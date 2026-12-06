//! Event skill 9221: pan tick.
//! Shares its body with `rice_seed_9220`.
//! Registered ids: 9221.

use lumeris_skill::prelude::*;

use super::rice_seed_9220::recover;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Same as 9220 with 999. RNG: [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    recover(w, s, d, arg, 999);
}

#[cfg(test)]
mod tests {
    #[test]
    fn pan_tick_trace() {
        super::super::rice_seed_9220::tests::check(9221, 999);
    }
}
