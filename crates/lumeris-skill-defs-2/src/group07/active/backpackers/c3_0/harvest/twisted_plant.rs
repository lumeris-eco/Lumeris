//! Harvest skill Twisted Plant: a plant shield on the target that absorbs damage up to its max HP.
//! Registered ids: 3413.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

/// -14 if `d` already has "PlantShield".
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    // security: a missing target is refused with -14
    let Some(d) = d else { return -14 };
    if additions::has(w, d, "PlantShield") { -14 } else { 0 }
}

/// Buff "PlantShield" on `d`, life `15000+15000*lv` ms. The absorb itself is done by the damage code. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 15000 + 15000 * i32::from(lv);
    additions::apply(w, d, buff(arg, "PlantShield", lifetime, start, end));
}

/// Sets `plant_shield` to the max HP and sets PlantParasite3RD.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.plant_shield = x.max_hp;
    }
    flag_bc(w, a, BuffFlag::PlantParasite3RD, true, true);
}

/// Clears `plant_shield` and PlantParasite3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.plant_shield = 0;
    }
    flag_bc(w, a, BuffFlag::PlantParasite3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{FIXTURE_HP, SkillFixture};

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, run};

    /// lv 1 on the PC: 30 s shield of the max HP; a second cast is refused with -14; the end clears it.
    #[tokio::test(start_paused = true)]
    async fn twisted_plant_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 3413, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PlantShield".into(), target: pc, life: 30000 }]);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.plant_shield, a.buff.test(BuffFlag::PlantParasite3RD)), (FIXTURE_HP, true));
        assert_eq!(fx.cast(entry(3413), pc, pc, 1), -14);
        fx.t.advance(30_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.plant_shield, a.buff.test(BuffFlag::PlantParasite3RD)), (0, false));
        fx.check_clean("3413");
    }

    #[test]
    fn twisted_plant_try_cast_without_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = fx.arg(3413, 1, pc, pc);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut arg), -14);
    }
}
