//! Dark Stalker skill Spell: a short debuff that blocks healing skills.
//! Registered ids: 3120.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// A roll `rnd(0, 99) < 30+10·lv` puts "Spell" on `d` for 4000 ms (the healing skills refuse to cast under it).
/// RNG: one `rnd(0, 99)`.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the only draw
    if w.rnd(0, 99) < 30 + 10 * i32::from(lv) {
        additions::apply(w, d, default_buff(arg.skill.clone(), "Spell", 4000));
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn spell_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39]);
        let mob = fx.mob;
        assert_eq!(fx.cast(entry(3120), fx.pc, mob, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Spell".into(), target: mob, life: 4000 }]);
    }

    #[test]
    fn spell_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(3120), fx.pc, fx.pc, 1), -14);
    }
}
