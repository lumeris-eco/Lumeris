//! ThunderFall_Effect: display-only skill id of the ThunderFall ticks; casting it does nothing.
//! Registered ids: 23003.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing (only the display skill id of the parent's ticks). RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn thunder_fall_effect_noop() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 23003, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        fx.check_clean("23003");
    }
}
