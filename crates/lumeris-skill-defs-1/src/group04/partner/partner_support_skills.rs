//! Partner support skills: cleanses, short buffs, single and area debuffs, heals and stat changes.
//! Registered ids: 6063, 6312, 6315, 6418, 6419, 6426, 6429, 6434, 6440, 6441, 6442, 6445, 6448, 6600, 6601, 6607,
//! 6611, 6633, 6635, 6678, 6679, 6687, 6694, 6706, 6709, 6816, 6823, 6837, 6843, 6859, 6915, 9173, 15156, 15273, 15389.

/// Helpers shared by the partner skill files of `group04`.
pub(crate) mod common {
    use lumeris_db::buff::BuffFlag;
    
    use lumeris_map_core::combat::additions;
    
    
    
    
    use lumeris_skill::prelude::*;

    /// The nine status effects removed by the partner cleanse skills.
    pub(crate) const CLEANSE9: [&str; 9] =
        ["Poison", "MoveSpeedDown", "MoveSpeedDown2", "Stone", "Silence", "Stun", "Sleep", "Frozen", "Confuse"];

    /// Whether `a` still resolves to an actor; a stale key counts as no target.
    pub(crate) fn live(w: &World, a: ActorKey) -> bool {
        w.resolve(a).is_some()
    }

    pub(crate) use lumeris_skill::kit::common::{
        bc_to as bc, calc_partner, hpmpsp as hpu, is_boss, set_flag, test_flag as flag, weapon_element as welem,
    };

    /// Whether `a` carries the `BuffFlag::Dead` flag.
    pub(crate) fn dead(w: &World, a: ActorKey) -> bool {
        flag(w, a, BuffFlag::Dead)
    }

    pub(crate) fn hp(w: &World, a: ActorKey) -> u32 {
        w.resolve(a).map_or(0, |x| x.actor.hp)
    }

    pub(crate) fn is_partner(w: &World, a: ActorKey) -> bool {
        w.resolve(a).is_some_and(|x| x.actor.as_partner().is_some())
    }

    /// The owner of partner `a`, when `a` is a partner and the owner still resolves.
    pub(crate) fn owner(w: &World, a: ActorKey) -> Option<ActorKey> {
        w.resolve(a)?.actor.as_partner()?.owner.filter(|&o| live(w, o))
    }

    /// Removes each addition of `names` that `a` currently has.
    pub(crate) fn cleanse(w: &mut World, a: ActorKey, names: &[&str]) {
        for n in names {
            if additions::has(w, a, n) {
                additions::remove(w, a, n);
            }
        }
    }

    /// The party filter of the "DivineProtection" (3410), "JokerDelay" (2494) and "NoFlashPlayer" (6766) skills:
    /// PCs of `area` in `leader`'s non-zero party, alive, not possessing, without `NoRegen`; `None` when `leader` has
    /// no party.
    pub(crate) fn party_members(w: &World, leader: ActorKey, area: &[ActorKey]) -> Option<Vec<ActorKey>> {
        let party = w.pc(leader).ok()?.party_id?;
        Some(
            area.iter()
                .copied()
                .filter(|&k| {
                    w.pc(k).is_ok_and(|p| {
                        p.party_id == Some(party) && party.0 != 0 && !p.buff.test(BuffFlag::Dead) && p.possession_target == 0
                    }) && !flag(w, k, BuffFlag::NoRegen)
                })
                .collect(),
        )
    }

    /// Test cast with an explicit `arg.skill` (id `id`, level `lv`): the fixture data lacks most of these skill ids.
    #[cfg(test)]
    pub(crate) fn cast(fx: &mut lumeris_skill::testkit::SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        use std::sync::Arc;

        use lumeris_db::skill::{Skill, SkillData};
        let rows = crate::group04::reg::ROWS;
        let e = rows.iter().find(|e| e.id == id).unwrap_or(&rows[0]);
        let mut arg = fx.arg(id, lv, s, d);
        let data = SkillData { id, lv, name: format!("S{id}"), ..Default::default() };
        arg.skill = Some(Skill { data: Arc::new(data), level: lv, ..Default::default() });
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        });
        (r, arg)
    }

    /// The fixture partner belongs to the fixture PC.
    #[cfg(test)]
    pub(crate) fn set_owner(fx: &mut lumeris_skill::testkit::SkillFixture) {
        let (pa, pc) = (fx.partner, fx.pc);
        if let Some(p) = fx.t.w.resolve_mut(pa).and_then(|x| x.actor.as_partner_mut()) {
            p.owner = Some(pc);
        }
    }

    /// The trace entry `magic_attack_*` leaves after its hits (the removal of the "Relement" addition).
    #[cfg(test)]
    pub(crate) fn relement() -> Tr {
        Tr::Remove { name: "Relement".into() }
    }

    /// Strict draws of one `physical_attack_*` hit on the fixture, by caster → target, in engine draw order:
    /// hit/avoid/crit/guard rolls, atk `(0, 0)`, and a PC caster's weapon wear roll `(0, 6000)` = 6000 (no wear).
    #[cfg(test)]
    pub(crate) const PHYS_PC_MOB: [i32; 6] = [6, 10, 40, 17, 0, 6000];
    #[cfg(test)]
    pub(crate) const PHYS_PARTNER_MOB: [i32; 5] = [6, 10, 40, 17, 0];

    /// `fcast!(fx, id, pc, mob, lv)`: [`cast`] with fixture actors.
    #[cfg(test)]
    macro_rules! fcast {
        ($fx:ident, $id:expr, $s:ident, $d:ident, $lv:expr) => {{
            let (s, d) = ($fx.$s, $fx.$d);
            $crate::group04::partner::partner_support_skills::common::cast(&mut $fx, $id, s, d, $lv)
        }};
    }
    #[cfg(test)]
    pub(crate) use fcast;

    /// The packets of the revive prompt; each skill sends them in its own order.
    pub(crate) enum Step<'a> {
        Bc,
        Event,
        Msg(&'a str),
    }

    /// The revive prompt: sets `TurningPurple`, `t_int["Revive"] = level` and the `t_str` name entry (only the server
    /// reads it, so it is written first), then sends `steps`.
    pub(crate) fn revive_prompt(w: &mut World, pc: ActorKey, level: u8, tstr: (&str, &str), steps: &[Step]) {
        set_flag(w, pc, BuffFlag::TurningPurple, true);
        if let Ok(p) = w.actor_mut(pc) {
            p.t_int["Revive"] = i32::from(level);
            p.t_str[tstr.0] = tstr.1.to_owned();
        }
        for s in steps {
            match s {
                Step::Bc => bc(w, pc, true),
                Step::Event => {
                    if let Some(sid) = w.session_of(pc) {
                        lumeris_map_core::script::event_activate(w, sid, 0xF100_0000);
                    }
                }
                Step::Msg(m) => {
                    if let Some(sid) = w.session_of(pc) {
                        lumeris_map_core::social::chat::send_system_text(w, sid, m);
                    }
                }
            }
        }
    }
}

/// Partner cleanse: 96 % chance to remove the nine common status effects.
pub mod partner_ares {
    use lumeris_skill::prelude::*;

    use super::common::{CLEANSE9, cleanse, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Target is `d`, or `s` when `d` is gone; `rnd(0, 99) >= 96` does nothing, otherwise removes [`CLEANSE9`].
    /// RNG: one `rnd(0, 99)`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        if w.rnd(0, 99) >= 96 {
            return;
        }
        cleanse(w, t, &CLEANSE9);
    }
}

/// Partner counter stance: a 10 s "Counter" buff.
pub mod partner_counter {
    use lumeris_map_core::combat::additions;
    use lumeris_map_core::combat::additions::concrete::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::live;

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 10000 ms "Counter" buff without handlers on `d` (or `s` when `d` is gone). RNG: none.
    // The buff carries no "Counter" variable; the physical attack code skips the counter strike when it is missing.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        additions::apply(w, t, default_buff(arg.skill.clone(), "Counter", 10000));
    }
}

/// Partner cure-all: same effect as `partner_ares`.
pub mod partner_cure_all {
    use lumeris_skill::prelude::*;

    use super::common::{CLEANSE9, cleanse, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Same as `partner_ares::proc`. RNG: one `rnd(0, 99)`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        if w.rnd(0, 99) >= 96 {
            return;
        }
        cleanse(w, t, &CLEANSE9);
    }
}

/// Partner cure poison.
pub mod partner_cure_poison {
    use lumeris_skill::prelude::*;

    use super::common::{cleanse, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Removes "Poison" from `d` (or `s` when `d` is gone). RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        cleanse(w, t, &["Poison"]);
    }
}

/// Partner dead march: neutral magic damage around the caster plus four 30 % debuff rolls per target.
pub mod partner_dead_march {
    use lumeris_map_core::combat::additions::{self, concrete};
    use lumeris_map_core::combat::damage::magic_attack_6;
    use lumeris_map_core::combat::skill_util::{DefaultAdditions as D, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::kit::area;
    use lumeris_skill::prelude::*;

    use super::common::{dead, hp, is_boss};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Targets within 350 of the caster, minus HP 0, dead, self and invalid attack targets; one neutral
    /// `magic_attack_6` of factor 1.0 when any remain; then each non-boss target gets four
    /// `can_addition_apply_default` rolls at 30 for 4000 ms debuffs.
    /// RNG: [`magic_attack_6` draws] → per target one `rnd(0, 99)` each for Stun, SlowFoot, Silence, Confuse.
    pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let list = area::area(w, s, 350, false);
        let hostiles: Vec<_> = list
            .into_iter()
            .filter(|&a| hp(w, a) != 0 && !dead(w, a) && a != s && check_valid_attack_target(w, s, a))
            .collect();
        if !hostiles.is_empty() {
            magic_attack_6(w, s, &hostiles, arg, Element::Neutral, 1.0);
        }
        for &act in &hostiles {
            if is_boss(w, act) {
                continue;
            }
            if can_addition_apply_default(w, s, act, D::Stun, 30) {
                let b = concrete::stun(w, arg.skill.clone(), act, 4000);
                additions::apply(w, act, b);
            }
            if can_addition_apply_default(w, s, act, D::SlowFoot, 30) {
                let b = concrete::move_speed_down(w, arg.skill.clone(), act, 4000);
                additions::apply(w, act, b);
            }
            if can_addition_apply_default(w, s, act, D::Silence, 30) {
                let b = concrete::silence(w, arg.skill.clone(), act, 4000);
                additions::apply(w, act, b);
            }
            if can_addition_apply_default(w, s, act, D::Confuse, 30) {
                let b = concrete::confuse(w, arg.skill.clone(), act, 4000);
                additions::apply(w, act, b);
            }
        }
    }
}

/// Partner defrag: holy heal and a 50 % cleanse of five debuffs.
pub mod partner_defrag {
    use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
    use lumeris_skill::prelude::*;

    use super::common::{cleanse, dead, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Target is `d`, or `s` when `d` is gone; a dead target gets nothing. Heals with
    /// `magic_attack_4(IgnoreAll, Holy, -1.0)`, then `rnd(0, 99) < 50` removes five debuffs.
    /// RNG: [`magic_attack_4` draws] → one `rnd(0, 99)`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        if dead(w, t) {
            return;
        }
        magic_attack_4(w, s, t, arg, DefType::IgnoreAll, Element::Holy, -1.0);
        if w.rnd(0, 99) < 50 {
            cleanse(w, t, &["Poison", "Silence", "Confuse", "Sleep", "MoveSpeedDown"]);
        }
    }
}

/// Partner delay cancel: a 10 s buff that sets `BuffFlag::DelayCancel`.
pub mod partner_delay_cancel {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::{live, set_flag};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 10000 ms "DelayCancel" buff on `d` (or `s` when `d` is gone); start and end set and clear
    /// `BuffFlag::DelayCancel` without a BUFF_CHANGE. RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, t, default_buff(arg.skill.clone(), "DelayCancel", 10000, 10000, beh));
    }

    fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::DelayCancel, true);
    }

    fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::DelayCancel, false);
    }
}

/// Partner fire weapon: a 50 s fire weapon icon.
pub mod partner_fire_weapon {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::{live, set_flag};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 50000 ms "PartnerFireWeapon" buff on `d` (or `s`); it only toggles the icon flag, no BUFF_CHANGE.
    /// RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, t, default_buff(arg.skill.clone(), "PartnerFireWeapon", 50000, 50000, beh));
    }

    fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::WeaponFireElementUp, true);
    }

    fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::WeaponFireElementUp, false);
    }
}

/// Partner holy weapon: a 60 s holy weapon icon.
pub mod partner_holy_weapon {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::{live, set_flag};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 60000 ms "PartnerHolyWeapon" buff on `d` (or `s`); it only toggles the icon flag, no BUFF_CHANGE.
    /// RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, t, default_buff(arg.skill.clone(), "PartnerHolyWeapon", 60000, 60000, beh));
    }

    fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::WeaponHolyElementUp, true);
    }

    fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        set_flag(w, a, BuffFlag::WeaponHolyElementUp, false);
    }
}

/// Partner life take: HP leech buff.
pub mod partner_life_take {
    use lumeris_map_core::combat::additions::{self, concrete::blood_leech};
    use lumeris_skill::prelude::*;

    use super::common::live;

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts `blood_leech(40000, 0.1)` on `d` (or `s` when `d` is gone). RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        additions::apply(w, t, blood_leech(arg.skill.clone(), 40000, 0.1));
    }
}

/// Partner magic sleep: 40 % sleep on one target.
pub mod partner_magic_sleep {
    use lumeris_map_core::combat::additions::{self, concrete::sleep};
    use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::prelude::*;

    use super::common::{dead, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Needs a live, not dead, valid attack target; `can_addition_apply_default(Sleep, 40)` → `sleep(40000)`.
    /// RNG: one `rnd(0, 99)` in `can_addition_apply_default`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        if !live(w, d) || dead(w, d) || !check_valid_attack_target(w, s, d) {
            return;
        }
        if can_addition_apply_default(w, s, d, DefaultAdditions::Sleep, 40) {
            let b = sleep(w, arg.skill.clone(), d, 40000);
            additions::apply(w, d, b);
        }
    }
}

/// Partner parry stance: a 10 s "Parry" buff.
pub mod partner_parry {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};
    use lumeris_skill::prelude::*;

    use super::common::live;

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 10000 ms "Parry" buff without handlers on `d` (or `s` when `d` is gone). RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        additions::apply(w, t, default_buff(arg.skill.clone(), "Parry", 10000));
    }
}

/// Partner poison: 40 % poison on one target or on every target around the caster.
pub mod partner_poison {
    use lumeris_map_core::combat::additions::{self, concrete::poison};
    use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::kit::area;
    use lumeris_skill::prelude::*;

    use super::common::{dead, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _area: bool) -> i32 {
        0
    }

    /// With `area`: every actor within 150 of the caster except dead ones, self and invalid attack targets; without:
    /// `d` when live, not dead and a valid attack target. Each gets `can_addition_apply_default(Poison, 40)` →
    /// `poison(30000)`. RNG: per target one `rnd(0, 99)` in `can_addition_apply_default`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, area: bool) {
        let targets = if area {
            area::area(w, s, 150, false)
                .into_iter()
                .filter(|&a| !dead(w, a) && a != s && check_valid_attack_target(w, s, a))
                .collect()
        } else {
            if !live(w, d) || dead(w, d) || !check_valid_attack_target(w, s, d) {
                return;
            }
            vec![d]
        };
        for act in targets {
            if can_addition_apply_default(w, s, act, DefaultAdditions::Poison, 40) {
                let b = poison(w, arg.skill.clone(), act, 30000);
                additions::apply(w, act, b);
            }
        }
    }
}

/// Partner rage: berserk on the caster.
pub mod partner_rage {
    use lumeris_map_core::combat::additions::{self, concrete::berserk};
    use lumeris_skill::prelude::*;

    use super::common::{calc_partner, dead, is_partner};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts `berserk(30000)` on the caster, then recalculates a partner caster. RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        if dead(w, s) {
            return;
        }
        additions::apply(w, s, berserk(arg.skill.clone(), 30000));
        if is_partner(w, s) {
            calc_partner(w, s);
        }
    }
}

/// Partner recovery: heals 40 % of max HP.
pub mod partner_recovery {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::numcast::cast_u32_f32;
    use lumeris_skill::prelude::*;

    use super::common::{dead, flag, hpu, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// `hp = min(max_hp, hp + (max_hp as f32 * 0.4) as u32)`, then hpmpsp-update; dead or `NoRegen` targets are
    /// skipped. RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        if dead(w, t) || flag(w, t, BuffFlag::NoRegen) {
            return;
        }
        let Ok(a) = w.actor_mut(t) else { return };
        #[allow(clippy::cast_precision_loss)]
        let heal = cast_u32_f32(a.max_hp as f32 * 0.4f32);
        // intentional: the u32 sum wraps; a wrapped sum is below `max_hp` and is kept
        let sum = a.hp.wrapping_add(heal);
        a.hp = if sum > a.max_hp { a.max_hp } else { sum };
        hpu(w, t);
    }
}

/// Partner rouse body: 25 s STR/VIT/AGI buff.
pub mod partner_rouse_body {
    use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::{bc, calc_partner, dead, is_partner, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts a 25000 ms "PartnerRouseBody" buff on `d` (or `s` when `d` is gone): STR +5, VIT +7, AGI +11.
    /// RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        if dead(w, t) {
            return;
        }
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, t, default_buff(arg.skill.clone(), "PartnerRouseBody", 25000, 25000, beh));
    }

    fn add(w: &mut World, a: ActorKey, sign: i16) {
        if let Ok(x) = w.actor_mut(a) {
            let st = &mut x.status;
            st.str_skill = st.str_skill.wrapping_add(5 * sign);
            st.vit_skill = st.vit_skill.wrapping_add(7 * sign);
            st.agi_skill = st.agi_skill.wrapping_add(11 * sign);
        }
        if is_partner(w, a) {
            calc_partner(w, a);
        }
        bc(w, a, true);
    }

    /// Adds the bonus.
    fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        add(w, a, 1);
    }

    /// Takes the bonus back.
    fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        add(w, a, -1);
    }
}

/// Partner sacred embrace: revive prompt for dead PCs and a holy heal for living allies around the caster.
pub mod partner_sacred_embrace {
    use lumeris_db::buff::BuffFlag;
    use lumeris_db::global::ActorType;
    use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
    use lumeris_skill::kit::area;
    use lumeris_skill::prelude::*;

    use super::common::{Step, dead, flag, revive_prompt};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Within 250 of the caster: a dead online PC without `TurningPurple` gets the revive prompt (event only); living
    /// PCs, partners and pets are healed with `magic_attack_8(IgnoreAll, Holy, -2.7)` (no attack-target filter).
    /// RNG: [`magic_attack_8` draws].
    pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
        let name = w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default();
        let mut allies = Vec::new();
        for act in area::area(w, s, 250, false) {
            let Some(ty) = w.resolve(act).map(|a| a.actor.actor_type()) else { continue };
            if ty == ActorType::Pc {
                let online = w.pc(act).is_ok_and(|p| p.online);
                if dead(w, act) && !flag(w, act, BuffFlag::TurningPurple) && online {
                    revive_prompt(w, act, lv, ("Reviver", &name), &[Step::Event]);
                } else if !dead(w, act) {
                    allies.push(act);
                }
            } else if matches!(ty, ActorType::Partner | ActorType::Pet) && !dead(w, act) {
                allies.push(act);
            }
        }
        if !allies.is_empty() {
            magic_attack_8(w, s, &allies, arg, DefType::IgnoreAll, Element::Holy, -2.7);
        }
    }
}

/// Partner slow attack: 40 % move speed down on one target.
pub mod partner_slow_attack {
    use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
    use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::prelude::*;

    use super::common::{dead, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Needs a live, not dead, valid attack target; `can_addition_apply_default(SlowFoot, 40)` →
    /// `move_speed_down(20000)`. RNG: one `rnd(0, 99)` in `can_addition_apply_default`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        if !live(w, d) || dead(w, d) || !check_valid_attack_target(w, s, d) {
            return;
        }
        if can_addition_apply_default(w, s, d, DefaultAdditions::SlowFoot, 40) {
            let b = move_speed_down(w, arg.skill.clone(), d, 20000);
            additions::apply(w, d, b);
        }
    }
}

/// Partner stamina take: SP leech buff.
pub mod partner_stamina_take {
    use lumeris_map_core::combat::additions::{self, concrete::sp_leech};
    use lumeris_skill::prelude::*;

    use super::common::live;

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Puts `sp_leech(10000, 0.1)` on `d` (or `s` when `d` is gone). RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        let t = if live(w, d) { d } else { s };
        additions::apply(w, t, sp_leech(arg.skill.clone(), 10000, 0.1));
    }
}

/// Partner stat down: lowers one stat of the target for 10 s.
pub mod partner_stat_down {
    use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
    use lumeris_map_core::combat::skill_util::check_valid_attack_target;
    use lumeris_map_core::status_calc::calc_status;
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    use super::common::{bc, calc_partner, dead, is_partner, live};

    // the chosen stat and amount ride on the addition as variables (`FnBehavior` holds plain fns)
    const STAT: &str = "PStatDown_stat";
    const AMOUNT: &str = "PStatDown_amount";

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _stat: &'static str, _amount: i16) -> i32 {
        0
    }

    /// Needs a live, not dead, valid attack target; puts a 10000 ms `"PStatDown{id}"` buff on it:
    /// `<stat>_skill -= amount`, recalc, BUFF_CHANGE; the end reverses it. RNG: none.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, stat: &'static str, amount: i16) {
        if !live(w, d) || dead(w, d) || !check_valid_attack_target(w, s, d) {
            return;
        }
        let id = arg.skill.as_ref().map_or(0, |k| k.id());
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        let mut b = default_buff(arg.skill.clone(), &format!("PStatDown{id}"), 10000, 10000, beh);
        let which = match stat {
            "agi" => 1,
            "vit" => 2,
            "str" => 3,
            _ => 0,
        };
        b.core.set_var(STAT, which);
        b.core.set_var(AMOUNT, i32::from(amount));
        additions::apply(w, d, b);
    }

    /// Adds `v` to the chosen stat, recalculates the actor and sends BUFF_CHANGE.
    fn apply(w: &mut World, a: ActorKey, c: &AdditionCore, v: i16) {
        if let Ok(x) = w.actor_mut(a) {
            let st = &mut x.status;
            let f = match c.var(STAT) {
                1 => &mut st.agi_skill,
                2 => &mut st.vit_skill,
                3 => &mut st.str_skill,
                _ => return,
            };
            *f = f.wrapping_add(v);
        }
        if is_partner(w, a) {
            calc_partner(w, a);
        } else if w.pc(a).is_ok() {
            calc_status(w, a);
        }
        bc(w, a, true);
    }

    fn amount(c: &AdditionCore) -> i16 {
        lumeris_map_core::combat::numcast::cast_i16(c.var(AMOUNT))
    }

    /// Subtracts the amount.
    fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        apply(w, a, c, amount(c).wrapping_neg());
    }

    /// Gives the amount back.
    fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        apply(w, a, c, amount(c));
    }
}

/// Partner stun attack: 40 % stun on one target.
pub mod partner_stun_attack {
    use lumeris_map_core::combat::additions::{self, concrete::stun};
    use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::prelude::*;

    use super::common::{dead, live};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Needs a live, not dead, valid attack target; `can_addition_apply_default(Stun, 40)` → `stun(3000)`.
    /// RNG: one `rnd(0, 99)` in `can_addition_apply_default`.
    pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        if !live(w, d) || dead(w, d) || !check_valid_attack_target(w, s, d) {
            return;
        }
        if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, 40) {
            let b = stun(w, arg.skill.clone(), d, 3000);
            additions::apply(w, d, b);
        }
    }
}

/// Partner war cry: 40 % stun on every target around the caster.
pub mod partner_war_cry {
    use lumeris_map_core::combat::additions::{self, concrete::stun};
    use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
    use lumeris_skill::kit::area;
    use lumeris_skill::prelude::*;

    use super::common::{dead, hp};

    /// Always castable.
    pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
        0
    }

    /// Every actor within 250 of the caster except HP 0, dead and invalid attack targets gets
    /// `can_addition_apply_default(Stun, 40)` → `stun(3000)`. RNG: per target one `rnd(0, 99)`.
    pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
        for act in area::area(w, s, 250, false) {
            if hp(w, act) == 0 || dead(w, act) || !check_valid_attack_target(w, s, act) {
                continue;
            }
            if can_addition_apply_default(w, s, act, DefaultAdditions::Stun, 40) {
                let b = stun(w, arg.skill.clone(), act, 3000);
                additions::apply(w, act, b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use super::common::{fcast, relement};

    fn apply_poison(fx: &mut SkillFixture, k: ActorKey) {
        let b = lumeris_map_core::combat::additions::concrete::default_buff(None, "Poison", 30000);
        fx.t.step(|w| additions::apply(w, k, b));
    }

    /// 6709 partner cure-all on the mob: draw 95 < 96 cleanses (Poison removed); draw 96 does nothing.
    #[test]
    fn partner_cure_all_trace() {
        let mut fx = SkillFixture::new();
        let k = fx.mob;
        apply_poison(&mut fx, k);
        fx.trace();
        fx.script([95]);
        fcast!(fx, 6709, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(!additions::has(&fx.t.w, fx.mob, "Poison"));
        let mut fx = SkillFixture::new();
        let k = fx.mob;
        apply_poison(&mut fx, k);
        fx.script([96]);
        fcast!(fx, 6709, partner, mob, 1);
        assert!(additions::has(&fx.t.w, fx.mob, "Poison"));
    }

    /// 6823 partner cleanse: the inclusive bound reaches 99 (no cleanse).
    #[test]
    fn partner_ares_trace() {
        let mut fx = SkillFixture::new();
        let k = fx.partner;
        apply_poison(&mut fx, k);
        fx.script([99]);
        fcast!(fx, 6823, partner, partner, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(additions::has(&fx.t.w, fx.partner, "Poison"));
    }

    /// 6440 partner cure poison: no draw, Poison removed.
    #[test]
    fn partner_cure_poison_trace() {
        let mut fx = SkillFixture::new();
        let k = fx.pc;
        apply_poison(&mut fx, k);
        fx.trace();
        fx.script([]);
        fcast!(fx, 6440, partner, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Remove { name: "Poison".into() }]);
    }

    /// 6418 / 6419 / 6429 / 6694 / 6706 / 6426 / 6441: flag buffs on d, no draw.
    #[test]
    fn partner_flag_buffs_trace() {
        for (id, name, life) in [
            (6418, "Parry", 10000),
            (6419, "Counter", 10000),
            (6429, "DelayCancel", 10000),
            (6694, "PartnerHolyWeapon", 60000),
            (6706, "PartnerFireWeapon", 50000),
            (6426, "BloodLeech", 40000),
            (6441, "SpLeech", 10000),
        ] {
            let mut fx = SkillFixture::new();
            fx.script([]);
            fcast!(fx, id, partner, pc, 1);
            assert!(fx.rng_args().is_empty());
            assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: fx.pc, life }], "{id}");
            fx.check_clean(name);
        }
    }

    /// The counter buff carries no "Counter" variable; the physical attack code sees it as missing and skips the
    /// strike, keeping the buff.
    #[test]
    fn partner_counter_no_variable() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6419, partner, pc, 1);
        assert!(additions::has(&fx.t.w, fx.pc, "Counter"));
        assert_eq!(additions::variable(&fx.t.w, fx.pc, "Counter", "Counter"), None);
    }

    /// 6429 sets `BuffFlag::DelayCancel` without a BUFF_CHANGE (the PC still gets the buff's own info packets).
    #[test]
    fn partner_delay_cancel_sets_bit() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6429, partner, partner, 1);
        assert!(fx.t.w.actor(fx.partner).is_ok_and(|a| a.buff.test(lumeris_db::buff::BuffFlag::DelayCancel)));
    }

    /// 6859 partner recovery: +40 % of max HP, clamped.
    #[test]
    fn partner_recovery_trace() {
        let mut fx = SkillFixture::new();
        if let Ok(a) = fx.t.w.actor_mut(fx.pc) {
            a.hp = 100;
        }
        fx.script([]);
        fcast!(fx, 6859, partner, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(fx.pc).map(|a| a.hp), Ok(500));
        fcast!(fx, 6859, partner, pc, 1);
        fcast!(fx, 6859, partner, pc, 1);
        assert_eq!(fx.t.w.actor(fx.pc).map(|a| a.hp), Ok(1000));
    }

    /// 6312 partner magic sleep on the mob: chance 40, draw 39 → Sleep(40000); 6837 Stun(3000); 6434
    /// MoveSpeedDown(20000); 6445 Poison(30000).
    #[test]
    fn partner_single_debuffs_trace() {
        for (id, name, life) in [(6312, "Sleep", 40000), (6837, "Stun", 3000), (6434, "MoveSpeedDown", 20000), (6445, "Poison", 30000)] {
            let mut fx = SkillFixture::new();
            fx.script([39]);
            fcast!(fx, id, partner, mob, 1);
            assert_eq!(fx.rng_args(), [(0, 99)], "{id}");
            assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: fx.mob, life }], "{id}");
            fx.check_clean(name);
            let mut fx = SkillFixture::new();
            fx.script([40]);
            fcast!(fx, id, partner, mob, 1);
            assert!(fx.trace().is_empty(), "{id}: 40 is not below 40");
        }
    }

    /// The single-target debuffs never roll on an invalid target (the PC is not attackable by its own side here).
    #[test]
    fn partner_single_debuff_invalid_target_no_draw() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6837, pc, pc, 1);
        assert!(fx.rng_args().is_empty());
    }

    /// 6315 partner war cry: area 250 around the partner reaches the mob (distance 141): one resist draw.
    #[test]
    fn partner_war_cry_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6315, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stun".into(), target: fx.mob, life: 3000 }]);
    }

    /// 6611 area partner poison: area 150 around the partner reaches the mob (box test): one resist draw.
    #[test]
    fn partner_area_poison_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6611, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Poison".into(), target: fx.mob, life: 30000 }]);
    }

    /// 6063 partner stat down, str 10 on the mob: named `PStatDown6063`, STR -10 then back.
    #[tokio::test(start_paused = true)]
    async fn partner_stat_down_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6063, partner, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "PStatDown6063".into(), target: fx.mob, life: 10000 }]);
        assert_eq!(fx.t.w.actor(fx.mob).map(|a| a.status.str_skill), Ok(-10));
        fx.t.advance(10_001).await;
        assert_eq!(fx.t.w.actor(fx.mob).map(|a| a.status.str_skill), Ok(0));
    }

    /// 6448 partner rouse body: STR +5 VIT +7 AGI +11 on the target.
    #[test]
    fn partner_rouse_body_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6448, partner, partner, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PartnerRouseBody".into(), target: fx.partner, life: 25000 }]);
        let st = fx.t.w.actor(fx.partner).map(|a| (a.status.str_skill, a.status.vit_skill, a.status.agi_skill));
        assert_eq!(st, Ok((5, 7, 11)));
    }

    /// 6687 partner rage: Berserk(30000) on the caster.
    #[test]
    fn partner_rage_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6687, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Berserk".into(), target: fx.partner, life: 30000 }]);
    }

    /// 6635 partner sacred embrace: the PC (alive, distance 100) is healed with one magic hit of k -2.7.
    #[test]
    fn partner_sacred_embrace_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6635, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -2.7 }, relement()]);
    }

    /// 6601 partner defrag: heal the PC (magic draw), then draw 49 < 50 cleanses Poison.
    #[test]
    fn partner_defrag_trace() {
        let mut fx = SkillFixture::new();
        let k = fx.pc;
        apply_poison(&mut fx, k);
        fx.trace();
        fx.script([0, 49]);
        fcast!(fx, 6601, partner, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 99)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.0 }, relement(), Tr::Remove { name: "Poison".into() }]);
    }

    /// 6633 partner dead march: magic hit on the mob, then four resist rolls at 30 in Stun, SlowFoot, Silence,
    /// Confuse order.
    #[test]
    fn partner_dead_march_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 0, 29, 30, 29]);
        fcast!(fx, 6633, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 99), (0, 99), (0, 99), (0, 99)]);
        assert_eq!(
            fx.trace(),
            [
                Tr::Magic { n: 1, element: Element::Neutral as u8, k: 1.0 },
                relement(),
                Tr::Apply { name: "Stun".into(), target: fx.mob, life: 4000 },
                Tr::Apply { name: "MoveSpeedDown".into(), target: fx.mob, life: 4000 },
                Tr::Apply { name: "Confuse".into(), target: fx.mob, life: 4000 },
            ]
        );
    }
}
