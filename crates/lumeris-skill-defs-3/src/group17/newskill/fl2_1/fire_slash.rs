//! Skill 25010: Fire Slash, a physical slash plus a fire magic hit on one target.
//!
//! Also holds the physical + magic body shared with `ice_stab`.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::{magic_attack_1, physical_attack_1};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

use super::a_storm_sword::{add_same_actor, weapon_element};

/// The shared body of `fire_slash`/`ice_stab`: `args2 = arg.partial_clone()`; attack type `ty`; `f = 1 + 0.5 * lv`;
/// `physical_attack_1` with the weapon element and `f`, `magic_attack_1(args2, magic, f)`, then `add_same_actor` merges
/// `args2` into `arg`. RNG: [physical attack draws] → [magic attack draws].
pub(crate) fn phys_magic(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, ty: AttackType, magic: Element) {
    let mut args2 = arg.partial_clone();
    arg.attack_type = ty as u8;
    let f = 1.0f32 + 0.5f32 * f32::from(lv);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, f);
    magic_attack_1(w, s, d, &mut args2, magic, f);
    add_same_actor(arg, &args2);
}

/// `check_valid_attack_target`, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// SLASH, magic element Fire. RNG: [physical attack draws] → [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    phys_magic(w, s, d, arg, lv, AttackType::Slash, Element::Fire);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::a_storm_sword::fx::*;
    use super::*;

    /// One 0x1392 entry: the magic damage is added into the physical hit's slot.
    pub(crate) fn check(id: u32, element: u8) {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain(MAG));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, id, pc, pc, 1), -14);
        let before = hp(&fx, mob);
        let (r, a) = cast(&mut fx, id, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(
            fx.trace(),
            [
                Tr::Phys { n: 1, element: 0, atk_bonus: 1.5, def_type: 0, overload: 1 },
                Tr::Magic { n: 1, element, k: 1.5 },
                Tr::Remove { name: "Relement".into() },
            ]
        );
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(a.affected_actors, [mob]);
        assert_eq!(i64::from(before) - i64::from(hp(&fx, mob)), i64::from(a.hp[0]));
        fx.check_clean("phys+magic");
    }

    #[test]
    fn fire_slash_lv1_trace() {
        check(25010, 1);
    }
}
