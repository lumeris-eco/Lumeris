//! Fencer skill AstuteStab: lowers the stab damage the holder takes (`damage_atk3_discount`).
//! Registered ids: 2064.

use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "AstuteStab" buff on `d` for `7500+2500*lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 7500 + 2500 * i32::from(lv);
    additions::apply(w, d, buff(arg, "AstuteStab", lifetime, start, end));
}

/// Sets `damage_atk3_discount = 0.2+0.05*lv` (assignment, no BUFF_CHANGE).
// intentional: the assignment overwrites (and the end clears) a value ShieldDefence added on top
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 0.2f32 + 0.05f32 * f32::from(level(c));
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_atk3_discount = v;
    }
}

/// Resets `damage_atk3_discount` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_atk3_discount = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// lv 2 on the PC: AstuteStab 12.5 s, discount 0.3; 0 at the end.
    #[tokio::test(start_paused = true)]
    async fn astute_stab_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2064, 2, pc, pc), 0);
        run(&mut fx, 2064, 2, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AstuteStab".into(), target: pc, life: 12500 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.damage_atk3_discount == 0.2 + 0.05 * 2.0));
        fx.t.advance(12_501).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.damage_atk3_discount == 0.0));
        fx.check_clean("2064 lv2");
    }
}
