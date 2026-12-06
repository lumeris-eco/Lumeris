//! Druid skill 3077: Clairvoyance, a timed marker buff on the target.
//! Registered ids: 3077.

use lumeris_skill::prelude::*;

use crate::group12::active::spell::c2_1::cabalist::hit_and_away::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Marker buff "ClairvoYance" on `d` for `30000 * lv` ms, empty handlers.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    marker(w, d, arg, "ClairvoYance", 30000 * i32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group12::active::spell::c2_1::cabalist::hit_and_away::tests::marker_case;

    #[tokio::test(start_paused = true)]
    async fn clairvo_yance_trace() {
        marker_case(3077, 2, "ClairvoYance", 60000).await;
    }
}
