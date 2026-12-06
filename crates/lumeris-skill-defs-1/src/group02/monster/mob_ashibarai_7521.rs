//! Monster skill Mob Ashibarai: two physical hits with a stiffen roll between them.
//! Registered ids: 7521.

use lumeris_map_core::combat::additions::concrete::stiff;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::roll;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Neutral `physical_attack_1`, factor 1.4; an 80% `Stiff` roll applies `stiff` for 3000 ms; the same physical
/// attack again. The attack type stays as the cast path set it. RNG: first attack's draws, the status roll, second
/// attack's draws.
// intentional: both hits deal damage, but the second physical attack resets the result arrays of `arg`, so the
// SKILL packet (and the HP the client shows) carries only the second hit
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.4);
    // status roll
    roll(w, s, d, arg, DefaultAdditions::Stiff, 80, stiff, 3000);
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.4);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::AttackType;

    use super::*;
    use crate::group02::monster::poison_7500::tests::{PA, mob_on_pc};

    fn phys() -> Tr {
        Tr::Phys { n: 1, element: 0, atk_bonus: 1.4, def_type: 0, overload: 1 }
    }

    /// Physical attack, roll 79 < 80 → Stiff(3000), physical attack; one result in the arg; the cast path's SLASH
    /// stays.
    #[test]
    fn mob_ashibarai_trace() {
        let script: Vec<i32> = PA.into_iter().chain([79]).chain(PA).collect();
        let (fx, tr, arg) = mob_on_pc(7521, 1, &script);
        assert_eq!(tr, [phys(), Tr::Apply { name: "Stiff".into(), target: fx.pc, life: 3000 }, phys()]);
        assert_eq!(fx.rng_args()[PA.len()], (0, 99));
        assert_eq!(arg.attack_type, AttackType::Blow as u8);
        assert_eq!(arg.affected_actors, [fx.pc]);
    }

    /// Two physical attacks: the second resets the result arrays (one entry, not two), and the skill does not set
    /// the attack type.
    #[test]
    fn mob_ashibarai_edge_two_hits_one_result() {
        let mut fx = lumeris_skill::testkit::SkillFixture::new();
        fx.script(PA.into_iter().chain([80]).chain(PA));
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(7521, 1, mob, pc);
        arg.attack_type = AttackType::Slash as u8;
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1));
        assert_eq!(fx.trace().iter().filter(|t| matches!(t, Tr::Phys { .. })).count(), 2);
        assert_eq!((arg.hp.len(), arg.attack_type), (1, AttackType::Slash as u8));
        fx.rng_args();
    }
}
