//! `do_damage`, `calc_damage`, `cause_damage` and `check_buff_for_damage`, plus the helpers the other damage
//! modules share.

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{Element, Race};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::skill::Skill;
use lumeris_db::status::Status;

use super::hit_cri::{self, AttackResult};
use super::{CalcOpts, apply, checkbuff, def, element};
use crate::combat::additions::{self, AdditionCore, BaseKind, Buff, Class};
use crate::combat::numcast;
use crate::combat::skill::{hpmpsp, show_effect_on_actor};
use crate::combat::skill_util::{self as su, DefaultAdditions, SkillList};
use crate::config::cfg;
use crate::events::SkillArg;
use crate::hooks::hooks;
use crate::item::items;
use crate::packets::combat as pk;
use crate::world::World;

// ---- helpers shared by the damage modules ----

pub(super) fn has(w: &World, a: ActorKey, name: &str) -> bool {
    additions::has(w, a, name)
}

pub(super) fn is_pc(w: &World, a: ActorKey) -> bool {
    w.pc(a).is_ok()
}

/// Variable `name` of the buff `name`: `None` when the buff or the key is missing.
pub(super) fn var(w: &World, a: ActorKey, name: &str) -> Option<i32> {
    additions::variable(w, a, name, name)
}

/// The core of the buff `name` (its variables and `skill`).
pub(super) fn core<'a>(w: &'a World, a: ActorKey, name: &str) -> Option<&'a AdditionCore> {
    let obj = w.resolve(a)?.actor.status.additions.get(name)?;
    obj.as_any().downcast_ref::<Buff>().map(|b| &b.core)
}

pub(super) fn core_mut<'a>(w: &'a mut World, a: ActorKey, name: &str) -> Option<&'a mut AdditionCore> {
    let obj = w.resolve_mut(a)?.actor.status.additions.get_mut(name)?;
    obj.as_any_mut().downcast_mut::<Buff>().map(|b| &mut b.core)
}

/// Skill `id` is in `list` of the PC `a` or in its dual-job skills.
pub(super) fn learned(w: &World, a: ActorKey, id: u32, list: SkillList) -> bool {
    let Ok(pc) = w.pc(a) else { return false };
    let main = match list {
        SkillList::Skills => &pc.skills,
        SkillList::Skills2 => &pc.skills2,
        SkillList::Skills2_1 => &pc.skills2_1,
        SkillList::Skills2_2 => &pc.skills2_2,
        SkillList::Skills3 => &pc.skills3,
        SkillList::SkillsReserve => &pc.skills_reserve,
    };
    main.contains_key(&id) || pc.dual_job_skills.iter().any(|s| s.id() == id)
}

pub(super) fn lvmax(w: &World, a: ActorKey, id: u32, list: SkillList) -> i32 {
    w.pc(a).map_or(0, |pc| i32::from(su::lvmax(pc, id, &[list])))
}

/// Sends a job chat line (0x0425) to `a` when it is a PC.
pub(super) fn attack_message(w: &mut World, a: ActorKey, ty: u8, sender: &str, content: &str) {
    if let Some(sid) = w.session_of(a) {
        w.send(sid, pk::chat_job(ty, sender, content));
    }
}

pub(super) fn sysmsg(w: &mut World, a: ActorKey, text: &str) {
    if let Some(sid) = w.session_of(a) {
        crate::social::chat::send_system_text(w, sid, text);
    }
}

/// show-effect about `target`, broadcast from `src`.
pub(super) fn effect_from(w: &mut World, src: ActorKey, target: ActorKey, effect: u32) {
    use crate::events::{EffectArg, MapEventArgs};
    let Some(id) = w.resolve(target).map(|a| a.actor.actor_id.0) else { return };
    let arg = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: effect, ..Default::default() });
    crate::world::broadcast::broadcast(w, crate::events::EventType::ShowEffect, Some(&arg), src, true);
}

/// Builds the shared status addition of `class` (Poison, Stun, …) for `target` and applies it; any other `class`
/// does nothing.
pub(super) fn apply_concrete(w: &mut World, class: Class, skill: Option<Skill>, target: ActorKey, life: i32) {
    use additions::concrete as c;
    let b = match class {
        Class::Poison => c::poison(w, skill, target, life),
        Class::Stun => c::stun(w, skill, target, life),
        Class::Silence => c::silence(w, skill, target, life),
        Class::CannotMove => c::cannot_move(skill, life),
        Class::Stiff => c::stiff(w, skill, target, life),
        Class::Confuse => c::confuse(w, skill, target, life),
        Class::Freeze => c::freeze(w, skill, target, life),
        Class::Sleep => c::sleep(w, skill, target, life),
        Class::Stone => c::stone(w, skill, target, life),
        Class::SlowFoot => c::slow_foot(w, skill, target, life),
        _ => return,
    };
    additions::apply(w, target, b);
}

/// A plain buff `name` (period = lifetime) with optional start/end handlers.
pub(super) fn default_buff(name: &str, skill: Option<Skill>, life: i32, beh: Option<additions::FnBehavior>) -> Buff {
    let mut b = Buff::new(AdditionCore::new(name, BaseKind::Buff, skill, life, life), Class::DefaultBuff);
    if let Some(f) = beh {
        b.beh.push(Box::new(f));
    }
    b
}

/// The contract element of the status `contract_lv` (job-40 contract skills).
pub(super) fn contract_element(lv: u8) -> Element {
    match lv {
        1 => Element::Fire,
        2 => Element::Water,
        3 => Element::Earth,
        4 => Element::Wind,
        _ => Element::Neutral,
    }
}

/// trunc(damage * iris / 100) in f32.
pub(super) fn pct(damage: i32, iris: i16) -> i32 {
    numcast::cast_i32_f32(damage as f32 * (f32::from(iris) / 100.0))
}

/// trunc(damage * rate / 100) in f64.
pub(super) fn pct_f64(damage: i32, rate: i32) -> i32 {
    numcast::cast_i32_f64(f64::from(damage) * (f64::from(rate) / 100.0))
}

/// The attacker's `<race>_dmg_up_iris` for a target of race `r` (INSECT has no value).
pub(super) fn race_up(st: &Status, r: Race) -> Option<i16> {
    Some(match r {
        Race::HUMAN => st.human_dmg_up_iris,
        Race::BIRD => st.bird_dmg_up_iris,
        Race::ANIMAL => st.animal_dmg_up_iris,
        Race::MAGIC_CREATURE => st.magic_c_dmg_up_iris,
        Race::PLANT => st.plant_dmg_up_iris,
        Race::WATER_ANIMAL => st.water_a_dmg_up_iris,
        Race::MACHINE => st.machine_dmg_up_iris,
        Race::ROCK => st.rock_dmg_up_iris,
        Race::ELEMENT => st.element_dmg_up_iris,
        Race::UNDEAD => st.undead_dmg_up_iris,
        _ => return None,
    })
}

/// The target's `<race>_dmg_down_iris` against an attacker of race `r`.
pub(super) fn race_down(st: &Status, r: Race) -> Option<i16> {
    Some(match r {
        Race::HUMAN => st.human_dmg_down_iris,
        Race::BIRD => st.bird_dmg_down_iris,
        Race::ANIMAL => st.animal_dmg_down_iris,
        Race::MAGIC_CREATURE => st.magic_c_dmg_down_iris,
        Race::PLANT => st.plant_dmg_down_iris,
        Race::WATER_ANIMAL => st.water_a_dmg_down_iris,
        Race::MACHINE => st.machine_dmg_down_iris,
        Race::ROCK => st.rock_dmg_down_iris,
        Race::ELEMENT => st.element_dmg_down_iris,
        Race::UNDEAD => st.undead_dmg_down_iris,
        _ => return None,
    })
}

/// The race/party "up" block of the attacker PC `s` against `d`.
fn party_race_up(w: &World, s: ActorKey, d: ActorKey, mut damage: i32) -> i32 {
    let (Ok(pc), Some(da)) = (w.pc(s), w.resolve(d)) else { return damage };
    if pc.party_id.is_some() && pc.status.pt_dmg_up_iris > 100 {
        damage = numcast::cast_i32_f32(damage as f32 * (f32::from(pc.status.pt_dmg_up_iris) / 100.0));
    }
    if let Some(v) = race_up(&pc.status, da.actor.race).filter(|&v| v > 100) {
        damage = pct(damage, v);
    }
    damage
}

/// The target-PC "down" block: party cut, element cut, race cut.
pub(super) fn party_race_down(w: &World, s: ActorKey, d: ActorKey, element: Element, mut damage: i32) -> i32 {
    let (Ok(pc), Some(sa)) = (w.pc(d), w.resolve(s)) else { return damage };
    let st = &pc.status;
    damage = def::pt_dmg_down(pc.party_id.is_some(), st, damage);
    if st.element_down_iris < 100 && element != Element::Neutral {
        damage = pct(damage, st.element_down_iris);
    }
    if let Some(v) = race_down(st, sa.actor.race).filter(|&v| v < 100) {
        damage = pct(damage, v);
    }
    damage
}

/// Runs `f` on the two actors with their additions (an `Actor` clone drops them), so the `&Actor` formulas that
/// also need `&mut World` for the draws see the real additions.
pub(super) fn with_pair<R>(w: &mut World, s: ActorKey, d: ActorKey, f: impl FnOnce(&mut World, &Actor, &Actor) -> R) -> Option<R> {
    let take = |w: &mut World, k: ActorKey| {
        let a = w.actor_mut(k).ok()?;
        let mut c = a.clone();
        c.status.additions = std::mem::take(&mut a.status.additions);
        Some(c)
    };
    let back = |w: &mut World, k: ActorKey, mut c: Actor| {
        if let Ok(a) = w.actor_mut(k) {
            a.status.additions = std::mem::take(&mut c.status.additions);
        }
    };
    let sa = take(w, s)?;
    if s == d {
        let r = f(w, &sa, &sa);
        back(w, s, sa);
        return Some(r);
    }
    let Some(da) = take(w, d) else {
        back(w, s, sa);
        return None;
    };
    let r = f(w, &sa, &da);
    back(w, s, sa);
    back(w, d, da);
    Some(r)
}

/// Whether `d` has any debuff flag counted by the 310/314 checks.
fn debuffed(w: &World, d: ActorKey) -> bool {
    use BuffFlag as B;
    let Some(a) = w.resolve(d) else { return false };
    [
        B::Stun, B::Stone, B::Frozen, B::Poison, B::Sleep, B::SpeedDown, B::Confused, B::Paralysis, B::STRDown,
        B::VITDown, B::INTDown, B::DEXDown, B::AGIDown, B::MAGDown, B::MaxHPDown, B::MaxMPDown, B::MaxSPDown,
        B::MinAtkDown, B::MaxAtkDown, B::MinMagicAtkDown, B::MaxMagicAtkDown, B::DefDown, B::DefRateDown,
        B::MagicDefDown, B::MagicDefRateDown, B::ShortHitDown, B::LongHitDown, B::MagicHitDown, B::ShortDodgeDown,
        B::LongDodgeDown, B::MagicAvoidDown, B::CriticalRateDown, B::CriticalDodgeDown, B::HPRegenDown, B::MPRegenDown,
        B::SPRegenDown, B::AttackSpeedDown, B::CastSpeedDown, B::Berserker,
    ]
    .into_iter()
    .any(|f| a.actor.buff.test(f))
}

fn right_hand(w: &World, a: ActorKey) -> Option<ItemType> {
    let pc = w.pc(a).ok()?;
    Some(pc.inventory.equipment(EquipSlot::RightHand)?.base_data(items()).item_type)
}

/// The 986 bonus of an attacking PC on a neutral attack: `rates * elements` when positive.
pub(super) fn bonus_986(w: &World, s: ActorKey, element: Element) -> Option<f32> {
    let pc = w.pc(s).ok()?;
    if element != Element::Neutral || !learned(w, s, 986, SkillList::Skills3) {
        return None;
    }
    // intentional, client-visible: only the main-job level counts
    let mainlv = pc.skills3.get(&986).map_or(0, |k| k.level);
    let rates = 0.02f32 + 0.002f32 * f32::from(mainlv);
    let we = pc.weapon_element();
    let st = &pc.status;
    let elements = st.attack_elements_item[we]
        .wrapping_add(st.attack_elements_skill[we])
        .wrapping_add(st.attackelements_iris[we]);
    (elements > 0).then_some(rates * elements as f32)
}

/// The two `contract_lv` adjustments of a magic element bonus.
pub(super) fn contract_magic(s_lv: u8, d_lv: u8, element: Element, mut ele: f32) -> f32 {
    if s_lv != 0 {
        ele += if contract_element(s_lv) == element { 0.5 } else { -0.65 };
    }
    if d_lv != 0 {
        ele += if contract_element(d_lv) == element { -0.15 } else { 1.0 };
    }
    ele
}

// ---- do_damage / calc_damage ----

/// `calc_damage` → `cause_damage` → `show_vessel` → remove "Relement".
pub fn do_damage(w: &mut World, is_phy: bool, s: ActorKey, d: ActorKey, arg: Option<&mut SkillArg>, o: &CalcOpts) {
    let (damage, res) = calc_damage(w, is_phy, s, d, arg, o);
    cause_damage(w, s, d, damage, false);
    su::show_vessel(w, d, damage, 0, 0, res);
    additions::remove(w, s, "Relement");
}

/// Computes `(damage, res)` of `s` hitting `d`; the damage is not applied. A missing actor, buff variable or
/// argument along the way gives `(0, Miss)`.
///
/// RNG: `attack_result` draws → `rnd(min, max)` → [Blocking via `check_buff_for_damage`] →
/// [physical: `checkdebuff`] / [magic: WithinWeeks apply check].
pub fn calc_damage(w: &mut World, is_phy: bool, s: ActorKey, d: ActorKey, mut arg: Option<&mut SkillArg>, o: &CalcOpts) -> (i32, AttackResult) {
    calc(w, is_phy, s, d, &mut arg, o).unwrap_or((0, AttackResult::Miss))
}

fn calc(w: &mut World, is_phy: bool, s: ActorKey, d: ActorKey, arg: &mut Option<&mut SkillArg>, o: &CalcOpts) -> Option<(i32, AttackResult)> {
    let ranged = w.resolve(s)?.actor.range > 3;
    let mut res = with_pair(w, s, d, |w, sa, da| hit_cri::attack_result(w, sa, da, ranged, 0, 0))?;
    if has(w, d, "Warn") && res == AttackResult::Critical {
        res = AttackResult::Hit;
    }
    let element = o.element;
    let mut damage;
    if is_phy {
        let st = &w.resolve(s)?.actor.status;
        let (min, mut max) = match arg.as_deref().map_or(0, |a| a.attack_type) {
            0 => (st.min_atk1, st.max_atk1),
            1 => (st.min_atk2, st.max_atk2),
            2 => (st.min_atk3, st.max_atk3),
            _ => (0, 0),
        };
        if min > max {
            max = min;
        }
        let mut atk = w.rnd(i32::from(min), i32::from(max));
        let (sa, da) = (&w.resolve(s)?.actor, &w.resolve(d)?.actor);
        let mut ele = element::efcal(w, sa, da, element, 0, false);
        if da.status.contract_lv != 0 {
            ele += if contract_element(da.status.contract_lv) == element { -0.15 } else { 1.0 };
        }
        atk = numcast::cast_i32_f64(f64::from(atk as f32 * ele * o.atk_bonus).ceil());
        damage = def::calc_phy_damage(sa, da, o.def_type, atk, o.ignore, AttackResult::Hit);
        damage = cbfd(w, s, d, damage)?;
        if has(w, s, "FrameHart") {
            damage = pct_f64(damage, var(w, s, "FrameHart")?);
        }
        if has(w, s, "HawkEye") {
            damage = numcast::cast_i32_f32(damage as f32 * (var(w, s, "HawkEye")? as f32 / 100.0));
        }
        if is_pc(w, s) {
            if learned(w, s, 310, SkillList::Skills2_1) {
                let lv = lvmax(w, s, 310, SkillList::Skills2_1);
                if debuffed(w, d) && right_hand(w, s) == Some(ItemType::BOW) {
                    damage = numcast::cast_i32_f32(damage as f32 * (1.1 + 0.02 * lv as f32));
                }
            }
            if learned(w, s, 314, SkillList::Skills2_2) {
                let lv = lvmax(w, s, 314, SkillList::Skills2_2);
                let blade = matches!(right_hand(w, s), Some(ItemType::SHORT_SWORD | ItemType::SWORD | ItemType::RAPIER));
                if debuffed(w, d) && blade {
                    damage = numcast::cast_i32_f32(damage as f32 * (1.1 + 0.02 * lv as f32));
                }
            }
        }
        damage = def::element_damage_down(&w.resolve(d)?.actor.status, element, damage);
        // intentional, client-visible: a physical hit without a skill argument ends here as 0 / Miss
        let ty = arg.as_deref()?.attack_type;
        let st = &w.resolve(s)?.actor.status;
        // intentional, client-visible: the attacker's own type discount (`physical_attack` reads the target's)
        let discount = match ty {
            0 => Some(st.damage_atk1_discount),
            1 => Some(st.damage_atk2_discount),
            2 => Some(st.damage_atk3_discount),
            _ => None,
        };
        if let Some(x) = discount {
            damage = numcast::cast_i32_f32(damage as f32 * (1.0 - x));
        }
        if is_pc(w, s) && is_pc(w, d) {
            damage = numcast::cast_i32_f32(damage as f32 * cfg().pvp_damage_rate_physic);
        }
        if damage <= 0 {
            damage = 1;
        }
        if o.skill_cri_bonus != 0 && res == AttackResult::Critical {
            let bonus = hit_cri::crit_bonus(&w.resolve(s)?.actor, &w.resolve(d)?.actor, o.skill_cri_bonus);
            damage = numcast::cast_i32_f32(damage as f32 * (bonus + o.cri_damage_bonus as f32));
            if has(w, s, "CriDamUp") {
                let rate = var(w, s, "CriDamUp")? as f32 / 100.0 + 1.0;
                damage = numcast::cast_i32_f32(damage as f32 * rate);
            }
        }
        checkbuff::checkdebuff(w, s, d, arg.as_deref_mut(), 0);
    } else {
        let st = &w.resolve(s)?.actor.status;
        let (min, mut max) = (st.min_matk, st.max_matk);
        if min > max {
            max = min;
        }
        let atk = w.rnd(i32::from(min), i32::from(max));
        let mut atk_bonus = o.atk_bonus;
        if let Some(b) = bonus_986(w, s, element) {
            atk_bonus += b;
        }
        let (sa, da) = (&w.resolve(s)?.actor, &w.resolve(d)?.actor);
        let atk = if element == Element::Neutral {
            numcast::cast_i32_f32(atk as f32 * 1.0 * atk_bonus)
        } else {
            let heal = atk_bonus < 0.0 && !(da.status.undead && element == Element::Holy);
            let ele = element::efcal(w, sa, da, element, 1, heal);
            let ele = contract_magic(sa.status.contract_lv, da.status.contract_lv, element, ele);
            numcast::cast_i32_f32(atk as f32 * ele * atk_bonus)
        };
        damage = def::calc_mag_damage(sa, da, o.def_type, atk, o.ignore);
        damage = cbfd(w, s, d, damage)?;
        damage = def::element_damage_down(&w.resolve(d)?.actor.status, element, damage);
        if is_pc(w, s) && is_pc(w, d) && damage > 0 {
            damage = numcast::cast_i32_f32(damage as f32 * cfg().pvp_damage_rate_magic);
        }
        if has(w, d, "BradStigma") {
            // intentional: multiplicative here, additive in `magic_attack`
            damage = pct_f64(damage, var(w, d, "BradStigma")?);
        }
        if matches!(res, AttackResult::Critical | AttackResult::Hit) && has(w, s, "WithinWeeks") && is_pc(w, s) {
            within_weeks(w, s, d, arg)?;
        }
        checkbuff::checkdebuff(w, s, d, arg.as_deref_mut(), 1);
    }
    damage = party_race_up(w, s, d, damage);
    if has(w, s, "BlowOfFriendship") {
        damage = numcast::cast_i32_f32(damage as f32 * 1.15);
    }
    if has(w, s, "DragonEyeOpen") {
        damage = pct_f64(damage, var(w, s, "DragonEyeOpen")?);
    }
    damage = party_race_down(w, s, d, element, damage);
    if res == AttackResult::Miss {
        damage = numcast::cast_i32_f32(damage as f32 * 0.6);
        res = AttackResult::Hit;
    }
    if (res == AttackResult::Avoid && is_phy) || res == AttackResult::Guard {
        damage = 0;
    }
    Some((damage, res))
}

/// The WithinWeeks status table of `calc_damage`; `None` (ending the calculation) when there is no skill argument
/// and the status applies.
fn within_weeks(w: &mut World, s: ActorKey, d: ActorKey, arg: &Option<&mut SkillArg>) -> Option<()> {
    let level = w.pc(s).ok()?.c_int["WithinWeeksLevel"];
    let (which, class, rate, life) = match level {
        1 => (DefaultAdditions::Silence, Class::Silence, 5, 750 + 250 * level),
        2 => (DefaultAdditions::CannotMove, Class::CannotMove, 5, 1000),
        3 => (DefaultAdditions::Stiff, Class::Stiff, 5, 1000),
        4 => (DefaultAdditions::Confuse, Class::Confuse, 5, 3000),
        5 => (DefaultAdditions::Stun, Class::Stun, 10 * level, 2000),
        _ => return Some(()),
    };
    if su::can_addition_apply_default(w, s, d, which, rate) {
        let skill = arg.as_deref()?.skill.clone();
        apply_concrete(w, class, skill, d, life);
    }
    Some(())
}

/// Buff-driven damage adjustments of `calc_damage` (its only caller); 0 when an actor or variable is missing.
///
/// RNG: [Blocking: `rnd(1,100)` → `can_addition_apply_default`].
pub fn check_buff_for_damage(w: &mut World, s: ActorKey, d: ActorKey, damage: i32) -> i32 {
    cbfd(w, s, d, damage).unwrap_or(0)
}

fn cbfd(w: &mut World, s: ActorKey, d: ActorKey, mut damage: i32) -> Option<i32> {
    if has(w, d, "Invincible") {
        // intentional: and continues; the later additive steps can make it non-zero again
        damage = 0;
    }
    if is_pc(w, s)
        && has(w, s, "BurnRate")
        && let Some(lv) = w.pc(s).ok()?.skills3.get(&3371).map(|k| k.level)
        && lv > 1
    {
        // intentional: a level above 5 (past the table) ends the calculation here
        let gold = *[0i64, 0, 100, 250, 500, 1000].get(usize::from(lv))?;
        let pc = w.pc_mut(s).ok()?;
        if pc.gold() > gold {
            pc.set_gold(pc.gold() - gold);
            damage = damage.wrapping_add(numcast::cast_i32_i64(gold));
        }
    }
    if is_pc(w, s) && w.resolve(d)?.actor.as_mob().is_some() {
        let a = w.resolve(d)?;
        let champ = a.actor.as_mob()?.base_data.as_ref()?.mob_type.name().contains("CHAMP");
        if champ && !w.resolve(s)?.actor.buff.test(BuffFlag::StateOfMonsterKillerChamp) {
            damage /= 10;
        }
    }
    let (sid, did) = (w.resolve(s)?.actor.actor_id, w.resolve(d)?.actor.actor_id);
    damage = crate::content::enshu::adjust_damage(w, sid, did, damage);
    let dt = &w.resolve(d)?.actor;
    if has(w, d, "DamageUp") {
        damage = numcast::cast_i32_f32(damage as f32 * (f32::from(dt.status.damage_up_lv) * 0.1 + 1.1));
    }
    let r = dt.status.physical_reduce_rate;
    if r > 0.0 {
        // intentional: a division here, a percentage subtraction in `physical_attack`
        damage = numcast::cast_i32_f32(damage as f32 / if r > 1.0 { r } else { 1.0 + r });
    }
    damage = crate::timed::boost::wind_guardian_cut(w, d, damage);
    let dt = &w.resolve(d)?.actor;
    if dt.seals > 0 {
        damage = numcast::cast_i32_f32(damage as f32 * (1.0 + 0.05 * f32::from(dt.seals)));
    }
    use BuffFlag as B;
    let ill = [B::Stun, B::Stone, B::Frozen, B::Poison, B::Sleep, B::SpeedDown, B::Confused, B::Paralysis];
    if has(w, s, "ruthless") && ill.into_iter().any(|f| dt.buff.test(f)) && let Ok(pc) = w.pc(s) {
        damage = numcast::cast_i32_f32(damage as f32 * (1.0 + pc.t_int["ruthless"] as f32 * 0.1));
    }
    if has(w, d, "DamageNullify") {
        damage = numcast::cast_i32_f32(damage as f32 * 0.0);
    }
    if has(w, d, "EnergyShield") {
        damage = match w.pc(d) {
            Ok(pc) => numcast::cast_i32_f32(damage as f32 * (1.0 - 0.02 * pc.t_int["EnergyShieldlv"] as f32)),
            Err(_) => numcast::cast_i32_f32(damage as f32 * 0.9),
        };
    }
    if has(w, d, "Counter") {
        damage /= 2;
    }
    damage = blocking(w, s, d, damage)?;
    if has(w, s, "Efuikasu") {
        let c = w.resolve(s)?.actor.killing_mark_counter;
        damage = numcast::cast_i32_f32(damage as f32 * (1.0 + c as f32 * 0.05));
    }
    if has(w, s, "DragonEyeOpen") {
        damage = pct_f64(damage, var(w, s, "DragonEyeOpen")?);
    }
    damage = party_race_up(w, s, d, damage);
    if w.resolve(s)?.actor.weapon_element() == Element::Holy && has(w, d, "Oratio") {
        damage = numcast::cast_i32_f32(damage as f32 * 1.25);
    }
    Some(damage)
}

/// Blocking of a shield-bearing PC target: a parry roll cuts the damage and may stun the attacker.
fn blocking(w: &mut World, s: ActorKey, d: ActorKey, mut damage: i32) -> Option<i32> {
    let lv = w.resolve(d)?.actor.status.blocking_lv;
    let Ok(pc) = w.pc(d) else { return Some(damage) };
    if !has(w, d, "Blocking") || lv == 0 {
        return Some(damage);
    }
    let ty = |s| pc.inventory.equipment(s).map(|i| i.base_data(items()).item_type);
    let (Some(r), Some(l)) = (ty(EquipSlot::RightHand), ty(EquipSlot::LeftHand)) else { return Some(damage) };
    if r != ItemType::SHIELD && l != ItemType::SHIELD {
        return Some(damage);
    }
    let lv = i32::from(lv);
    let sutan_odds = lv * 5;
    // intentional: a `blocking_lv` above 5 (past the table) ends the calculation here
    let parry_odds = *[0, 15, 25, 35, 65, 75].get(usize::try_from(lv).ok()?)?;
    let mut parry_result = 4.0f32 + 6.0 * lv as f32;
    if learned(w, d, 116, SkillList::Skills) {
        parry_result += (lvmax(w, d, 116, SkillList::Skills) * 3) as f32;
    }
    if w.rnd(1, 100) <= parry_odds {
        // parry
        damage -= numcast::cast_i32_f32(damage as f32 * parry_result / 100.0);
        if su::can_addition_apply_default(w, d, s, DefaultAdditions::Stun, sutan_odds) {
            apply_concrete(w, Class::Stun, Some(Skill::default()), s, 1000 + 500 * lv);
        }
    }
    Some(damage)
}

/// Applies `dmg` from `s` to `d` after `checkbuff`, HolyVolition and the instance solo revive, then
/// `apply_damage` and the HP/MP/SP update. `ignore_shield` is unused.
pub fn cause_damage(w: &mut World, s: ActorKey, d: ActorKey, dmg: i32, ignore_shield: bool) {
    let _ = ignore_shield;
    if w.resolve(d).is_none_or(|a| a.actor.hp < 1) {
        return;
    }
    let mut dmg = checkbuff::checkbuff(w, s, d, None, 3, dmg);
    if is_pc(w, d) {
        if has(w, d, "HolyVolition") {
            if let Ok(a) = w.actor_mut(d) {
                a.hp = 1;
            }
            show_effect_on_actor(w, d, 4173);
            dmg = 0;
        }
        let revive = w.pc(d).is_ok_and(|pc| {
            i64::from(dmg) > i64::from(pc.hp) && pc.t_int["InstanceReviveMarker"] == 4 && pc.t_int["SoloReviveCount"] > 0
        });
        if revive {
            solo_revive(w, d);
            dmg = 0;
        }
    }
    if let Ok(a) = w.actor_mut(d) {
        a.hp = if i64::from(dmg) > i64::from(a.hp) { 0 } else { numcast::cast_u32_u64((i64::from(a.hp) - i64::from(dmg)).cast_unsigned()) };
        a.hp = a.hp.min(a.max_hp);
    }
    apply::apply_damage(w, s, d, dmg, false, None);
    hpmpsp(w, d);
}

/// The `InstanceReviveMarker` solo revive of `cause_damage`: full heal, push back and stun nearby enemies.
fn solo_revive(w: &mut World, d: ActorKey) {
    let left = match w.pc_mut(d) {
        Ok(pc) => {
            pc.t_int["SoloReviveCount"] -= 1;
            (pc.hp, pc.mp, pc.sp) = (pc.max_hp, pc.max_mp, pc.max_sp);
            pc.t_int["SoloReviveCount"]
        }
        Err(_) => return,
    };
    for item in su::get_actors_area_who_can_be_attacked_targets(w, d, 300) {
        if su::check_valid_attack_target(w, d, item) {
            su::push_back(w, d, item, 3);
            show_effect_on_actor(w, item, 5275);
            if !has(w, item, "Stun") {
                apply_concrete(w, Class::Stun, None, item, 3000);
            }
        }
    }
    show_effect_on_actor(w, d, 4243);
    sysmsg(w, d, &format!("A revive was used on you! Remaining: {left}"));
    (hooks().skill.cast_passive_skills)(w, d);
    if !has(w, d, "HolyVolition") {
        additions::apply(w, d, default_buff("HolyVolition", None, 2000, None));
    }
}
