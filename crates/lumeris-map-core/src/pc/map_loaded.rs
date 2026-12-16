//! c-player-map-loaded (0x11FE): the enter-map sequence. Each module's part is its `on_map_loaded` step function,
//! called once at the position of its first step; the PC-specific steps are inline.

use lumeris_db::data::gd;
use lumeris_db::map::MapFlags;
use lumeris_lib::Packet;

use super::{info, self_pc, tasks, today};
use crate::events::EventType;
use crate::ids::SessionId;
use crate::packets::pc as pk;
use crate::session::SessionState;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::flags::map_has_flag;
use crate::{HResult, combat, content, housing, item, partner, quest, script, social, timed};

/// Grants or removes the `no_save` map skills: 2457 on an `odwar` map and 10500 on a Dominion map for WRP rank
/// <= 10; each is removed elsewhere. A skill missing from the skill data is skipped instead of being dereferenced.
fn grant_map_skills(w: &mut World, k: lumeris_db::ids::ActorKey, map: u32) -> HResult {
    let odwar = gd().odwar.get(&map).is_some();
    let dominion = map_has_flag(w, map, MapFlags::DOMINION.0 as u32);
    let pc = w.pc_mut(k)?;
    let want = [(2457, odwar), (10500, dominion && pc.wrp_ranking <= 10)];
    for (id, on) in want {
        if !on {
            pc.skills.remove(&id);
        } else if !pc.skills.contains_key(&id)
            && let Some(mut sk) = gd().skills.get_skill(id, 1)
        {
            sk.no_save = true;
            pc.skills.insert(id, sk);
        }
    }
    Ok(())
}

/// Handles c-player-map-loaded (0x11FE).
pub fn on_map_loaded(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    // security: one map-loaded per map change (every register sets `Loading`); a replay would re-arm the regen tasks.
    if w.session(sid)?.state != SessionState::Loading {
        return Ok(());
    }
    w.session_mut(sid)?.api_items_checked = false;
    crate::world::actors::on_map_loaded(w, sid)?; // runs before the timed steps; the order is unobservable (other maps)
    timed::on_map_loaded(w, sid)?;

    // BGM, weather and sky
    let pc = w.pc_mut(k)?;
    let map = pc.map_id;
    let temp_bgm = pc.t_int["TempBGM"];
    let (bgm, weather, sky) = quest::quest::seasonal_map_visuals(map);
    if temp_bgm > 0 {
        pc.t_int.remove("TempBGM");
        w.send(sid, pk::change_bgm(temp_bgm as u32, 50, 100));
    } else if bgm > 0 {
        w.send(sid, pk::change_bgm(bgm, 50, 100));
    }
    if weather > 0 {
        w.send(sid, pk::fg_weather(weather));
    }
    if sky > 0 {
        w.send(sid, pk::fg_sky(sky));
    }

    partner::on_map_loaded(w, sid)?;
    housing::on_map_loaded(w, sid)?; // flying garden
    content::on_map_loaded(w, sid)?; // dungeon

    // status, equipment and buffs
    crate::status_calc::calc_status(w, k);
    item::send_equip(w, k);
    crate::world::pc_view::on_actor_change_buff(w, sid, k, None);
    // possession partners change the visible char info
    let pc = w.pc(k)?;
    if pc.possession_partner_slot_id_in_right_hand != 0
        || pc.possession_partner_slot_id_in_left_hand != 0
        || pc.possession_partner_slot_id_in_accesory != 0
        || pc.possession_partner_slot_id_in_clothes != 0
    {
        broadcast(w, EventType::CharInfoUpdate, None, k, true);
    }

    quest::on_map_loaded(w, sid)?; // quest info, points, count, time, status
    quest::navi::send_current_steps(w, sid); // navigation target markers
    send_stamp(w, sid);
    social::tamaire::send_tamaire(w, sid);
    social::tamaire::reward_lender(w, sid);
    send_title_list(w, sid);
    send_wrp_ranking(w, sid);
    grant_map_skills(w, k, map)?;
    combat::on_map_loaded(w, sid)?;

    // heart skills, bond master skill, player info
    combat::skill::send_heart_skill_list(w, sid);
    social::bond::update_master_skill(w, sid);
    info::send_player_info(w, sid);
    // WRP map greeting
    if map_has_flag(w, map, MapFlags::WRP.0 as u32)
        && let Some(t) = crate::l10n::strings().wrp_enter
    {
        send_system_text(w, sid, t);
    }
    social::on_map_loaded(w, sid)?; // bond list, party info, ring info, party positions
    info::send_ring_ff(w, sid);

    // theater movie of the map
    let secs = chrono::Local::now().time().signed_duration_since(chrono::NaiveTime::MIN).num_seconds() as u32;
    if let Some(m) = gd().theater.next_movie(map, secs) {
        let url = m.url.clone();
        let welcome = crate::l10n::strings().theater_welcome.unwrap_or_default();
        w.send(sid, pk::theater_info(pk::THEATER_MESSAGE, welcome));
        w.send(sid, pk::theater_info(pk::THEATER_MOVIE_ADDRESS, &url));
    }

    // PC tasks; the quest time task belongs to the quest module.
    tasks::add(w, k, tasks::AUTO_SAVE, Box::new(tasks::AutoSave { pc: k }));
    if map_has_flag(w, map, MapFlags::HEALING.0 as u32) {
        tasks::add(w, k, tasks::CITY_RECOVER, Box::new(tasks::CityRecover { pc: k }));
    } else {
        w.remove_task(k, tasks::CITY_RECOVER.0);
    }
    let harsh = MapFlags::COLD.0 | MapFlags::HOT.0 | MapFlags::WET.0;
    if map_has_flag(w, map, harsh as u32) {
        tasks::add(w, k, tasks::CITY_DOWN, Box::new(tasks::CityDown { pc: k }));
    } else {
        w.remove_task(k, tasks::CITY_DOWN.0);
    }
    if w.pc(k)?.possession_target != 0 {
        partner::tasks::start_possession_recover(w, k);
    }

    // intentional (client-visible): the actor id of login-finished is never set.
    w.send(sid, pk::login_finished());
    w.session_mut(sid)?.state = SessionState::Loaded;

    script::on_map_loaded(w, sid)?; // next-map event, then the map default event
    if map == 90001999 {
        crate::world::custom_map::enter_ff_on_map_loaded(w, sid);
    }
    quest::quest::send_npc_states(w, sid);

    // walking speed
    w.pc_mut(k)?.set_speed(410);
    info::send_actor_speed(w, sid, 410);
    if w.pc(k)?.trance_id != 0 {
        broadcast(w, EventType::CharInfoUpdate, None, k, true);
    }

    content::defwar::send_info_on_enter(w, sid);
    item::on_map_loaded(w, sid)?; // API item check
    item::window::on_map_loaded(w, sid)?;

    // The daily stamp key is stored in one fixed "m/d/Y" format, independent of locale.
    if w.pc(k)?.a_str["DailyStamp_DAY"] != today("%-m/%-d/%Y") {
        w.send(sid, pk::show_daily_stamp(1));
    }
    timed::on_map_loaded_boosts(w, sid) // the map default event starts from the script step above
}

/// Sends both stamp pages.
pub fn send_stamp(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let stamp = pc.stamp;
    w.send(sid, pk::stamp_info(0, &stamp));
    w.send(sid, pk::stamp_info(1, &stamp));
}

/// A record counter from `a_str[k]` parsed as u64; empty or malformed counts as 0.
fn record(pc: &lumeris_db::actor::ActorPc, k: &str) -> u64 {
    pc.a_str[k].parse().unwrap_or(0)
}

/// Sends the owned and new title records.
pub fn send_title_list(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    // the owned and new bits live where check_title and unlock_title keep them
    let titles: [u64; 5] = std::array::from_fn(|i| record(pc, &format!("称号记录{}", i + 1)));
    let new: [u64; 5] = std::array::from_fn(|i| record(pc, &format!("N称号记录{}", i + 1)));
    let b = pk::title_list([&[0; 3], &[0; 3], &titles, &new]);
    w.send(sid, b);
}

/// Sends the PC's WRP ranking (0x0236) to itself.
pub fn send_wrp_ranking(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let b = pk::wrp_ranking(pc.actor_id.0, pc.wrp_ranking);
    w.send(sid, b);
}
