//! Monster skill 7522: brandish, two to four slashes on one target.
//! Registered ids: 7522.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Attack, SLASH; `combo = rnd(2, 4)`; `d` listed `combo` times; `delay_rate = 4.5`;
/// `physical_attack_2(list, caster weapon element, 0.75)`.
/// RNG: `rnd(2, 4)` ∈ {2, 3, 4} (both bounds inclusive), then `physical_attack_2` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    let combo = w.rnd(2, 4); // combo draw
    let list = vec![d; usize::try_from(combo).unwrap_or(0)];
    arg.delay_rate = 4.5;
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    physical_attack_2(w, s, &list, arg, e, 0.75);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group02::monster::poison_7500::tests::{PA, mob_on_pc};

    /// combo 4 (the inclusive upper bound): the PC four times in one physical attack k 0.75, SLASH, delay_rate 4.5.
    #[test]
    fn brandish_trace() {
        let script: Vec<i32> = [4].into_iter().chain(PA).chain(PA).chain(PA).chain(PA).collect();
        let (fx, tr, arg) = mob_on_pc(7522, 1, &script);
        assert_eq!(tr, [Tr::Phys { n: 4, element: 0, atk_bonus: 0.75, def_type: 0, overload: 2 }]);
        assert_eq!(fx.rng_args()[0], (2, 4));
        assert_eq!((arg.attack_type, arg.delay_rate), (AttackType::Slash as u8, 4.5));
        assert_eq!(arg.affected_actors, [fx.pc; 4]);
    }
}
