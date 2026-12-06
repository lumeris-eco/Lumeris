//! Elementaler skill 3040: Water Groove, a water bullet fired at the cast cell.
//! Registered ids: 3040.

use lumeris_skill::kit::groove;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `groove::proc_sub` with Water. RNG: per tick [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    groove::proc_sub(w, s, d, arg, lv, Element::Water);
}

#[cfg(test)]
mod tests {
    use super::super::earth_groove::tests::groove_case;

    #[tokio::test(start_paused = true)]
    async fn water_groove_trace() {
        groove_case(3040).await;
    }
}
