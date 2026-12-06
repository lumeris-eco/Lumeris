//! Cloud Palm: a fixed blow on frozen targets and a physical blow on everyone else nearby.
//! Registered ids: 20006.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{fix_attack_2, physical_attack_2};
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::ground::send_skill;
use lumeris_skill::prelude::*;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Valid targets within 1000 of the caster split by `Frozen`: the frozen ones take a neutral fixed attack of 500 on
/// a copy of the arg, sent as SKILL to everyone who sees the caster; the others take a neutral physical attack
/// (x1.0). RNG: the fixed attack draws, then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (frozen, normal): (Vec<_>, Vec<_>) = targets(w, s, s, 1000, false).into_iter().partition(|&a| additions::has(w, a, "Frozen"));
    let mut arg2 = arg.partial_clone();
    fix_attack_2(w, s, &frozen, &mut arg2, Element::Neutral, 500.0);
    send_skill(w, s, &arg2, true);
    physical_attack_2(w, s, &normal, arg, Element::Neutral, 1.0);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_map_core::combat::additions::concrete::freeze;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    /// Engine draws of a mob→X magic attack over `n` targets on the fixture: matk `next(0, 0)` each.
    pub(crate) fn mag_mob_pc(n: usize) -> Vec<i32> {
        vec![0; n]
    }

    /// Engine draws of one mob→X physical attack entry: crit 50, hit 1, avoid 1 → avoided.
    pub(crate) const PA: [i32; 3] = [50, 1, 1];

    /// Engine draws of a fixed hit that kills the fixture PC: armor wear `next(0, 3500)`, auto-revive `next(0, 99)`.
    pub(crate) const HIT_PC: [i32; 2] = [3500, 99];

    /// Frozen PC → fixed attack 500 (no matk draw), SKILL; the partner → neutral physical attack (x1).
    #[test]
    fn cloud_palm_trace() {
        let mut fx = SkillFixture::new();
        fx.script(HIT_PC.into_iter().chain(PA));
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| {
            let b = freeze(w, None, pc, 5000);
            additions::apply(w, pc, b)
        });
        fx.trace();
        run(&mut fx, 20006, mob, pc, 1);
        assert_eq!(
            tr(&mut fx),
            [
                Tr::Fix { dmg: 500 },
                Tr::Magic { n: 1, element: Element::Neutral as u8, k: 500.0 },
                Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 2 },
            ]
        );
        assert_eq!(fx.rng_args(), [(0, 3500), (0, 99), (1, 100), (1, 100), (1, 100)]);
        fx.check_clean("20006");
    }
}
