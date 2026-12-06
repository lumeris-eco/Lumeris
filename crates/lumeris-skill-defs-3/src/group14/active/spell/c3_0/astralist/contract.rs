//! Contract: marks the target with the caster's contract level.
//! Registered ids: 3417.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "Contract" to `d` for 120000 ms. No random draws.
// Only a PC may cast it; a non-PC caster applies nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(w, d, buff(arg, "Contract", 120000, beh));
}

/// Sets `contract_lv` to the skill level and sets Pactio3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let level = c.skill.as_ref().map_or(0, |s| s.level);
    if let Ok(x) = w.actor_mut(a) {
        x.status.contract_lv = level;
    }
    flag(w, a, BuffFlag::Pactio3RD, true);
    bc(w, a, true);
}

/// Resets `contract_lv` to 0 and clears Pactio3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.contract_lv = 0;
    }
    flag(w, a, BuffFlag::Pactio3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[tokio::test(start_paused = true)]
    async fn contract_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3417, 3, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("Contract", mob, 120_000)]);
        assert_eq!(status(&fx, mob).contract_lv, 3);
        assert!(buff_on(&fx, mob, BuffFlag::Pactio3RD));
        fx.t.advance(120_001).await;
        assert_eq!(status(&fx, mob).contract_lv, 0);
        assert!(fx.rng_args().is_empty());
    }
}
