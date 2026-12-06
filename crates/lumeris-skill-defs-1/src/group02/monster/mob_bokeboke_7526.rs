//! Monster skill Mob Bokeboke: eight status rolls, no damage.
//! Registered ids: 7526.

use lumeris_map_core::combat::additions::concrete::{confuse, freeze, move_speed_down, poison, silence, sleep, stone, stun};
use lumeris_map_core::combat::skill_util::DefaultAdditions as K;
use lumeris_skill::prelude::*;

use super::poison_7500::{Make, roll};

/// Roll kind, rate in percent, applied addition; the rolls run in this order.
const ROLLS: [(K, i32, Make); 8] = [
    (K::Stone, 4, stone),
    (K::Frozen, 4, freeze),
    (K::Poison, 6, poison),
    (K::Confuse, 6, confuse),
    (K::Stun, 8, stun),
    (K::Sleep, 8, sleep),
    (K::SlowFoot, 10, move_speed_down),
    (K::Silence, 10, silence),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Eight independent rolls on `d`, each applying its addition for 3000 ms; no damage. RNG: one roll each, in
/// `ROLLS` order.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for (kind, rate, make) in ROLLS {
        roll(w, s, d, arg, kind, rate, make, 3000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::poison_7500::tests::mob_on_pc;

    /// Draws hit only the rate-10 rolls (9 < 10, 9 ≥ 8): MoveSpeedDown and Silence, eight draws.
    #[test]
    fn mob_bokeboke_trace() {
        let (fx, tr, _) = mob_on_pc(7526, 1, &[4, 4, 6, 6, 8, 8, 9, 9]);
        let pc = fx.pc;
        let names: Vec<_> = tr.iter().filter_map(|t| if let Tr::Apply { name, life: 3000, .. } = t { Some(name.as_str()) } else { None }).collect();
        assert_eq!(names, ["MoveSpeedDown", "Silence"]);
        assert!(tr.iter().all(|t| !matches!(t, Tr::Phys { .. } | Tr::Magic { .. })));
        assert_eq!(fx.rng_args(), [(0, 99); 8]);
        assert!(lumeris_map_core::combat::additions::has(&fx.t.w, pc, "Silence"));
    }
}
