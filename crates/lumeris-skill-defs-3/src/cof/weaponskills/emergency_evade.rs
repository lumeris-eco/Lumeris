//! Emergency Evade: leaves the iai stance for half a second of invulnerability.
//! Registered ids: 2178.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

/// 0 while "IaiStanceActive" is present, else -14 (no skill creates that addition, so in play it is always -14).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "IaiStanceActive") { 0 } else { -14 }
}

/// Ends and removes "IaiStanceActive", then an "Invulnerable" `default_buff` of 500 ms on the caster without
/// handlers. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::end_and_remove(w, s, "IaiStanceActive");
    additions::apply(w, s, default_buff(arg.skill.clone(), "Invulnerable", 500));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    #[test]
    fn emergency_avoid_try_cast_needs_iai_stance() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2178, pc, Some(mob)), -14);
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "IaiStanceActive", 60_000)));
        assert_eq!(try_(&mut fx, 2178, pc, Some(mob)), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn emergency_avoid_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "IaiStanceActive", 60_000)));
        fx.trace();
        run(&mut fx, 2178, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Apply { name: "Invulnerable".into(), target: pc, life: 500 }]);
        assert!(!additions::has(&fx.t.w, pc, "IaiStanceActive"));
        fx.t.advance(500).await;
        assert!(!additions::has(&fx.t.w, pc, "Invulnerable"));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2178");
    }
}
