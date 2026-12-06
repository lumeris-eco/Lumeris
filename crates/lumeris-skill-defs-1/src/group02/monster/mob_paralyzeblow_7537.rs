//! Monster skill Mob Paralyzeblow: may stun the target, no damage.
//! Registered ids: 7537.

use lumeris_map_core::combat::additions::concrete::stun;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::roll;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// An 8% `Stun` roll on `d` applies `stun` for 3000 ms; no damage despite the name. RNG: the status roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    roll(w, s, d, arg, DefaultAdditions::Stun, 8, stun, 3000);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::poison_7500::tests::mob_on_pc;

    /// 7 < 8 → Stun(3000); 8 → nothing.
    #[test]
    fn mob_paralyzeblow_trace() {
        let (fx, tr, _) = mob_on_pc(7537, 1, &[7]);
        assert_eq!(tr, [Tr::Apply { name: "Stun".into(), target: fx.pc, life: 3000 }]);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        let (_, tr, _) = mob_on_pc(7537, 1, &[8]);
        assert!(tr.is_empty());
    }
}
