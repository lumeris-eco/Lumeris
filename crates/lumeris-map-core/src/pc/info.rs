//! PC info senders shared by the enter-map sequence, the actor handlers and the housing code.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::exp::EXP_UNKNOWN;
use lumeris_db::global::{AttackType, DemForm, PcJob, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, EquipSlot, ItemType};
use lumeris_db::map::MapFlags;
use lumeris_db::status::required_bonus_point;

use super::{map_size, online_pc, ride_pet, self_pc};
use crate::events::EventType;
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::pc::{self as pk, ExtStats, LevelInfo};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::flags::map_has_flag;

/// Experience needed for `level`, read from the experience table column `col`.
fn exp_for(level: u32, col: fn(&lumeris_db::exp::PcLevel) -> u64) -> u64 {
    gd().exp.get(level).map_or(EXP_UNKNOWN, col)
}

/// Progress through the current level in per mille: `(cur - base) / (next - base) * 1000` computed in f32 and cast to
/// u32, with 1000 and above sent as 999.
fn exp_pct(cur: u64, level: u32, col: fn(&lumeris_db::exp::PcLevel) -> u64) -> u32 {
    let base = exp_for(level, col);
    let next = exp_for(level + 1, col);
    let pct = (cur.wrapping_sub(base) as f32 / next.wrapping_sub(base) as f32 * 1000.0) as u32;
    if pct >= 1000 { 999 } else { pct }
}

/// Sends the full player info block: stats, gold, HP/MP/SP, ranges, capacity, job, skills, level, exp and mode.
pub fn send_player_info(w: &mut World, sid: SessionId) {
    let Some((k, _)) = online_pc(w, sid) else {
        return;
    };
    // first, so a job change refreshes the H.E.ART tab too
    crate::combat::skill::send_heart_skill_list(w, sid);
    w.send(sid, pk::stats_break());
    send_gold_update(w, sid);
    send_actor_hpmpsp(w, sid, k);
    send_status(w, sid);
    send_range(w, sid);
    send_status_extend(w, sid);
    send_capacity(w, sid);
    send_player_job(w, sid);
    crate::combat::skill::send_skill_list(w, sid);
    send_player_level(w, sid);
    send_exp(w, sid);
    send_actor_mode(w, sid);
    crate::content::dem::send_cl(w, sid);
    send_motion_mask(w, sid);
    if let Some((_, pc)) = self_pc(w, sid) {
        let b = pk::expoint(pc.ex_stat_point, pc.stats_point(), pc.ex_skill_point);
        w.send(sid, b);
    }
    crate::content::dual_job::send_info(w, sid);
    crate::content::dual_job::send_skill_list(w, sid);
}

/// Casts the passive skills, sends the attack type and the player-info packet, then the full player info block.
pub fn send_char_info(w: &mut World, sid: SessionId) {
    let Some((k, _)) = online_pc(w, sid) else {
        return;
    };
    (hooks().skill.cast_passive_skills)(w, k);
    send_attack_type(w, sid);
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let (width, height) = map_size(pc.map_id);
    let cx = pk::info::PlayerInfoCtx {
        width,
        height,
        possession_is_item: pc.possession_target >= 10000,
        ride_pet: ride_pet(w, pc),
    };
    let b = pk::info::player_info(pc, cx, &gd().items.items);
    w.send(sid, b);
    send_player_info(w, sid);
}

/// Sends the current gold.
pub fn send_gold_update(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let b = pk::gold_update(pc.gold() as u64);
    w.send(sid, b);
}

/// Sends the max and current HP/MP/SP/EP of actor `a`; for the PC itself also updates its party member entry.
pub fn send_actor_hpmpsp(w: &mut World, sid: SessionId, a: ActorKey) {
    let Some((me, _)) = online_pc(w, sid) else {
        return;
    };
    let Ok(x) = w.actor(a) else { return };
    let id = x.actor_id.0;
    let max = pk::max_hpmpsp(id, [x.max_hp, x.max_mp, x.max_sp, x.max_ep]);
    let cur = pk::hpmpsp(id, [x.hp, x.mp, x.sp, x.ep]);
    w.send(sid, max);
    w.send(sid, cur);
    if a == me
        && let Ok(pc) = w.pc(me)
        && pc.party_id.is_some()
    {
        let c = pc.char_id;
        crate::social::party::update_member_hpmpsp(w, c);
    }
}

/// Sends the equipped attack range.
pub fn send_range(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let b = pk::item_equip_range(pc.range);
    w.send(sid, b);
}

/// Sends the PC's own actor mode through `on_player_mode`.
pub fn send_actor_mode(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    super::view::on_player_mode(w, sid, k, None);
}

/// Sends the base, job and dual-job levels and the stat and skill points.
pub fn send_player_level(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let l = LevelInfo {
        level: pc.level(),
        job_levels: [pc.job_level1(), pc.job_level2x(), pc.job_level2t(), pc.job_level3()],
        // A dual job missing from the list sends level 0.
        dual: (pc.dual_job_id != 0)
            .then(|| pc.player_dual_job_list.get(&pc.dual_job_id).map_or(0, |d| d.dual_job_level)),
        stats_point: pc.stats_point(),
        skill_points: [pc.skill_point(), pc.skill_point2x(), pc.skill_point2t(), pc.skill_point3()],
    };
    w.send(sid, pk::player_level(&l));
}

/// Sends the job, the joint job and the dual-job id.
pub fn send_player_job(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let joint = (pc.job_joint != PcJob::NONE).then_some(u32::from(pc.job_joint.0));
    let b = pk::player_job(u32::from(pc.job.0), joint, u16::from(pc.dual_job_id));
    w.send(sid, b);
}

/// The s-player-status arrays (str, dex, int, vit, agi, mag): base, correction and bonus-point cost.
pub fn status_arrays(pc: &ActorPc) -> ([u16; 6], [i16; 6], [u16; 6]) {
    let s = &pc.status;
    let base_stats = [pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag];
    let chips = [s.str_chip, s.dex_chip, s.int_chip, s.vit_chip, s.agi_chip, s.mag_chip];
    let rev = [s.str_rev, s.dex_rev, s.int_rev, s.vit_rev, s.agi_rev, s.mag_rev];
    let rest = [
        [s.str_item, s.str_mario, s.str_skill, s.str_iris],
        [s.dex_item, s.dex_mario, s.dex_skill, s.dex_iris],
        [s.int_item, s.int_mario, s.int_skill, s.int_iris],
        [s.vit_item, s.vit_mario, s.vit_skill, s.vit_iris],
        [s.agi_item, s.agi_mario, s.agi_skill, s.agi_iris],
        [s.mag_item, s.mag_mario, s.mag_skill, s.mag_iris],
    ];
    let plain = pc.form == DemForm::Machina || pc.race != PcRace::Dem;
    let mut base = [0u16; 6];
    let mut revide = [0i16; 6];
    let mut bonus = [0u16; 6];
    for i in 0..6 {
        base[i] = (i32::from(base_stats[i]) + i32::from(chips[i])) as u16;
        let chip = if plain { 0 } else { i32::from(chips[i]) };
        let r = i32::from(rev[i]) - chip + rest[i].iter().map(|v| i32::from(*v)).sum::<i32>();
        revide[i] = r as i16;
        bonus[i] = required_bonus_point(base_stats[i]);
    }
    (base, revide, bonus)
}

/// Sends s-player-status.
pub fn send_status(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let (base, revide, bonus) = status_arrays(pc);
    w.send(sid, pk::player_status(base, revide, bonus));
}

/// The status-extend block; with `atk1_by_type` the first attack pair follows the attack type (pre-calc always uses
/// ATK1).
pub fn ext_stats(pc: &ActorPc, atk1_by_type: bool) -> ExtStats {
    let s = &pc.status;
    let (min1, max1) = match (atk1_by_type, s.attack_type) {
        (false, _) | (true, AttackType::Blow) => (s.min_atk1, s.max_atk1),
        (true, AttackType::Slash) => (s.min_atk2, s.max_atk2),
        (true, AttackType::Stab) => (s.min_atk3, s.max_atk3),
    };
    ExtStats {
        speed: pc.speed(),
        atk_min: [min1, s.min_atk2, s.min_atk3],
        atk_max: [max1, s.max_atk2, s.max_atk3],
        matk_min: s.min_matk,
        matk_max: s.max_matk,
        def: s.def,
        def_add: s.def_add as u16,
        mdef: s.mdef,
        mdef_add: s.mdef_add as u16,
        hit_melee: s.hit_melee,
        hit_ranged: s.hit_ranged,
        avoid_melee: s.avoid_melee,
        avoid_ranged: s.avoid_ranged,
        aspd: s.aspd,
        cspd: s.cspd,
    }
}

/// Sends status-extend with the attack-type-dependent first attack pair.
pub fn send_status_extend(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let b = pk::status_extend(&ext_stats(pc, true));
    w.send(sid, b);
}

/// Sends the base and job exp progress in per mille and the WRP.
pub fn send_exp(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let lv = u32::from(pc.level());
    let cexp = if !pc.rebirth() || pc.job != pc.job_3() {
        exp_pct(pc.cexp, lv, |l| l.cexp)
    } else {
        exp_pct(pc.cexp, lv, |l| l.cexp2)
    };
    let dual = pc.player_dual_job_list.get(&pc.dual_job_id).filter(|_| pc.dual_job_id != 0);
    let jexp = if pc.job_joint != PcJob::NONE {
        exp_pct(pc.joint_jexp, u32::from(pc.joint_job_level()), |l| l.jexp2)
    } else if pc.dual_job_id != 0 {
        let (lv, x) = dual.map_or((0, 0), |d| (d.dual_job_level, d.dual_job_exp));
        exp_pct(x, u32::from(lv), |l| l.dualjexp)
    } else if pc.job == pc.job_basic() {
        exp_pct(pc.jexp, u32::from(pc.job_level1()), |l| l.jexp)
    } else if pc.job == pc.job_2x() {
        exp_pct(pc.jexp, u32::from(pc.job_level2x()), |l| l.jexp2)
    } else if pc.job == pc.job_2t() {
        exp_pct(pc.jexp, u32::from(pc.job_level2t()), |l| l.jexp2)
    } else {
        exp_pct(pc.jexp, u32::from(pc.job_level3()), |l| l.jexp3)
    };
    let b = pk::player_exp(cexp, jexp, pc.wrp());
    w.send(sid, b);
}

/// Sends the body volume and payload; toggles the overweight buff and broadcasts it when the state changes.
pub fn send_capacity(w: &mut World, sid: SessionId) {
    let Some((k, pc)) = online_pc(w, sid) else {
        return;
    };
    let inv = &pc.inventory;
    let b = ContainerType::Body;
    let (vol, pay, max_vol, max_pay) = (inv.volume(b), inv.payload(b), inv.max_volume(b), inv.max_payload(b));
    let over = pay >= max_pay || vol >= max_vol;
    let changed = over != pc.buff.test(lumeris_db::buff::BuffFlag::Overweight);
    w.send(sid, pk::capacity(vol, pay, max_vol, max_pay));
    if changed {
        if let Ok(pc) = w.pc_mut(k) {
            pc.buff.set(lumeris_db::buff::BuffFlag::Overweight, over);
        }
        broadcast(w, EventType::BuffChange, None, k, true);
    }
}

/// The change-map packet for the PC's current position; `None` when the PC is gone.
pub fn change_map_packet(w: &World, sid: SessionId) -> Option<Vec<u8>> {
    let (_, pc) = self_pc(w, sid)?;
    let (width, height) = map_size(pc.map_id);
    let fg = w.session(sid).ok()?.player.fg_take_off;
    // The return map id belongs to the map instance, which does not expose it yet, so the plain map id is sent. A
    // dungeon piece sends its turn and grid cell; any other map the 4/FF/FF presets.
    Some(pk::change_map(
        pc.map_id,
        lumeris_db::global::pos_x16to8(pc.x, width),
        lumeris_db::global::pos_y16to8(pc.y, height),
        (pc.dir / 45) as u8,
        crate::content::dungeon::change_map_fields(w, pc.map_id),
        fg,
    ))
}

/// Sends the change-map packet and clears the FG take-off flag.
pub fn send_change_map(w: &mut World, sid: SessionId) {
    if online_pc(w, sid).is_none() {
        return;
    }
    let Some(b) = change_map_packet(w, sid) else {
        return;
    };
    if let Ok(s) = w.session_mut(sid) {
        s.player.fg_take_off = false;
    }
    // entering a dungeon piece resets the walk speed to the configured one
    if let Ok(k) = w.session_pc(sid)
        && w.pc(k).is_ok_and(|p| crate::content::dungeon::is_dungeon(w, p.map_id))
        && let Ok(a) = w.actor_mut(k)
    {
        a.set_speed(crate::config::cfg().speed);
    }
    w.send(sid, b);
}

/// Sends the flying-castle (FF) enter packet; map 90001999 goes to the custom server FF map instead.
pub fn send_goto_ff(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    if pc.map_id == 90001999 {
        crate::world::custom_map::send_goto_ser_ff_map(w, sid);
        return;
    }
    // The packet is sent on every map, instance or not.
    let (width, height) = map_size(pc.map_id);
    // intentional: the ring id is the visitor's own ring, as the client expects; a PC without a ring gets no packet.
    let Some(ring) = pc.ring_id.map(|r| r.0) else { return };
    let b = pk::ff_enter(
        pc.map_id,
        lumeris_db::global::pos_x16to8(pc.x, width),
        lumeris_db::global::pos_y16to8(pc.y, height),
        (pc.dir / 45) as u8,
        ring,
    );
    w.send(sid, b);
}

/// Sends the flying-garden enter packet with the creator's FG equipment.
pub fn send_goto_fg(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    // The packet is sent on every map, like `send_goto_ff`.
    let equips = crate::world::instance::creator_fg_equips(w, pc.map_id).unwrap_or([0; 8]);
    let (width, height) = map_size(pc.map_id);
    let b = pk::goto_fg(
        pc.map_id,
        lumeris_db::global::pos_x16to8(pc.x, width),
        lumeris_db::global::pos_y16to8(pc.y, height),
        (pc.dir / 45) as u8,
        equips,
    );
    w.send(sid, b);
}

/// Picks the attack type from the left-hand bow, else the right-hand weapon, else blow, and broadcasts it.
pub fn send_attack_type(w: &mut World, sid: SessionId) {
    let Some((k, pc)) = online_pc(w, sid) else {
        return;
    };
    let items = &gd().items.items;
    let equips = if pc.form == DemForm::Normal { pc.inventory.equipments() } else { pc.inventory.parts() };
    let left = equips[EquipSlot::LeftHand as usize].as_ref();
    let right = equips[EquipSlot::RightHand as usize].as_ref();
    let left_bow = left.filter(|i| i.base_data(items).item_type == ItemType::BOW);
    let t = match (left_bow, right) {
        (Some(i), _) | (None, Some(i)) => i.base_data(items).item_type.attack_type(),
        (None, None) => AttackType::Blow,
    };
    if let Ok(pc) = w.pc_mut(k) {
        pc.status.attack_type = t;
    }
    broadcast(w, EventType::AttackTypeChange, None, k, true);
}

/// Sends the PC's actor id with `speed`.
pub fn send_actor_speed(w: &mut World, sid: SessionId, speed: u16) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let b = pk::actor_speed(pc.actor_id.0, speed);
    w.send(sid, b);
}

/// Sends `text` as a public chat line from actor 0, only while the PC is online.
pub fn send_announce(w: &mut World, sid: SessionId, text: &str) {
    if online_pc(w, sid).is_some() {
        w.send(sid, pk::chat_public_announce(text));
    }
}

/// Counts a detected client hack: the counter resets after 600 s, more than 2 warns the PC, more than 10 announces to
/// everyone and logs the PC out.
pub fn send_hack(w: &mut World, sid: SessionId) {
    let now = tokio::time::Instant::now();
    let Ok(s) = w.session_mut(sid) else { return };
    let p = &mut s.player;
    if p.hack_stamp.is_none_or(|t| now.duration_since(t).as_secs() >= 600) {
        p.hack_counter = 0;
        p.hack_stamp = Some(now);
    }
    p.hack_counter += 1;
    let n = p.hack_counter;
    if n > 10 {
        let all: Vec<SessionId> = w.sessions.keys().copied().collect();
        for s in all {
            // intentional (client-visible): the warning text keeps the "Dont hack" spelling.
            send_announce(w, s, "Dont hack");
        }
        // security: the PC is logged out here, so further hacks cannot re-announce to every player.
        crate::core::disconnect::logout(w, sid);
    } else if n > 2 {
        crate::social::chat::send_system_text(w, sid, "Dont hack");
    }
}

/// Sends the ring's flying-castle (FF) info. The ring's live FF state (loaded by the housing code) is sent as is,
/// without reloading it from the database, and a ring whose FF is not loaded sends nothing. Reload it first if the
/// stored copy can diverge.
pub fn send_ring_ff(w: &mut World, sid: SessionId) {
    let Some(ring) = w.session_pc(sid).and_then(|k| w.pc(k)).ok().and_then(|p| p.ring_id) else { return };
    let Some(ff) = w.housing.ff.get(&ring).map(|st| &st.ff) else { return };
    let info = pk::FfInfo {
        ob_mode: ff.ob_mode,
        health_mode: ff.health_mode,
        is_lock: ff.is_lock,
        name: ff.name.clone(),
        material_point: ff.material_point,
        expand_point: ff.expand_point,
        material_consume: ff.material_consume,
        levels: [
            (ff.level, ff.ff_exp),
            (ff.f_level, ff.ff_f_exp),
            (ff.su_level, ff.ff_su_exp),
            (ff.bp_level, ff.ff_bp_exp),
            (ff.dem_level, ff.ff_dem_exp),
        ],
    };
    // intentional (client-visible): the local wall clock is read as an epoch value.
    let next_fee = chrono::Local::now().naive_local().and_utc().timestamp() as u32;
    for b in pk::ring_ff(&info, next_fee) {
        w.send(sid, b);
    }
}

/// Sends the unlocked expressions and emotions from the PC's motion-unlock masks.
pub fn send_motion_mask(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = online_pc(w, sid) else {
        return;
    };
    let m = |k: &str| pc.c_mask.get(k).value as u32;
    let expr = pk::expression_unlock(0xF | m("MotionUnlockExpr"));
    let emo = pk::exemotion_unlock([
        m("MotionUnlockEmo1"),
        m("MotionUnlockEmo2"),
        m("MotionUnlockEmo3"),
        m("MotionUnlockEmo4"),
        m("MotionUnlockEmo5"),
    ]);
    w.send(sid, expr);
    w.send(sid, emo);
}

/// Sends the attack and defence elements (base + item + iris + skill); also used after status recalculation.
pub fn send_elements(w: &mut World, sid: SessionId) {
    let Some((_, pc)) = self_pc(w, sid) else {
        return;
    };
    let s = &pc.status;
    let atk = std::array::from_fn(|i| {
        pc.attack_elements.0[i]
            + s.attack_elements_item.0[i]
            + s.attackelements_iris.0[i]
            + s.attack_elements_skill.0[i]
    });
    let def =
        std::array::from_fn(|i| pc.elements.0[i] + s.elements_item.0[i] + s.elements_iris.0[i] + s.elements_skill.0[i]);
    w.send(sid, pk::elements(atk, def));
}

/// The PC's current map has `flag`.
pub fn on_flag_map(w: &World, pc: &ActorPc, flag: MapFlags) -> bool {
    map_has_flag(w, pc.map_id, flag.0 as u32)
}
