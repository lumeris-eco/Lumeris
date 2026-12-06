//! ModeChange: passive that swaps attack and magic attack (third swap mode).
//! Registered ids: 4901.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::prelude::*;

use super::passive_str::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Removes "Transition" from d, then applies the passive "ModeChange" on d.
/// RNG: none.
// intentional (client-visible): the buff is not yet in the actor's additions while its own start runs, so the player
// info sent by start shows the unswapped stats
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::remove(w, d, "Transition");
    apply_passive(w, d, arg, "ModeChange", start, end);
}

/// Sets `AtkMatkSwap3RD` and broadcasts the buff state.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::AtkMatkSwap3RD, true);
    bc(w, a);
}

/// Clears `AtkMatkSwap3RD` and broadcasts the buff state.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::AtkMatkSwap3RD, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::common::test_flag;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, try_};

    #[test]
    fn mode_change_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(try_(&mut fx, 4901, pc, Some(pc)), 0);
        run(&mut fx, 4901, pc, pc, 1);
        assert_eq!(
            fx.trace(),
            [Tr::Remove { name: "Transition".into() }, Tr::Apply { name: "ModeChange".into(), target: pc, life: 0 }]
        );
        assert!(test_flag(&fx.t.w, pc, BuffFlag::AtkMatkSwap3RD));
        additions::remove(&mut fx.t.w, pc, "ModeChange");
        assert!(!test_flag(&fx.t.w, pc, BuffFlag::AtkMatkSwap3RD));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("4901");
    }
}
