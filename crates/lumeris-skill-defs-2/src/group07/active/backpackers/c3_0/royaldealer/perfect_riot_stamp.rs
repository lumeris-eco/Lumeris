//! Royal Dealer skill Perfect Riot Stamp: a marker buff that strengthens skill 2180 against the target.
//! Registered ids: 2502.

use lumeris_map_core::combat::additions;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Buff "PerfectRiotStamp" of `8000+2000*lv` ms on `d` with empty handlers; the physical attack code reads it for
/// skill 2180. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 8000 + 2000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "PerfectRiotStamp", lifetime, lifetime, Default::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// lv 1 on the PC: PerfectRiotStamp 10 s.
    #[tokio::test(start_paused = true)]
    async fn perfect_riot_stamp_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2502, 1, pc, pc), 0);
        run(&mut fx, 2502, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PerfectRiotStamp".into(), target: pc, life: 10000 }]);
        fx.t.advance(10_001).await;
        assert!(!additions::has(&fx.t.w, pc, "PerfectRiotStamp"));
        fx.check_clean("2502 lv1");
    }
}
