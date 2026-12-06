//! Dark Stalker skill Light Seal: a timed debuff on a hostile target.
//! Registered ids: 2278.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::prelude::*;

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// On a `can_addition_apply("LightSeal", 20+10·lv)` success, "LightSeal" on `d` for `7000+1000·lv` ms with empty
/// handlers (nothing reads it). RNG: one `rnd(0, 99)`.
// security: a hostile target is required, so the skill never debuffs the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    // the only draw: the addition roll
    if can_addition_apply(w, s, d, "LightSeal", 20 + 10 * i32::from(lv)) {
        additions::apply(w, d, default_buff(arg.skill.clone(), "LightSeal", 7000 + 1000 * i32::from(lv)));
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn light_seal_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let mob = fx.mob;
        assert_eq!(fx.cast(entry(2278), fx.pc, mob, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "LightSeal".into(), target: mob, life: 8000 }]);
    }
}
