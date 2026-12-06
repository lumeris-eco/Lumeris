//! Ice Stab: a stabbing physical hit followed by a Water magic hit.
//! Registered ids: 25020.

use lumeris_db::global::AttackType;
use lumeris_skill::prelude::*;

use super::super::fl2_1::fire_slash::phys_magic;

/// 0 when `check_valid_attack_target` accepts the target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::super::fl2_1::fire_slash::try_cast(w, s, d, arg)
}

/// The Fire Slash body (`phys_magic`) with STAB and magic Water.
/// RNG: [`physical_attack_1` draws] → [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    phys_magic(w, s, d, arg, lv, AttackType::Stab, Element::Water);
}

#[cfg(test)]
mod tests {
    #[test]
    fn ice_stab_lv1_trace() {
        super::super::super::fl2_1::fire_slash::tests::check(25020, 2);
    }
}
