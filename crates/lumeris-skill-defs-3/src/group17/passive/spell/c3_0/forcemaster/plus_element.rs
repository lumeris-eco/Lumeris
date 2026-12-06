//! PlusElement: always-active passive marker with no effect.
//! Registered ids: 986.

use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword as h;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive marker "PlusElement" on the caster with empty start/end; it has no effect and nothing reads the name.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    h::marker(w, s, arg, "PlusElement");
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    use super::*;

    #[test]
    fn plus_element_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let before = st(&fx, pc);
        assert_eq!(cast(&mut fx, 986, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PlusElement".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(active(&fx, pc, "PlusElement"));
        assert_eq!(st(&fx, pc).hit_melee_skill, before.hit_melee_skill);
        fx.check_clean("986");
    }
}
