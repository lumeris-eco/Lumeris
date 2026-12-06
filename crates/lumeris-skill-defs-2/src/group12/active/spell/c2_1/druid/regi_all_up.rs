//! Druid skill 3307: Regi All Up, raises every status resistance of the target.
//! Registered ids: 3307.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use super::super::cabalist::hit_and_away::marker;
use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, flags_bc};

const FLAGS: [BuffFlag; 9] = [
    BuffFlag::ConfuseResist,
    BuffFlag::FaintResist,
    BuffFlag::FrozenResist,
    BuffFlag::ParalysisResist,
    BuffFlag::PoisonResist,
    BuffFlag::SilenceResist,
    BuffFlag::SleepResist,
    BuffFlag::SpeedDownResist,
    BuffFlag::StoneResist,
];
const REGI: [&str; 9] = ["SleepRegi", "PoisonRegi", "StunRegi", "SilenceRegi", "StoneRegi", "ConfuseRegi", "SlowFootRegi", "FrozenRegi", "StiffRegi"];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// On `d`, the default buff "RegiAllUp" for `300000 + 120000 * lv` ms with the nine resist flags, then the nine
/// empty `<Status>Regi` buffs of the same life (read by the resist checks).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 300_000 + 120_000 * i32::from(lv);
    additions::apply(w, d, buff(arg, "RegiAllUp", life, start, end));
    for n in REGI {
        marker(w, d, arg, n, life);
    }
}

/// Sets the nine resist flags.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flags_bc(w, a, &FLAGS, true);
}

/// Clears the nine resist flags.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flags_bc(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[tokio::test(start_paused = true)]
    async fn regi_all_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, 3307, 1, pc, Some(pc)), 0);
        run(&mut fx, 3307, 1, pc, pc);
        let want: Vec<_> = std::iter::once("RegiAllUp").chain(REGI).map(|n| apply(n, pc, 420_000)).collect();
        assert_eq!(fx.trace(), want);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| FLAGS.iter().all(|&f| a.buff.test(f))));
        fx.t.advance(420_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !FLAGS.iter().any(|&f| a.buff.test(f))));
        assert!(!additions::has(&fx.t.w, pc, "StiffRegi"));
        assert!(fx.rng_args().is_empty());
    }
}
