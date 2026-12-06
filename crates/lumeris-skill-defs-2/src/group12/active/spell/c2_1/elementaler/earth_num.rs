//! Elementaler skill 3263: Earth Num, earth damage with a chance to petrify.
//! Registered ids: 3263.
//!
//! Also holds the rate formula shared with Water Num.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::flag0_none;

/// `(rate, lifetime)` by level; 0/0 outside 1..5.
pub(crate) fn table(lv: u8) -> (i32, i32) {
    match lv {
        1 => (20, 4000),
        2 => (30, 4500),
        3 => (40, 5000),
        4 => (55, 5500),
        5 => (70, 6000),
        _ => (0, 0),
    }
}

/// `100 - (100 - rate) * (1 - m)` truncated to i32, `m` rising with the target's own `element` value.
pub(crate) fn modified_rate(rate: i32, element: i32) -> i32 {
    let m = match element {
        2..=100 => 0.25f32,
        101..=200 => 0.5,
        201..=300 => 0.75,
        301.. => 0.9,
        _ => 0.0,
    };
    cast_i32_f32(100.0f32 - f32::from(cast_i16(100 - rate)) * (1.0f32 - m))
}

/// `magic_attack_1(d, elem, 0)`, `flag[0] = NONE`, then the element-modified `(rate, lifetime)`.
pub(crate) fn hit(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, elem: Element) -> (i32, i32) {
    magic_attack_1(w, s, d, arg, elem, 0.0);
    flag0_none(arg);
    let (rate, life) = table(lv);
    let e = w.resolve(d).map_or(0, |a| a.actor.elements[elem]);
    (modified_rate(rate, e), life)
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `hit(Earth)`, then `rnd(0, 99) < rate` → Stone on `d` for `life` ms (no resist check).
/// RNG: [magic attack draws] → one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (rate, life) = hit(w, s, d, arg, lv, Element::Earth);
    // the Stone roll
    if w.rnd(0, 99) < rate {
        let b = concrete::stone(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn num_rate_vectors() {
        assert_eq!(modified_rate(20, 0), 20);
        assert_eq!(modified_rate(20, 1), 20);
        assert_eq!(modified_rate(20, 2), 40);
        assert_eq!(modified_rate(30, 150), 65);
        assert_eq!(modified_rate(55, 300), 88);
        assert_eq!(modified_rate(70, 301), 97);
        assert_eq!(modified_rate(0, 50), 25);
        assert_eq!(table(6), (0, 0));
    }

    /// lv 1 on a mob with Earth 150 (rate 60): draw 59 stones it for 4000.
    #[test]
    fn earth_num_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").elements[Element::Earth] = 150;
        assert_eq!(tc(&mut fx, 3263, 1, pc, Some(mob)), 0);
        fx.script(MAG.into_iter().chain([59]));
        let a = run(&mut fx, 3263, 1, pc, mob);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(a.flag.first(), Some(&0));
        assert_eq!(core(&mut fx), [mag(1, Element::Earth, 0.0), apply("Stone", mob, 4000)]);
        fx.script(MAG.into_iter().chain([60]));
        run(&mut fx, 3263, 1, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Earth, 0.0)]);
    }
}
