//! Wizard skill Mag Silence: a zero-damage hit that may silence the target.
//! Registered ids: 3139.
//!
//! Also holds `common`, the helpers shared by the skills of `group12`.

use lumeris_map_core::combat::additions::{self, concrete::silence};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use common::{flag0_none, valid};

pub(crate) mod common {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions::{AdditionCore, BehFn, Buff, FnBehavior};
    use lumeris_map_core::combat::flag;
    use lumeris_map_core::combat::skill_util::check_valid_attack_target;
    use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
    use lumeris_map_core::world::broadcast::broadcast;
    use lumeris_skill::kit::default_buff;
    use lumeris_skill::prelude::*;

    pub(crate) use lumeris_skill::kit::common::{bc, bc_to, set_flag, test_flag};

    /// Whether `d` is a valid attack target of `s`; a missing `d` is invalid.
    pub(crate) fn valid(w: &World, s: ActorKey, d: Option<ActorKey>) -> bool {
        d.is_some_and(|d| check_valid_attack_target(w, s, d))
    }

    /// Sets `arg.flag[0] = NONE` after a single-target magic attack.
    // an attack that left no result has no flag to set; skipped
    pub(crate) fn flag0_none(arg: &mut SkillArg) {
        if let Some(f) = arg.flag.get_mut(0) {
            *f = flag::NONE;
        }
    }

    /// The default buff `name` for `lifetime` ms on the arg's skill, with the given start/end handlers.
    pub(crate) fn buff(arg: &SkillArg, name: &str, lifetime: i32, start: BehFn, end: BehFn) -> Buff {
        default_buff(arg.skill.clone(), name, lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() })
    }

    /// Sets each buff flag to `on`, then BUFF_CHANGE to all who see the actor (self included).
    pub(crate) fn flags_bc(w: &mut World, a: ActorKey, flags: &[BuffFlag], on: bool) {
        for &f in flags {
            set_flag(w, a, f, on);
        }
        bc(w, a);
    }

    /// Broadcasts show-effect `effect_id` on `target` to everyone who sees `src` (self included).
    pub(crate) fn effect(w: &mut World, src: ActorKey, target: ActorKey, effect_id: u32) {
        let e = EffectArg { effect_id, actor_id: target.id.0, ..EffectArg::default() };
        broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), src, true);
    }

    /// The skill level inside a handler (0 without a skill).
    pub(crate) fn level(c: &AdditionCore) -> u8 {
        c.skill.as_ref().map_or(0, |s| s.level)
    }

    /// The caster's `cardinal_rank` when it holds `"Cardinal"`, else 0.
    pub(crate) fn cardinal(w: &World, s: ActorKey) -> f32 {
        if lumeris_map_core::combat::additions::has(w, s, "Cardinal") { w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank) } else { 0.0 }
    }

    /// Whether the actor has the Dead buff flag.
    pub(crate) fn dead(w: &World, a: ActorKey) -> bool {
        test_flag(w, a, BuffFlag::Dead)
    }
}

#[cfg(test)]
pub(crate) mod t {
    use std::sync::Arc;

    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_db::skill::{Skill, SkillData};
    use lumeris_skill::registry::SkillEntry;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::reg::ROWS;

    /// One PC→mob magic-attack target on the fixture: the matk roll `(0, 0)`, then the caster's weapon wear roll
    /// `(0, 6000)` = 6000 (no wear).
    pub(crate) const MAG: [i32; 2] = [0, 6000];
    /// The same once an addition recalculated the PC caster's status: matk `(1, 4)`.
    pub(crate) const MAG1: [i32; 2] = [1, 6000];
    /// One PC→mob physical attack: hit/avoid/crit/guard rolls Hit, atk `(0, 0)`, weapon wear 6000.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    pub(crate) fn skill(id: u32, lv: u8) -> Option<Skill> {
        Some(Skill { data: Arc::new(SkillData { id, lv, name: format!("S{id}"), ..Default::default() }), level: lv, ..Default::default() })
    }

    /// A cast arg carrying a skill of `id`/`lv` (the fixture data has no skills; handlers read the skill level).
    pub(crate) fn arg(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        SkillArg { skill: skill(id, lv), ..fx.arg(id, lv, s, d) }
    }

    /// The try-cast of `id` alone.
    pub(crate) fn tc(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: Option<ActorKey>) -> i32 {
        let mut a = arg(fx, id, lv, s, d.unwrap_or(s));
        (entry(id).try_cast)(&mut fx.t.w, s, d, &mut a)
    }

    /// The proc of `id` once in a step with `prep` applied to the arg; returns the arg.
    pub(crate) fn run_with(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey, prep: impl FnOnce(&mut SkillArg)) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d);
        prep(&mut a);
        let p = entry(id).proc;
        fx.t.step(|w| p(w, s, d, &mut a, lv));
        a
    }

    pub(crate) fn run(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        run_with(fx, id, lv, s, d, |_| {})
    }

    /// The 8-bit cell of actor `k` (the cast cell of a ground skill aimed at it).
    pub(crate) fn cell(fx: &SkillFixture, k: ActorKey) -> (u8, u8) {
        let a = fx.t.w.actor(k).expect("actor");
        let info = fx.t.w.maps[&a.map_id].info;
        (pos_x16to8(a.x, info.width), pos_y16to8(a.y, info.height))
    }

    /// `run_with` on `at`'s cell.
    pub(crate) fn run_at(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey, at: ActorKey) -> SkillArg {
        let c = cell(fx, at);
        run_with(fx, id, lv, s, d, |a| (a.x, a.y) = c)
    }

    pub(crate) fn mag(n: usize, e: Element, k: f32) -> Tr {
        Tr::Magic { n, element: e as u8, k }
    }

    /// The trace a magic attack leaves after its hits (it removes "Relement").
    pub(crate) fn relement() -> Tr {
        Tr::Remove { name: "Relement".into() }
    }

    /// The trace without area and Relement noise.
    pub(crate) fn core(fx: &mut SkillFixture) -> Vec<Tr> {
        fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. }) && *t != relement()).collect()
    }

    pub(crate) fn apply(name: &str, target: ActorKey, life: i32) -> Tr {
        Tr::Apply { name: name.into(), target, life }
    }
}

/// -14 unless `d` is a valid attack target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if valid(w, s, d) { 0 } else { -14 }
}

/// Zero-factor neutral magic attack, `flag[0] = NONE`, then a Silence apply roll at rate 50 for `1000 + 1000*lv`
/// ms; a level outside 1..5 has rate 0 (no draw). RNG: the magic-attack draws, then one `rnd(0, 99)` for the
/// apply roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.0);
    flag0_none(arg);
    let (rate, life) = match lv {
        1..=5 => (50, 1000 + 1000 * i32::from(lv)),
        _ => (0, 0),
    };
    // the apply roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Silence, rate) {
        let b = silence(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::t::*;
    use super::*;

    /// lv 3 on the mob: magic k 0, the hit shows no damage, draw 49 < 50 → Silence 4000.
    #[test]
    fn mag_silence_lv3_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(MAG.into_iter().chain([49]));
        assert_eq!(tc(&mut fx, 3139, 3, pc, Some(mob)), 0);
        let a = run(&mut fx, 3139, 3, pc, mob);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(a.flag.first(), Some(&0));
        assert_eq!(core(&mut fx), [mag(1, Element::Neutral, 0.0), apply("Silence", mob, 4000)]);
        fx.check_clean("3139");
    }

    /// Draw 50 fails; a level outside 1..5 makes no draw at all.
    #[test]
    fn mag_silence_roll_and_level_bounds() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(MAG.into_iter().chain([50]));
        run(&mut fx, 3139, 1, pc, mob);
        fx.rng_args();
        assert!(!core(&mut fx).iter().any(|t| matches!(t, Tr::Apply { .. })));
        fx.script(MAG);
        run(&mut fx, 3139, 6, pc, mob);
        fx.rng_args();
    }

    /// Try-cast: the caster itself and a missing target are -14.
    #[test]
    fn mag_silence_try_cast_invalid() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3139, 1, pc, Some(pc)), -14);
        assert_eq!(tc(&mut fx, 3139, 1, pc, None), -14);
    }
}
