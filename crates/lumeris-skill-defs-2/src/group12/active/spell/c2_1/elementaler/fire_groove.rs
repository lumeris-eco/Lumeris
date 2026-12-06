//! Elementaler skill 3016: Fire Groove, a fire bullet fired at the cast cell.
//! Registered ids: 3016.

use lumeris_skill::kit::groove;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `groove::proc_sub` with Fire. RNG: per tick [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    groove::proc_sub(w, s, d, arg, lv, Element::Fire);
}

#[cfg(test)]
mod tests {
    use super::super::earth_groove::tests::groove_case;

    #[tokio::test(start_paused = true)]
    async fn fire_groove_trace() {
        groove_case(3016).await;
    }
}
