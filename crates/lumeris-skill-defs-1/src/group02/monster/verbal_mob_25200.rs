//! Monster skill Verbal Mob: single-target wind physical hit.
//! Registered ids: 25200.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Wind `physical_attack_1` on `d`, factor 20.0. RNG: only the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Wind, 20.0);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::AttackType;

    use lumeris_skill::prelude::*;

    use crate::group02::monster::poison_7500::tests::{PA, mob_on_pc};

    /// Mob → PC: one Wind physical attack, factor 20.0; the attack type stays at the default BLOW.
    #[test]
    fn verbal_mob_trace() {
        let (_, tr, arg) = mob_on_pc(25200, 1, &PA);
        assert_eq!(tr, [Tr::Phys { n: 1, element: Element::Wind as u8, atk_bonus: 20.0, def_type: 0, overload: 1 }]);
        assert_eq!(arg.attack_type, AttackType::Blow as u8);
    }
}
