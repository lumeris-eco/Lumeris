//! Chain Lightning: a Wind magic line in front of the caster.
//! Registered ids: 23000.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::get_vaild_attack_target;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::rot_rect;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid targets of the 700×200 rectangle in front of the caster take Wind `magic_attack_6` with factor 1.
/// RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = get_vaild_attack_target(w, s, &rot_rect(w, s, 700));
    magic_attack_6(w, s, &list, arg, Element::Wind, 1.0);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// Facing east (dir 270): the mob one cell east and one 600 east are hit; the one behind is not.
    #[test]
    fn chain_lightning_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let far = mob_at(fx.w(), 10050 + 600, 10050);
        let behind = mob_at(fx.w(), 10050 - 100, 10050);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        let (r, a) = cast(&mut fx, 23000, pc, mob, 1);
        assert_eq!(r, 0);
        assert!(matches!(fx.trace()[0], Tr::Magic { n: 2, element: 3, k: 1.0 }));
        assert!(a.affected_actors.contains(&mob) && a.affected_actors.contains(&far) && !a.affected_actors.contains(&behind));
    }
}
