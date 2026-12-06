//! Command skill 125: martial art damage value, kept as a passive variable.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "MartialArtDamUp" on the caster. Nothing reads its value; EraserMaster (984)
/// changes it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MartialArtDamUp", true, start, end);
}

/// Sets the variable "MartialArtDamUp" to `10 * lv`, truncated to i16.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(cast_i16(10 * i32::from(level(c))));
    c.set_var("MartialArtDamUp", v);
}

/// Removes the variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "MartialArtDamUp");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, traced};

    #[test]
    fn martial_art_dam_up_trace() {
        traced(&mut SkillFixture::new(), 125, 1, "MartialArtDamUp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 125, 1, "MartialArtDamUp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "MartialArtDamUp", "MartialArtDamUp"), Some(10));
        forced(&mut fx, 125, 3, "MartialArtDamUp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "MartialArtDamUp", "MartialArtDamUp"), Some(30));
    }
}
