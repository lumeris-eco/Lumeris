//! Monster skill Sleep Strike: a physical hit, then may silence the target.
//! Registered ids: 7503.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::concrete::silence;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::roll;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; one Neutral `physical_attack_1`, factor 0.8, then a 50% `Silence` roll on `d` applies `silence` for
/// 5000 ms. RNG: the physical attack draws, then the status roll.
// intentional: despite its name this skill applies Silence, not Sleep; the client shows the Silence icon
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    physical_attack_1(w, s, d, arg, Element::Neutral, 0.8);
    // status roll
    roll(w, s, d, arg, DefaultAdditions::Silence, 50, silence, 5000);
}

#[cfg(test)]
mod tests {
    #[test]
    fn sleep_strike_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7503, "Silence", 5000, 0.8, false);
    }
}
