//! SpeedUP: 60 s of extra move speed equal to the skill level (`proc` shared with `power_up_3067`).
//! Registered ids: 3071.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::power_up_3067::{level, level_buff};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC caster gives `d` 60 s of `speed_skill + level` (i32). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    level_buff(w, s, d, arg, "SpeedUP", start, end);
}

fn add(w: &mut World, a: ActorKey, v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(v);
    }
}

/// Adds the skill level to `speed_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, i32::from(level(c)));
}

/// Removes the skill level from `speed_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, -i32::from(level(c)));
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn speed_up_trace() {
        super::super::power_up_3067::tests::check(3071, "SpeedUP", |s| s.speed_skill).await;
    }
}
