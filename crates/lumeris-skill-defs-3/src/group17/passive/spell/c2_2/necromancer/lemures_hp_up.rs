//! LemuresHpUp: always-active passive marker for the Lemures summon.
//! Registered ids: 961.

use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword as h;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive marker "LemuresHpUp" on the caster with empty start/end; the Lemures summon reads the skill level, not the addition.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    h::marker(w, s, arg, "LemuresHpUp");
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    use super::*;

    #[test]
    fn lemures_hp_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let before = st(&fx, pc);
        assert_eq!(cast(&mut fx, 961, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "LemuresHpUp".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(active(&fx, pc, "LemuresHpUp"));
        assert_eq!(st(&fx, pc).hit_melee_skill, before.hit_melee_skill);
        fx.check_clean("961");
    }
}
