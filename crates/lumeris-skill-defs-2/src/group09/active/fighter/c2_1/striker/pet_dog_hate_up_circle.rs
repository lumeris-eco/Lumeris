//! Dog pet taunt: draws the hate of the mobs around the pet.
//! Registered ids: 6307.

use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid attack target within 100 of the caster:
/// `attract_mob(s, a, a.hp·0.15·lv)` (cast to i32). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    for act in area::targets(w, s, s, 100, false) {
        let hp = w.resolve(act).map_or(0, |a| a.actor.hp);
        let hate = cast_i32_f32(hp as f32 * 0.15f32 * f32::from(lv));
        attract_mob(w, s, act, hate);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn pet_dog_hate_up_circle_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(6307), fx.pc, fx.mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace().first(), Some(&Tr::Area { center: PC_POS, r: 100, n: 2 }));
    }
}
