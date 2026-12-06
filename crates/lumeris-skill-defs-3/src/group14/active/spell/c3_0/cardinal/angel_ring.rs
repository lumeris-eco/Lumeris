//! Angel Ring: holy magic on every enemy around the target.
//! Registered ids: 3399.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::at;

const FACTORS: [f32; 7] = [0.0, 4.3, 5.0, 6.2, 7.5, 8.0, 10.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears the arg's affected list, then holy magic on every valid attack target within 200 of `d`, factor
/// `FACTORS[lv]`. Random draws: those of `magic_attack_6`, per target.
// A level above 6 does nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(factor) = at(&FACTORS, lv) else {
        return;
    };
    arg.affected_actors.clear();
    let list = area::targets(w, s, d, 200, true);
    magic_attack_6(w, s, &list, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[test]
    fn angel_ring_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3399, 1, pc, mob), 0);
        assert!(fx.trace().contains(&magic(1, Element::Holy, 4.3)));
        assert_eq!(fx.rng_args().len(), 2);
    }
}
