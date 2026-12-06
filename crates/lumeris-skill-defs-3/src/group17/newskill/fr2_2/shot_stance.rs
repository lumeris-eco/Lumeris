//! Shot Stance: a passive marker.
//! Registered ids: 951.

use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword as h;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive marker "ShotStance" on the caster with empty start/end; nothing reads it.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    h::marker(w, s, arg, "ShotStance");
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    use super::*;

    #[test]
    fn shot_stance_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let before = st(&fx, pc);
        assert_eq!(cast(&mut fx, 951, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ShotStance".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(active(&fx, pc, "ShotStance"));
        assert_eq!(st(&fx, pc).hit_melee_skill, before.hit_melee_skill);
        fx.check_clean("951");
    }
}
