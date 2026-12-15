//! `magic_attack` and the element-shield handlers of Relement / TranceBody.

use lumeris_db::actor::Actor;
use lumeris_db::buff::{BuffFlag, body_element_up};
use lumeris_db::global::Element;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::mob::MobType;

use super::calc_damage::{
    attack_message, bonus_986, contract_magic, core, core_mut, default_buff, has, is_pc, learned,
    lvmax, party_race_down, pct, pct_f64, race_up, sysmsg, var, with_pair,
};
use super::{AttackResult, DefType, MagOpts, Restore, def, element, hit_cri};
use crate::combat::additions::{self, AdditionCore, FnBehavior};
use crate::combat::numcast;
use crate::combat::flag;
use crate::combat::skill::hpmpsp;
use crate::combat::skill_util::{self as su, SkillList};
use crate::config::cfg;
use crate::events::{EventType, SkillArg};
use crate::item::items;
use crate::partner::pet::{PetGrowthReason, process_pet_growth};
use crate::world::World;
use crate::world::broadcast::{broadcast, send_effect};

/// Nesting limit of the reflect/possession recursion (see [`magic_attack`]).
const MAX_DEPTH: u32 = 32;

thread_local!(static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

const SHIELDS: [&str; 6] = ["HolyShield", "DarkShield", "FireShield", "WaterShield", "WindShield", "EarthShield"];

/// Removes `a` and its hp/mp/sp/flag entries from `arg`.
fn arg_remove(arg: &mut SkillArg, a: ActorKey) {
    if let Some(ix) = arg.affected_actors.iter().position(|&k| k == a) {
        for v in [&mut arg.hp, &mut arg.mp, &mut arg.sp] {
            if ix < v.len() {
                v.remove(ix);
            }
        }
        if ix < arg.flag.len() {
            arg.flag.remove(ix);
        }
        arg.affected_actors.remove(ix);
    }
}

/// Appends `n` empty hp/mp/sp/flag entries to `arg`.
fn arg_extend(arg: &mut SkillArg, n: usize) {
    let len = |v: &Vec<i32>| v.len() + n;
    arg.hp.resize(len(&arg.hp), 0);
    arg.mp.resize(len(&arg.mp), 0);
    arg.sp.resize(len(&arg.sp), 0);
    arg.flag.resize(arg.flag.len() + n, flag::NONE);
}

/// Magic attack of `s` on `affected` with the options `o`; returns the last target's damage.
/// A bad `index` or a missing buff variable ends the rest of the attack (returns 0).
///
/// RNG: per target [GoodLucky `rnd(0,99)`] → `magic_attack_result` draws → [reflex `rnd(0,100)`] →
/// [possession `rnd(0,99)` per entry] → [!`set_atk` `rnd(min,max)`] → [DJoint `rnd(0,99)`] → `apply_damage`
/// draws.
pub fn magic_attack(w: &mut World, s: ActorKey, affected: &[ActorKey], arg: &mut SkillArg, o: &MagOpts) -> i32 {
    // security: a reflex self-bounce recurses once per successful roll, without end when reflex_odds >= 1.0
    // (shipped odds are <= 0.5, so 32 nested calls never happen in practice); stop before the stack overflows
    let depth = DEPTH.get();
    if depth >= MAX_DEPTH {
        return 0;
    }
    let _g = Restore(&DEPTH, depth);
    DEPTH.set(depth + 1);
    run(w, s, affected, arg, o).unwrap_or(0)
}

fn run(w: &mut World, s: ActorKey, d_list: &[ActorKey], arg: &mut SkillArg, o: &MagOpts) -> Option<i32> {
    let first = *d_list.first()?;
    w.resolve(s)?;
    if d_list.len() > 10 {
        for &item in d_list {
            // intentional, client-visible: `index` goes in as the element value (never read)
            let ev = o.index;
            super::do_damage_1(w, false, s, item, Some(arg), o.def_type, o.element, ev, o.matk_bonus, 0.0);
        }
        return Some(0);
    }
    let element = o.element;
    let index = usize::try_from(o.index).ok()?;
    let mut matk_bonus = o.matk_bonus;
    let map_id = w.resolve(first)?.actor.map_id;
    if index == 0 {
        arg.affected_actors = d_list.to_vec();
        arg.init();
    }
    let (min, mut max) = if o.weapon_attack {
        // a non-PC attacker or an empty right hand ends the attack
        let it = w.pc(s).ok()?.inventory.equipment(EquipSlot::RightHand)?;
        let v = i32::from(it.stats[20]) + i32::from(it.base_data(items()).matk);
        (v, v)
    } else {
        let st = &w.resolve(s)?.actor.status;
        (i32::from(st.min_matk), i32::from(st.max_matk))
    };
    if min > max {
        max = min;
    }
    let mut damage = 0;
    let mut counter = 0usize;
    for &i in d_list {
        damage = 0;
        let mut target = i;
        // intentional, client-visible: every `continue` before the loop tail skips `counter += 1`
        let Some(ia) = w.resolve(i) else { continue };
        match &ia.actor {
            Actor::Item(_) => continue,
            Actor::Mob(m) if m.base_data.as_ref().is_some_and(|b| not_touch(b.mob_type)) => continue,
            _ => {}
        }
        if has(w, i, "GoodLucky") && learned(w, i, 960, SkillList::Skills2_2) {
            let pc = w.pc(i).ok()?;
            let dual = pc.dual_job_skills.iter().find(|k| k.id() == 960).map_or(0, |k| k.level);
            let main = pc.skills2_2.get(&960).map_or(0, |k| k.level);
            let maxlv = i32::from(dual.max(main)) * 4;
            if w.rnd(0, 99) < maxlv {
                // evaded
                sysmsg(w, i, "Magic was evaded");
                continue;
            }
        }
        let slot = index + counter;
        let mut rest_kryrie = 0;
        if has(w, i, "DispelField") {
            rest_kryrie = var(w, i, "DispelField")?;
            *arg.flag.get_mut(slot)? = flag::HP_DAMAGE | flag::NO_DAMAGE;
            if rest_kryrie > 0 {
                let c = core_mut(w, i, "DispelField")?;
                c.set_var("DispelField", rest_kryrie - 1);
                send_effect(w, i, 4173);
                if rest_kryrie == 1 {
                    additions::remove(w, i, "DispelField");
                }
            }
        }
        if rest_kryrie == 0 {
            let res = with_pair(w, s, i, hit_cri::magic_attack_result)?;
            let missed = match res {
                AttackResult::Miss => Some(flag::MISS),
                AttackResult::Avoid => Some(flag::AVOID),
                AttackResult::Parry => Some(flag::AVOID2),
                AttackResult::Guard => Some(flag::GUARD),
                _ => None,
            };
            if let Some(f) = missed {
                *arg.flag.get_mut(slot)? = f;
                let y = arg.skill.as_ref().map_or("Normal attack".to_owned(), |k| k.data.name.clone());
                let (sn, tn) = (name(w, s), name(w, target));
                attack_message(w, target, 2, &format!("From {sn} at {y}"), &format!("By you {res:?}"));
                attack_message(w, s, 3, &format!("Your {y} to {tn}"), &format!("By {res:?}"));
            } else {
                // intentional, client-visible: `magic_attack_14` drops `no_reflect`, so the reflected call can
                // reflect again
                if has(w, i, "MagicReflect") && i != s && !o.no_reflect {
                    arg_remove(arg, i);
                    let oldcount = i32::try_from(arg.flag.len()).ok()?;
                    arg_extend(arg, 1);
                    arg.affected_actors.push(s);
                    additions::remove(w, i, "MagicReflect");
                    super::magic_attack_14(w, s, &[s], arg, DefType::MDef, element, o.element_value, matk_bonus, oldcount, o.set_atk, true);
                    continue;
                }
                let reflex = w.resolve(i)?.actor.status.reflex_odds;
                let shield = w.pc(i).ok().and_then(|pc| pc.inventory.equipment(EquipSlot::LeftHand)).map(|it| it.base_data(items()).item_type);
                if reflex > 0.0 && shield == Some(ItemType::SHIELD) && (w.rnd(0, 100) as f32) < 100.0 * reflex {
                    // reflected by the shield
                    arg_remove(arg, i);
                    let oldcount = i32::try_from(arg.flag.len()).ok()?;
                    arg_extend(arg, 1);
                    arg.affected_actors.push(s);
                    super::magic_attack_14(w, s, &[s], arg, DefType::MDef, element, o.element_value, matk_bonus, oldcount, false, true);
                    continue;
                }
                let (is_possession, is_host) = match w.pc(i) {
                    Ok(pc) if pc.possession_target != 0 => (true, false),
                    Ok(_) if !crate::world::actors::possessed_actors(w, i).is_empty() => (true, true),
                    _ => (false, false),
                };
                if is_host && is_possession && matk_bonus > 0.0 {
                    let pd = super::possession::process_attack_possession(w, i);
                    if !pd.is_empty() {
                        arg_remove(arg, i);
                        let oldcount = i32::try_from(arg.flag.len()).ok()?;
                        arg_extend(arg, pd.len());
                        let take = i32::from(w.resolve(i)?.actor.status.possession_take_over);
                        for &j in &pd {
                            // the host takes the hit instead of the possessor
                            arg.affected_actors.push(if w.rnd(0, 99) < take { i } else { j });
                        }
                        super::magic_attack_10(w, s, &pd, arg, element, o.element_value, matk_bonus, oldcount);
                        continue;
                    }
                }
                if let Some(b) = bonus_986(w, s, element) {
                    // intentional, client-visible: the bonus persists into every later target
                    matk_bonus += b;
                }
                let matk = if o.set_atk {
                    numcast::cast_i32_f32(matk_bonus)
                } else {
                    let matk = w.rnd(min, max);
                    if element == Element::Neutral {
                        numcast::cast_i32_f32(matk as f32 * 1.0 * matk_bonus)
                    } else {
                        let ele = element_bonus(w, s, i, element, matk_bonus, arg)?;
                        numcast::cast_i32_f32(matk as f32 * ele * matk_bonus)
                    }
                };
                damage = if matk_bonus > 0.0 {
                    let (sa, ia) = (&w.resolve(s)?.actor, &w.resolve(i)?.actor);
                    def::calc_mag_damage(sa, ia, o.def_type, matk, o.ignore)
                } else {
                    matk
                };
                damage = scale_target(w, s, target, damage, matk_bonus)?;
                if is_possession && is_host && has(w, target, "DJoint") {
                    let c = core(w, target, "DJoint")?;
                    let (rate, to) = (c.var_opt("Rate")?, c.var_opt("Target")?);
                    if w.rnd(0, 99) < rate {
                        // DJoint redirects the hit
                        let dst = w.maps.get(&map_id).and_then(|m| m.get_actor(ActorId(to.cast_unsigned())));
                        if let Some(dst) = dst {
                            target = dst;
                            *arg.affected_actors.get_mut(slot)? = target;
                        }
                    }
                }
                if matches!(w.resolve(s)?.actor, Actor::Pet(_)) {
                    process_pet_growth(w, s, PetGrowthReason::SkillHit);
                }
                if matches!(w.resolve(i)?.actor, Actor::Pet(_)) && damage > 0 {
                    process_pet_growth(w, i, PetGrowthReason::MagicalBeenHit);
                }
                let ride = w.pc(target).is_ok_and(|pc| crate::pc::ride_pet(w, pc));
                damage = reduce_target(w, s, target, damage, matk_bonus, element)?;
                if !o.set_atk {
                    damage = amplify(w, s, target, damage, element, arg)?;
                }
                damage = final_target(w, s, i, damage, matk_bonus, element, arg)?;
                suck_blood(w, s, target, damage, o.suck_blood, arg);
                let y = arg.skill.as_ref().map_or("Attack".to_owned(), |k| k.data.name.clone());
                let (sn, tn) = (name(w, s), name(w, target));
                let mut kind = "Magic damage";
                if damage < 0 {
                    if w.resolve(target)?.actor.buff.test(BuffFlag::NoRegen) {
                        damage = 0;
                    }
                    kind = "Healing";
                    let t = format!("Accepted {} points{kind}", damage.wrapping_neg());
                    attack_message(w, target, 1, &format!("From {sn} at {y}"), &t);
                } else {
                    attack_message(w, target, 2, &format!("From {sn} at {y}"), &format!("Received {damage} points{kind}"));
                }
                let abs = if damage >= 0 { damage } else { damage.wrapping_neg() };
                attack_message(w, s, 3, &format!("Your {y} to {tn}"), &format!("Caused {abs} points{kind}"));
                *arg.hp.get_mut(slot)? = damage;
                apply_hp(w, target, damage)?;
                let ta = &w.resolve(target)?.actor;
                *arg.flag.get_mut(slot)? = if damage > 0 {
                    if ta.hp > 0 {
                        flag::HP_DAMAGE
                    } else if !ride && !ta.buff.test(BuffFlag::Reborn) {
                        flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT
                    } else {
                        flag::HP_DAMAGE | flag::ATTACK_EFFECT
                    }
                } else {
                    flag::HP_HEAL | flag::NO_DAMAGE
                };
                let ta = w.actor_mut(target).ok()?;
                ta.hp = ta.hp.min(ta.max_hp);
            }
        }
        super::apply_damage_1(w, s, target, damage, Some(arg));
        let conv = !matches!(element, Element::Neutral | Element::Holy | Element::Dark);
        if conv && has(w, s, "Relement") {
            let lv = core(w, s, "Relement")?.skill.as_ref().map_or(0, |k| k.level);
            let to = match element {
                Element::Earth => Element::Wind,
                Element::Wind => Element::Fire,
                Element::Fire => Element::Water,
                _ => Element::Earth,
            };
            let id = match to {
                Element::Earth => 3110,
                Element::Wind => 3108,
                Element::Fire => 3107,
                _ => 3109,
            };
            let atk1 = i32::from(lv) * 5 + 10 * lvmax(w, s, id, SkillList::Skills2_2);
            element_shield(w, target, to, atk1, i32::from(lv), arg);
        }
        if conv && has(w, i, "TranceBody") {
            let lv = core(w, i, "TranceBody")?.skill.as_ref().map_or(0, |k| k.level);
            let id = match element {
                Element::Earth => 3042,
                Element::Wind => 3018,
                Element::Fire => 3007,
                _ => 3030,
            };
            let atk1 = 15 + i32::from(lv) * 5 + 5 * lvmax(w, i, id, SkillList::Skills);
            element_shield(w, i, element, atk1, i32::from(lv), arg);
        }
        hpmpsp(w, target);
        counter += 1;
    }
    additions::remove(w, s, "Relement");
    Some(damage)
}

/// The eleven NOTOUCH types a magic attack skips; other `*NOTOUCH*` types (`INSECT_NOTOUCH`, …) are attacked.
fn not_touch(t: MobType) -> bool {
    use MobType as M;
    matches!(
        t,
        M::ANIMAL_NOTOUCH
            | M::BIRD_NOTOUCH
            | M::ELEMENT_BOSS_NOTOUCH
            | M::HUMAN_NOTOUCH
            | M::ELEMENT_NOTOUCH
            | M::PLANT_NOTOUCH
            | M::MACHINE_NOTOUCH
            | M::NONE_NOTOUCH
            | M::UNDEAD_NOTOUCH
            | M::WATER_ANIMAL_NOTOUCH
            | M::PLANT_BOSS_NOTOUCH
    )
}

fn name(w: &World, a: ActorKey) -> String {
    w.resolve(a).map(|x| x.actor.name.clone()).unwrap_or_default()
}

/// The element bonus of a non-neutral cast: `None` when a buff variable is missing.
fn element_bonus(w: &mut World, s: ActorKey, i: ActorKey, element: Element, matk_bonus: f32, arg: &SkillArg) -> Option<f32> {
    let (sa, ia) = (&w.resolve(s)?.actor, &w.resolve(i)?.actor);
    let heal = matk_bonus < 0.0 && !(ia.status.undead && element == Element::Holy);
    let mut ele = element::efcal(w, sa, ia, element, 1, heal);
    let (s_lv, i_lv) = (sa.status.contract_lv, ia.status.contract_lv);
    if (has(w, s, "EvilSoul") || has(w, s, "SoulTaker")) && element == Element::Dark && ele > 0.0 {
        if has(w, s, "EvilSoul") {
            ele += var(w, s, "EvilSoul")? as f32 / 100.0;
        }
        if has(w, s, "SoulTaker") && arg.skill.as_ref().is_some_and(|k| k.id() != 0) {
            ele += var(w, s, "SoulTaker")? as f32 / 100.0;
        }
    }
    Some(contract_magic(s_lv, i_lv, element, ele))
}

/// PvP, DamageUp, DamageNullify, `magic_reduce_rate`, magic iris and the 1-floor.
fn scale_target(w: &World, s: ActorKey, t: ActorKey, mut damage: i32, matk_bonus: f32) -> Option<i32> {
    if is_pc(w, s) && is_pc(w, t) && damage > 0 {
        damage = numcast::cast_i32_f32(damage as f32 * cfg().pvp_damage_rate_magic);
    }
    let st = &w.resolve(t)?.actor.status;
    if has(w, t, "DamageUp") {
        damage = numcast::cast_i32_f32(damage as f32 * (f32::from(st.damage_up_lv) * 0.1 + 1.1));
    }
    if has(w, t, "DamageNullify") {
        damage = numcast::cast_i32_f32(damage as f32 * 0.0);
    }
    let r = st.magic_reduce_rate;
    if r > 0.0 {
        damage = numcast::cast_i32_f32(damage as f32 / if r > 1.0 { r } else { 1.0 + r });
    }
    if st.magic_rate_iris < 100 && matk_bonus >= 0.0 {
        damage = pct(damage, st.magic_rate_iris);
    }
    if damage <= 0 && matk_bonus >= 0.0 {
        damage = 1;
    }
    Some(damage)
}

/// Invulnerable, MagicShield, the second `magic_reduce_rate`, Assumptio and the target-PC down block.
fn reduce_target(w: &World, s: ActorKey, t: ActorKey, mut damage: i32, matk_bonus: f32, element: Element) -> Option<i32> {
    if has(w, t, "Invulnerable") && matk_bonus > 0.0 {
        damage = 0;
    }
    if has(w, t, "MagicShield") {
        damage = match w.pc(t) {
            Ok(pc) => numcast::cast_i32_f32(damage as f32 * (1.0 - 0.02 * pc.t_int["MagicShieldlv"] as f32)),
            Err(_) => numcast::cast_i32_f32(damage as f32 * 0.9),
        };
    }
    let r = w.resolve(t)?.actor.status.magic_reduce_rate;
    if r != 0.0 {
        // intentional, client-visible: `damage * 1.0 - rate` subtracts the rate itself once more
        damage = numcast::cast_i32_f32(damage as f32 * 1.0 - r);
    }
    damage = crate::timed::boost::wind_guardian_cut(w, t, damage);
    if has(w, t, "Assumptio") {
        damage = numcast::cast_i32_f32((damage as f32 / 3.0) * 2.0);
    }
    Some(party_race_down(w, s, t, element, damage))
}

/// The amplification block, run when `set_atk` is off.
fn amplify(w: &World, s: ActorKey, t: ActorKey, mut damage: i32, element: Element, arg: &SkillArg) -> Option<i32> {
    let sa = &w.resolve(s)?.actor;
    if has(w, s, "Efuikasu") {
        damage = numcast::cast_i32_f32(damage as f32 * (1.0 + sa.killing_mark_counter as f32 * 0.05));
    }
    if has(w, t, "BradStigma") && element == Element::Dark {
        let rate = var(w, t, "BradStigma")?;
        damage = damage.wrapping_add(pct_f64(damage, rate));
    }
    if has(w, s, "BlowOfFriendship") {
        damage = numcast::cast_i32_f32(damage as f32 * 1.15);
    }
    if has(w, s, "DragonEyeOpen") {
        damage = pct_f64(damage, var(w, s, "DragonEyeOpen")?);
    }
    // a skill-less `arg` ends the attack here when Zensss is active
    if has(w, s, "Zensss") && !sa.zen_out_list.contains(&arg.skill.as_ref()?.id()) {
        let zen = var(w, s, "Zensss")? as f32 / 10.0;
        damage = numcast::cast_i32_f32(damage as f32 * zen);
    }
    if let Ok(pc) = w.pc(s) {
        if pc.party_id.is_some() && pc.status.pt_dmg_up_iris > 100 {
            damage = pct(damage, pc.status.pt_dmg_up_iris);
        }
        // intentional, client-visible: BIRD and HUMAN read each other's iris
        let race = match w.resolve(t)?.actor.race {
            lumeris_db::global::Race::BIRD => lumeris_db::global::Race::HUMAN,
            lumeris_db::global::Race::HUMAN => lumeris_db::global::Race::BIRD,
            r => r,
        };
        if let Some(v) = race_up(&pc.status, race).filter(|&v| v > 100) {
            damage = pct(damage, v);
        }
    }
    if sa.weapon_element() == Element::Holy && has(w, t, "Oratio") {
        damage = numcast::cast_i32_f32(damage as f32 / 0.8);
    }
    Some(damage)
}

/// MentalStrength, neutral/element down, BarrierShield and the skill rate/damage maps, on `i`.
fn final_target(w: &World, s: ActorKey, i: ActorKey, mut damage: i32, matk_bonus: f32, element: Element, arg: &SkillArg) -> Option<i32> {
    if has(w, i, "MentalStrength") && matk_bonus > 0.0 {
        let rate = var(w, i, "MentalStrength")?;
        damage = numcast::cast_i32_f64(f64::from(damage) * (1.0 - f64::from(rate) / 100.0));
    }
    damage = def::element_damage_down(&w.resolve(i)?.actor.status, element, damage);
    if has(w, i, "BarrierShield") && matk_bonus > 0.0 {
        damage = 0;
    }
    let skid = arg.skill.as_ref().map_or(0, |k| k.id());
    if skid != 0 {
        let st = &w.resolve(s)?.actor.status;
        if let Some(&r) = st.skill_rate.get(&skid) {
            damage = numcast::cast_i32_f32(damage as f32 * (1.0 + r as f32 / 100.0));
        }
        if let Some(&d) = st.skill_damage.get(&skid) {
            damage = damage.wrapping_add(numcast::cast_i32_i64(d));
        }
    }
    Some(damage)
}

/// Suck blood: a PC attacker heals trunc(damage * `rate`).
fn suck_blood(w: &mut World, s: ActorKey, t: ActorKey, damage: i32, rate: f32, arg: &SkillArg) {
    let ok = rate != 0.0 && damage != 0 && w.resolve(s).is_some_and(|a| !a.actor.buff.test(BuffFlag::NoRegen));
    if !ok || !is_pc(w, s) {
        return;
    }
    let hp = numcast::cast_i32_f32(damage as f32 * rate);
    if let Ok(a) = w.actor_mut(s) {
        a.hp = a.hp.wrapping_add(numcast::cast_u32(hp)).min(a.max_hp);
    }
    su::show_vessel(w, s, hp.wrapping_neg(), 0, 0, AttackResult::Hit);
    let y = arg.skill.as_ref().map_or("Attack".to_owned(), |k| k.data.name.clone());
    let sn = name(w, s);
    let t_ = format!("Received {} pointsHealing", damage.wrapping_neg());
    attack_message(w, t, 1, &format!("From {sn} at {y}"), &t_);
}

/// Applies the HP change (a 0-HP target is left alone; PlantShield absorbs first); `None` when the PlantShield
/// buff is missing while its shield value breaks.
fn apply_hp(w: &mut World, t: ActorKey, damage: i32) -> Option<()> {
    let ta = w.actor_mut(t).ok()?;
    if ta.hp == 0 {
        return Some(());
    }
    if damage > 0 {
        if ta.status.plant_shield > 0 {
            let left = i64::from(ta.status.plant_shield) - i64::from(damage);
            if left <= 0 {
                ta.status.plant_shield = 0;
                w.resolve(t)?.actor.status.additions.get("PlantShield")?;
                additions::end_only(w, t, "PlantShield");
                let ta = w.actor_mut(t).ok()?;
                ta.hp = if i64::from(ta.hp) > left.abs() { u32::try_from(i64::from(ta.hp) + left).unwrap_or(0) } else { 0 };
            } else {
                ta.status.plant_shield -= damage.cast_unsigned();
            }
        } else {
            ta.hp = if i64::from(damage) > i64::from(ta.hp) { 0 } else { ta.hp - damage.cast_unsigned() };
        }
    } else {
        ta.hp = ta.hp.wrapping_sub(damage.cast_unsigned());
    }
    Some(())
}

fn shield_start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (atk1, to) = (c.var("ElementShield"), c.var("ShieldElement"));
    let Some(e) = u8::try_from(to).ok().and_then(Element::from_u8) else { return };
    if let Ok(x) = w.actor_mut(a) {
        x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_add(atk1);
        if let Some(f) = body_element_up(e) {
            x.buff.set(f, true);
        }
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

fn shield_end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (atk1, to) = (c.var("ElementShield"), c.var("ShieldElement"));
    let Some(e) = u8::try_from(to).ok().and_then(Element::from_u8) else { return };
    if let Ok(x) = w.actor_mut(a) {
        x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_sub(i32::from(numcast::cast_i16(atk1)));
        if let Some(f) = body_element_up(e) {
            x.buff.set(f, false);
        }
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// The Relement / TranceBody conversion: drop the six shields and the body element-up flags, apply "{to}Shield" for
/// `150000 + 30000*lv` ms.
fn element_shield(w: &mut World, t: ActorKey, to: Element, atk1: i32, lv: i32, arg: &SkillArg) {
    for n in SHIELDS {
        additions::remove(w, t, n);
    }
    if let Ok(x) = w.actor_mut(t) {
        for e in [Element::Dark, Element::Earth, Element::Fire, Element::Water, Element::Wind, Element::Holy] {
            if let Some(f) = body_element_up(e) {
                x.buff.set(f, false);
            }
        }
    }
    let life = 150_000 + 30_000 * lv;
    let beh = FnBehavior { start: Some(shield_start), end: Some(shield_end), ..Default::default() };
    let mut b = default_buff(&format!("{to:?}Shield"), arg.skill.clone(), life, Some(beh));
    // atk1 and the element are stored on the buff at creation, so start and end use the same values
    b.core.set_var("ElementShield", atk1);
    b.core.set_var("ShieldElement", i32::from(to as u8));
    additions::apply(w, t, b);
}
