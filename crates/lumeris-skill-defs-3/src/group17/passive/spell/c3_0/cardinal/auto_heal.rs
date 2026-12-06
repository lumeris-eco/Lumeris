//! AutoHeal: always-active passive marker that enables the auto-heal proc on damage.
//! Registered ids: 1109.

use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword as h;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive marker "AutoHeal" on the caster with empty start/end; `apply_damage` checks that it exists and reads the level of 1109.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    h::marker(w, s, arg, "AutoHeal");
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    use super::*;

    #[test]
    fn auto_heal_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let before = st(&fx, pc);
        assert_eq!(cast(&mut fx, 1109, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AutoHeal".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(active(&fx, pc, "AutoHeal"));
        assert_eq!(st(&fx, pc).hit_melee_skill, before.hit_melee_skill);
        fx.check_clean("1109");
    }
}
