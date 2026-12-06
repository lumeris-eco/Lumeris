//! Harvest skill Bounce: a damage reflect buff.
//! Registered ids: 2497, 8476.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Buff "Bounce" on `d`, 180000 ms (mob version 20000 ms). The reflect itself is done by the physical attack code.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, mob_use: bool) {
    let lifetime = if mob_use { 20000 } else { 180000 };
    additions::apply(w, d, buff(arg, "Bounce", lifetime, start, end));
}

/// Sets ThornSpike3RD and broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::ThornSpike3RD, true, true);
}

/// Clears ThornSpike3RD and broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::ThornSpike3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    #[tokio::test(start_paused = true)]
    async fn bounce_pc_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2497, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Bounce".into(), target: pc, life: 180000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::ThornSpike3RD)));
        fx.t.advance(180_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::ThornSpike3RD)));
        fx.check_clean("2497");
    }

    #[test]
    fn bounce_mob_version_lasts_20s() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 8476, 1, mob, mob);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Bounce".into(), target: mob, life: 20000 }]);
    }
}
