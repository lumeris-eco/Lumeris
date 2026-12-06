//! Event skill 3145: magic up.
//! Shares its body with `power_up_3067`.
//! Registered ids: 3145.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::power_up_3067::{level, level_buff};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `mag_skill + skill level` for 60 s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    level_buff(w, s, d, arg, "MagicUP", start, end);
}

fn add(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.mag_skill = x.status.mag_skill.wrapping_add(v);
    }
}

/// Adds the skill level to `mag_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, i16::from(level(c)));
}

/// Takes the skill level back off `mag_skill`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, -i16::from(level(c)));
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn magic_up_trace() {
        super::super::power_up_3067::tests::check(3145, "MagicUP", |s| i32::from(s.mag_skill)).await;
    }
}
