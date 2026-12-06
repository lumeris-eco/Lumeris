//! Guardian skill 1101: Hatred Up, raises the hate a partner builds.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "HatredUp" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "HatredUp", true, start, end);
}

/// Sets `hatred_up_rate` to `lv * 25` (as u8); the partner hate step (`on_attacked`) divides it by 100 in integers.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.hatred_up_rate = cast_u8(i32::from(level(c)) * 25);
    }
}

/// Resets `hatred_up_rate` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.hatred_up_rate = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn hatred_up_trace() {
        traced(&mut SkillFixture::new(), 1101, 1, "HatredUp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 1101, 1, "HatredUp", start, end);
        assert_eq!(st(&fx, pc).hatred_up_rate, 25);
        forced(&mut fx, 1101, 5, "HatredUp", start, end);
        assert_eq!(st(&fx, pc).hatred_up_rate, 125);
        additions::remove(&mut fx.t.w, pc, "HatredUp");
        assert_eq!(st(&fx, pc).hatred_up_rate, 0);
    }
}
