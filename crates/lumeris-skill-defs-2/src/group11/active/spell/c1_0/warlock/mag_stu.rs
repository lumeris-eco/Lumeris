//! Warlock skill Mag Stun: a zero-damage hit that may stun the target.
//! Registered ids: 3143.
//!
//! Also `mag_status`, the body shared by Mag Confuse, Mag Freeze, Mag Slow, Mag Stun and Mag Poison.

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::{self, Buff, concrete::stun};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// `(rate, lifetime)` by level 1..5.
const TABLE: [(i32, i32); 5] = [(42, 4000), (44, 4500), (46, 5000), (48, 5500), (50, 6000)];

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// `mag_status` with Stun.
/// RNG: the magic-attack draws, then one `rnd(0, 99)` for the apply roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mag_status(w, s, d, arg, lv, DefaultAdditions::Stun, &TABLE, stun);
}

/// Builds the concrete addition (`confuse`, `stun`, ...) for a target and lifetime.
pub(crate) type MakeFn = fn(&mut World, Option<Skill>, ActorKey, i32) -> Buff;

/// The shared body of the status spells: a zero-factor neutral magic attack, `arg.flag[0] = NONE`, then
/// `can_addition_apply_default(s, d, kind, rate)` and the addition. `table[lv-1] = (rate, lifetime)`; any other
/// level is `(0, 0)`, so it never draws. RNG: the magic-attack draws, then one `rnd(0, 99)` for the apply roll.
#[allow(clippy::too_many_arguments)]
pub(crate) fn mag_status(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, kind: DefaultAdditions, table: &[(i32, i32); 5], make: MakeFn) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.0);
    // an empty flag list (an aborted hit) ends the body here, before the roll
    let Some(f) = arg.flag.get_mut(0) else { return };
    *f = flag::NONE;
    let (rate, life) = usize::from(lv).checked_sub(1).and_then(|i| table.get(i)).copied().unwrap_or((0, 0));
    // the apply roll
    if can_addition_apply_default(w, s, d, kind, rate) {
        let b = make(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 1: the zero-factor hit, flag NONE, roll 0 < 42 applies Stun 4000 ms.
    #[test]
    fn mag_stu_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[0]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 3143, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(arg.flag.first(), Some(&0));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Stun".into(), target: mob, life: 4000 }), "{tr:?}");
        assert!(additions::has(&fx.t.w, mob, "Stun"));
    }

    /// A roll of 99 fails; level 6 has rate 0 and draws nothing.
    #[test]
    fn mag_stu_miss_and_lv6() {
        let mut fx = SkillFixture::new();
        fx.script([MAG.as_slice(), &[99]].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3143, pc, mob, 1);
        fx.rng_args();
        assert!(!additions::has(&fx.t.w, mob, "Stun"));
        fx.script(MAG);
        proc_only(&mut fx, 3143, pc, mob, 6);
        assert_eq!(fx.rng_args().len(), 2);
    }

    #[test]
    fn mag_stu_try_cast() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3143, pc, Some(pc), 1), -14);
    }
}
