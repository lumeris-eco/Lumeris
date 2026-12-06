//! Monster skill Rush: pushes the target back, then a physical hit.
//! Registered ids: 7523.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Arg type Attack, attack type SLASH; `push_back(s, d, 4)`; one Neutral `physical_attack_1` on `d`, factor 0.75.
/// RNG: the same-cell draws of `push_back`, then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    push_back(w, s, d, 4);
    physical_attack_1(w, s, d, arg, Element::Neutral, 0.75);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::poison_7500::tests::{PA, mob_on_pc};

    /// Adjacent PC: pushed 4 cells without a draw, then one physical attack, factor 0.75, SLASH.
    #[test]
    fn rush_trace() {
        let (_, tr, arg) = mob_on_pc(7523, 1, &PA);
        assert_eq!(tr, [Tr::PushBack { n: 4 }, Tr::Phys { n: 1, element: 0, atk_bonus: 0.75, def_type: 0, overload: 1 }]);
        assert_eq!(arg.attack_type, AttackType::Slash as u8);
    }
}
