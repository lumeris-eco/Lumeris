//! Fire Addup (Blacksmith passive): registered, does nothing.
//! Registered ids: 930.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing. No random draws.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn fire_addup_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 930, 1, pc, pc), 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        assert!(!additions::has(&fx.t.w, pc, "FireAddup"));
    }
}
