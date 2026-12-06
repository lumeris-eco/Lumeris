//! Man Avo Up: a passive marker that halves the hate mobs and pets take from the holder's attacks.
//! Registered ids: 505.

use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword as h;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive marker "GentleMagic" on the caster with empty start/end; `apply_damage` halves the hate a
/// mob or pet gets from an attacker holding "GentleMagic".
/// RNG: none.
// intentional: the addition is named "GentleMagic", not "ManAvoUp"; it is the only producer of that name and its
// hate halving (gameplay)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    h::marker(w, s, arg, "GentleMagic");
}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    use super::*;

    #[test]
    fn man_avo_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let before = st(&fx, pc);
        assert_eq!(cast(&mut fx, 505, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "GentleMagic".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(active(&fx, pc, "GentleMagic"));
        assert_eq!(st(&fx, pc).hit_melee_skill, before.hit_melee_skill);
        fx.check_clean("505");
    }

    /// The marker is "GentleMagic", not "ManAvoUp".
    #[test]
    fn man_avo_up_edge_gentle_magic_name() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 505, pc, pc, 1);
        assert!(active(&fx, pc, "GentleMagic"));
        assert!(!lumeris_map_core::combat::additions::has(fx.w(), pc, "ManAvoUp"));
    }
}
