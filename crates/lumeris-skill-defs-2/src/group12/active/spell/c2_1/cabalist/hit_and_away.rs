//! Cabalist skill 3270: Hit and Away, a timed marker buff on the target.
//! Registered ids: 3270.
//!
//! Also holds `marker`, the empty-handler default buff of Hit and Away, Rand Mark, Clairvoyance and Stone Skin.

use lumeris_skill::prelude::*;

/// Default buff `name` for `life` ms on `d` with empty start/end handlers (a marker nobody reads). RNG: none.
pub(crate) fn marker(w: &mut World, d: ActorKey, arg: &SkillArg, name: &str, life: i32) {
    use lumeris_map_core::combat::additions::{self, concrete};
    additions::apply(w, d, concrete::default_buff(arg.skill.clone(), name, life));
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Marker buff "HitAndAway" on `d` for `1000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    marker(w, d, arg, "HitAndAway", 1000 * i32::from(lv));
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// One marker cast on the PC: the trace is the single Apply, no draw, and the buff expires.
    pub(crate) async fn marker_case(id: u32, lv: u8, name: &str, life: i32) {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, id, lv, pc, Some(pc)), 0);
        run(&mut fx, id, lv, pc, pc);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [apply(name, pc, life)]);
        fx.t.advance(u64::try_from(life).unwrap_or(0) + 1).await;
        assert!(!lumeris_map_core::combat::additions::has(&fx.t.w, pc, name));
        fx.check_clean(name);
    }

    #[tokio::test(start_paused = true)]
    async fn hit_and_away_trace() {
        marker_case(3270, 3, "HitAndAway", 3000).await;
    }
}
