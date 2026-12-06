//! Wizard skill Mag Stone: a zero-damage hit that may petrify the target.
//! Registered ids: 3136.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::mag_silence::common::{flag0_none, valid};

/// -14 unless `d` is a valid attack target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if valid(w, s, d) { 0 } else { -14 }
}

/// The empty 60 s `"MagStone"` marker on the caster, then a zero-factor neutral magic attack, `flag[0] = NONE`,
/// and an apply roll at rate 40 that applies Stone for `2500 + 500*lv` ms. RNG: the magic-attack draws, then one
/// `rnd(0, 99)` for the apply roll.
// intentional: the resist check uses the Stun kind (StunRegi, the mob's Stun slot) for a Stone
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    additions::apply(w, s, concrete::default_buff(arg.skill.clone(), "MagStone", 60000));
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.0);
    flag0_none(arg);
    let (rate, life) = match lv {
        1..=5 => (40, 2500 + 500 * i32::from(lv)),
        _ => (0, 0),
    };
    // the apply roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, rate) {
        let b = concrete::stone(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 5: marker on the caster, magic k 0, draw 39 < 40 → Stone 5000 on the mob.
    #[test]
    fn mag_stone_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3136, 5, pc, Some(mob)), 0);
        assert_eq!(tc(&mut fx, 3136, 5, pc, Some(pc)), -14);
        fx.script(MAG1.into_iter().chain([39]));
        let a = run(&mut fx, 3136, 5, pc, mob);
        fx.rng_args();
        assert_eq!(a.flag.first(), Some(&0));
        assert_eq!(core(&mut fx), [apply("MagStone", pc, 60000), mag(1, Element::Neutral, 0.0), apply("Stone", mob, 5000)]);
    }

    /// The Stun slot of a mob's abnormal-status resists (not Stone) gives full immunity: no draw.
    #[test]
    fn mag_stone_uses_stun_resist() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").abnormal.0[DefaultAdditions::Stun as usize] = 100;
        fx.script(MAG1);
        run(&mut fx, 3136, 1, pc, mob);
        fx.rng_args();
        assert!(!additions::has(&fx.t.w, mob, "Stone"));
    }
}
