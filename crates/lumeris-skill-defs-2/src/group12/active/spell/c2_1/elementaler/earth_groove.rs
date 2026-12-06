//! Elementaler skill 3053: Earth Groove, an earth bullet fired at the cast cell.
//! Registered ids: 3053.

use lumeris_skill::kit::groove;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `groove::proc_sub` with Earth. RNG: per tick [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    groove::proc_sub(w, s, d, arg, lv, Element::Earth);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn actors(fx: &SkillFixture) -> Option<usize> {
        fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len())
    }

    /// A groove skill fired at the caster's own cell: the bullet task and actor appear, no draw (the kit's
    /// own tests cover the flight), and the bullet is gone after two ticks.
    pub(crate) async fn groove_case(id: u32) {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, id, 1, pc, Some(pc)), 0);
        let n = actors(&fx);
        run_at(&mut fx, id, 1, pc, pc, pc);
        assert_eq!(fx.trace(), [Tr::Task { name: "Groove".into(), due: 200 }]);
        assert_eq!(actors(&fx), n.map(|n| n + 1));
        fx.t.advance(200 * 3).await;
        assert_eq!(actors(&fx), n);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("Groove");
    }

    #[tokio::test(start_paused = true)]
    async fn earth_groove_trace() {
        groove_case(3053).await;
    }
}
