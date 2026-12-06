//! Tasks owned by the timed module: theater, farm harvest and the dungeon countdown.

use chrono::{NaiveDateTime, Timelike};
use lumeris_db::data::gd;
use lumeris_db::econ::garden::FfGarden;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_db::persist::FfSave;

use crate::HResult;
use crate::ids::TaskId;
use crate::l10n::{fmt_net, strings};
use crate::packets::timed as P;
use crate::sched::{Due, MapTask};
use crate::world::World;

/// Local seconds since midnight.
pub fn secs_of_day(now: NaiveDateTime) -> u32 {
    now.time().num_seconds_from_midnight()
}

/// The theater task (one instance, first due at once, then every 60 s).
pub struct Theater;

impl MapTask for Theater {
    fn name(&self) -> &str {
        "Theater"
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        theater_tick(w, secs_of_day(chrono::Local::now().naive_local()));
        Ok(())
    }
}

/// Online PCs of a map snapshot, in `actors_by_id` order.
fn online_pcs(w: &World, keys: &[ActorKey]) -> Vec<ActorKey> {
    keys.iter().copied().filter(|&k| w.pc(k).is_ok_and(|p| p.online)).collect()
}

/// One theater tick for local time of day `now_s`: per theater map, the countdown messages at 10/7/5/3/2/1 minutes
/// (with the ticket check at 10), then PLAY at 0, which takes one ticket.
pub fn theater_tick(w: &mut World, now_s: u32) {
    let theater = &gd().theater;
    for (j, _) in theater.maps() {
        let movie = theater.next_movie(j, now_s);
        // intentional: a theater map that is not hosted ends the whole tick.
        let Some(map) = w.maps.get(&j) else { return };
        let snapshot: Vec<ActorKey> = map.actors_by_id.values().copied().collect();
        let map_name = map.info.name.clone();
        let Some(movie) = movie else { continue };
        let min = (i64::from(movie.start) - i64::from(now_s)) / 60;
        match min {
            10 | 7 | 5 | 3 | 2 | 1 => {
                tracing::info!("{map_name} is going to play <{}> in {min} minutes", movie.name);
                let countdown = fmt_net(strings().theater_countdown.unwrap_or_default(), &[&movie.name, &min]);
                for k in online_pcs(w, &snapshot) {
                    if min == 10 {
                        // intentional: a PC without the ticket item ends the whole tick.
                        let Some(stack) = w
                            .pc(k)
                            .ok()
                            .and_then(|p| p.inventory.get_item_by(movie.ticket, SearchType::ItemId))
                            .map(|i| i.stack)
                        else {
                            return;
                        };
                        if stack == 0 {
                            crate::world::map_change::send_actor_to_map(w, k, j.wrapping_sub(10000), 10, 1, false);
                        } else if let Some(sid) = w.session_of(k) {
                            let welcome = strings().theater_welcome.unwrap_or_default();
                            w.send(sid, P::theater_info(P::THEATER_MESSAGE, Some(welcome)));
                            w.send(sid, P::theater_info(P::THEATER_MOVIE_ADDRESS, Some(&movie.url)));
                        }
                    }
                    let Some(sid) = w.session_of(k) else { continue };
                    if let Some(text) = &countdown {
                        w.send(sid, P::theater_info(P::THEATER_MESSAGE, Some(text)));
                    }
                    if min == 1 {
                        w.send(sid, P::theater_info(P::THEATER_STOP_BGM, None));
                    }
                }
            }
            // intentional, client-visible: with one movie a day, the ticks just before and just after its start
            // both compute 0 minutes, so PLAY is sent and a ticket taken twice.
            0 => {
                tracing::info!("{map_name} is now playing <{}>", movie.name);
                for k in online_pcs(w, &snapshot) {
                    crate::item::delete_item_id(w, k, movie.ticket, 1, true);
                    if let Some(sid) = w.session_of(k) {
                        w.send(sid, P::theater_info(P::THEATER_PLAY, Some("")));
                    }
                }
            }
            _ => {}
        }
    }
}

/// The farm auto-harvest task (one instance, first due after 60 s, then every 600 s). Sends no packets.
pub struct FarmHarvest;

impl MapTask for FarmHarvest {
    fn name(&self) -> &str {
        "FarmHarvest"
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        // the live ring gardens are the ones held by the housing module
        let ffs = w.housing.ff.values_mut().map(|st| (&mut st.ff, st.ring_name.as_str()));
        for save in farm_harvest(ffs, chrono::Utc::now().naive_utc()) {
            push_ff_save(w, save);
        }
        Ok(())
    }
}

/// Queues a flying garden save for the DB writer.
fn push_ff_save(w: &World, save: FfSave) {
    let save = std::sync::Arc::new(save);
    w.db.push(crate::db_writer::DbJob::Write {
        name: "ff_save",
        run: Box::new(move |db| {
            let s = save.clone();
            Box::pin(async move { db.ff_save(&s).await })
        }),
    });
}

/// The farm harvest tick: auto-harvests every loaded ring's farm; returns the saves to queue.
pub fn farm_harvest<'a>(rings: impl IntoIterator<Item = (&'a mut FfGarden, &'a str)>, now: NaiveDateTime) -> Vec<FfSave> {
    let mut saves = Vec::new();
    for (ff, name) in rings {
        if ff.ff_id != 0 && auto_harvest_ring(ff, now) {
            saves.push(ff.capture(name));
        }
    }
    saves
}

/// Every crop 7+ days past maturity goes into the harvest box as one piece of its category's first product (none for
/// an unknown seed); at most 5000 plots per call.
pub fn auto_harvest_ring(ff: &mut FfGarden, now: NaiveDateTime) -> bool {
    let crops = &gd().econ.crops;
    let (mut guard, mut harvested) = (0u32, 0u32);
    let box_ = &mut ff.harvest_box;
    ff.crop_plots.retain(|plot| {
        guard += 1;
        if guard > 5000 || plot.harvested || !plot.is_mature(now) || plot.days_since_mature(now) < 7 {
            return true;
        }
        let product = crops.get(plot.seed_item_id).and_then(|i| crops.products(i.category).first().copied());
        if let Some(p) = product.filter(|&p| p != 0) {
            box_.add(p, 1);
        }
        harvested += 1;
        false
    });
    if harvested == 0 {
        return false;
    }
    ff.farm_harvest_count = ff.farm_harvest_count.saturating_add(harvested);
    ff.recalc_farm_level();
    true
}

/// The dungeon collapse countdown (first due after 1 s, then every second).
pub struct DungeonTimer {
    pub dungeon: u32,
    /// The dungeon's maps, in order.
    pub maps: Vec<u32>,
    pub lifetime: i32,
    pub counter: i32,
}

/// The countdown announce for `rest` seconds, or `None` when this second is silent.
pub fn dungeon_countdown_text(rest: i32) -> Option<String> {
    const MARKS: [i32; 14] = [7200, 3600, 1800, 900, 600, 300, 240, 180, 120, 60, 50, 40, 30, 20];
    if !(MARKS.contains(&rest) || rest <= 15) {
        return None;
    }
    let s = strings();
    let time = match rest {
        3600.. => format!("{}{}", rest / 3600, s.itd_hour.unwrap_or_default()),
        60..3600 => format!("{}{}", rest / 60, s.itd_minute.unwrap_or_default()),
        _ => format!("{rest}{}", s.itd_second.unwrap_or_default()),
    };
    fmt_net(s.itd_crashing.unwrap_or_default(), &[&time])
}

impl MapTask for DungeonTimer {
    fn name(&self) -> &str {
        "Dungeon"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        self.counter = self.counter.saturating_add(1);
        let rest = self.lifetime.saturating_sub(self.counter);
        // `rest <= 0` (not just `== 0`) ends it, so a non-positive lifetime cannot announce forever.
        if rest <= 0 {
            w.deactivate_task(me);
            crate::extras::dungeon::destroy(w, self.dungeon, crate::extras::dungeon::DestroyType::TimeOver);
            return Ok(());
        }
        let Some(text) = dungeon_countdown_text(rest) else {
            return Ok(());
        };
        let pkt = crate::packets::pc::chat_public_announce(&text);
        for map in &self.maps {
            let Some(m) = w.maps.get(map) else { continue };
            let keys: Vec<ActorKey> = m.actors_by_id.values().copied().collect();
            for k in online_pcs(w, &keys) {
                if let Some(sid) = w.session_of(k) {
                    w.send(sid, pkt.clone());
                }
            }
        }
        Ok(())
    }
}

/// Starts the collapse countdown of `dungeon` with `lifetime_s` seconds.
pub fn spawn_dungeon_timer(w: &mut World, dungeon: u32, maps: Vec<u32>, lifetime_s: i32) -> TaskId {
    let t = DungeonTimer { dungeon, maps, lifetime: lifetime_s, counter: 0 };
    w.activate_task(Box::new(t), 1000, Due::Periodic { period_ms: 1000 })
}

/// Startup step, the timed part: the theater task, then the farm harvest task.
pub fn activate_system_tasks(w: &mut World) {
    w.activate_task(Box::new(Theater), 0, Due::Periodic { period_ms: 60_000 });
    w.activate_task(Box::new(FarmHarvest), 60_000, Due::Periodic { period_ms: 600_000 });
}
