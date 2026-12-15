//! `apply_damage`: the after-effects of damage on a target (wear, hate, defensive procs, death and kill credit).

use std::time::{Duration, Instant};

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{Element, PossessionPosition};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{ContainerType, EquipSlot};
use lumeris_db::map::MapFlags;

use super::calc_damage::{effect_from, has, is_pc, learned, lvmax, sysmsg};
use super::{AttackResult, wear};
use crate::combat::additions::{self, Class};
use crate::combat::numcast;
use crate::combat::exp::death_penalty_applies;
use crate::combat::skill::{hpmpsp, is_boss_mob};
use crate::combat::skill_util::{self as su, DefaultAdditions, SkillList};
use crate::combat::{flag, penalty};
use crate::events::{EffectArg, MapEventArgs, SkillArg, SkillArgType};
use crate::hooks::hooks;
use crate::world::World;

/// Applies the after-effects of `damage` dealt by `s` to `d`: attacker tracking, equipment wear, the Pressure,
/// AutoHeal and IndomitableSpirit procs, hate, Desist MP gain, and on death the PC death or mob kill credit.
///
/// RNG: [s PC: `weapon_worn` `rnd(0,6000)`] → [d PC, damage > max HP/100: `armor_worn` `rnd(0,3500)` (+ `rnd(1,11)`)]
/// → [Pressure: per qualifying threshold `rnd(0,100)`; per area actor `push_back` draws + the Stun apply check] →
/// [AutoHeal: up to lv × `rnd(1,100)`] → kill block (`death_penalty` draws).
pub fn apply_damage(w: &mut World, s: ActorKey, d: ActorKey, damage: i32, double_hate: bool, arg: Option<&mut SkillArg>) {
    let now = Instant::now();
    if let Ok(a) = w.actor_mut(d) {
        // the attack stamp and the attacker list reset only when the stamp is older than 5 s
        if now.duration_since(a.status.attack_stamp) > Duration::from_secs(5) {
            a.status.attack_stamp = now;
            a.status.attacking_actors.clear();
        }
        if !a.status.attacking_actors.contains(&s) {
            a.status.attacking_actors.push(s);
        }
    } else {
        return;
    }
    if is_pc(w, s) {
        wear::weapon_worn(w, s);
    }
    if let Ok(pc) = w.pc(d)
        && i64::from(damage) > i64::from(pc.max_hp / 100)
    {
        wear::armor_worn(w, d);
    }
    if let Some(a) = arg
        && let Some(k) = a.skill.as_ref().filter(|k| k.id() == 2541)
        && ![flag::MISS, flag::AVOID, flag::GUARD, flag::AVOID2].iter().any(|f| a.flag.contains(f))
    {
        let lv = k.level;
        a.auto_cast.push(su::create_auto_cast_info(2542, lv, 1000, 0xFF, 0xFF));
    }
    if pressure(w, s, d, damage).is_none() || auto_heal(w, d, damage).is_none() || indomitable(w, d, damage).is_none() {
        // intentional: a skill level above 5 (past the rate tables) ends `apply_damage` here
        return;
    }
    let Some(d_kind) = w.resolve(d).map(|a| match &a.actor {
        Actor::Mob(m) if !m.another => 1,
        Actor::Pet(_) => 2,
        Actor::Pc(_) => 3,
        Actor::Partner(_) => 4,
        _ => 0,
    }) else {
        return;
    };
    if (d_kind == 1 || d_kind == 2) && damage >= 0 {
        let attacker = possession_host_pc(w, s).unwrap_or(s);
        let dmg = if has(w, s, "GentleMagic") { damage / 2 } else { damage };
        (hooks().ai.on_attacked)(w, d, attacker, dmg);
        if double_hate {
            (hooks().ai.on_attacked)(w, d, attacker, damage.wrapping_mul(2));
        }
    }
    if d_kind == 4 && damage >= 0 {
        // the partner AI decides from its mode whether it fights back
        let attacker = possession_host_pc(w, s).unwrap_or(s);
        crate::partner::partner_on_attacked(w, d, attacker, damage);
    }
    if d_kind == 3 && w.pc(d).is_ok_and(|p| p.online) {
        crate::partner::possession::possession_prepare_cancel(w, d, true);
        for n in ["Hiding", "fish", "Cloaking", "IAmTree", "Invisible"] {
            additions::end_and_remove(w, d, n);
        }
    }
    if has(w, d, "Desist") && damage >= 0 {
        let Some(v) = super::calc_damage::var(w, d, "Desist") else { return };
        let factor = v as f32 / 100.0;
        let mp = numcast::cast_i32_f64(f64::from(damage as f32 * factor).floor());
        if let Ok(a) = w.actor_mut(d) {
            a.mp = if i64::from(a.max_mp) < i64::from(a.mp) + i64::from(mp) {
                a.max_mp
            } else {
                a.mp.wrapping_add(numcast::cast_u32(mp))
            };
        }
        hpmpsp(w, d);
    }
    if w.resolve(d).is_none_or(|a| a.actor.hp != 0) {
        return;
    }
    if has(w, s, "Efuikasu")
        && let Ok(a) = w.actor_mut(s)
    {
        let cap = if a.killing_mark_soul_use { 10 } else { 20 };
        a.killing_mark_counter = a.killing_mark_counter.wrapping_add(1).min(cap);
    }
    if w.resolve(d).is_some_and(|a| a.actor.buff.test(BuffFlag::Dead)) {
        return;
    }
    if d_kind == 3 {
        pc_death(w, s, d);
    }
    if d_kind == 1 && is_pc(w, s) {
        mob_kill_credit(w, s, d);
    }
    crate::events::on_die(w, d);
}

/// The possession host of a possessing PC `s` when that host is a PC.
fn possession_host_pc(w: &World, s: ActorKey) -> Option<ActorKey> {
    let host = crate::combat::skill::possession_host(w, s)?;
    is_pc(w, host).then_some(host)
}

/// Pressure (skill 1113): below each HP threshold a roll may heal and strike back around `d`. `None` for a level past
/// the rate tables, which ends `apply_damage`.
fn pressure(w: &mut World, s: ActorKey, d: ActorKey, damage: i32) -> Option<()> {
    let level = w.resolve(d)?.actor.status.pressure_lv;
    if level <= 0 {
        return Some(());
    }
    // only a PC target can have Pressure
    if !is_pc(w, d) || !learned(w, d, 1113, SkillList::Skills3) {
        return Some(());
    }
    let hprank = [0.2f32, 0.2, 0.25, 0.25, 0.3];
    let factor = 3.0f32 + 0.3 * level as f32;
    for i in 1..level {
        let rank = *hprank.get(usize::try_from(i - 1).ok()?)?;
        let (hp, max_hp) = w.pc(d).map(|p| (p.hp, p.max_hp)).ok()?;
        if !(hp < numcast::cast_u32_f32(max_hp as f32 * rank) && i64::from(hp) > i64::from(damage)) {
            continue;
        }
        // intentional, client-visible: no break: every later qualifying threshold rolls and fires too
        if w.rnd(0, 100) > level.wrapping_mul(10) {
            // roll failed
            continue;
        }
        let affected = crate::world::spatial::get_actors_area(w, d, 400, false, true);
        let level2 = lvmax(w, d, 1113, SkillList::Skills3);
        let mut arg2 = SkillArg { skill: skill(1113, level2), ..SkillArg::default() };
        arg2.init();
        let level1100 = lvmax(w, d, 1100, SkillList::Skills3);
        if level1100 != 0 && !w.resolve(d)?.actor.buff.test(BuffFlag::NoRegen) {
            let rate = *[0.24f32, 0.22, 0.20, 0.18, 0.16].get(usize::try_from(level2 - 1).ok()?)?;
            // intentional, client-visible: the area entries and the Stun carry skill 2066 lv 5
            arg2 = SkillArg { skill: skill(2066, 5), ..SkillArg::default() };
            arg2.init();
            heal(w, d, rate, &mut arg2, true);
        }
        for act in affected {
            arg2.arg_type = SkillArgType::Attack;
            arg2.flag.push(flag::HP_DAMAGE);
            arg2.attack_type = 0;
            arg2.hp.push(damage);
            arg2.sp.push(0);
            arg2.mp.push(0);
            arg2.affected_actors.push(act);
            // `physical_attack_2` with an empty target list returns at once
            super::physical_attack_2(w, d, &[], &mut arg2, Element::Neutral, factor);
            effect_from(w, d, act, 4002);
            effect_from(w, d, d, 4321);
            su::push_back(w, d, act, 4);
            if su::can_addition_apply_default(w, s, act, DefaultAdditions::Stun, level.wrapping_mul(10)) {
                super::calc_damage::apply_concrete(w, Class::Stun, arg2.skill.clone(), act, 4000);
            }
        }
    }
    Some(())
}

fn skill(id: u32, lv: i32) -> Option<lumeris_db::skill::Skill> {
    lumeris_db::data::gd().skills.get_skill(id, numcast::cast_u8(lv))
}

/// The HP/MP/SP heal of Pressure and IndomitableSpirit: trunc(max * rate) each, flags, clamp, effect 4321,
/// `show_vessel`, HP/MP/SP update. `after`: Pressure sends the effect after the heal, IndomitableSpirit before.
fn heal(w: &mut World, d: ActorKey, rate: f32, arg2: &mut SkillArg, after: bool) {
    if !after {
        effect_from(w, d, d, 4321);
    }
    let Ok(a) = w.actor_mut(d) else { return };
    let hp = numcast::cast_i32_f32(a.max_hp as f32 * rate);
    let mp = numcast::cast_i32_f32(a.max_mp as f32 * rate);
    let sp = numcast::cast_i32_f32(a.max_sp as f32 * rate);
    arg2.hp.push(hp);
    arg2.mp.push(mp);
    arg2.sp.push(sp);
    arg2.flag.push(flag::HP_HEAL | flag::SP_HEAL | flag::MP_HEAL | flag::NO_DAMAGE);
    a.hp = a.hp.wrapping_add(numcast::cast_u32(hp)).min(a.max_hp);
    a.mp = a.mp.wrapping_add(numcast::cast_u32(mp)).min(a.max_mp);
    a.sp = a.sp.wrapping_add(numcast::cast_u32(sp)).min(a.max_sp);
    if after {
        effect_from(w, d, d, 4321);
    }
    su::show_vessel(w, d, -hp, -mp, -sp, AttackResult::Hit);
    hpmpsp(w, d);
}

/// AutoHeal (skill 1109): below an HP threshold a 40% roll casts Healing (3054) on the PC. `None` for a level past
/// the rate table.
fn auto_heal(w: &mut World, d: ActorKey, damage: i32) -> Option<()> {
    let ok = is_pc(w, d) && has(w, d, "AutoHeal") && !w.resolve(d)?.actor.buff.test(BuffFlag::NoRegen);
    if !ok || !learned(w, d, 1109, SkillList::Skills3) {
        return Some(());
    }
    let level = lvmax(w, d, 1109, SkillList::Skills3);
    let rates = [0.2f32, 0.4, 0.6, 0.7, 0.8];
    let mut active = false;
    for i in 1..=level {
        let rate = *rates.get(usize::try_from(i - 1).ok()?)?;
        let (hp, max_hp) = w.pc(d).map(|p| (p.hp, p.max_hp)).ok()?;
        if hp < numcast::cast_u32_f32(max_hp as f32 * rate) && i64::from(hp) > i64::from(damage) && w.rnd(1, 100) <= 40 {
            // AutoHeal fires
            active = true;
            break;
        }
    }
    if active {
        // `level2 == 0` → Lv 1 (an unlearned Healing heals at the level-1 rate)
        let level2 = lvmax(w, d, 3054, SkillList::Skills).max(1);
        let id = w.resolve(d)?.actor.actor_id.0;
        let arg = SkillArg {
            s_actor: id,
            d_actor: id,
            skill: skill(3054, level2),
            arg_type: SkillArgType::Cast,
            use_mpsp: false,
            ..SkillArg::default()
        };
        if let Some(sid) = w.session_of(d) {
            crate::combat::skill::on_skill_cast_complete(w, sid, arg);
        }
    }
    Some(())
}

/// IndomitableSpirit (skill 1100): below each HP threshold heals a share of HP/MP/SP. `None` for a level past the
/// rate tables.
fn indomitable(w: &mut World, d: ActorKey, damage: i32) -> Option<()> {
    if !is_pc(w, d) || !has(w, d, "IndomitableSpirit") || !learned(w, d, 1100, SkillList::Skills3) {
        return Some(());
    }
    let level = lvmax(w, d, 1100, SkillList::Skills3);
    let active = [0.08f32, 0.16, 0.24, 0.32, 0.4];
    let recovery = [0.24f32, 0.22, 0.20, 0.18, 0.16];
    for i in 1..level {
        let ix = usize::try_from(i - 1).ok()?;
        let (rate, rec) = (*active.get(ix)?, *recovery.get(ix)?);
        let (hp, max_hp) = w.pc(d).map(|p| (p.hp, p.max_hp)).ok()?;
        if hp < numcast::cast_u32_f32(max_hp as f32 * rate) && i64::from(hp) > i64::from(damage) {
            if w.resolve(d)?.actor.buff.test(BuffFlag::NoRegen) {
                break;
            }
            let mut arg2 = SkillArg::default();
            heal(w, d, rec, &mut arg2, false);
        }
    }
    Some(())
}

/// The PC-death part of the kill block: ride-pet durability, possession cancel, `death_penalty`, then
/// `process_wrp` last.
fn pc_death(w: &mut World, s: ActorKey, d: ActorKey) {
    let ride = w.pc(d).is_ok_and(|pc| crate::pc::ride_pet(w, pc));
    if ride && let Some((slot, name)) = pet_wear(w, d) {
        crate::item::send_item_info(w, d, slot, true);
        if let Some(t) = crate::l10n::strings().pet_friendly_down.and_then(|f| crate::l10n::fmt_net(f, &[&name])) {
            sysmsg(w, d, &t);
        }
        if let (Some(sid), Some(id)) = (w.session_of(d), w.resolve(d).map(|a| a.actor.actor_id.0)) {
            let e = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: 8044, ..Default::default() });
            crate::world::pc_view::on_show_effect(w, sid, d, Some(&e));
        }
        crate::item::equip::on_item_move(w, d, slot, ContainerType::Body as u8, 1, false);
    }
    if w.pc(d).is_ok_and(|pc| pc.possession_target != 0) {
        crate::partner::possession::cancel(w, d, PossessionPosition::None);
    }
    if w.pc(d).is_ok_and(|pc| death_penalty_applies(pc.mode())) {
        penalty::death_penalty(w, d);
    }
    let wrp = w.pc(d).ok().and_then(|pc| w.maps.get(&pc.map_id)).is_some_and(|m| m.info.flags.test(MapFlags::WRP));
    if is_pc(w, s) && wrp {
        penalty::process_wrp(w, s, d);
    }
}

/// Lowers the durability of the PET slot item by one (not below 0); returns its slot and name.
fn pet_wear(w: &mut World, d: ActorKey) -> Option<(u32, String)> {
    let it = w.pc_mut(d).ok()?.inventory.equipment_mut(EquipSlot::Pet)?;
    if it.durability != 0 {
        it.durability -= 1;
    }
    Some((it.slot, it.base_data(crate::item::items()).name.clone()))
}

/// The mob-kill credit of the kill block: a boss with a spawn delay of 30 min or more credits its damage table
/// (plus their possessors, possession hosts and party) within 12700; else the killer's online party and the killer
/// get `quest_mob_killed`. Then every damage-table PC within 3000 gets `event_mob_killed`.
fn mob_kill_credit(w: &mut World, s: ActorKey, d: ActorKey) {
    use crate::quest::quest::{event_mob_killed, quest_mob_killed};
    let Some((boss, name, map_id)) = w.resolve(d).and_then(|a| {
        let m = a.actor.as_mob()?;
        let boss = m.base_data.as_ref().is_some_and(|b| is_boss_mob(b.mob_type.name()));
        Some((boss, a.actor.name.clone(), a.actor.map_id))
    }) else {
        return;
    };
    let table: Vec<(ActorId, i32)> =
        (hooks().ai.state)(w, d).map(|st| st.damage_table.iter().map(|(k, v)| (*k, *v)).collect()).unwrap_or_default();
    let in_table = |id: ActorId| table.iter().any(|(k, _)| *k == id);
    let spawn_delay = (hooks().ai.state)(w, d).map_or(0, |st| st.spawn_delay_ms);
    let online_pc = |w: &World, k: ActorKey| w.pc(k).is_ok_and(|p| p.online);
    let id_of = |w: &World, k: ActorKey| w.resolve(k).map(|a| a.actor.actor_id);
    if boss && spawn_delay >= 1_800_000 {
        let near: Vec<ActorKey> = crate::world::spatial::get_actors_area(w, d, 12700, false, true)
            .into_iter()
            .filter(|&k| online_pc(w, k))
            .collect();
        for &k in &near {
            announce(w, k, &format!("This time: [{name}] kill completed; damage from placement/summon skills is not counted as your personal damage."));
            announce(w, k, "Assigning kill......");
        }
        let mut owners = Vec::new();
        for &(id, value) in &table {
            let Some(act) = near.iter().copied().find(|&k| id_of(w, k) == Some(id)) else { continue };
            announce(w, act, &format!("This kill: [{name}], you contributed: {value} damage"));
            owners.push(act);
            for p in crate::world::actors::possessed_actors(w, act) {
                let ok = online_pc(w, p)
                    && id_of(w, p).is_some_and(|pid| !in_table(pid))
                    && w.resolve(p).is_some_and(|a| a.actor.map_id == map_id);
                if ok {
                    announce(w, p, &format!("This kill: [{name}], you provided no damage but credited via possession kill"));
                    owners.push(p);
                }
            }
            let target = w.pc(act).map_or(0, |p| p.possession_target);
            if target != 0 && !in_table(ActorId(target)) && w.resolve(act).is_some_and(|a| a.actor.map_id == map_id) {
                let host = near.iter().copied().find(|&k| id_of(w, k) == Some(ActorId(target)));
                if let Some(h) = host {
                    announce(w, h, &format!("This kill: [{name}], you provided no damage but credited via possession runner kill"));
                    owners.push(h);
                }
            }
            let party = w.pc(act).ok().and_then(|p| p.party_id).and_then(|pid| crate::social::party::members_online(w, pid));
            for m in party.map_or_else(Vec::new, |m| m.0) {
                let ok = id_of(w, m).is_some_and(|mid| !in_table(mid)) && w.resolve(m).is_some_and(|a| a.actor.map_id == map_id);
                if ok {
                    announce(w, m, &format!("This kill: [{name}], you provided no damage but credited via party kill"));
                    owners.push(m);
                }
            }
        }
        for o in owners {
            if online_pc(w, o)
                && let Some(sid) = w.session_of(o)
            {
                event_mob_killed(w, sid, d);
                quest_mob_killed(w, sid, d, false);
            }
        }
    } else {
        let party = w.pc(s).ok().and_then(|p| p.party_id).and_then(|pid| crate::social::party::members_online(w, pid));
        for m in party.map_or_else(Vec::new, |m| m.0) {
            if m != s && let Some(sid) = w.session_of(m) {
                quest_mob_killed(w, sid, d, true);
            }
        }
        if let Some(sid) = w.session_of(s) {
            quest_mob_killed(w, sid, d, false);
        }
    }
    for k in crate::world::spatial::get_actors_area(w, d, 3000, false, true) {
        if id_of(w, k).is_some_and(in_table) && online_pc(w, k) && let Some(sid) = w.session_of(k) {
            event_mob_killed(w, sid, d);
        }
    }
}

fn announce(w: &mut World, k: ActorKey, text: &str) {
    if let Some(sid) = w.session_of(k) {
        crate::pc::info::send_announce(w, sid, text);
    }
}
