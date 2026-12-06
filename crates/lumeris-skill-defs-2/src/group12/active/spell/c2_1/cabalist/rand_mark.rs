//! Cabalist skill 3272: Rand Mark, a timed marker buff on the target.
//! Registered ids: 3272.

use lumeris_skill::prelude::*;

use super::hit_and_away::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Marker buff "RandMark" on `d` for `1000 * lv` ms, empty handlers. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    marker(w, d, arg, "RandMark", 1000 * i32::from(lv));
}

#[cfg(test)]
mod tests {
    use super::super::hit_and_away::tests::marker_case;

    #[tokio::test(start_paused = true)]
    async fn rand_mark_trace() {
        marker_case(3272, 2, "RandMark", 2000).await;
    }
}
