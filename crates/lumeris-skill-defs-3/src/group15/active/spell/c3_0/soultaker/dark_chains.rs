//! Soul Taker skill 3397: Dark Chains, a single dark magic hit plus a stat-down debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, flag};

const DOWN: [i32; 6] = [0, 13, 15, 18, 18, 18];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A mob caster against "MagicReflect" swaps caster and target (consuming the reflect); dark magic
/// `1.2 + 0.3 * lv` (f32); `default_buff("DarkChains", 10000 + 5000 * lv)` on the (final) target.
/// RNG: the `magic_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.2f32 + 0.3 * f32::from(lv);
    let (mut s, mut d) = (s, d);
    if w.resolve(s).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) && additions::has(w, d, "MagicReflect") {
        (s, d) = (d, s);
        // the reflect is removed through `additions::remove`, so its end handler runs and its flag and timer go too
        additions::remove(w, s, "MagicReflect");
    }
    magic_attack_1(w, s, d, arg, Element::Dark, factor);
    let life = 10_000 + 5000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "DarkChains", life, life, beh));
}

const PC: [Field; 5] =
    [|s| &mut s.str_skill, |s| &mut s.dex_skill, |s| &mut s.mag_skill, |s| &mut s.int_skill, |s| &mut s.agi_skill];
const PC_FLAGS: [BuffFlag; 5] =
    [BuffFlag::STRDown, BuffFlag::DEXDown, BuffFlag::MAGDown, BuffFlag::INTDown, BuffFlag::AGIDown];
const OTHER: [Field; 13] = [
    |s| &mut s.min_atk1_skill,
    |s| &mut s.min_atk2_skill,
    |s| &mut s.min_atk3_skill,
    |s| &mut s.max_atk1_skill,
    |s| &mut s.max_atk2_skill,
    |s| &mut s.max_atk3_skill,
    |s| &mut s.min_matk_skill,
    |s| &mut s.max_matk_skill,
    |s| &mut s.hit_melee_skill,
    |s| &mut s.hit_ranged_skill,
    |s| &mut s.avoid_melee_skill,
    |s| &mut s.avoid_ranged_skill,
    |s| &mut s.mdef_skill,
];
const OTHER_FLAGS: [BuffFlag; 5] = [
    BuffFlag::MinAtkDown,
    BuffFlag::MaxAtkDown,
    BuffFlag::ShortHitDown,
    BuffFlag::MagicDefDown,
    BuffFlag::ShortDodgeDown,
];

fn fields(w: &World, a: ActorKey) -> (&'static [Field], &'static [BuffFlag]) {
    if w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Pc) {
        (&PC, &PC_FLAGS)
    } else {
        (&OTHER, &OTHER_FLAGS)
    }
}

/// Takes `{0,13,15,18,18,18}[lv]` off a PC's STR/DEX/MAG/INT/AGI, or off anything else's atk/matk/hit/avoid/mdef.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level above 5 is not in the skill data (max 5); it uses the lv 5 value
    let v = DOWN[lv_index(c).min(DOWN.len() - 1)];
    c.set_var("DarkChains", v);
    let (fs, flags) = fields(w, a);
    fs.iter().for_each(|&f| add(w, a, f, v.wrapping_neg()));
    flags.iter().for_each(|&f| flag(w, a, f, true));
    bc(w, a, true);
}

/// Gives the stored value back and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("DarkChains");
    let (fs, flags) = fields(w, a);
    fs.iter().for_each(|&f| add(w, a, f, v));
    flags.iter().for_each(|&f| flag(w, a, f, false));
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 2 PC→mob: Dark 1.8, then a 20 s debuff of 15 on the mob's atk/matk/hit/avoid/mdef.
    #[test]
    fn dark_chains_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3397, 2, pc, mob), 0);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Magic { n: 1, element: Element::Dark as u8, k: 1.2 + 0.3 * 2.0 });
        assert_eq!(tr[1], Tr::Remove { name: "Relement".into() }, "the Dark element path");
        assert_eq!(tr[2], Tr::Apply { name: "DarkChains".into(), target: mob, life: 20_000 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.status.max_atk1_skill, a.status.mdef_skill)).ok(), Some((-15, -15)));
        additions::remove(fx.w(), mob, "DarkChains");
        assert_eq!(fx.t.w.actor(mob).map(|a| (a.status.max_atk1_skill, a.status.mdef_skill)).ok(), Some((0, 0)));
        fx.check_clean("3397");
    }

    /// A mob caster against "MagicReflect" swaps roles; the reflect is removed through `additions::remove`.
    #[test]
    fn dark_chains_magic_reflect_swaps_and_removes() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(fx.w(), pc, default_buff(None, "MagicReflect", 10_000, 10_000, FnBehavior::default()));
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 3397, 1, mob, pc);
        assert!(!additions::has(&fx.t.w, pc, "MagicReflect"));
        assert!(additions::has(&fx.t.w, mob, "DarkChains"));
        assert!(!additions::has(&fx.t.w, pc, "DarkChains"));
        assert!(fx.trace().contains(&Tr::Remove { name: "MagicReflect".into() }));
    }
}
