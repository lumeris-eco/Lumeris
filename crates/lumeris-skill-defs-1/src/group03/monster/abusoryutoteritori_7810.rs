//! Monster skill Abusoryutoteritori: wind magic on an area; the caster heals the damage dealt.
//! Registered ids: 7810.

use lumeris_map_core::combat::damage::{fix_attack_1, magic_attack_6};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Wind `magic_attack_6`, factor 10.0, on the valid attack targets within 500 of the ground cell (invisible actors
/// excluded); then `heal` = the sum of `arg.hp` and `fix_attack_1(s, s, Holy, -heal)` heals the caster.
/// RNG: the magic attack draws, then the fixed attack draws.
// intentional: `fix_attack_1` resets `affected_actors`, so the SKILL packet the client sees shows only the caster's
// heal; the area damage is applied already
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let list: Vec<_> = area::area_xy(w, map_id, x, y, 500, false).into_iter().filter(|&a| check_valid_attack_target(w, s, a)).collect();
    magic_attack_6(w, s, &list, arg, Element::Wind, 10.0f32);
    let heal = arg.hp.iter().fold(0i32, |a, &h| a.wrapping_add(h));
    fix_attack_1(w, s, s, arg, Element::Holy, heal.wrapping_neg() as f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC and partner take Wind damage; the caster heals the sum; the final packet lists only the caster.
    #[test]
    fn abusoryutoteritori_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG, MAG]);
        fx.t.w.rng_test.strict = false;
        let arg = cast_at_pc(&mut fx, 7810, mob, pc, 1);
        assert_eq!(fx.rng_args()[..2], [(0, 0); 2]);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Magic { n: 2, element: Element::Wind as u8, k: 10.0 });
        assert!(tr.iter().any(|t| matches!(t, Tr::Fix { dmg } if *dmg < 0)));
        assert_eq!(arg.affected_actors, [mob]);
        fx.check_clean("7810");
    }

    /// The fixed attack overwrites the area packet with the self heal only; with no target the heal is 0.
    #[test]
    fn abusoryutoteritori_no_target_heals_zero() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.t.w.rng_test.strict = false;
        // cast cell far from everyone
        let arg = run_with(&mut fx, 7810, mob, pc, 1, |a| (a.x, a.y) = (10, 10));
        assert!(fx.trace().contains(&Tr::Fix { dmg: 0 }));
        assert_eq!(arg.affected_actors, [mob]);
    }
}
