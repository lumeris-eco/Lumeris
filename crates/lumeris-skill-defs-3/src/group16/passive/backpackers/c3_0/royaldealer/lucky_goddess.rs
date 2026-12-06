//! Lucky Goddess (Royal Dealer passive): a marker passive with no effect.
//! Registered ids: 1114.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC caster puts the empty passive "LuckyGoddess" on `d`; nothing reads it. No random draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_ok() {
        marker(w, d, arg, "LuckyGoddess", true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{check_marker, run};

    #[test]
    fn lucky_goddess_trace() {
        check_marker(1114, "LuckyGoddess");
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        run(&mut fx, 1114, mob, mob, 1);
        assert!(fx.trace().is_empty(), "a mob caster applies nothing");
    }
}
