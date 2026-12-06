//! Ranger skill 2103: unlock a treasure box through the caster's script.
//! Registered ids: 2103.

use lumeris_map_core::script::skill_event::skill_open_treasure_box;
use lumeris_skill::kit::skill_event;
use lumeris_skill::prelude::*;

/// -59 while the caster's script runs, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    skill_event::try_cast(w, s)
}

/// Clears `arg.d_actor` and `arg.show_effect`, then runs `skill_open_treasure_box` as the caster's script.
/// RNG: none here (the treasure draws run in the script).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    skill_event::proc(
        w,
        s,
        arg,
        Box::new(|ctx| {
            Box::pin(async move {
                let mut ctx = ctx;
                skill_open_treasure_box(&mut ctx).await
            })
        }),
    );
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// The cast clears `d_actor` and `show_effect` and starts the caster's script; no draw.
    #[test]
    fn unlock_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 2103, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!((a.d_actor, a.show_effect), (0, false));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2103 lv1");
    }
}
