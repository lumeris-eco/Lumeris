//! Cabalist skill Chgst Rand: a dark hit with seven independent status rolls.
//! Registered ids: 3309.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::valid;

/// -14 unless `d` is a valid attack target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if valid(w, s, d) { 0 } else { -14 }
}

/// Dark magic attack with factor `1.1 + 0.1*lv`, then seven independent apply rolls at rate `2*lv`, each lasting
/// `4500 + 1000*lv` ms: Stun, SlowFoot (MoveSpeedDown), Silence, CannotMove, Confuse, Frozen (Freeze), Poison.
/// RNG: the magic-attack draws, then up to seven `rnd(0, 99)` (each skipped for a boss or a mob immune to that
/// slot).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 2 * i32::from(lv);
    let life = 4500 + 1000 * i32::from(lv);
    magic_attack_1(w, s, d, arg, Element::Dark, 1.1f32 + 0.1f32 * f32::from(lv));
    let sk = || arg.skill.clone();
    use DefaultAdditions as D;
    // up to seven apply rolls, in this order
    for which in [D::Stun, D::SlowFoot, D::Silence, D::CannotMove, D::Confuse, D::Frozen, D::Poison] {
        if !can_addition_apply_default(w, s, d, which, rate) {
            continue;
        }
        let b = match which {
            D::Stun => concrete::stun(w, sk(), d, life),
            D::SlowFoot => concrete::move_speed_down(w, sk(), d, life),
            D::Silence => concrete::silence(w, sk(), d, life),
            D::CannotMove => concrete::cannot_move(sk(), life),
            D::Confuse => concrete::confuse(w, sk(), d, life),
            D::Frozen => concrete::freeze(w, sk(), d, life),
            _ => concrete::poison(w, sk(), d, life),
        };
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 5 (rate 10, life 9500): the seven rolls in order; 9, 10, 0, 99, 99, 99, 5 → Stun, Silence, Poison.
    #[test]
    fn chgst_rand_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3309, 5, pc, Some(mob)), 0);
        assert_eq!(tc(&mut fx, 3309, 5, pc, Some(pc)), -14);
        fx.script(MAG.into_iter().chain([9, 10, 0, 99, 99, 99, 5]));
        run(&mut fx, 3309, 5, pc, mob);
        let args = fx.rng_args();
        assert_eq!(args[2..], [(0, 99); 7]);
        assert_eq!(
            core(&mut fx),
            [mag(1, Element::Dark, 1.1f32 + 0.1f32 * 5.0), apply("Stun", mob, 9500), apply("Silence", mob, 9500), apply("Poison", mob, 9500)]
        );
    }

    /// A mob immune (100) to Silence skips that roll without a draw; CannotMove has no slot and still rolls.
    #[test]
    fn chgst_rand_mob_immune_slot_no_draw() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").abnormal.0[DefaultAdditions::Silence as usize] = 100;
        fx.script(MAG.into_iter().chain([99; 6]));
        run(&mut fx, 3309, 1, pc, mob);
        assert_eq!(fx.rng_args().len(), 2 + 6);
    }
}
