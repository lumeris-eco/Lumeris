//! Royal Dealer skill Damage Up: marks the target so that it takes more damage.
//! Registered ids: 2491.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Buff "DamageUp" of `140000-20000*lv` ms on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 140000 - 20000 * i32::from(lv);
    additions::apply(w, d, buff(arg, "DamageUp", lifetime, start, end));
}

/// `damage_up_lv = lv` (the damage code scales damage taken by `1.1 + 0.1 * damage_up_lv`), then sets
/// GetDamageUpDamageMark3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_up_lv = lv;
    }
    flag_bc(w, a, BuffFlag::GetDamageUpDamageMark3RD, true, true);
}

/// Resets `damage_up_lv` to 0 and clears GetDamageUpDamageMark3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_up_lv = 0;
    }
    flag_bc(w, a, BuffFlag::GetDamageUpDamageMark3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// lv 3 on the mob: DamageUp 80 s, `damage_up_lv` 3; cleared at the end.
    #[tokio::test(start_paused = true)]
    async fn damage_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2491, 3, pc, mob), 0);
        run(&mut fx, 2491, 3, pc, mob);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DamageUp".into(), target: mob, life: 80000 }]);
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.damage_up_lv == 3 && a.buff.test(BuffFlag::GetDamageUpDamageMark3RD)));
        fx.t.advance(80_001).await;
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.damage_up_lv == 0 && !a.buff.test(BuffFlag::GetDamageUpDamageMark3RD)));
        fx.check_clean("2491 lv3");
    }
}
