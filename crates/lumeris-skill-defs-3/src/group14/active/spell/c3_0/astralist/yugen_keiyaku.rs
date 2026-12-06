//! Yugen Keiyaku: a marker buff that the damage code checks by name.
//! Registered ids: 3389.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff};

/// A weapon element other than Neutral → 0, else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if weapon_element(w, s) != Element::Neutral {
        0
    } else {
        -12
    }
}

/// Applies "YugenKeiyaku" to `d` for 150000 + 30000 * lv ms, with BUFF_CHANGE at start and end only (the damage
/// code checks the name). No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let beh = FnBehavior {
        start: Some(changed),
        end: Some(changed),
        ..Default::default()
    };
    additions::apply(
        w,
        d,
        buff(arg, "YugenKeiyaku", 150000 + 30000 * i32::from(lv), beh),
    );
}

/// Start and end handler: sends BUFF_CHANGE.
fn changed(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// The fixture PC's weapon is Neutral → -12; the proc alone applies 180 s at lv 1.
    #[test]
    fn yugen_keiyaku_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 3389, 1, pc, mob), -12);
        run(&mut fx, 3389, 1, pc, mob);
        assert_eq!(fx.trace(), [apply("YugenKeiyaku", mob, 180_000)]);
        assert!(fx.rng_args().is_empty());
    }
}
