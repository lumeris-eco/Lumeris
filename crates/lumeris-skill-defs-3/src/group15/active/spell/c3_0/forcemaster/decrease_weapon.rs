//! Force Master skill 3375: Decrease Weapon, a timed weapon-element buff on an ally or an enemy, depending on the
//! level.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::decrease_shield::{decrease_proc, decrease_try_cast};
use super::force_master::{bc, flag};

/// The same cast check as Decrease Shield ([`decrease_try_cast`]).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    decrease_try_cast(w, s, d, arg)
}

/// Buff `"DecreaseWeapon"`, effect 5137. RNG: none.
// intentional: the enemy levels put an "Up" icon flag on the enemy; the client shows it that way
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    decrease_proc(w, s, d, arg, lv, "DecreaseWeapon", 5137, start, end);
}

/// Sets `WeaponNatureElementUp` (icon only; nothing on the server reads it).
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::WeaponNatureElementUp, true);
    bc(w, a, true);
}

/// Clears `WeaponNatureElementUp`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::WeaponNatureElementUp, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use super::BuffFlag;
    use crate::group15::active::spell::c3_0::forcemaster::decrease_shield::tests::{check_trace, check_try_cast};

    #[test]
    fn decrease_weapon_try_cast() {
        check_try_cast(3375);
    }

    #[test]
    fn decrease_weapon_lv3_trace() {
        check_trace(3375, "DecreaseWeapon", BuffFlag::WeaponNatureElementUp);
    }
}
