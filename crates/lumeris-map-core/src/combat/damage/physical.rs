//! Physical attacks: hit resolution, damage, on-hit effects and counters for normal attacks and physical skills.

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{Element, Race};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::mob::MobType;
use lumeris_db::skill::Skill;
use lumeris_db::status::Status;

use super::ammo::{self, hand_type, learned};
use super::hit_cri::{self, AttackResult};
use super::calc_damage::apply_concrete;
use super::{PhysOpts, Restore, def, element, possession};
use crate::combat::additions::{self, Buff, Class};
use crate::combat::numcast::{cast_i16, cast_i32_f32, cast_i32_f64, cast_i32_i64, cast_i32_u32, cast_u16, cast_u32, cast_u32_f32, cast_u32_f64};
use crate::combat::skill::{self, hpmpsp};
use crate::combat::skill_util::{DefaultAdditions, SkillList, can_addition_apply_default, lvmax, show_vessel};
use crate::combat::flag;
use crate::config::cfg;
use crate::events::{EventType, MapEventArgs, SkillArg};
use crate::packets::combat as pk;
use crate::partner::pet::{PetGrowthReason, process_pet_growth};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::actors::possessed_actors;
use crate::world::broadcast::{broadcast, send_effect};

/// Nesting limit of the physical recursion (miss revenge, possession, counters through other paths).
const MAX_DEPTH: u32 = 32;

thread_local! {
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// True while a Counter / Gladiator / ArtFullTrap4 swing runs.
    static IN_COUNTER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The debuff flags that enable the skill 310/314 bonus against a debuffed target.
const DEBUFFS: &[BuffFlag] = {
    use BuffFlag::*;
    &[
        Stun, Stone, Frozen, Poison, Sleep, SpeedDown, Confused, Paralysis, STRDown, VITDown, INTDown, DEXDown, AGIDown,
        MAGDown, MaxHPDown, MaxMPDown, MaxSPDown, MinAtkDown, MaxAtkDown, MinMagicAtkDown, MaxMagicAtkDown, DefDown,
        DefRateDown, MagicDefDown, MagicDefRateDown, ShortHitDown, LongHitDown, MagicHitDown, ShortDodgeDown,
        LongDodgeDown, MagicAvoidDown, CriticalRateDown, CriticalDodgeDown, HPRegenDown, MPRegenDown, SPRegenDown,
        AttackSpeedDown, CastSpeedDown, Berserker,
    ]
};

/// The NOTOUCH mob types a physical attack skips (a fixed list, not every `*NOTOUCH*` type).
fn not_touch(a: &Actor) -> bool {
    use MobType::*;
    a.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|b| {
        matches!(
            b.mob_type,
            ANIMAL_NOTOUCH
                | BIRD_NOTOUCH
                | ELEMENT_BOSS_NOTOUCH
                | HUMAN_NOTOUCH
                | ELEMENT_NOTOUCH
                | PLANT_NOTOUCH
                | MACHINE_NOTOUCH
                | NONE_NOTOUCH
                | UNDEAD_NOTOUCH
                | WATER_ANIMAL_NOTOUCH
                | PLANT_BOSS_NOTOUCH
        )
    })
}

/// Sends the attack log line (0x0425) to `a` itself when it is a PC.
fn attack_message(w: &mut World, a: ActorKey, ty: u8, sender: &str, content: &str) {
    if let Some(sid) = w.session_of(a) {
        w.send(sid, pk::chat_job(ty, sender, content));
    }
}

fn has(w: &World, k: ActorKey, name: &str) -> bool {
    additions::has(w, k, name)
}

/// Variable `key` of the addition `name` on `k`; 0 when absent.
fn var(w: &World, k: ActorKey, name: &str, key: &str) -> i32 {
    additions::variable(w, k, name, key).unwrap_or(0)
}

fn pc_of(w: &World, k: ActorKey) -> Option<&ActorPc> {
    w.pc(k).ok()
}

fn set_flag(arg: &mut SkillArg, slot: Option<usize>, f: u32) {
    if let Some(x) = slot.and_then(|s| arg.flag.get_mut(s)) {
        *x = f;
    }
}

fn set_hp(arg: &mut SkillArg, slot: Option<usize>, v: i32) {
    if let Some(x) = slot.and_then(|s| arg.hp.get_mut(s)) {
        *x = v;
    }
}

/// Removes `a` and its hp/mp/sp/flag slots from `arg`.
fn arg_remove(arg: &mut SkillArg, a: ActorKey) {
    let Some(i) = arg.affected_actors.iter().position(|&x| x == a) else { return };
    for v in [&mut arg.hp, &mut arg.mp, &mut arg.sp] {
        if i < v.len() {
            v.remove(i);
        }
    }
    if i < arg.flag.len() {
        arg.flag.remove(i);
    }
    arg.affected_actors.remove(i);
}

/// Appends `n` empty hp/mp/sp/flag slots to `arg`.
fn arg_extend(arg: &mut SkillArg, n: usize) {
    for v in [&mut arg.hp, &mut arg.mp, &mut arg.sp] {
        v.resize(v.len() + n, 0);
    }
    arg.flag.resize(arg.flag.len() + n, flag::NONE);
}

/// The `rate` of the BloodLeech or SpLeech addition `name`; 0 when the entry has another behavior type.
fn leech_rate(w: &World, s: ActorKey, name: &str) -> f32 {
    use additions::concrete::{BloodLeechBeh, SpLeechBeh};
    let Some(b) = additions::get(w, s, name) else { return 0.0 };
    let rate = if name == "BloodLeech" { b.behavior::<BloodLeechBeh>().map(|x| x.rate) } else { b.behavior::<SpLeechBeh>().map(|x| x.rate) };
    rate.unwrap_or(0.0)
}

/// The race iris of `st` for `race` (`up`: `*_dmg_up_iris`, else `*_dmg_down_iris`); `None` for other races.
fn race_iris(st: &Status, race: Race, up: bool) -> Option<i16> {
    let (u, d) = match race {
        Race::HUMAN => (st.human_dmg_up_iris, st.human_dmg_down_iris),
        Race::BIRD => (st.bird_dmg_up_iris, st.bird_dmg_down_iris),
        Race::ANIMAL => (st.animal_dmg_up_iris, st.animal_dmg_down_iris),
        Race::MAGIC_CREATURE => (st.magic_c_dmg_up_iris, st.magic_c_dmg_down_iris),
        Race::PLANT => (st.plant_dmg_up_iris, st.plant_dmg_down_iris),
        Race::WATER_ANIMAL => (st.water_a_dmg_up_iris, st.water_a_dmg_down_iris),
        Race::MACHINE => (st.machine_dmg_up_iris, st.machine_dmg_down_iris),
        Race::ROCK => (st.rock_dmg_up_iris, st.rock_dmg_down_iris),
        Race::ELEMENT => (st.element_dmg_up_iris, st.element_dmg_down_iris),
        Race::UNDEAD => (st.undead_dmg_up_iris, st.undead_dmg_down_iris),
        _ => return None,
    };
    Some(if up { u } else { d })
}

/// `damage * (iris / 100)`, computed in f32 and truncated to i32.
fn iris(damage: i32, v: i16) -> i32 {
    cast_i32_f32(damage as f32 * (f32::from(v) / 100.0))
}

/// The body of a physical attack: returns the **last** processed target's damage, not the sum.
/// RNG order: [normal attack with bow/gun ammo: `get_long_arrow`] → per target: [card 989 `rnd(0, 99)` →
/// `get_long_card`] → `attack_result` → hit path: [ConSword `rnd(0, 1000)`] → [possession:
/// `process_attack_possession`, per hit possessor `rnd(0, 99)`, recursive call] → [no `set_atk`: `rnd(min, max)`] →
/// [DJoint `rnd(0, 99)`] → [Blocking `rnd(1, 100)` → `can_addition_apply_default`] → [Bounce `rnd(0, 100)`] →
/// [AppliePoison `can_addition_apply_default`] → [Counter: nested attack] → [Gladiator `rnd(0, 100)` → nested
/// attack] → [ArtFullTrap4: nested attack] → [BloodLeech PC `rnd(0, 10000)`] → [SpLeech PC `rnd(0, 99)`] →
/// `apply_damage_2` → [WithinWeeks, EnchantWeapon: `can_addition_apply_default`] → [miss: miss revenge
/// `rnd(0, 100)` → recursive call].
pub fn physical_attack(w: &mut World, s: ActorKey, d_actor: &[ActorKey], arg: &mut SkillArg, o: &PhysOpts) -> i32 {
    // security: miss revenge recurses once per successful roll, which never ends when miss_revenge_rate > 100;
    // stop at MAX_DEPTH before the stack overflows
    let depth = DEPTH.get();
    if depth >= MAX_DEPTH {
        return 0;
    }
    let _g = Restore(&DEPTH, depth);
    DEPTH.set(depth + 1);
    run(w, s, d_actor, arg, o)
}

fn run(w: &mut World, s: ActorKey, d_actor: &[ActorKey], arg: &mut SkillArg, o: &PhysOpts) -> i32 {
    let Some(&first) = d_actor.first() else { return 0 };
    let Some(sa) = w.resolve(s) else { return 0 };
    let s_is_pc = matches!(sa.actor, Actor::Pc(_));
    if sa.actor.status.additions.contains_key("ArmBreak") && arg.skill.is_some() {
        if s_is_pc && let Some(sid) = w.session_of(s) {
            send_system_text(w, sid, "Currently under physical skill seal");
        }
        return 0;
    }
    if arg.skill.is_none() && let Some(pc) = pc_of(w, s) {
        let (rh, lh) = (hand_type(pc, EquipSlot::RightHand), hand_type(pc, EquipSlot::LeftHand));
        let ammo_left = pc.inventory.equipment(EquipSlot::LeftHand).is_some_and(|i| i.stack > 0);
        let bow = rh == Some(ItemType::BOW) && lh == Some(ItemType::ARROW);
        let gun = matches!(rh, Some(ItemType::GUN | ItemType::DUALGUN | ItemType::RIFLE)) && lh == Some(ItemType::BULLET);
        if (bow || gun) && ammo_left {
            ammo::get_long_arrow(w, s, arg);
        }
    }
    if d_actor.len() > 10 {
        for &d in d_actor {
            // intentional: `o.index` goes into the `ele_value` argument, which the damage calculation never reads
            super::do_damage_2(w, true, s, d, Some(&mut *arg), o.def_type, o.element, o.index, o.atk_bonus, o.skill_cri_bonus, o.cri_damage_bonus, 0.0);
        }
        return 0;
    }
    let mut damage = 0;
    let mut counter = 0;
    let map_id = w.resolve(first).map(|a| a.actor.map_id);
    if o.index == 0 {
        arg.affected_actors = d_actor.to_vec();
        arg.init();
    }
    let Some(sa) = w.resolve(s) else { return 0 };
    let st = &sa.actor.status;
    let (min, mut max) = match arg.attack_type {
        0 => (i32::from(st.min_atk1), i32::from(st.max_atk1)),
        1 => (i32::from(st.min_atk2), i32::from(st.max_atk2)),
        2 => (i32::from(st.min_atk3), i32::from(st.max_atk3)),
        _ => (0, 0),
    };
    if min > max {
        max = min;
    }
    let s_name = sa.actor.name.clone();
    for &i in d_actor {
        let Some(ia) = w.resolve(i) else { continue };
        if matches!(ia.actor, Actor::Item(_)) || not_touch(&ia.actor) {
            // intentional: the skip leaves `counter` unchanged, so later targets move up into this hp/flag slot
            continue;
        }
        throw_card(w, s, arg);
        let (Some(sc), Some(ic)) = (w.resolve(s).map(|a| a.actor.clone()), w.resolve(i).map(|a| a.actor.clone())) else {
            continue;
        };
        let mut res = hit_cri::attack_result(w, &sc, &ic, sc.range > 3, o.skill_hit_bonus, o.skill_cri_bonus);
        if has(w, i, "Warn") && res == AttackResult::Critical {
            res = AttackResult::Hit;
        }
        let skill_id = arg.skill.as_ref().map_or(0, Skill::id);
        if has(w, s, "PerfectRiotStamp") && skill_id == 2180 {
            res = AttackResult::Hit;
        }
        if has(w, s, "Super_A_T_PJoint") && skill_id != 0 {
            additions::remove(w, s, "Super_A_T_PJoint");
            res = AttackResult::Critical;
        }
        let mut target = i;
        let slot = usize::try_from(o.index + counter).ok();
        let hit = matches!(res, AttackResult::Hit | AttackResult::Critical);
        if hit {
            if !hit_path(w, s, i, &mut target, arg, o, res, slot, (min, max), map_id, &mut damage) {
                continue;
            }
        } else {
            let f = match res {
                AttackResult::Miss => flag::MISS,
                AttackResult::Avoid => flag::AVOID,
                AttackResult::Parry => flag::AVOID2,
                _ => flag::GUARD,
            };
            set_flag(arg, slot, f);
            let what = arg.skill.as_ref().map_or_else(|| "Normal attack".to_owned(), |k| k.data.name.clone());
            let t_name = w.resolve(target).map(|a| a.actor.name.clone()).unwrap_or_default();
            attack_message(w, target, 2, &format!("From {s_name} at {what}"), &format!("By you {res:?}"));
            attack_message(w, s, 3, &format!("Your {what} to {t_name}"), &format!("By {res:?}"));
        }
        // intentional: runs for misses and Kyrie blocks too, with the damage left from the previous target
        super::apply_damage_2(w, s, target, damage, o.double_hate, Some(&mut *arg));
        if hit && s_is_pc {
            on_hit_procs(w, s, target, arg, d_actor.len());
        }
        let miss = matches!(res, AttackResult::Miss | AttackResult::Avoid | AttackResult::Guard);
        if miss && d_actor.len() == 1 {
            let rate = w.resolve(s).map_or(0, |a| i32::from(a.actor.status.miss_revenge_rate));
            if rate > 0 && w.rnd(0, 100) < rate {
                // miss revenge roll
                let (s_id, i_id) = (w.resolve(s).map_or(0, |a| a.actor.actor_id.0), w.resolve(i).map_or(0, |a| a.actor.actor_id.0));
                let (mut ty, mut we) = (0, Element::Neutral);
                if let Ok(sm) = w.actor_mut(s) {
                    sm.status.miss_revenge_hit = true;
                    (ty, we) = (sm.status.attack_type as u8, sm.weapon_element());
                }
                arg.s_actor = s_id;
                arg.d_actor = i_id;
                arg.attack_type = ty;
                arg.delay_rate = 1.0;
                super::physical_attack_1(w, s, target, arg, we, 1.0);
                // security: clear the flag whatever the revenge swing's result, so a missed revenge swing never
                // forces the next attack to a Critical
                if let Ok(sm) = w.actor_mut(s) {
                    sm.status.miss_revenge_hit = false;
                }
            }
        }
        trance_body(w, i, o.element);
        counter += 1;
        hpmpsp(w, target);
    }
    // attack delay from ASPD
    if let Some(sa) = w.resolve(s) {
        let st = &sa.actor.status;
        let aspd = cast_i16(i32::from(st.aspd) + i32::from(st.aspd_skill)).min(800);
        let mut delay = 2000u32.wrapping_sub(cast_u32_f32((2000 * i32::from(aspd)) as f32 * 0.001));
        delay = cast_u32_f32(delay as f32 * arg.delay_rate);
        if st.aspd_skill_perc >= 1.0 {
            delay = cast_u32_f32(delay as f32 / st.aspd_skill_perc);
        }
        arg.delay = delay;
    }
    damage
}

/// A PC attacking with a THROW/CARD weapon uses up one per target.
/// RNG: with skill 989 learned and a CARD stack: normal attack `rnd(0, 99)`, skill 2517/2518 `rnd(0, 99)` (then
/// `get_long_card`); other skills none.
fn throw_card(w: &mut World, s: ActorKey, arg: &mut SkillArg) {
    let Some(pc) = pc_of(w, s) else { return };
    let Some(rh) = pc.inventory.equipment(EquipSlot::RightHand) else { return };
    let (ty, stack, slot) = (hand_type(pc, EquipSlot::RightHand), rh.stack, rh.slot);
    if !matches!(ty, Some(ItemType::THROW | ItemType::CARD)) {
        return;
    }
    if !learned(pc, 989, &[SkillList::Skills3]) {
        if stack > 0 {
            crate::item::delete_item(w, s, slot, 1, false);
        }
        return;
    }
    if ty != Some(ItemType::CARD) || stack == 0 {
        return;
    }
    let lv = i32::from(lvmax(pc, 989, &[SkillList::Skills3]));
    let per = match arg.skill.as_ref().map(Skill::id) {
        None => 5,
        Some(2517 | 2518) => 3,
        Some(_) => return,
    };
    if w.rnd(0, 99) > lv * per {
        // card roll
        ammo::get_long_card(w, s, arg);
    }
}

/// The Hit/Critical branch. Returns false when possessors take the hit (no `apply_damage_2`, `counter` stays
/// unchanged).
#[allow(clippy::too_many_arguments)]
fn hit_path(
    w: &mut World,
    s: ActorKey,
    i: ActorKey,
    target: &mut ActorKey,
    arg: &mut SkillArg,
    o: &PhysOpts,
    res: AttackResult,
    slot: Option<usize>,
    (min, max): (i32, i32),
    map_id: Option<u32>,
    damage: &mut i32,
) -> bool {
    // ConSword (skill 956)
    let mut rest_kyrie = 0;
    if let Some(lv) = pc_of(w, i).filter(|p| learned(p, 956, &[SkillList::Skills2_2])).map(|p| lvmax(p, 956, &[SkillList::Skills2_2])) {
        let nr = w.rnd(0, 1000); // ConSword roll
        if i32::from(lv) * 20 > nr && has(w, i, "ConSword") {
            set_flag(arg, slot, flag::HP_DAMAGE | flag::NO_DAMAGE);
            send_effect(w, i, 4173);
            rest_kyrie = 1;
        }
    }
    // MobKyrie
    if has(w, i, "MobKyrie") {
        rest_kyrie = var(w, i, "MobKyrie", "MobKyrie");
        set_flag(arg, slot, flag::HP_DAMAGE | flag::NO_DAMAGE);
        if rest_kyrie > 0 {
            if let Some(b) = w
                .actor_mut(i)
                .ok()
                .and_then(|a| a.status.additions.get_mut("MobKyrie"))
                .and_then(|x| x.as_any_mut().downcast_mut::<Buff>())
            {
                let v = b.core.var("MobKyrie");
                b.core.set_var("MobKyrie", v.wrapping_sub(1));
            }
            send_effect(w, i, 4173);
            if rest_kyrie == 1 {
                additions::remove(w, i, "MobKyrie");
                additions::remove(w, i, "KyrieEleison");
            }
        }
    }
    // ArtFullTrap1-3: heal HP, SP or MP
    for (n, which) in [("ArtFullTrap1", 0), ("ArtFullTrap2", 1), ("ArtFullTrap3", 2)] {
        if !has(w, i, n) {
            continue;
        }
        let Ok(a) = w.actor_mut(i) else { continue };
        let sum = i32::from(a.status.max_matk_bs) + i32::from(a.status.max_atk_bs);
        let heal = if which == 0 { sum } else { cast_i32_f32(sum as f32 / 5.0) };
        match which {
            0 => a.hp = a.hp.wrapping_add(cast_u32(heal)).min(a.max_hp),
            1 => a.sp = a.sp.wrapping_add(cast_u32(heal)).min(a.max_sp),
            _ => a.mp = a.mp.wrapping_add(cast_u32(heal)).min(a.max_mp),
        }
        match which {
            0 => show_vessel(w, i, -heal, 0, 0, AttackResult::Hit),
            1 => show_vessel(w, i, 0, 0, -heal, AttackResult::Hit),
            _ => show_vessel(w, i, 0, -heal, 0, AttackResult::Hit),
        }
    }
    if rest_kyrie != 0 {
        return true;
    }
    // possession
    let is_host = pc_of(w, i).is_some_and(|p| p.possession_target == 0) && !possessed_actors(w, i).is_empty();
    if is_host && o.atk_bonus > 0.0 {
        let list = possession::process_attack_possession(w, i);
        if !list.is_empty() {
            arg_remove(arg, i);
            let oldcount = arg.flag.len();
            arg_extend(arg, list.len());
            let take_over = w.resolve(i).map_or(0, |a| i32::from(a.actor.status.possession_take_over));
            for &j in &list {
                let r = w.rnd(0, 99); // take-over roll
                arg.affected_actors.push(if r < take_over { i } else { j });
            }
            super::physical_attack_3(w, s, &list, arg, o.element, i32::try_from(oldcount).unwrap_or(i32::MAX), o.atk_bonus);
            return false;
        }
    }
    let crit = res == AttackResult::Critical;
    let skill_id = arg.skill.as_ref().map(Skill::id);
    // base attack: `atk_bonus` as is with `set_atk`, else rolled and scaled by element
    let atk = if o.set_atk {
        cast_i32_f32(o.atk_bonus)
    } else {
        let atk = w.rnd(min, max); // attack roll
        let (Some(sa), Some(ia)) = (w.resolve(s), w.resolve(i)) else { return true };
        let mut ele = element::efcal(w, &sa.actor, &ia.actor, o.element, 0, false);
        let contract = ia.actor.status.contract_lv;
        if contract != 0 {
            let tmp = match contract {
                1 => Element::Fire,
                2 => Element::Water,
                3 => Element::Earth,
                4 => Element::Wind,
                _ => Element::Neutral,
            };
            if tmp == o.element {
                ele -= 0.15;
            } else {
                ele += 1.0;
            }
        }
        let (evil, taker) = (has(w, s, "EvilSoul"), has(w, s, "SoulTaker"));
        // a normal attack (no skill) gets no EvilSoul/SoulTaker bonus
        if (evil || taker) && o.element == Element::Dark && ele > 0.0 && matches!(skill_id, Some(2537 | 2230 | 2229)) {
            if evil {
                ele += var(w, s, "EvilSoul", "EvilSoul") as f32 / 100.0;
            }
            if taker {
                ele += var(w, s, "SoulTaker", "SoulTaker") as f32 / 100.0;
            }
        }
        let mut atk = cast_i32_f64(f64::from(atk as f32 * ele * o.atk_bonus).ceil());
        if let Some(id) = skill_id
            && sa.actor.status.double_up_list.contains(&cast_u16(cast_i32_u32(id)))
        {
            atk = atk.wrapping_mul(2);
        }
        atk
    };
    {
        let (Some(sa), Some(ia)) = (w.resolve(s), w.resolve(i)) else { return true };
        *damage = def::calc_phy_damage(&sa.actor, &ia.actor, o.def_type, atk, o.ignore, res);
        // per-attack-type damage discount and the PvP rate
        let st = &ia.actor.status;
        let discount = match arg.attack_type {
            0 => Some(st.damage_atk1_discount),
            1 => Some(st.damage_atk2_discount),
            2 => Some(st.damage_atk3_discount),
            _ => None,
        };
        if let Some(x) = discount {
            *damage = cast_i32_f32(*damage as f32 * (1.0 - x));
        }
        if matches!(sa.actor, Actor::Pc(_)) && matches!(ia.actor, Actor::Pc(_)) {
            *damage = cast_i32_f32(*damage as f32 * cfg().pvp_damage_rate_physic);
        }
    }
    if *damage <= 0 {
        *damage = 1;
    }
    // DJoint redirect
    if is_host && has(w, *target, "DJoint") && w.rnd(0, 99) < var(w, *target, "DJoint", "Rate") {
        // DJoint roll
        let id = ActorId(cast_u32(var(w, *target, "DJoint", "Target")));
        if let Some(dst) = map_id.and_then(|m| w.maps.get(&m)).and_then(|m| m.get_actor(id)) {
            *target = dst;
            if let Some(x) = slot.and_then(|s| arg.affected_actors.get_mut(s)) {
                *x = dst;
            }
        }
    }
    let t = *target;
    // critical bonus
    if crit {
        let Some(cb) = w.resolve(s).zip(w.resolve(t)).map(|(a, b)| hit_cri::crit_bonus(&a.actor, &b.actor, o.skill_cri_bonus)) else {
            return true;
        };
        *damage = cast_i32_f32(*damage as f32 * (cb + o.cri_damage_bonus as f32));
        if has(w, s, "CriDamUp") {
            let rate = var(w, s, "CriDamUp", "CriDamUp") as f32 / 100.0 + 1.0;
            *damage = cast_i32_f32(*damage as f32 * rate);
        }
    }
    // ride and pet growth
    let t_pet = pc_of(w, t).and_then(|p| p.pet);
    let ride = t_pet.and_then(|k| w.resolve(k)).is_some_and(|a| matches!(&a.actor, Actor::Pet(p) if p.ride));
    let s_pet = w.resolve(s).is_some_and(|a| matches!(a.actor, Actor::Pet(_)));
    let (i_pet, i_pc) = w.resolve(i).map_or((false, false), |a| (matches!(a.actor, Actor::Pet(_)), matches!(a.actor, Actor::Pc(_))));
    if s_pet {
        process_pet_growth(w, s, if crit { PetGrowthReason::CriticalHit } else { PetGrowthReason::PhysicalHit });
    }
    if i_pet && *damage > 0 {
        process_pet_growth(w, i, PetGrowthReason::PhysicalBeenHit);
    }
    if i_pc && *damage > 0 && ride && let Some(p) = t_pet {
        process_pet_growth(w, p, PetGrowthReason::PhysicalBeenHit);
    }
    // BurnRate (main-job 3371 only)
    if has(w, s, "BurnRate")
        && let Ok(pc) = w.pc_mut(s)
        && let Some(lv) = pc.skills3.get(&3371).map(|k| usize::from(k.level))
        && lv > 1
        // levels past the 6-entry gold table add nothing
        && let Some(&g) = [0i64, 0, 100, 250, 500, 1000].get(lv)
        && pc.gold() > g
    {
        pc.set_gold(pc.gold() - g);
        *damage = damage.wrapping_add(cast_i32_i64(g));
    }
    target_reductions(w, s, t, o.element, damage);
    attacker_bonuses(w, s, i, t, o.element, skill_id, damage);
    // NoRegen targets take no healing
    if w.resolve(t).is_some_and(|a| a.actor.buff.test(BuffFlag::NoRegen)) && *damage < 0 {
        *damage = 0;
    }
    let d = *damage;
    // SuckBlood
    if o.suck_blood != 0.0 && d != 0 && let Ok(Actor::Pc(sp)) = w.actor_mut(s) {
        let mut hp = cast_i32_f32(d as f32 * o.suck_blood);
        let t_sb = sp.t_int["SuckBlood"];
        if t_sb > 0 {
            hp = cast_i32_f32(hp as f32 * (1.0 + t_sb as f32 * 0.1));
        }
        sp.hp = sp.hp.wrapping_add(cast_u32(hp)).min(sp.max_hp);
        let s_name = sp.name.clone();
        show_vessel(w, s, -hp, 0, 0, AttackResult::Hit);
        let y = arg.skill.as_ref().map_or_else(|| "Normal attack".to_owned(), |k| k.data.name.clone());
        attack_message(w, t, 1, &format!("From {s_name} at {y}"), &format!("Received {} pointsRecovery", d.wrapping_neg()));
    }
    // Bounce
    if let Some(pcs) = pc_of(w, i).filter(|_| has(w, i, "Bounce")) {
        let lv = learned(pcs, 2497, &[SkillList::Skills3]).then(|| lvmax(pcs, 2497, &[SkillList::Skills3]));
        if w.rnd(0, 100) < 35 && let Some(lv) = lv {
            // Bounce roll
            let lv = f32::from(lv);
            let rank = match w.resolve(s).map(|a| &a.actor) {
                Some(Actor::Pc(_)) => 0.4 + 0.2 * lv,
                Some(Actor::Mob(m)) if !m.another => 2.0 + 0.2 * lv,
                _ => 0.0,
            };
            let d1 = cast_i32_f32(d as f32 * rank);
            arg.affected_actors.push(s);
            arg.hp.push(d1);
            arg.sp.push(0);
            arg.mp.push(0);
            arg.flag.push(flag::HP_DAMAGE);
            if let Ok(sm) = w.actor_mut(s) {
                sm.hp = if i64::from(sm.hp) < i64::from(d1) + 1 {
                    // saturate at 0: `hp - (hp + 1)` must not wrap to u32::MAX and leave the attacker immortal
                    0
                } else {
                    sm.hp.wrapping_sub(cast_u32(d1))
                };
            }
        }
    }
    // attack log messages
    let what = arg.skill.as_ref().map_or_else(|| "Normal attack".to_owned(), |k| k.data.name.clone());
    let kind = if d < 0 {
        "Healing"
    } else if crit {
        "Physical critical damage"
    } else {
        "Physical damage"
    };
    let (s_name, t_name) = (
        w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default(),
        w.resolve(t).map(|a| a.actor.name.clone()).unwrap_or_default(),
    );
    if d > 0 {
        attack_message(w, t, 2, &format!("From {s_name} at {what}"), &format!("Received {d} points{kind}"));
    }
    attack_message(w, s, 3, &format!("Your {what} to {t_name}"), &format!("Caused {d} points{kind}"));
    // AppliePoison
    if has(w, s, "AppliePoison") && !has(w, i, "Poison") && can_addition_apply_default(w, s, i, DefaultAdditions::Poison, 95) {
        apply_concrete(w, Class::Poison, arg.skill.clone(), i, 15000);
    }
    hp_apply(w, s, i, t, arg, slot, d, crit, ride);
    leech(w, s, arg, d);
    true
}

/// The target's damage cuts, then HpLostDamUp and the attacker's final multipliers up to HawkEye.
fn target_reductions(w: &mut World, s: ActorKey, t: ActorKey, element: Element, damage: &mut i32) {
    let Some(ta) = w.resolve(t) else { return };
    let (tst, t_pc) = (&ta.actor.status, ta.actor.as_pc());
    if has(w, t, "DamageUp") {
        *damage = cast_i32_f32(*damage as f32 * (f32::from(tst.damage_up_lv) * 0.1 + 1.1));
    }
    if tst.physical_reduce_rate > 0.0 {
        // a rate above 100 can push the cut out of i32 range; `cast_i32_f32` then gives `i32::MIN` and the
        // subtraction wraps
        *damage = damage.wrapping_sub(cast_i32_f32(*damage as f32 * (tst.physical_reduce_rate / 100.0)));
    }
    if tst.physical_rate_iris < 100 {
        *damage = iris(*damage, tst.physical_rate_iris);
    }
    *damage = crate::timed::boost::wind_guardian_cut(w, t, *damage);
    if has(w, t, "DamageNullify") {
        *damage = 0;
    }
    if has(w, t, "EnergyShield") {
        let k = if t_pc.is_some() { 1.0 - 0.02 * ta.actor.t_int["EnergyShieldlv"] as f32 } else { 0.9 };
        *damage = cast_i32_f32(*damage as f32 * k);
    }
    if has(w, t, "Counter") {
        *damage /= 2;
    }
    if has(w, t, "Assumptio") {
        *damage = cast_i32_f32((*damage as f32 / 3.0) * 2.0);
    }
    if let Some(pc) = t_pc {
        *damage = def::pt_dmg_down(pc.party_id.is_some(), tst, *damage);
        if tst.element_down_iris < 100 && element != Element::Neutral {
            *damage = iris(*damage, tst.element_down_iris);
        }
        let s_race = w.resolve(s).map_or(Race::NONE, |a| a.actor.race);
        if let Some(v) = race_iris(tst, s_race, false).filter(|&v| v < 100) {
            *damage = iris(*damage, v);
        }
    }
    blocking(w, s, t, damage);
    // HpLostDamUp
    if has(w, s, "HpLostDamUp") {
        let lost = var(w, s, "HpLostDamUp", "HPLost");
        if let Ok(sm) = w.actor_mut(s)
            && i64::from(sm.hp) > i64::from(lost)
        {
            sm.hp = sm.hp.wrapping_sub(cast_u32(lost));
            *damage = damage.wrapping_add(var(w, s, "HpLostDamUp", "DamUp"));
            // a plain HP/MP/SP update; no handler reads a skill arg on it
            hpmpsp(w, s);
        }
    }
    // Efuikasu, BradStigma and the final attacker multipliers
    if has(w, s, "Efuikasu") {
        let k = w.resolve(s).map_or(0, |a| a.actor.killing_mark_counter);
        *damage = cast_i32_f32(*damage as f32 * (1.0 + k as f32 * 0.05));
    }
    if has(w, t, "BradStigma") && element == Element::Dark {
        let rate = var(w, t, "BradStigma", "BradStigma");
        *damage = damage.wrapping_add(cast_i32_f64(f64::from(*damage) * (f64::from(rate) / 100.0)));
    }
    for n in ["FrameHart", "BlowOfFriendship", "DragonEyeOpen"] {
        if !has(w, s, n) {
            continue;
        }
        *damage = if n == "BlowOfFriendship" {
            cast_i32_f32(*damage as f32 * 1.15)
        } else {
            cast_i32_f64(f64::from(*damage) * (f64::from(var(w, s, n, n)) / 100.0))
        };
    }
}

/// Blocking on a PC target with a shield in either hand.
/// RNG: `rnd(1, 100)`, then on a parry `can_addition_apply_default` (Stun) draws.
fn blocking(w: &mut World, s: ActorKey, t: ActorKey, damage: &mut i32) {
    let Some(pc) = pc_of(w, t) else { return };
    let bl = pc.status.blocking_lv;
    if !has(w, t, "Blocking") || bl == 0 {
        return;
    }
    let (rh, lh) = (hand_type(pc, EquipSlot::RightHand), hand_type(pc, EquipSlot::LeftHand));
    let (Some(rh), Some(lh)) = (rh, lh) else { return };
    if rh != ItemType::SHIELD && lh != ItemType::SHIELD {
        return;
    }
    // a Blocking level past the 6-entry odds table never blocks
    let Some(&parry_odds) = [0, 15, 25, 35, 65, 75].get(usize::from(bl)) else { return };
    let bl = i32::from(bl);
    let mut parry_result = (4 + 6 * bl) as f32;
    if learned(pc, 116, &[SkillList::Skills]) {
        parry_result += (i32::from(lvmax(pc, 116, &[SkillList::Skills])) * 3) as f32;
    }
    if w.rnd(1, 100) <= parry_odds {
        // parry roll
        *damage = damage.wrapping_sub(cast_i32_f32(*damage as f32 * parry_result / 100.0));
        if can_addition_apply_default(w, t, s, DefaultAdditions::Stun, bl * 5) {
            // the Stun carries no skill
            apply_concrete(w, Class::Stun, None, s, 1000 + 500 * bl);
        }
    }
}

/// The attacker's party/race/310/314 bonuses, Oratio, HawkEye, RoyalDealer, the target's Neutral/Element cut and
/// MentalStrength, then the per-skill `skill_rate`/`skill_damage` bonuses.
fn attacker_bonuses(w: &mut World, s: ActorKey, i: ActorKey, t: ActorKey, element: Element, skill_id: Option<u32>, damage: &mut i32) {
    let (Some(sa), Some(ta)) = (w.resolve(s), w.resolve(t)) else { return };
    let sst = &sa.actor.status;
    if let Some(pc) = sa.actor.as_pc() {
        if pc.party_id.is_some() && sst.pt_dmg_up_iris > 100 {
            *damage = iris(*damage, sst.pt_dmg_up_iris);
        }
        if let Some(v) = race_iris(sst, ta.actor.race, true).filter(|&v| v > 100) {
            *damage = iris(*damage, v);
        }
        let debuffed = DEBUFFS.iter().any(|&f| ta.actor.buff.test(f));
        let rh = hand_type(pc, EquipSlot::RightHand);
        for (id, list, weapons) in [
            (310, SkillList::Skills2_1, &[ItemType::BOW][..]),
            (314, SkillList::Skills2_2, &[ItemType::SHORT_SWORD, ItemType::SWORD, ItemType::RAPIER][..]),
        ] {
            if learned(pc, id, &[list]) && debuffed && rh.is_some_and(|r| weapons.contains(&r)) {
                let lv = f32::from(lvmax(pc, id, &[list]));
                *damage = cast_i32_f32(*damage as f32 * (1.1 + 0.02 * lv));
            }
        }
    }
    if sa.actor.weapon_element() == Element::Holy && has(w, t, "Oratio") {
        *damage = cast_i32_f32(*damage as f32 * 1.25);
    }
    if has(w, s, "HawkEye") {
        *damage = cast_i32_f32(*damage as f32 * (var(w, s, "HawkEye", "HawkEye") as f32 / 100.0));
    }
    // RoyalDealer counts for a PC attacker only; levels past the 6-entry gold table add nothing
    if has(w, s, "RoyalDealer")
        && let Some(pc) = sa.actor.as_pc()
        && let Some(&g) = [0, 0, 100, 250, 500, 1000].get(pc.skills3.get(&3371).map_or(0, |k| usize::from(k.level)))
    {
        *damage = damage.wrapping_add(g);
    }
    let Some(ia) = w.resolve(i) else { return };
    let ist = &ia.actor.status;
    *damage = def::element_damage_down(ist, element, *damage);
    if has(w, i, "MentalStrength") {
        let rate = var(w, i, "MentalStrength", "MentalStrength");
        *damage = cast_i32_f64(f64::from(*damage) * (1.0 - f64::from(rate) / 100.0));
    }
    if let Some(id) = skill_id.filter(|&id| id != 0) {
        if let Some(&v) = sst.skill_rate.get(&id) {
            *damage = cast_i32_f32(*damage as f32 * (1.0 + v as f32 / 100.0));
        }
        if let Some(&v) = sst.skill_damage.get(&id) {
            *damage = damage.wrapping_add(cast_i32_i64(v));
        }
    }
}

/// HP write (PlantShield first), hp/flag slot, Counter, Gladiator, ArtFullTrap4.
/// RNG: [Counter: nested attack] → [Gladiator `rnd(0, 100)` → nested attack] → [ArtFullTrap4: nested attack].
#[allow(clippy::too_many_arguments)]
fn hp_apply(w: &mut World, s: ActorKey, i: ActorKey, t: ActorKey, arg: &mut SkillArg, slot: Option<usize>, d: i32, crit: bool, ride: bool) {
    let Some((hp, shield)) = w.resolve(t).map(|a| (a.actor.hp, a.actor.status.plant_shield)) else { return };
    if hp != 0 {
        let left = i64::from(shield) - i64::from(d);
        if d > 0 && shield > 0 && left <= 0 {
            if let Ok(ta) = w.actor_mut(t) {
                ta.status.plant_shield = 0;
            }
            // end PlantShield before the HP write: its end handlers may send player info
            additions::end_only(w, t, "PlantShield");
        }
        let Ok(ta) = w.actor_mut(t) else { return };
        if d > 0 && shield > 0 {
            if left <= 0 {
                ta.hp = if i64::from(ta.hp) > left.abs() { cast_u32(cast_i32_i64(i64::from(ta.hp) + left)) } else { 0 };
            } else {
                ta.status.plant_shield = ta.status.plant_shield.wrapping_sub(cast_u32(d));
            }
        } else if d > 0 {
            ta.hp = if i64::from(d) > i64::from(ta.hp) { 0 } else { ta.hp.wrapping_sub(cast_u32(d)) };
        } else {
            ta.hp = cast_u32(cast_i32_i64(i64::from(ta.hp) - i64::from(d)));
        }
    }
    let Ok(ta) = w.actor_mut(t) else { return };
    ta.hp = ta.hp.min(ta.max_hp);
    let (alive, reborn) = (ta.hp != 0, ta.buff.test(BuffFlag::Reborn));
    let c = if crit { flag::CRITICAL } else { 0 };
    set_hp(arg, slot, d);
    if !alive {
        let die = if !ride && !reborn { flag::DIE } else { 0 };
        set_flag(arg, slot, die | flag::HP_DAMAGE | flag::ATTACK_EFFECT | c);
        return;
    }
    set_flag(arg, slot, flag::HP_DAMAGE | flag::ATTACK_EFFECT | c);
    // a Counter without a "Counter" variable (the partner variant) strikes nothing and stays active
    if let Some(v) = additions::variable(w, t, "Counter", "Counter") {
        counter_attack(w, t, s, v as f32 / 100.0, true);
    }
    if has(w, t, "Gladiator") && let Some(pc) = pc_of(w, t) {
        // `lvmax` also finds a Gladiator learned only through the dual job
        let lv = i32::from(lvmax(pc, 3362, &[SkillList::Skills3]));
        // intentional: tests `i`'s HP, not `target`'s (they differ after a DJoint redirect)
        if w.rnd(0, 100) <= 30 + 10 * lv && w.resolve(i).is_some_and(|a| a.actor.hp > 0) {
            // Gladiator roll
            counter_attack(w, t, s, 1.5, false);
        }
    }
    if has(w, t, "ArtFullTrap4") {
        // the ArtFullTrap4 strike carries no poison
        counter_attack(w, t, s, 1.0, false);
    }
}

/// `skill::attack` from `t` on `s` at `rate` [then ends Counter], then broadcasts the ATTACK of the new arg from
/// `t`.
fn counter_attack(w: &mut World, t: ActorKey, s: ActorKey, rate: f32, end_counter: bool) {
    // security: two actors with Counter / ArtFullTrap4 would counter each other's counter forever and overflow the
    // stack, taking the whole server down; a counter swing never triggers another counter
    if IN_COUNTER.get() {
        return;
    }
    let mut a = SkillArg::default();
    {
        let _g = Restore(&IN_COUNTER, false);
        IN_COUNTER.set(true);
        skill::attack(w, t, s, &mut a, rate);
    }
    if end_counter {
        additions::end_only(w, t, "Counter");
    }
    broadcast(w, EventType::Attack, Some(&MapEventArgs::Skill(Box::new(a))), t, true);
}

/// BloodLeech and SpLeech on the attacker.
/// RNG: [BloodLeech PC `rnd(0, 10000)`] → [SpLeech PC `rnd(0, 99)`].
fn leech(w: &mut World, s: ActorKey, arg: &mut SkillArg, d: i32) {
    let no_regen = |w: &World| w.resolve(s).is_some_and(|a| a.actor.buff.test(BuffFlag::NoRegen));
    let s_pc = w.pc(s).is_ok();
    if has(w, s, "BloodLeech") && !no_regen(w) {
        let rate = leech_rate(w, s, "BloodLeech");
        if s_pc {
            let b = w.rnd(0, 10000); // BloodLeech roll
            if f64::from(b) <= 10000.0 - (2000.0 + f64::from(1000.0 * rate) / 0.1)
                && let Ok(sm) = w.actor_mut(s)
            {
                let max = cast_u32_f64(f64::from(sm.max_hp) * (0.08 + 0.02 * f64::from(rate) / 0.1));
                let heal = cast_u32_f32(d as f32 * rate).min(max);
                sm.hp = sm.hp.wrapping_add(heal).min(sm.max_hp);
                show_vessel(w, s, cast_i32_i64(-i64::from(heal)), 0, 0, AttackResult::Hit);
                hpmpsp(w, s);
            }
        } else if let Ok(sm) = w.actor_mut(s) {
            let heal = cast_i32_f32(d as f32 * rate);
            sm.hp = sm.hp.wrapping_add(cast_u32(heal)).min(sm.max_hp);
            arg.affected_actors.push(s);
            arg.hp.push(heal);
            arg.sp.push(0);
            arg.mp.push(0);
            arg.flag.push(flag::HP_HEAL | flag::NO_DAMAGE);
        }
        // intentional: outside the if/else, so a successful PC roll sends two updates
        hpmpsp(w, s);
    }
    if has(w, s, "SpLeech") && !no_regen(w) {
        let rate = leech_rate(w, s, "SpLeech");
        if s_pc {
            let level = cast_i32_f32(rate / 0.05);
            if w.rnd(0, 99) < level.wrapping_mul(10)
                && let Ok(sm) = w.actor_mut(s)
            {
                // SpLeech roll
                let cap = i64::from(cast_u32_f64(f64::from(sm.max_sp) * 0.05 * f64::from(level)));
                let sp = cast_u32(cast_i32_i64(i64::from(d).min(cap)));
                sm.sp = sm.sp.wrapping_add(sp).min(sm.max_sp);
                show_vessel(w, s, 0, 0, cast_i32_i64(-i64::from(sp)), AttackResult::Hit);
                hpmpsp(w, s);
            }
        } else if let Ok(sm) = w.actor_mut(s) {
            let mut sp = cast_u32_f32(d as f32 * rate);
            if f64::from(sp) > f64::from(sm.max_sp) * 0.5 * 5.0 {
                sp = cast_u32_f64(f64::from(sm.max_sp) * 0.5 * 5.0);
            }
            // intentional: non-PC SP is added twice
            sm.sp = sm.sp.wrapping_add(sp).wrapping_add(sp).min(sm.max_sp);
            show_vessel(w, s, 0, 0, cast_i32_i64(-i64::from(sp)), AttackResult::Hit);
            hpmpsp(w, s);
        }
    }
}

/// WithinWeeks and EnchantWeapon on a Hit/Critical by a PC.
/// RNG: one `can_addition_apply_default` draw per matching level.
fn on_hit_procs(w: &mut World, s: ActorKey, t: ActorKey, arg: &SkillArg, n_targets: usize) {
    let (ww, ew) = (has(w, s, "WithinWeeks"), has(w, s, "EnchantWeapon"));
    let Some(pc) = pc_of(w, s) else { return };
    let (wl, el) = (pc.c_int["WithinWeeksLevel"], pc.c_int["EnchantWeaponLevel"]);
    use DefaultAdditions as D;
    if ww {
        let proc = match wl {
            1 => Some((D::Silence, 5, Class::Silence, 750 + 250 * wl)),
            2 => Some((D::CannotMove, 5, Class::CannotMove, 1000)),
            3 => Some((D::Stiff, 5, Class::Stiff, 1000)),
            4 => Some((D::Confuse, 5, Class::Confuse, 3000)),
            5 => Some((D::Stun, 10 * wl, Class::Stun, 2000)),
            _ => None,
        };
        if let Some((which, rate, class, life)) = proc
            && can_addition_apply_default(w, s, t, which, rate)
        {
            apply_concrete(w, class, arg.skill.clone(), t, life);
        }
    }
    if ew && n_targets == 1 {
        let proc = match el {
            1 => Some((D::CannotMove, 25, Class::CannotMove, 6000)),
            2 => Some((D::Frozen, 20, Class::Freeze, 4000)),
            3 => Some((D::Stiff, 15, Class::Stiff, 2000)),
            _ => None,
        };
        if let Some((which, rate, class, life)) = proc
            && can_addition_apply_default(w, s, t, which, rate)
        {
            apply_concrete(w, class, arg.skill.clone(), t, life);
        }
    }
}

/// TranceBody on `i` hit by Fire/Water/Wind/Earth drops the six shields, TranceBody itself and the
/// six `Body*ElementUp` flags.
fn trance_body(w: &mut World, i: ActorKey, element: Element) {
    if !has(w, i, "TranceBody") || matches!(element, Element::Neutral | Element::Holy | Element::Dark) || w.pc(i).is_err() {
        return;
    }
    for n in ["HolyShield", "DarkShield", "FireShield", "WaterShield", "WindShield", "EarthShield", "TranceBody"] {
        additions::remove(w, i, n);
    }
    if let Ok(a) = w.actor_mut(i) {
        use BuffFlag::*;
        for f in [BodyDarkElementUp, BodyEarthElementUp, BodyFireElementUp, BodyWaterElementUp, BodyWindElementUp, BodyHolyElementUp] {
            a.buff.set(f, false);
        }
    }
    // no "{element}Shield" buff follows the break; the attack goes on
}
