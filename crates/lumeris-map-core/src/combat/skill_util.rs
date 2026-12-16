//! Skill utilities that core code and the damage pipeline call: target checks, area helpers, status-effect chance
//! and duration (`can_addition_apply`, `addition_apply`), seals, `show_vessel`, push-back and jump-back, mob-type and
//! weapon checks, ammo checks, `lvmax` and small skill helpers.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]

use std::any::Any;

use lumeris_db::actor::{Actor, ActorPc, PlayerMode};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{AbnormalStatus, ActorType, Element, MotionType, PcRace, PossessionPosition, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{ContainerType, EquipSlot, Item, ItemType, SearchType};
use lumeris_db::map::MapInfo;
use lumeris_db::mob::MobType;
use lumeris_db::mob::ai::ai_flag;
use lumeris_db::skill::{Skill, equip_flag_by_name};

use crate::HResult;
use crate::combat::additions::{self, AdditionCore, Behavior, Buff};
use crate::combat::numcast::{cast_i32_f32, cast_u8, cast_u16, cast_u32_f32};
use crate::combat::damage::{AttackResult, DefType, def, element, hit_cri};
use crate::combat::{flag, geom};
use crate::config::cfg;
use crate::events::{AutoCastInfo, ChatArg, EffectArg, EventType, MapEventArgs, MoveType, SkillArg, SkillArgType};
use crate::hooks::hooks;
use crate::ids::TaskId;
use crate::sched::{Due, MapTask};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::actors::{current_key, possessed_actors};
use crate::world::broadcast::broadcast;
use crate::world::movement::{MoveKind, move_actor};
use crate::world::spatial::{calc_dir, get_actors_area, get_actors_area_at};

/// The skill lists `lvmax` can search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillList {
    Skills,
    Skills2,
    Skills2_1,
    Skills2_2,
    Skills3,
    SkillsReserve,
}

/// The default status effects; 0-8 map onto `AbnormalStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DefaultAdditions {
    Poison = 0,
    Stone = 1,
    Paralyse = 2,
    Sleep = 3,
    Silence = 4,
    SlowFoot = 5,
    Confuse = 6,
    Frozen = 7,
    Stun = 8,
    Stiff = 14,
    CannotMove = 15,
}

impl DefaultAdditions {
    /// The addition name `can_addition_apply` gets for this effect.
    pub fn name(self) -> &'static str {
        match self {
            Self::Poison => "Poison",
            Self::Stone => "Stone",
            Self::Paralyse => "Paralyse",
            Self::Sleep => "Sleep",
            Self::Silence => "Silence",
            Self::SlowFoot => "SlowFoot",
            Self::Confuse => "Confuse",
            Self::Frozen => "Frozen",
            Self::Stun => "Stun",
            Self::Stiff => "Stiff",
            Self::CannotMove => "CannotMove",
        }
    }
}

/// The public rate of the MagHitUpCircle (Sage) and AllRateUp (Cabalist) buffs: those skills attach this behaviour so
/// `can_addition_apply` can read the rate.
#[derive(Debug, Clone, Copy)]
pub struct RateBuff {
    pub rate: f32,
}

impl Behavior for RateBuff {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The addition `name` on `a` as a `Buff` (a placeholder or another type answers `None`).
pub fn addition<'a>(w: &'a World, a: ActorKey, name: &str) -> Option<&'a Buff> {
    w.resolve(a)?.actor.status.additions.get(name)?.as_any().downcast_ref::<Buff>()
}

/// The data part (variables, skill, lifetime) of the addition `name` on `a`.
pub fn addition_core<'a>(w: &'a World, a: ActorKey, name: &str) -> Option<&'a AdditionCore> {
    addition(w, a, name).map(|b| &b.core)
}

fn has(w: &World, a: ActorKey, name: &str) -> bool {
    additions::has(w, a, name)
}

fn is_type(w: &World, a: ActorKey, t: ActorType) -> bool {
    w.resolve(a).is_some_and(|m| m.actor.actor_type() == t)
}

fn map_info(w: &World, map_id: u32) -> Option<&'static MapInfo> {
    w.maps.get(&map_id).map(|m| m.info)
}

/// The AI mode mask of a mob (0 without AI state).
fn mob_ai_mask(w: &World, k: ActorKey) -> i32 {
    (hooks().ai.mode_mask)(w, k).unwrap_or(0)
}

/// True for a defence-war symbol mob (the object players defend; SYMBOL_TRASH, its wreck, is not one).
pub fn is_symbol_mob(w: &World, k: ActorKey) -> bool {
    mob_ai_mask(w, k) & ai_flag::SYMBOL != 0
}

/// The AI master of a mob.
fn mob_master(w: &World, k: ActorKey) -> Option<ActorKey> {
    (hooks().ai.state)(w, k).and_then(|s| s.master)
}

/// True for a combat NPC fighting on the players' side: a mob shown as a combat NPC that a PC owns. Players,
/// their pets and other allies leave it alone; hostile mobs take it as a target.
pub fn is_pc_ally_npc(w: &World, k: ActorKey) -> bool {
    w.resolve(k)
        .and_then(|a| a.actor.as_mob())
        .is_some_and(|m| m.another_id != 0 && m.owner.is_some_and(|o| is_type(w, o, ActorType::Pc)))
}

/// `lvmax(pc, id, lists)`: the highest level of `id` in the named lists and the dual-job skills; 0 when absent.
pub fn lvmax(pc: &ActorPc, id: u32, lists: &[SkillList]) -> u8 {
    let dual = pc.dual_job_skills.iter().find(|s| s.id() == id).map_or(0, |s| s.level);
    lists
        .iter()
        .filter_map(|l| {
            let d = match l {
                SkillList::Skills => &pc.skills,
                SkillList::Skills2 => &pc.skills2,
                SkillList::Skills2_1 => &pc.skills2_1,
                SkillList::Skills2_2 => &pc.skills2_2,
                SkillList::Skills3 => &pc.skills3,
                SkillList::SkillsReserve => &pc.skills_reserve,
            };
            d.get(&id).map(|s| s.level)
        })
        .fold(dual, u8::max)
}

/// The PC cast time: PHYSIC skills by aspd, others by cspd with a 500 ms floor; the float to u32 conversion wraps
/// (`cast_u32_f32`).
pub fn pc_cast_delay(cast_time: i32, physic: bool, aspd: i16, cspd: i16) -> u32 {
    let ct = cast_time as f32;
    if physic {
        cast_u32_f32(ct * (1.0 - f32::from(aspd) / 1000.0))
    } else {
        cast_u32_f32((ct * (1.0 - f32::from(cspd) / 1000.0)).max(500.0))
    }
}

/// The mob cast time: `cspd` is `cspd + cspd_skill`.
pub fn mob_cast_delay(cast_time: i32, cspd: i32) -> u32 {
    // intentional: `min(850, …)` never binds and a negative factor wraps through `cast_u32_f32`
    cast_u32_f32(cast_time as f32 * (1.0 - (cspd as f32 / 1000.0).min(850.0)))
}

// ---- weapon and ammo checks ----

fn item_flag(it: &Item) -> Option<u32> {
    equip_flag_by_name(it.base_data(&gd().items.items).item_type.name())
}

/// Whether the equipped weapon fits the skill's `equip_flag`: the right hand decides, else the left; a failed hand
/// test refuses the cast. With both hands empty only the HAND flag (0x1) passes.
pub fn check_skill_can_cast_for_weapon(w: &World, pc: ActorKey, skill: &Skill) -> bool {
    let want = skill.data.equip_flag;
    if want == 0 {
        return true;
    }
    let Ok(p) = w.pc(pc) else { return false };
    // an item type without an equip-flag name fails the hand test
    let hand = |s| p.inventory.equipment(s).map(|it| item_flag(it).is_some_and(|f| want & f != 0));
    match hand(EquipSlot::RightHand).or_else(|| hand(EquipSlot::LeftHand)) {
        Some(ok) => ok,
        // HAND
        None => want & 0x1 != 0,
    }
}

fn hand_type(p: &ActorPc, s: EquipSlot) -> Option<(ItemType, u16, u32)> {
    p.inventory.equipment(s).map(|it| (it.base_data(&gd().items.items).item_type, it.stack, it.slot))
}

fn is_gun(t: ItemType) -> bool {
    matches!(t, ItemType::GUN | ItemType::DUALGUN | ItemType::RIFLE)
}

/// The shared body of the ammo checks: right hand `weapon`, left hand `ammo` with at least `n`.
fn ammo_check(p: &ActorPc, n: i32, ammo: ItemType, missing: i32, short: i32) -> i32 {
    match hand_type(p, EquipSlot::LeftHand) {
        Some((t, stack, _)) if t == ammo => {
            if i32::from(stack) >= n {
                0
            } else {
                short
            }
        }
        _ => missing,
    }
}

/// The bow-and-arrow check for `n` arrows: 0, -5 (no bow), -34 (no arrows) or -55 (too few).
pub fn check_pc_bow_and_arrow(w: &World, pc: ActorKey, n: i32) -> i32 {
    let Ok(p) = w.pc(pc) else { return -5 };
    match hand_type(p, EquipSlot::RightHand) {
        Some((ItemType::BOW, ..)) => ammo_check(p, n, ItemType::ARROW, -34, -55),
        _ => -5,
    }
}

/// The gun-and-bullet check for `n` bullets: 0, -5 (no gun), -35 (no bullets) or -56 (too few).
pub fn check_pc_gun_and_bullet(w: &World, pc: ActorKey, n: i32) -> i32 {
    let Ok(p) = w.pc(pc) else { return -5 };
    match hand_type(p, EquipSlot::RightHand) {
        Some((t, ..)) if is_gun(t) => ammo_check(p, n, ItemType::BULLET, -35, -56),
        _ => -5,
    }
}

/// The bow rule or the gun rule, else -5.
pub fn check_pc_long_attack(w: &World, pc: ActorKey, n: i32) -> i32 {
    let Ok(p) = w.pc(pc) else { return -5 };
    match hand_type(p, EquipSlot::RightHand) {
        Some((ItemType::BOW, ..)) => ammo_check(p, n, ItemType::ARROW, -34, -55),
        Some((t, ..)) if is_gun(t) => ammo_check(p, n, ItemType::BULLET, -35, -56),
        _ => -5,
    }
}

/// Deletes `n` from the left-hand stack when the right hand passes `weapon` and the left is `ammo` with `>= n`.
fn ammo_down(w: &mut World, pc: ActorKey, n: i32, weapon: fn(ItemType) -> bool, ammo: ItemType) {
    let Ok(p) = w.pc(pc) else { return };
    if !hand_type(p, EquipSlot::RightHand).is_some_and(|(t, ..)| weapon(t)) {
        return;
    }
    if let Some((t, stack, slot)) = hand_type(p, EquipSlot::LeftHand)
        && t == ammo
        && i32::from(stack) >= n
    {
        crate::item::delete_item(w, pc, slot, cast_u16(n), false);
    }
}

/// Uses up `n` arrows when a bow is equipped.
pub fn pc_arrow_down(w: &mut World, pc: ActorKey, n: i32) {
    ammo_down(w, pc, n, |t| t == ItemType::BOW, ItemType::ARROW);
}

/// Uses up `n` bullets when a gun is equipped.
pub fn pc_bullet_down(w: &mut World, pc: ActorKey, n: i32) {
    ammo_down(w, pc, n, is_gun, ItemType::BULLET);
}

/// The arrow branch, then the gun branch.
pub fn pc_arrow_and_bullet_down(w: &mut World, pc: ActorKey, n: i32) {
    pc_arrow_down(w, pc, n);
    pc_bullet_down(w, pc, n);
}

// ---- target selection ----

fn knight(m: PlayerMode) -> bool {
    matches!(
        m,
        PlayerMode::KnightEast
            | PlayerMode::KnightFlower
            | PlayerMode::KnightNorth
            | PlayerMode::KnightRock
            | PlayerMode::KnightSouth
            | PlayerMode::KnightWest
    )
}

fn arena(a: PlayerMode, b: PlayerMode) -> bool {
    a == b && matches!(a, PlayerMode::ColiseumMode | PlayerMode::Wrp | PlayerMode::KnightWar)
}

/// Whether `s` may attack `d`: PvP modes for PCs, symbol mobs, slaves and masters, pets and shadows by owner.
pub fn check_valid_attack_target(w: &World, s: ActorKey, d: ActorKey) -> bool {
    if s == d {
        return false;
    }
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return false };
    let (sa, da) = (&sa.actor, &da.actor);
    if da.as_pc().is_some_and(|p| !p.online) {
        return false;
    }
    let dt = da.actor_type();
    if matches!(dt, ActorType::Skill | ActorType::Item) || da.buff.test(BuffFlag::Dead) {
        return false;
    }
    match sa.actor_type() {
        ActorType::Pc => {
            let Some(pc) = sa.as_pc() else { return false };
            // an ownerless pet or shadow is no target
            let owner_ok = |o: Option<ActorKey>| {
                o.and_then(|o| w.pc(o).ok()).is_some_and(|o| arena(pc.mode(), o.mode()) && pc.party_id != o.party_id)
            };
            match da {
                Actor::Mob(_) if dt == ActorType::Mob => mob_ai_mask(w, d) & ai_flag::SYMBOL == 0 && !is_pc_ally_npc(w, d),
                Actor::Pc(t) => {
                    let (a, b) = (pc.mode(), t.mode());
                    if !(arena(a, b) || (knight(a) && knight(b))) {
                        return false;
                    }
                    if knight(a) && knight(b) && a == b {
                        return false;
                    }
                    !(pc.party_id.is_some() && pc.party_id == t.party_id) && t.possession_target == 0
                }
                Actor::Pet(p) => owner_ok(p.owner_pc),
                Actor::Shadow(sh) if dt == ActorType::Shadow => owner_ok(sh.base.owner_pc),
                _ => false,
            }
        }
        ActorType::Mob => {
            let master = mob_master(w, s);
            let slave_of_pc = master.is_some_and(|m| is_type(w, m, ActorType::Pc));
            if let Some(m) = master
                && dt == ActorType::Mob
                && let Some(dm) = mob_master(w, d)
                && w.resolve(dm).map(|x| x.actor.actor_id) == w.resolve(m).map(|x| x.actor.actor_id)
            {
                return false;
            }
            if slave_of_pc {
                return matches!(dt, ActorType::Mob | ActorType::Partner) && !is_pc_ally_npc(w, d);
            }
            match dt {
                ActorType::Pc => da.as_pc().is_some_and(|p| p.possession_target == 0),
                ActorType::Partner | ActorType::Pet | ActorType::Shadow => true,
                ActorType::Mob => mob_ai_mask(w, d) & ai_flag::SYMBOL != 0 || is_pc_ally_npc(w, d),
                _ => false,
            }
        }
        // partners and golems act for a PC, so the PC rule on symbols and allied combat NPCs applies to them too
        ActorType::Partner | ActorType::Golem => dt == ActorType::Mob && !is_symbol_mob(w, d) && !is_pc_ally_npc(w, d),
        _ => false,
    }
}

/// The attackable actors around `s` within `range`, in region order.
pub fn get_actors_area_who_can_be_attacked_targets(w: &mut World, s: ActorKey, range: i16) -> Vec<ActorKey> {
    let area = get_actors_area(w, s, range, false, true);
    get_vaild_attack_target(w, s, &area)
}

/// The actors around `center` within `range` that `caster` can attack.
pub fn get_actors_area_who_can_be_attacked_targets_around(w: &mut World, caster: ActorKey, center: ActorKey, range: i16) -> Vec<ActorKey> {
    let area = get_actors_area(w, center, range, false, true);
    get_vaild_attack_target(w, caster, &area)
}

/// The actors around a 16-bit position on `s`'s map within `range` that `s` can attack.
pub fn get_actors_area_who_can_be_attacked_targets_at(w: &mut World, s: ActorKey, range: i16, x: i16, y: i16) -> Vec<ActorKey> {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return Vec::new() };
    let area = get_actors_area_at(w, map_id, x, y, range, true, &[]);
    get_vaild_attack_target(w, s, &area)
}

/// The actors of `list` that `s` can attack.
pub fn get_vaild_attack_target(w: &World, s: ActorKey, list: &[ActorKey]) -> Vec<ActorKey> {
    list.iter().copied().filter(|&d| check_valid_attack_target(w, s, d)).collect()
}

/// The target of an auto-target skill: the locked target, else (with auto-lock on) the first attackable actor in range.
pub fn get_d_actor(w: &mut World, s: ActorKey, arg: &SkillArg) -> Option<ActorKey> {
    let pc = w.pc(s).ok()?;
    let (sid, map_id, auto_lock, target_id) = (w.session_of(s), pc.map_id, pc.c_int["AutoLockMode"], pc.t_int["targetID"]);
    let range = i32::from(arg.skill.as_ref().map_or(0, |k| k.data.range));
    let say = |w: &mut World, t: &str| {
        if let Some(sid) = sid {
            send_system_text(w, sid, t);
        }
    };
    let mut target = w.maps.get(&map_id).and_then(|m| m.get_actor(ActorId(target_id.cast_unsigned())));
    if target.and_then(|t| w.resolve(t)).is_none_or(|t| t.actor.hp == 0) {
        if auto_lock == 0 {
            say(w, "No locked target, type /autolock to enable or disable AutoLockMode.");
            return None;
        }
        let area = get_actors_area(w, s, crate::combat::numcast::cast_i16((range + 2) * 100), false, true);
        let Some(&first) = area.iter().find(|&&a| check_valid_attack_target(w, s, a)) else {
            say(w, "No target available to lock within skill range.");
            return None;
        };
        target = Some(first);
    }
    let t = target?;
    let (sx, sy, speed) = w.resolve(s).map(|a| (a.actor.x, a.actor.y, a.actor.speed()))?;
    let (tx, ty, thp) = w.resolve(t).map(|a| (a.actor.x, a.actor.y, a.actor.hp))?;
    let reach = ((i32::from(sx) - i32::from(tx)).abs() / 100).max((i32::from(sy) - i32::from(ty)).abs() / 100);
    if range + 2 < reach {
        say(w, "[Your current locked target] is out of skill range.");
        return None;
    }
    if thp == 0 {
        say(w, "Locked target is dead or no longer exists.");
        return None;
    }
    let dir = calc_dir(sx, sy, tx, ty);
    move_actor(w, MoveKind::Stop, s, [sx, sy, 0], dir, speed, false, MoveType::RUN);
    Some(t)
}

// ---- status-effect application ----

fn is_boss(a: &Actor) -> bool {
    a.actor_type() == ActorType::Mob && a.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|b| check_mob_type_name(b.mob_type, "boss"))
}

/// Whether the status effect `name` lands at `rate` percent: a matching Regi cuts it to a tenth, PoisonRateUp raises
/// poison by half, MagHitUpCircle and AllRateUp multiply it.
/// RNG: one `rnd(0, 99)` unless the target is a boss or `rate <= 0`.
pub fn can_addition_apply(w: &mut World, s: ActorKey, d: ActorKey, name: &str, rate: i32) -> bool {
    if w.resolve(d).is_none_or(|a| is_boss(&a.actor)) || rate <= 0 {
        return false;
    }
    let mut r = rate as f32;
    if has(w, d, &format!("{name}Regi")) {
        r *= 0.1;
    }
    if s != d && name == "Poison" && has(w, s, "PoisonRateUp") {
        r *= 1.5;
    }
    for n in ["MagHitUpCircle", "AllRateUp"] {
        if let Some(b) = addition(w, s, n).and_then(|b| b.behavior::<RateBuff>()) {
            r *= b.rate;
        }
    }
    (w.rnd(0, 99) as f32) < r // effect roll
}

/// As `can_addition_apply`, after the caster's control-rate bonus and the mob's resistance to `which`.
/// RNG: as `can_addition_apply`; none when the mob resists 100.
pub fn can_addition_apply_default(w: &mut World, s: ActorKey, d: ActorKey, which: DefaultAdditions, rate: i32) -> bool {
    let mut rate = rate;
    let bonus = w.resolve(s).map_or(0, |a| a.actor.status.control_rate_bonus);
    if bonus != 0 {
        rate = rate.wrapping_add(i32::from(bonus));
    }
    if let Some(da) = w.resolve(d)
        && da.actor.actor_type() == ActorType::Mob
        && (which as u8) < 9
    {
        let regi = da.actor.abnormal.0[usize::from(which as u8)];
        if regi == 100 {
            return false;
        }
        // intentional: `regi / 100` is integer division, so 1..99 resist nothing
        rate = cast_i32_f32(rate as f32 * (1f32 - f32::from(regi / 100)));
    }
    can_addition_apply(w, s, d, which.name(), rate)
}

/// The duration a status effect lasts on `d`, or 0 when it misses; `resistance` picks the target's resist value.
/// RNG: one `rnd(0, 99)`.
pub fn addition_apply(
    w: &mut World,
    s: ActorKey,
    d: ActorKey,
    baserate: i32,
    time: i32,
    resistance: Option<AbnormalStatus>,
    fixedrate: i32,
) -> i32 {
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return 0 };
    // the resistance is read from the actor itself, so PC targets work too
    let res = resistance.map_or(0, |r| i32::from(da.actor.abnormal[r]));
    // intentional: the target's hit_magic is used as its avoid
    let (hit, avoid) = (i32::from(sa.actor.status.hit_magic), i32::from(da.actor.status.hit_magic));
    addition_apply_raw(w, hit, avoid, baserate, time, res, fixedrate)
}

/// The duration roll: `time` scaled by `(255 - resistance) / 255` on a hit, else 0; `fixedrate` is a hit floor.
/// RNG: one `rnd(0, 99)`.
pub fn addition_apply_raw(w: &mut World, hit: i32, avoid: i32, baserate: i32, time: i32, resistance: i32, fixedrate: i32) -> i32 {
    let rand = w.rnd(0, 99); // effect roll
    let rate = f64::from(baserate) * (f64::from(hit) / (f64::from(hit) + 0.5 * f64::from(avoid) + 10.0) * 2.0);
    if f64::from(rand) < rate || (fixedrate > 0 && rand < fixedrate) {
        time.wrapping_mul(255i32.wrapping_sub(resistance)) / 255
    } else {
        0
    }
}

/// Puts `count` seal stacks on `d` while `s` has Seals (not while possessing or with EvilSoul).
pub fn seals(w: &mut World, s: ActorKey, d: Option<ActorKey>, count: i32) {
    let Some(sa) = w.resolve(s) else { return };
    let s_pc = sa.actor.as_pc().map(|p| p.possession_target);
    if s_pc.is_some_and(|t| t != 0) || has(w, s, "EvilSoul") {
        return;
    }
    let Some(d) = d else { return };
    if !has(w, s, "Seals") {
        return;
    }
    let Some(did) = w.resolve(d).map(|a| a.actor.actor_id.0) else { return };
    if s_pc.is_some() {
        let e = MapEventArgs::Effect(EffectArg { actor_id: did, effect_id: 4238, ..Default::default() });
        broadcast(w, EventType::ShowEffect, Some(&e), s, true);
    }
    if let Ok(a) = w.actor_mut(d) {
        a.is_seals = 1;
    }
    for _ in 0..count {
        crate::combat::additions::apply(w, d, crate::combat::additions::concrete::seals(None, 15000));
    }
}

// ---- vessel display ----

fn skill_event(arg: &SkillArg) -> MapEventArgs {
    MapEventArgs::Skill(Box::new(arg.clone()))
}

/// Shows an HP/MP/SP change on `a` (negative = heal). `res` is unused.
pub fn show_vessel(w: &mut World, a: ActorKey, hp: i32, mp: i32, sp: i32, _res: AttackResult) {
    let Some(ma) = w.resolve(a) else { return };
    let (a_hp, id, is_pc) = (ma.actor.hp, ma.actor.actor_id.0, ma.actor.actor_type() == ActorType::Pc);
    let item = || Some(gd().items.items.new_item(10_000_000, true));
    let mut arg = SkillArg { affected_actors: vec![a], ..Default::default() };
    arg.init();
    arg.s_actor = id;
    arg.arg_type = SkillArgType::ItemActive;
    arg.item = item();
    arg.hp[0] = hp;
    arg.mp[0] = mp;
    arg.sp[0] = sp;
    if a_hp == 0 {
        arg.flag[0] = flag::DIE | flag::HP_DAMAGE | flag::ATTACK_EFFECT;
        arg.arg_type = SkillArgType::Attack;
    } else if hp > 0 {
        arg.flag[0] |= flag::HP_DAMAGE;
    } else if hp < 0 {
        arg.item = item();
        arg.flag[0] |= flag::HP_HEAL;
        arg.arg_type = SkillArgType::ItemActive;
    }
    if mp > 0 {
        arg.flag[0] |= flag::MP_DAMAGE;
    } else if mp < 0 {
        arg.flag[0] |= flag::MP_HEAL;
    }
    if sp > 0 {
        arg.flag[0] |= flag::SP_DAMAGE;
    } else if sp < 0 {
        arg.flag[0] |= flag::SP_HEAL;
    }
    let mut tome = true;
    if a_hp == 0 {
        if is_pc {
            arg.arg_type = SkillArgType::ItemActive;
            if let Some(sid) = w.session_of(a) {
                crate::combat::pc_view::on_actor_skill_use(w, sid, a, Some(&skill_event(&arg)));
            }
            tome = false;
            arg.arg_type = SkillArgType::Attack;
        }
        if has(w, a, "HolyVolition") && hp > 0 {
            arg.flag[0] = flag::HP_DAMAGE | flag::ATTACK_EFFECT;
        }
    }
    broadcast(w, EventType::Skill, Some(&skill_event(&arg)), a, tome);
    crate::combat::skill::hpmpsp(w, a);
}

// ---- movement ----

/// The stepping of `push_back`/`jump_back`: up to `step` tiles in `(dx, dy)`, one back on the first unwalkable tile.
fn step_tiles(info: &MapInfo, mut x: u8, mut y: u8, dx: i32, dy: i32, step: i32) -> (u8, u8) {
    for _ in 0..step {
        x = cast_u8(i32::from(x) + dx);
        y = cast_u8(i32::from(y) + dy);
        if u16::from(x) >= info.width || u16::from(y) >= info.height || info.walkable_at(x, y) != Some(2) {
            x = cast_u8(i32::from(x) - dx);
            y = cast_u8(i32::from(y) - dy);
            break;
        }
    }
    (x, y)
}

/// Starts a move of `a` to the tile at `speed` with `move_type`.
fn knock_move(w: &mut World, a: ActorKey, info: &MapInfo, (x, y): (u8, u8), speed: u16, move_type: MoveType) {
    let pos = [pos_x8to16(x, info.width), pos_y8to16(y, info.height), 0];
    // intentional: `speed` is passed as the direction
    move_actor(w, MoveKind::Start, a, pos, speed, speed, true, move_type);
}

/// Knocks `dest` back from `ori` by `step` tiles at speed 3000, unless it has FortressCircleSEQ or SolidBody.
/// RNG: as `push_back_speed`.
pub fn push_back(w: &mut World, ori: ActorKey, dest: ActorKey, step: i32) {
    if !has(w, dest, "FortressCircleSEQ") && !has(w, dest, "SolidBody") {
        push_back_speed(w, ori, dest, step, 3000, MoveType::RUN);
    }
}

/// Knocks `dest` back from `ori` by `step` tiles; symbol mobs stay put.
/// RNG: `rnd(-1, 1)` for x, then for y, per retry while both offsets are 0.
pub fn push_back_speed(w: &mut World, ori: ActorKey, dest: ActorKey, step: i32, speed: u16, move_type: MoveType) {
    let (Some(oa), Some(da)) = (w.resolve(ori), w.resolve(dest)) else { return };
    let Some(info) = map_info(w, oa.actor.map_id) else { return };
    let (ox, oy, dx16, dy16, dt) = (oa.actor.x, oa.actor.y, da.actor.x, da.actor.y, da.actor.actor_type());
    if dt == ActorType::Mob && mob_ai_mask(w, dest) & (ai_flag::SYMBOL | ai_flag::SYMBOL_TRASH) != 0 {
        return;
    }
    let (x, y) = (pos_x16to8(dx16, info.width), pos_y16to8(dy16, info.height));
    let mut dx = i32::from(x) - i32::from(pos_x16to8(ox, info.width));
    let mut dy = i32::from(y) - i32::from(pos_y16to8(oy, info.height));
    while dx == 0 && dy == 0 {
        dx = w.rnd(-1, 1); // x roll
        dy = w.rnd(-1, 1); // y roll
    }
    let to = step_tiles(info, x, y, dx.signum(), dy.signum(), step);
    crate::trace!(w, crate::testkit::trace::Tr::PushBack { n: step });
    knock_move(w, dest, info, to, speed, move_type);
    if matches!(dt, ActorType::Mob | ActorType::Pet | ActorType::Shadow) {
        (crate::hooks::hooks().ai.on_path_interrupt)(w, dest);
    }
}

/// Interrupts the current path of a mob, pet, shadow or partner; nothing for other actors.
pub fn path_interrupt(w: &mut World, a: ActorKey) {
    match w.resolve(a).map(|x| x.actor.actor_type()) {
        Some(ActorType::Mob | ActorType::Pet | ActorType::Shadow) => (crate::hooks::hooks().ai.on_path_interrupt)(w, a),
        Some(ActorType::Partner) => crate::partner::on_path_interrupt(w, a),
        _ => {}
    }
}

/// Moves `ori` `step` tiles away from its facing, no RNG.
pub fn jump_back(w: &mut World, ori: ActorKey, step: i32, speed: u16, move_type: MoveType) {
    let Some(oa) = w.resolve(ori) else { return };
    let Some(info) = map_info(w, oa.actor.map_id) else { return };
    let (ox, oy, dir) = (oa.actor.x, oa.actor.y, oa.actor.dir);
    let (out_x, out_y) = geom::get_t_pos(info, ox, oy, dir, true);
    let (x, y) = (pos_x16to8(ox, info.width), pos_y16to8(oy, info.height));
    let (dx, dy) = ((i32::from(x) - i32::from(out_x)).signum(), (i32::from(y) - i32::from(out_y)).signum());
    let to = step_tiles(info, x, y, dx, dy, step);
    knock_move(w, ori, info, to, speed, move_type);
}

// ---- misc skill helpers ----

/// The host of a possessing PC, else the PC.
pub fn get_possessed_actor(w: &World, pc: ActorKey) -> ActorKey {
    let Ok(p) = w.pc(pc) else { return pc };
    if p.possession_target == 0 {
        return pc;
    }
    w.maps
        .get(&p.map_id)
        .and_then(|m| m.get_actor(ActorId(p.possession_target)))
        .filter(|&k| is_type(w, k, ActorType::Pc))
        .unwrap_or(pc)
}

/// Makes a mob hate `s` by `hate`, as if attacked.
pub fn attract_mob(w: &mut World, s: ActorKey, d: ActorKey, hate: i32) {
    if is_type(w, d, ActorType::Mob) {
        (hooks().ai.on_attacked)(w, d, s, hate);
    }
}

/// Whether the right-hand weapon type is one of `types`; non-PCs always pass.
pub fn is_equipment_right(w: &World, s: ActorKey, types: &[ItemType]) -> bool {
    match w.resolve(s).map(|a| &a.actor) {
        Some(Actor::Pc(p)) => hand_type(p, EquipSlot::RightHand).is_some_and(|(t, ..)| types.contains(&t)),
        _ => true,
    }
}

/// The stack of the first item with `item_id`.
pub fn count_item(w: &World, pc: ActorKey, item_id: u32) -> i32 {
    w.pc(pc).ok().and_then(|p| p.inventory.get_item_by(item_id, SearchType::ItemId)).map_or(0, |i| i32::from(i.stack))
}

/// Deletes `count` items with `item_id` from the first stack; false (nothing taken) when that stack holds fewer.
// security: callers gate any reward on the result, so a missing or short item never pays out
#[must_use]
pub fn take_item(w: &mut World, pc: ActorKey, item_id: u32, count: u16) -> bool {
    count_item(w, pc, item_id) >= i32::from(count) && crate::item::delete_item_id(w, pc, item_id, count, true).is_some()
}

/// Adds `count` single identified items. Returns copies of them.
pub fn give_item(w: &mut World, pc: ActorKey, item_id: u32, count: u16, _identified: bool) -> Vec<Item> {
    let mut out = Vec::new();
    for _ in 0..count {
        let mut item = gd().items.items.new_item(item_id, true);
        item.stack = 1;
        item.identified = 1;
        crate::item::add_item(w, pc, item.clone_item(), true, true);
        out.push(item);
    }
    out
}

/// An autocast entry; callers without a position pass 0xFF for x and y.
pub fn create_auto_cast_info(skill_id: u32, level: u8, delay: i32, x: u8, y: u8) -> AutoCastInfo {
    AutoCastInfo { skill_id, level, delay, x, y }
}

const NOTOUCH: [MobType; 11] = [
    MobType::ANIMAL_NOTOUCH,
    MobType::BIRD_NOTOUCH,
    MobType::ELEMENT_BOSS_NOTOUCH,
    MobType::HUMAN_NOTOUCH,
    MobType::ELEMENT_NOTOUCH,
    MobType::PLANT_NOTOUCH,
    MobType::MACHINE_NOTOUCH,
    MobType::NONE_NOTOUCH,
    MobType::UNDEAD_NOTOUCH,
    MobType::WATER_ANIMAL_NOTOUCH,
    MobType::PLANT_BOSS_NOTOUCH,
];

/// The magic damage per target in first-insertion order, not applied.
/// RNG per target (NOTOUCH mobs skipped): `rnd(min_matk, max_matk)` → `attack_result` draws → [DJoint on a
/// possession host: `rnd(0, 99)`].
pub fn calc_magic_attack_without_damage(
    w: &mut World,
    s: ActorKey,
    d: &[ActorKey],
    arg: &mut SkillArg,
    element: Element,
    matk_bonus: f32,
) -> Vec<(ActorKey, i32)> {
    let mut table: Vec<(ActorKey, i32)> = Vec::new();
    let Some(sa) = w.resolve(s).map(|a| a.actor.clone()) else { return table };
    let mut matk_bonus = matk_bonus;
    if sa.status.plus_element_rate > 0.0 {
        matk_bonus += sa.status.plus_element_rate;
    }
    let (min, max) = (i32::from(sa.status.min_matk), i32::from(sa.status.max_matk).max(i32::from(sa.status.min_matk)));
    let s_pc = sa.actor_type() == ActorType::Pc;
    let mut counter = 0usize;
    for &i in d {
        let Some(ia) = w.resolve(i).map(|a| a.actor.clone()) else { continue };
        if ia.actor_type() == ActorType::Mob
            && ia.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|b| NOTOUCH.contains(&b.mob_type))
        {
            continue;
        }
        let (mut possession, mut host) = (false, false);
        if let Some(p) = ia.as_pc() {
            if !possessed_actors(w, i).is_empty() && p.possession_target == 0 {
                (possession, host) = (true, true);
            }
            if p.possession_target != 0 {
                (possession, host) = (true, false);
            }
        }
        let mut matk = w.rnd(min, max); // matk roll
        if element == Element::Neutral {
            matk = cast_i32_f32(matk as f32 * 1f32 * matk_bonus);
        } else {
            let heal = matk_bonus < 0.0 && !(ia.status.undead && element == Element::Holy);
            let ele = element::efcal(w, &sa, &ia, element, 1, heal);
            matk = cast_i32_f32(matk as f32 * ele * matk_bonus);
        }
        let mut damage = if matk_bonus > 0.0 { def::calc_mag_damage(&sa, &ia, DefType::MDef, matk, 0.0) } else { matk };
        let _res = hit_cri::attack_result(w, &sa, &ia, true, 0, 0);
        if ia.buff.test(BuffFlag::Frozen) && element == Element::Fire && has(w, i, "WaterFrozenElement") {
            // the element addition is removed only when present
            additions::remove(w, i, "WaterFrozenElement");
        }
        if ia.buff.test(BuffFlag::Stone) && element == Element::Water && has(w, i, "StoneFrozenElement") {
            // likewise for StoneFrozenElement
            additions::remove(w, i, "StoneFrozenElement");
        }
        let mut target = i;
        let t_pc = ia.actor_type() == ActorType::Pc;
        if s_pc && t_pc && damage > 0 {
            damage = cast_i32_f32(damage as f32 * cfg().pvp_damage_rate_magic);
        }
        if has(w, i, "DamageNullify") {
            damage = cast_i32_f32(damage as f32 * 1f32);
        }
        if damage <= 0 && matk_bonus >= 0.0 {
            damage = 1;
        }
        if possession
            && host
            && let Some((rate, to)) = addition_core(w, i, "DJoint").map(|c| (c.var("Rate"), c.var("Target")))
            && w.rnd(0, 99) < rate // DJoint roll
            && let Some(dst) = w.maps.get(&ia.map_id).and_then(|m| m.get_actor(ActorId(to.cast_unsigned())))
        {
            target = dst;
            // a redirect past the end of `affected_actors` leaves the list unchanged
            if let Some(slot) = arg.affected_actors.get_mut(counter) {
                *slot = target;
            }
        }
        if s_pc
            && let Some(m) = w.resolve(target).filter(|t| t.actor.actor_type() == ActorType::Mob).and_then(|t| t.actor.as_mob())
            && m.base_data.as_ref().is_some_and(|b| b.mob_type.name().contains("CHAMP"))
            && !sa.buff.test(BuffFlag::StateOfMonsterKillerChamp)
        {
            damage /= 10;
        }
        match table.iter_mut().find(|(k, _)| *k == target) {
            Some(e) => e.1 = e.1.wrapping_add(damage),
            None => table.push((target, damage)),
        }
        counter += 1;
    }
    table
}

/// The PC's partner.
pub fn get_partner(w: &World, s: ActorKey) -> Option<ActorKey> {
    w.pc(s).ok()?.partner
}

/// The PC's pet.
pub fn get_pet(w: &World, s: ActorKey) -> Option<ActorKey> {
    w.pc(s).ok()?.pet
}

fn check_mob_type_name(t: MobType, ty: &str) -> bool {
    t.name().to_lowercase().contains(&ty.to_lowercase())
}

/// Whether the mob type name contains `ty`, case insensitive.
pub fn check_mob_type(mob: &Actor, ty: &str) -> bool {
    mob.as_mob().and_then(|m| m.base_data.as_ref()).is_some_and(|b| check_mob_type_name(b.mob_type, ty))
}

/// Whether the mob's type is one of `types`.
pub fn check_mob_type_any(mob: Option<&Actor>, types: &[MobType]) -> bool {
    mob.and_then(|a| a.as_mob()).and_then(|m| m.base_data.as_ref()).is_some_and(|b| types.contains(&b.mob_type))
}

/// Cancels possession at `pos`; `None` cancels chest, left hand, neck and right hand in that order. SoulProtect
/// blocks it.
pub fn possession_cancel(w: &mut World, pc: ActorKey, pos: PossessionPosition) {
    if has(w, pc, "SoulProtect") {
        return;
    }
    if pos == PossessionPosition::None {
        for p in [PossessionPosition::Chest, PossessionPosition::LeftHand, PossessionPosition::Neck, PossessionPosition::RightHand] {
            possession_cancel(w, pc, p);
        }
    } else {
        crate::partner::possession::cancel(w, pc, pos);
    }
}

/// Sets the PC's size and broadcasts it while online.
pub fn change_player_size(w: &mut World, pc: ActorKey, size: u32) {
    let Ok(p) = w.pc_mut(pc) else { return };
    p.size = size;
    if p.online {
        broadcast(w, EventType::PlayerSizeUpdate, None, pc, true);
    }
}

/// show-effect at the actor's tile, with actor id 0xFFFFFFFF.
pub fn show_effect_by_actor(w: &mut World, a: ActorKey, effect: u32) {
    let Some(ma) = w.resolve(a) else { return };
    let (x, y, map_id) = (ma.actor.x, ma.actor.y, ma.actor.map_id);
    let Some(info) = map_info(w, map_id) else { return };
    show_effect_at(w, a, pos_x16to8(x, info.width), pos_y16to8(y, info.height), effect);
}

/// show-effect at a tile.
pub fn show_effect_at(w: &mut World, a: ActorKey, x: u8, y: u8, effect: u32) {
    crate::world::broadcast::send_effect_at(w, a, x, y, effect);
}

/// Whether `d` is within `range` of `s`.
pub fn is_in_range(w: &World, s: ActorKey, d: ActorKey, range: i16) -> bool {
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return false };
    let r = i32::from(range);
    // intentional: OR of the two axes, so a target in line on one axis is in range
    (i32::from(sa.actor.x) - i32::from(da.actor.x)).abs() < r || (i32::from(sa.actor.y) - i32::from(da.actor.y)).abs() < r
}

/// Whether a pet's type name contains "RIDE" at a position past 1.
pub fn is_ride_pet(w: &World, a: ActorKey) -> bool {
    match w.resolve(a).map(|m| &m.actor) {
        Some(Actor::Pet(p)) => p.base.base_data.as_ref().and_then(|b| b.mob_type.name().to_uppercase().find("RIDE")).is_some_and(|i| i > 1),
        _ => false,
    }
}

/// Sends the chat motion of `a` to every PC within 10000.
pub fn npc_motion(w: &mut World, a: ActorKey, motion: MotionType) {
    let Some(id) = w.resolve(a).map(|m| m.actor.actor_id.0) else { return };
    let p = crate::packets::world::actor::chat_motion(id, motion.0, 0);
    for k in get_actors_area(w, a, 10000, true, true) {
        if is_type(w, k, ActorType::Pc)
            && let Some(sid) = w.session_of(k)
        {
            w.send(sid, p.clone());
        }
    }
}

/// Whether a DEM's first RIGHT_HAND2 item has type `ty`.
pub fn check_dem_right_equip(w: &World, s: ActorKey, ty: ItemType) -> bool {
    let Ok(p) = w.pc(s) else { return false };
    p.race == PcRace::Dem
        && p.inventory.get_container(ContainerType::RightHand2).first().is_some_and(|i| i.base_data(&gd().items.items).item_type == ty)
}

/// The delayed chat of `actor_speak`.
struct Speak {
    actor: ActorKey,
    msg: String,
}

impl MapTask for Speak {
    fn name(&self) -> &str {
        "Activator2"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if let Some(k) = current_key(w, self.actor) {
            let pc = is_type(w, k, ActorType::Pc);
            let arg = MapEventArgs::Chat(ChatArg { content: std::mem::take(&mut self.msg), ..Default::default() });
            broadcast(w, EventType::Chat, Some(&arg), k, pc);
        }
        w.deactivate_task(me);
        Ok(())
    }
}

/// A one-shot timer (`due_ms`, usually 500) that sends the chat (to the speaker too when it is a PC).
pub fn actor_speak(w: &mut World, a: ActorKey, msg: &str, due_ms: i32) {
    w.activate_task(Box::new(Speak { actor: a, msg: msg.to_owned() }), due_ms, Due::Periodic { period_ms: due_ms });
}

/// Switches the scout ranged mode to `ty`: drops FreeFire/ArcheryFocusUp, recalculates range and status.
pub fn changde_weapons(w: &mut World, s: ActorKey, ty: u8) {
    if w.pc(s).is_err() {
        return;
    }
    for n in ["FreeFire", "ArcheryFocusUp"] {
        additions::remove(w, s, n);
    }
    let Ok(pc) = w.pc_mut(s) else { return };
    crate::status_calc::calc_range(pc);
    if pc.t_int["ScoutRangedMode"] == i32::from(ty) {
        return;
    }
    pc.t_int["ScoutRangedMode"] = i32::from(ty);
    let sp = pc.sp;
    crate::status_calc::calc_status(w, s);
    if let Some(sid) = w.session_of(s) {
        crate::pc::info::send_status_extend(w, sid);
        crate::pc::info::send_range(w, sid);
    }
    (hooks().skill.cast_passive_skills)(w, s);
    if let Ok(pc) = w.pc_mut(s) {
        pc.sp = sp;
    }
    broadcast(w, EventType::ChangeEquip, None, s, true);
    broadcast(w, EventType::HpmpspUpdate, None, s, true);
}
