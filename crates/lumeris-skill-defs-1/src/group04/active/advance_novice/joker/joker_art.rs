//! JokerArt: an area strike paired with a gamble on the caster's own HP.
//! Registered ids: 3390.

use lumeris_map_core::combat::damage::{AttackResult, cause_damage, physical_attack_1, physical_attack_2};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::{hp, welem};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets within 400 of the caster that pass `check_valid_attack_target`; `rnd(0, 9999) <= 7000` → the
/// caster hits itself with `physical_attack` k 1000.0, else `cause_damage(s, s, hp - 1)` with the vessel shown
/// on `d`; then `physical_attack` over the targets with k {0,15,23,31,39,47}[lv]. RNG: one `rnd(0, 9999)`,
/// then the `physical_attack` draws (twice).
// intentional: the branches look swapped (the likely one is the self hit) and the vessel shows on `d`; the
// client sees exactly this
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&factor) = [0.0f32, 15.0, 23.0, 31.0, 39.0, 47.0].get(usize::from(lv)) else { return };
    let targets = area::targets(w, s, s, 400, false);
    let e = welem(w, s);
    // the self-hit roll
    if w.rnd(0, 9999) <= 7000 {
        physical_attack_1(w, s, s, arg, e, 1000.0);
    } else {
        // `hp - 1` as u32 (wrapping), reinterpreted as i32
        let dmg = hp(w, s).wrapping_sub(1).cast_signed();
        cause_damage(w, s, s, dmg, false);
        show_vessel(w, d, dmg, 0, 0, AttackResult::Hit);
    }
    let e = welem(w, s);
    physical_attack_2(w, s, &targets, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// Draw 7001: the caster drops to 1 HP (`cause_damage` rolls `weapon_worn` and `armor_worn`), then the area
    /// physical attack with k 31
    /// (lv 3) on the mob.
    #[test]
    fn joker_art_trace() {
        let mut fx = SkillFixture::new();
        let draws = [7001, 6000, 3500, 6, 10, 40, 17, 0, 6000];
        fx.script(draws);
        fcast!(fx, 3390, pc, mob, 3);
        assert_eq!(fx.rng_args()[..3], [(0, 9999), (0, 6000), (0, 3500)]);
        assert_eq!(fx.t.w.actor(fx.pc).unwrap().hp, 1);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { center: PC_POS, r: 400, .. }), "{tr:?}");
        assert_eq!(*tr.last().unwrap(), Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 31.0, def_type: 0, overload: 2 });
    }

    /// Draw 7000 (the likely branch) makes the caster hit itself with k 1000 first.
    #[test]
    fn joker_art_self_hit() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        fx.t.w.rng_test.script.push_back(7000);
        fcast!(fx, 3390, pc, mob, 1);
        let tr = fx.trace();
        assert_eq!(tr[1], Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1000.0, def_type: 0, overload: 1 });
        assert_eq!(*tr.last().unwrap(), Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 15.0, def_type: 0, overload: 2 });
    }
}
