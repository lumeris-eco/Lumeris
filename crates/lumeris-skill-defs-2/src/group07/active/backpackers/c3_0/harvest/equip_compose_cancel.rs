//! Harvest skill Equip Compose Cancel: the client handles it; the server side does nothing.
//! Registered ids: 2505.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// No server-side effect. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::entry;

    #[test]
    fn equip_compose_cancel_is_a_no_op() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2505), fx.pc, fx.mob, 1), 0);
        assert!(fx.trace().is_empty());
        fx.check_clean("2505");
    }
}
