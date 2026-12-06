//! Stryder skill Banned Outfit: may forbid the target's weapon for a while.
//! Registered ids: 3382.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0,100) < {0,50,95,95,95,100}[lv]` → buff "BannedOutfit" of `20000+8000*lv` ms on `d` (icon only).
/// RNG: one `rnd(0, 100)`, always drawn.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 20000 + 8000 * i32::from(lv);
    // always drawn, before the level lookup
    let r = w.rnd(0, 100);
    // intentional: a level past the table ends the skill here, after the draw
    let Some(&rank) = [0, 50, 95, 95, 95, 100].get(usize::from(lv)) else { return };
    if r < rank {
        additions::apply(w, d, buff(arg, "BannedOutfit", lifetime, start, end));
    }
}

/// Sets WeaponFobbiden3RD and broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::WeaponFobbiden3RD, true, true);
}

/// Clears WeaponFobbiden3RD and broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::WeaponFobbiden3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// lv 1: `rnd(0, 100)` = 49 < 50 → BannedOutfit 28 s on the mob.
    #[test]
    fn banned_outfit_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3382, 1, pc, mob), 0);
        fx.script([49]);
        run(&mut fx, 3382, 1, pc, mob);
        assert_eq!(fx.rng_args(), [(0, 100)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "BannedOutfit".into(), target: mob, life: 28000 }]);
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::WeaponFobbiden3RD)));
        fx.check_clean("3382 lv1");
    }

    /// lv 1: 50 fails.
    #[test]
    fn banned_outfit_lv1_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([50]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3382, 1, pc, mob);
        assert!(fx.trace().is_empty());
    }
}
