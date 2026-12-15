//! PC tasks: one `MapTask` struct each.

use lumeris_db::actor::{ActorPc, PlayerMode};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::persist::{CharSave, SaveScope};

use super::today;
use crate::HResult;
use crate::db_writer::DbJob;
use crate::events::EventType;
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::World;
use crate::world::broadcast::broadcast;

/// (name, due ms, period ms) of each PC task.
pub const PING: (&str, i32, i32) = ("Ping", 0, 10_000);
pub const RECOVER: (&str, i32, i32) = ("Recover", 3_000, 3_000);
pub const AUTO_SAVE: (&str, i32, i32) = ("AutoSave", 0, 300_000);
pub const CITY_RECOVER: (&str, i32, i32) = ("CityRecover", 5_000, 5_000);
pub const CITY_DOWN: (&str, i32, i32) = ("CityDown", 5_000, 5_000);
pub const REGENERATION: (&str, i32, i32) = ("Regeneration", 5_000, 5_000);

/// Registers task `t` under the name of one of the constants above and activates it.
pub fn add(w: &mut World, pc: ActorKey, (name, due, period): (&str, i32, i32), t: Box<dyn MapTask>) {
    w.add_task(pc, name, t, due, period);
}

macro_rules! pc_task {
    ($($(#[$m:meta])* $name:ident => $body:ident),* $(,)?) => {$(
        $(#[$m])*
        pub struct $name {
            pub pc: ActorKey,
        }

        impl MapTask for $name {
            fn name(&self) -> &str {
                stringify!($name)
            }

            fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
                $body(w, self.pc, me)
            }
        }
    )*};
}

pc_task!(
    /// Daily-login counters, NC point reward and recover restart (0 / 10 s).
    Ping => ping,
    /// Natural recovery check (3 s / 3 s).
    Recover => recover,
    /// Periodic item save (0 / 300 s).
    AutoSave => auto_save,
    /// Town healing on healing maps (5 s / 5 s).
    CityRecover => city_recover,
    /// HP drain on cold, hot and wet maps (5 s / 5 s).
    CityDown => city_down,
    /// 10% HP/MP/SP regeneration (5 s / 5 s).
    Regeneration => regeneration,
);

/// Online-time and consecutive-login counters; this task stores title progress but does not evaluate titles.
fn daily_login(pc: &mut ActorPc) {
    pc.a_int["AccumulatedOnlineTime10sPlus1"] += 1;
    if pc.a_int["AccumulatedOnlineTime10sPlus1"] >= 360 {
        pc.a_int["AccumulatedOnlineTime10sPlus1"] = 0;
        pc.a_int["AccumulatedOnlineHours"] += 1;
    }
    let now = today("%Y-%m-%d");
    let mark = pc.a_str["ConsecutiveLoginRecord"].clone();
    if mark != now {
        pc.a_str["ConsecutiveLoginRecord"] = now.clone();
        let consecutive = chrono::NaiveDate::parse_from_str(&mark, "%Y-%m-%d").ok().is_some_and(|d| {
            let days =
                (chrono::Local::now().naive_local() - d.and_time(chrono::NaiveTime::MIN)).as_seconds_f64() / 86400.0;
            (1.0..=2.0).contains(&days)
        });
        if !mark.is_empty() && !consecutive {
            for k in ["Title20Progress", "Title21Progress", "Title22Progress"] {
                pc.a_int[k] = 1;
            }
        }
    } else if pc.a_int["Title20Progress"] == 0 {
        for k in ["Title20Progress", "Title21Progress", "Title22Progress"] {
            pc.a_int[k] = 2;
        }
    }
}

/// The ping task body.
fn ping(w: &mut World, k: ActorKey, _me: TaskId) -> HResult {
    let now = chrono::Local::now().naive_local();
    let pc = w.pc_mut(k)?;
    daily_login(pc);
    crate::timed::check_nc_point_reward(w, k, now);
    add(w, k, RECOVER, Box::new(Recover { pc: k }));
    // intentional: `last_ping - now` is never positive, so the 120 s ping timeout never fires.
    if let Some(sid) = w.session_of(k)
        && let Ok(s) = w.session(sid)
        && s.last_ping.saturating_duration_since(tokio::time::Instant::now()).as_secs() > 120
    {
        s.kick.notify_one();
    }
    Ok(())
}

/// The recover task body; it runs no buff check.
fn recover(w: &mut World, k: ActorKey, me: TaskId) -> HResult {
    let registered = w.actor_rt(k)?.tasks.get("Recover").copied();
    let pc = w.pc_mut(k)?;
    let now = chrono::Local::now().naive_local();
    if (now - pc.t_time["LastNaturalRecoveryTime"]).as_seconds_f64() < 3.0 {
        w.remove_task(k, "Recover");
        w.deactivate_task(me);
        return Ok(());
    }
    if registered.is_some_and(|id| id != me) {
        w.deactivate_task(me);
        return Ok(());
    }
    pc.t_time["LastNaturalRecoveryTime"] = now;
    let sit = pc.map_id == 91000999 && pc.furniture_id != 0 && pc.furniture_id != 255;
    let stop_mode = pc.mode() == PlayerMode::KnightEast;
    if pc.hp > 0 && pc.buff.test(BuffFlag::Dead) {
        pc.buff.set(BuffFlag::Dead, false);
        pc.buff.set(BuffFlag::TurningPurple, false);
    }
    let alive = pc.hp > 0 && !pc.buff.test(BuffFlag::TurningPurple) && !pc.buff.test(BuffFlag::Dead);
    if registered.is_none()
        && let Ok(rt) = w.actor_rt_mut(k)
    {
        rt.tasks.insert("Recover".to_owned(), me);
    }
    if sit {
        broadcast(w, EventType::FurnitureSit, None, k, true);
    }
    if stop_mode || !alive {
        w.remove_task(k, "Recover");
    }
    Ok(())
}

/// The auto-save task body: saves the items, not the full char info.
fn auto_save(w: &mut World, k: ActorKey, me: TaskId) -> HResult {
    let pc = w.pc(k)?;
    if !pc.online {
        w.deactivate_task(me);
        return Ok(());
    }
    let save = CharSave::capture(pc, SaveScope { item_info: true, full_info: false }, &gd().maps);
    w.db.push(DbJob::SaveChar(Box::new(save), None));
    Ok(())
}

/// Adds `add` with u32 wrap-around, then clamps to `max`.
fn heal(cur: u32, add: i64, max: u32) -> u32 {
    cur.wrapping_add(add as u32).min(max)
}

/// One town-healing HP tick: `max_hp * (100 + vit/3) / 2000` in i64 (also the hot spring status rate).
pub(crate) fn town_hp_regen(pc: &ActorPc) -> i64 {
    let vit = i64::from(pc.vit) + i64::from(pc.status.vit_item) + i64::from(pc.status.vit_rev);
    i64::from(pc.max_hp) * (100 + vit / 3) / 2000
}

/// The town-healing body: `max * (100 + stats/3) / 2000` (SP uses `/6`) computed in i64.
fn city_recover(w: &mut World, k: ActorKey, _me: TaskId) -> HResult {
    let pc = w.pc_mut(k)?;
    if pc.hp >= pc.max_hp && pc.mp >= pc.max_mp && pc.sp >= pc.max_sp {
        return Ok(());
    }
    let hp_add = town_hp_regen(pc);
    let s = &pc.status;
    let mag = i64::from(pc.mag) + i64::from(s.mag_item) + i64::from(s.mag_rev);
    let sp = i64::from(pc.int)
        + i64::from(pc.vit)
        + i64::from(s.int_item)
        + i64::from(s.int_rev)
        + i64::from(s.vit_rev)
        + i64::from(s.vit_item);
    pc.hp = heal(pc.hp, hp_add, pc.max_hp);
    pc.mp = heal(pc.mp, i64::from(pc.max_mp) * (100 + mag / 3) / 2000, pc.max_mp);
    pc.sp = heal(pc.sp, i64::from(pc.max_sp) * (100 + sp / 6) / 2000, pc.max_sp);
    broadcast(w, EventType::HpmpspUpdate, None, k, true);
    Ok(())
}

/// The harsh-climate body: -5 HP per tick, never below 1.
fn city_down(w: &mut World, k: ActorKey, _me: TaskId) -> HResult {
    let pc = w.pc_mut(k)?;
    pc.hp = if pc.hp > 5 { pc.hp - 5 } else { 1 };
    broadcast(w, EventType::HpmpspUpdate, None, k, true);
    Ok(())
}

/// The regeneration body: a knight-east stop removes the task but still runs the body once.
fn regeneration(w: &mut World, k: ActorKey, _me: TaskId) -> HResult {
    if w.pc(k)?.mode() == PlayerMode::KnightEast {
        w.remove_task(k, "Regeneration");
    }
    let pc = w.pc_mut(k)?;
    pc.hp = heal(pc.hp, (0.1f32 * pc.max_hp as f32) as i64, pc.max_hp);
    pc.mp = heal(pc.mp, (0.1f32 * pc.max_mp as f32) as i64, pc.max_mp);
    pc.sp = heal(pc.sp, (0.1f32 * pc.max_sp as f32) as i64, pc.max_sp);
    broadcast(w, EventType::HpmpspUpdate, None, k, true);
    Ok(())
}
