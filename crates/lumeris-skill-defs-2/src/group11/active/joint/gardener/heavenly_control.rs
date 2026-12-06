//! Gardener skill 2451: Heavenly Control; the cast has no server-side effect.
//! Registered ids: 2451.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// No effect; the client gets the normal skill packet.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    #[test]
    fn heavenly_control_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2451, pc, pc, 1).0, 0);
        assert!(fx.trace().is_empty());
        fx.check_clean("2451");
    }
}
