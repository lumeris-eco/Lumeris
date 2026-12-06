//! Monster skill Iai: single-target slash.
//! Registered ids: 7524.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Sets the attack type to SLASH, then one Neutral `physical_attack_1` on `d`, factor 2.5.
/// RNG: only the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.attack_type = AttackType::Slash as u8;
    physical_attack_1(w, s, d, arg, Element::Neutral, 2.5);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::AttackType;

    use super::*;
    use crate::group02::monster::poison_7500::tests::{PA, mob_on_pc};

    /// Mob → PC: one Neutral physical attack, factor 2.5; SLASH.
    #[test]
    fn iai_trace() {
        let (_, tr, arg) = mob_on_pc(7524, 1, &PA);
        assert_eq!(tr, [Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.5, def_type: 0, overload: 1 }]);
        assert_eq!(arg.attack_type, AttackType::Slash as u8);
    }
}
