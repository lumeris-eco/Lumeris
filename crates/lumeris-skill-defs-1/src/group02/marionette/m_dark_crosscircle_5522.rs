//! Marionette skill 5522: queues the dark cross circle follow-up (5523).
//! Registered ids: 5522.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues an auto-cast of skill 5523, level 1, no delay (`create_auto_cast_info(5523, 1, 0, 0xFF, 0xFF)`).
/// RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.auto_cast.push(create_auto_cast_info(5523, 1, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;

    #[test]
    fn m_dark_crosscircle_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 5522, pc, mob, 1);
        assert_eq!(arg.auto_cast.len(), 1);
        assert_eq!((arg.auto_cast[0].skill_id, arg.auto_cast[0].level, arg.auto_cast[0].delay), (5523, 1, 0));
        assert!(fx.trace().is_empty());
        fx.check_clean("5522");
    }
}
