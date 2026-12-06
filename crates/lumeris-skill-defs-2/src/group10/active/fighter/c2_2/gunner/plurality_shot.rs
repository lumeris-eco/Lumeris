//! Gunner skill Plurality Shot: a random number of shots on one target, one bullet each.
//! Registered ids: 2286.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_map_core::item::delete_item;
use lumeris_skill::prelude::*;

use super::fast_draw::{hand, weapon_element};

const MIN: [i32; 6] = [0, 2, 2, 3, 3, 4];
const MAX: [i32; 6] = [0, 2, 3, 4, 5, 6];
const MIN_DOUBLE: [i32; 6] = [0, 3, 3, 4, 4, 5];
const MAX_DOUBLE: [i32; 6] = [0, 3, 4, 5, 6, 7];
/// The caster's temporary variable that carries the hit count from `try_cast` to `proc`.
const NUMDOWN: &str = "PluralityShot_numdown";

/// `Some(dual)` for GUN/RIFLE (false) or DUALGUN (true) in the right hand.
fn gun_kind(w: &World, pc: ActorKey) -> Option<bool> {
    match hand(w, pc, EquipSlot::RightHand)?.0 {
        ItemType::GUN | ItemType::RIFLE => Some(false),
        ItemType::DUALGUN => Some(true),
        _ => None,
    }
}

/// A gun needs a BULLET in the left hand (-35); then the hit count `rnd(min[L], max[L])` (the dual-gun tables for
/// DUALGUN), -56 when the stack is smaller; other weapons -5.
/// RNG: one `rnd(min, max)` once the BULLET check passed.
// The hit count is kept per caster until its `proc`, so another PC casting during the 500 ms cast time cannot change
// this cast's hits or bullet cost.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Some(dual) = gun_kind(w, s) else { return -5 };
    let Some((ItemType::BULLET, stack, _)) = hand(w, s, EquipSlot::LeftHand) else { return -35 };
    let l = usize::from(arg.skill.as_ref().map_or(0, |k| k.level));
    let (min, max) = if dual { (MIN_DOUBLE.get(l), MAX_DOUBLE.get(l)) } else { (MIN.get(l), MAX.get(l)) };
    // a level outside the tables refuses the cast
    let (Some(&min), Some(&max)) = (min, max) else { return -5 };
    let n = w.rnd(min, max); // the only draw of the cast check
    if let Ok(a) = w.actor_mut(s) {
        a.t_int[NUMDOWN] = n;
    }
    if i32::from(stack) >= n { 0 } else { -56 }
}

/// A PC with a gun and at least `n` bullets deletes one bullet `n` times; `arg_type = Attack`, `delay_rate = 4.5`, one
/// `physical_attack_2` on `[d] × n`, k 1.2. A caster without a passed `try_cast` (a non-PC) has `n = 0` and hits
/// nothing. RNG: [`physical_attack_2` draws] per hit.
// security: `proc` checks the gun and the bullets again; when either is gone (taken off during the cast) no hit
// lands, so the skill never gives a free multi-shot.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut n = w.resolve(s).map_or(0, |a| a.actor.t_int[NUMDOWN]);
    if let Ok(a) = w.actor_mut(s) {
        a.t_int.remove(NUMDOWN);
    }
    if gun_kind(w, s).is_some()
        && let Some((ItemType::BULLET, stack, slot)) = hand(w, s, EquipSlot::LeftHand)
        && i32::from(stack) >= n
    {
        for _ in 0..n {
            delete_item(w, s, slot, 1, false);
        }
    } else {
        n = 0;
    }
    arg.arg_type = SkillArgType::Attack;
    let list = vec![d; usize::try_from(n).unwrap_or(0)];
    arg.delay_rate = 4.5;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, 1.2);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn plurality_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2286, 1, pc, mob), -5);
        assert!(fx.rng_args().is_empty(), "no draw before the bullet check");
    }

    /// The count lives on the caster; a `proc` without its own `try_cast` hits nothing.
    #[test]
    fn plurality_shot_numdown_is_per_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.t_int[NUMDOWN] = 3;
        }
        let arg = run(&mut fx, 2286, 2, mob, pc);
        assert_eq!(arg.delay_rate, 4.5);
        assert_eq!(fx.trace(), [Tr::Phys { n: 0, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int[NUMDOWN]), Ok(3), "another caster's count is untouched");
    }

    /// Count 2 from `try_cast`, but the gun and bullets are gone at `proc`: no hit, the variable is consumed.
    #[test]
    fn plurality_shot_no_ammo_at_proc_hits_nothing() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.t_int[NUMDOWN] = 2;
        }
        fx.script([]);
        run(&mut fx, 2286, 2, pc, mob);
        assert_eq!(fx.trace(), [Tr::Phys { n: 0, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.t_int.contains_key(NUMDOWN)), Ok(false));
        assert!(fx.rng_args().is_empty());
    }
}
