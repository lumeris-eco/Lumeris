//! Event skill 9219: move up 4.
//! Shares its body with `move_up2_6415`.
//! Registered ids: 9219.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::move_up2_6415::{move_up, move_up_end, move_up_start};

/// Refused while possessing or getting ready to (-25) and while hosting a possessor (-24): the official Rocket Booster
/// text (recommendset.html) says Ignition cannot be used in either state.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Ok(p) = w.pc(s) else { return 0 };
    if p.possession_target != 0 || p.buff.test(BuffFlag::GetReadyPossession) {
        return -25;
    }
    if !lumeris_map_core::world::actors::possessed_actors(w, s).is_empty() {
        return -24;
    }
    0
}

/// The 90 s "MoveUp4" buff on the possession host, or on the caster itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "MoveUp4", start, end);
}

/// Speed +100, `BuffFlag::RocketBoosterIgintion`. Other move-up buffs are not cleared first
/// (see `move_up_start`).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "MoveUp4_Speed", 100, Some(BuffFlag::RocketBoosterIgintion));
}

/// Takes the speed and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "MoveUp4_Speed", Some(BuffFlag::RocketBoosterIgintion));
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_skill::prelude::SkillArg;

    #[test]
    fn refused_while_possessing() {
        let mut fx = lumeris_skill::testkit::SkillFixture::new();
        let pc = fx.pc;
        let mut arg = SkillArg::default();
        assert_eq!(super::try_cast(&mut fx.t.w, pc, None, &mut arg), 0);
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 7;
        assert_eq!(super::try_cast(&mut fx.t.w, pc, None, &mut arg), -25);
    }

    #[tokio::test(start_paused = true)]
    async fn move_up4_trace() {
        super::super::move_up2_6415::tests::check(9219, "MoveUp4", 100, Some(BuffFlag::RocketBoosterIgintion)).await;
    }
}
