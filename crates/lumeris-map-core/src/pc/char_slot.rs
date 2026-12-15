//! char-slot 0x01FD: load the character and put it into the world.

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::data::gd;
use lumeris_db::exp::PcLevel;
use lumeris_db::global::{PcRace, pos_x8to16, pos_y8to16};
use lumeris_db::item::EquipSlot;
use lumeris_lib::Packet;

use super::{info, map_size, tasks};
use crate::db_writer::DbJob;
use crate::ids::SessionId;
use crate::session::SessionState;
use crate::world::actors::{current_key, insert_actor, register_actor};
use crate::world::instance::is_map_instance;
use crate::world::{HandlerKind, World};
use crate::{HErr, HResult};

/// char-slot slot: `[6] u8`.
pub fn parse_char_slot(p: &mut Packet) -> Result<u8, HErr> {
    Ok(p.get_u8_at(6)?)
}

/// Handles char-slot (0x01FD). The DB read runs off the world lock; `enter_world` does the rest once the load
/// completes.
pub fn on_char_slot(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = parse_char_slot(p)?;
    let s = w.session(sid)?;
    if s.state != SessionState::Authenticated || s.core.char_slot_pending {
        return Ok(());
    }
    let account = s.account.as_ref().ok_or(HErr::NotInWorld)?.account_id;
    let echo = p.data.clone();
    // writes queued while the account sat in character select (an offline bond break, ...) land first
    let dbq = w.db.clone();
    w.session_mut(sid)?.core.char_slot_pending = true;
    w.spawn.db_then(
        move |db| {
            Box::pin(async move {
                dbq.barrier().await;
                let chars = db.get_chars(account).await.ok()?;
                // an empty slot drops the packet
                let id = chars.into_iter().find(|(c, _)| c.slot == slot)?.0.char_id;
                db.load_char(id).await.ok().flatten()
            })
        },
        move |w, rec| {
            if let Ok(s) = w.session_mut(sid) {
                s.core.char_slot_pending = false;
            }
            let Some(rec) = rec else { return };
            match ActorPc::from_record(rec, gd()) {
                Ok(pc) => enter_world(w, sid, pc, &echo),
                Err(e) => tracing::warn!("char slot {slot}: {e}"),
            }
        },
    );
    Ok(())
}

/// The EXP floor of `level` in the column `col`.
fn exp_floor(level: u8, col: fn(&PcLevel) -> u64) -> u64 {
    gd().exp.get(u32::from(level)).map_or(lumeris_db::exp::EXP_UNKNOWN, col)
}

/// Puts a loaded character into the world.
/// A saved possession target still holds only if the actor with that id on the character's map names this character
/// as its possessor: a PC host's equipment (id below 10000) or a dropped item (10000 and up).
fn possession_target_holds(w: &World, pc: &ActorPc) -> bool {
    let Some(a) = w
        .maps
        .get(&pc.map_id)
        .and_then(|m| m.actors_by_id.get(&lumeris_db::ids::ActorId(pc.possession_target)))
        .and_then(|&k| w.resolve(k))
    else {
        return false;
    };
    let me = Some(pc.char_id);
    match &a.actor {
        Actor::Pc(h) if pc.possession_target < 10000 => {
            [EquipSlot::ChestAcce, EquipSlot::UpperBody, EquipSlot::RightHand, EquipSlot::LeftHand]
                .iter()
                .any(|&s| h.inventory.equipment(s).is_some_and(|it| it.possessioned_actor == me))
        }
        Actor::Item(ai) if pc.possession_target >= 10000 => ai.item.possessioned_actor == me,
        _ => false,
    }
}

pub fn enter_world(w: &mut World, sid: SessionId, mut pc: ActorPc, echo: &[u8]) {
    let Some(account) = w.session(sid).ok().filter(|s| s.state == SessionState::Authenticated).and_then(|s| s.account.as_ref())
    else {
        return;
    };
    // security: the character must not already be held by a live session, and no other session of the account may
    // hold or be loading a PC. A sessionless PC (golem owner / possession host left by logout, already saved) does not
    // block; a golem owner is reclaimed below.
    let account = account.account_id;
    let held = w.pc_by_char.get(&pc.char_id).and_then(|&k| w.session_of(k)).is_some_and(|o| w.sessions.contains_key(&o));
    let twice = w.sessions.iter().any(|(&o, s)| {
        o != sid
            && s.account.as_ref().is_some_and(|a| a.account_id == account)
            && (s.pc.is_some() || matches!(s.state, SessionState::Loading | SessionState::Loaded))
    });
    if held || twice {
        tracing::warn!("char slot: char {} or its account is already in the world", pc.char_id.0);
        return;
    }
    // security: the possession host this character left at logout is released and removed. Otherwise the char id
    // moves to the new PC, which can possess again while the old host still counts it as its possessor (one bonus on
    // any number of hosts, and one more ghost PC per relog).
    if let Some(&old) = w.pc_by_char.get(&pc.char_id)
        && w.pc(old).is_ok_and(|p| p.possession_target != 0)
    {
        crate::partner::possession::cancel_possession(w, old, lumeris_db::global::PossessionPosition::None);
        let hosts: Vec<_> = w.pc_by_char.values().copied().collect();
        for h in hosts {
            let Ok(p) = w.pc_mut(h) else { continue };
            for s in [EquipSlot::ChestAcce, EquipSlot::UpperBody, EquipSlot::RightHand, EquipSlot::LeftHand] {
                if let Some(it) = p.inventory.equipment_mut(s).filter(|it| it.possessioned_actor == Some(pc.char_id)) {
                    it.possessioned_actor = None;
                }
            }
        }
        crate::world::actors::drop_actor(w, old);
        pc.possession_target = 0;
    }
    if pc.dual_job_id != 0
        && let Some(d) = pc.player_dual_job_list.get(&pc.dual_job_id)
    {
        pc.dual_job_level = d.dual_job_level;
    }
    // a golem standing for this character is handed back (after the duplicate check above)
    crate::partner::golem::reclaim_on_login(w, sid, &mut pc);
    // not yet done: riding pets and the per-character statistics are not set up here.
    if pc.possession_target != 0 && !possession_target_holds(w, &pc) {
        pc.possession_target = 0;
        pc.possession_position = lumeris_db::global::PossessionPosition::None;
    }
    pc.online = true;

    // map resolution
    let hosted = |w: &World, m: u32| w.maps.contains_key(&m);
    if !hosted(w, pc.map_id) {
        if !hosted(w, pc.save_map) || is_map_instance(w, pc.save_map) {
            let start = w.startup.get(&(pc.race as u8)).map(|s| s.start_map);
            pc.save_map = start.filter(|&m| hosted(w, m) && !is_map_instance(w, m)).unwrap_or(10023100);
            pc.save_x = 242;
            pc.save_y = 128;
        }
        pc.map_id = pc.save_map;
        if pc.c_int.contains_key("Beginner_Map") {
            pc.c_int["Beginner_Map"] = 0;
        }
        let (width, height) = map_size(pc.map_id);
        pc.x = pos_x8to16(pc.save_x, width);
        pc.y = pos_y8to16(pc.save_y, height);
    }
    if pc.possession_target == 0
        && let Some(i) = w.maps.get(&pc.map_id).and_then(|m| m.inst.as_ref())
    {
        pc.map_id = i.exit_map;
        let (width, height) = map_size(i.exit_map);
        pc.x = pos_x8to16(i.exit_x, width);
        pc.y = pos_y8to16(i.exit_y, height);
    }

    // EXP floors
    if pc.race != PcRace::Dem {
        pc.cexp = pc.cexp.max(exp_floor(pc.level(), |l| l.cexp));
        pc.dominion_cexp = pc.dominion_cexp.max(exp_floor(pc.dominion_level(), |l| l.cexp));
        pc.dominion_jexp = pc.dominion_jexp.max(exp_floor(pc.dominion_job_level(), |l| l.jexp2));
        let floor = if pc.job == pc.job_basic() {
            exp_floor(pc.job_level1(), |l| l.jexp)
        } else if pc.job == pc.job_2x() {
            exp_floor(pc.job_level2x(), |l| l.jexp2)
        } else if pc.job == pc.job_2t() {
            exp_floor(pc.job_level2t(), |l| l.jexp2)
        } else {
            exp_floor(pc.job_level3(), |l| l.jexp3)
        };
        pc.jexp = pc.jexp.max(floor);
    }
    // Dominion stat floors; a race without a startup entry is skipped.
    if let Some(s) = w.startup.get(&(pc.race as u8)) {
        pc.dominion_str = pc.dominion_str.max(s.str_);
        pc.dominion_dex = pc.dominion_dex.max(s.dex);
        pc.dominion_int = pc.dominion_int.max(s.int);
        pc.dominion_vit = pc.dominion_vit.max(s.vit);
        pc.dominion_agi = pc.dominion_agi.max(s.agi);
        pc.dominion_mag = pc.dominion_mag.max(s.mag);
    }
    // WRP ranking and joint job
    pc.wrp_ranking = crate::social::wrp::ranking_of(w, pc.char_id);
    let items = &gd().items.items;
    if let Some(j) = pc
        .inventory
        .equipments()
        .iter()
        .flatten()
        .map(|i| i.base_data(items).joint_job)
        .find(|j| *j != lumeris_db::global::PcJob::NONE)
    {
        pc.job_joint = j;
    }
    // the HP 0 warp runs before the PC is registered, so it registers on the save map rather than the old one
    if pc.hp == 0 {
        if pc.save_map == 0 {
            pc.save_map = 10023000;
            pc.save_x = 123;
            pc.save_y = 233;
        }
        pc.map_id = pc.save_map;
        let (width, height) = map_size(pc.map_id);
        pc.x = pos_x8to16(pc.save_x, width);
        pc.y = pos_y8to16(pc.save_y, height);
        pc.hp = 1;
    }

    // put the PC into the world
    let (char_id, map_id) = (pc.char_id, pc.map_id);
    let k = insert_actor(w, Actor::Pc(Box::new(pc)), HandlerKind::Pc(Some(sid)));
    if let Ok(s) = w.session_mut(sid) {
        s.pc = Some(k);
        s.char_id = Some(char_id);
    }
    // bond data, party and ring online
    let _ = crate::social::on_login(w, sid);
    register_actor(w, k, map_id);
    // registration gives the PC its wire id, which is part of the key
    let k = current_key(w, k).unwrap_or(k);
    if let Ok(s) = w.session_mut(sid) {
        s.state = SessionState::Loading;
    }

    // ring castle maps
    if map_id == 90001999 || map_id == 91000999 {
        info::send_goto_ff(w, sid);
        // intentional: the client gets the received char-slot packet echoed back here instead of 0x122A
        w.send(sid, echo.to_vec());
    }
    // recovery task and status
    tasks::add(w, k, tasks::RECOVER, Box::new(tasks::Recover { pc: k }));
    crate::status_calc::calc_status(w, k);
    // `online = 1` is written only when SQL logging is on
    if crate::config::cfg().sql_log {
        w.db.push(DbJob::SetOnline(char_id, true));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::ActorPc;
    use lumeris_db::model::Account;

    use crate::session::SessionState;
    use crate::testkit::{FIXTURE_MAP, TestWorld};

    fn at_char_select(t: &mut TestWorld, account_id: u32) -> crate::ids::SessionId {
        let sid = t.add_session();
        let s = t.w.sessions.get_mut(&sid).unwrap();
        s.state = SessionState::Authenticated;
        s.account = Some(Account { account_id, ..Default::default() });
        sid
    }

    fn pc_of(t: &TestWorld, char_id: lumeris_db::ids::CharId) -> ActorPc {
        let mut pc = ActorPc::new();
        pc.char_id = char_id;
        pc.map_id = FIXTURE_MAP;
        pc.hp = 1;
        pc.name = format!("{}", t.w.next_gen);
        pc
    }

    #[test]
    fn enter_world_refuses_a_second_copy() {
        let mut t = TestWorld::new();
        let (old, k) = t.add_pc(FIXTURE_MAP, 0, 0);
        t.w.sessions.get_mut(&old).unwrap().account = Some(Account { account_id: 7, ..Default::default() });
        let held = t.w.pc(k).unwrap().char_id;
        // same character from another account's session
        let other = at_char_select(&mut t, 8);
        let pc = pc_of(&t, held);
        t.step(|w| super::enter_world(w, other, pc, &[]));
        assert_eq!(t.w.sessions[&other].pc, None);
        assert_eq!(t.w.pc_by_char[&held], k);
        // another character of the account that is already in the world
        let same = at_char_select(&mut t, 7);
        let pc = pc_of(&t, lumeris_db::ids::CharId(held.0 + 100));
        t.step(|w| super::enter_world(w, same, pc, &[]));
        assert_eq!(t.w.sessions[&same].pc, None);
        // an unrelated account still enters
        let fresh = at_char_select(&mut t, 9);
        let pc = pc_of(&t, lumeris_db::ids::CharId(held.0 + 200));
        t.step(|w| super::enter_world(w, fresh, pc, &[]));
        assert!(t.w.sessions[&fresh].pc.is_some());
    }
}
