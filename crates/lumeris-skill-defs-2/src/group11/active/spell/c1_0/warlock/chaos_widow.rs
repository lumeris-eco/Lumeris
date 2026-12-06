//! Warlock skill Chaos Widow: a dark hit with a bonus hit on a Darks-marked target.
//! Registered ids: 3134.

use std::sync::Arc;

use lumeris_map_core::combat::damage::{DefType, magic_attack_1, magic_attack_15};
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::{broadcast, send_effect};
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// A Darks-marked target first takes the bonus hit: effect 5202, mark cleared, a dark magic attack with factor
/// `1.5+0.5*lv` (lv6: 3) on a copy of the arg that shows skill 100, whose SKILL packet goes to `s`'s viewers and
/// `s`. Then the main dark hit against magic defence with factor `1.10+0.25*lv` (lv6: 5), draining 0.05 of the
/// damage (lv6: 0.3) only after a bonus hit. RNG: the bonus hit's magic-attack draws, then the main hit's.
// only the bonus arg's own copy of the skill data carries id 100; the caster's skill data keeps its id (the
// client still gets the id-100 SKILL packet)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 1.10f32 + 0.25f32 * f32::from(lv);
    let mut suck = 0.0;
    if w.resolve(d).is_some_and(|a| a.actor.darks == 1) {
        let factor2 = if lv == 6 { 3.0 } else { 1.5f32 + 0.5f32 * f32::from(lv) };
        suck = if lv == 6 { 0.3 } else { 0.05 };
        send_effect(w, d, 5202);
        if let Ok(a) = w.actor_mut(d) {
            a.darks = 0;
        }
        let mut add = arg.partial_clone();
        if let Some(sk) = add.skill.as_mut() {
            Arc::make_mut(&mut sk.data).id = 100;
        }
        magic_attack_1(w, s, d, &mut add, Element::Dark, factor2);
        broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(add))), s, true);
    }
    if lv == 6 {
        factor = 5.0;
    }
    magic_attack_15(w, s, &[d], arg, DefType::MDef, Element::Dark, 200, factor, 0, false, false, suck, false, 0.0);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// lv 1 unmarked: only the main hit (k 1.35).
    #[test]
    fn chaos_widow_lv1_unmarked() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3134, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Dark, 1.35));
    }

    /// lv 1 marked: the bonus hit (k 2.0) first, the mark gone; the caster's skill data keeps its id.
    #[test]
    fn chaos_widow_lv1_marked_skill_id() {
        let mut fx = SkillFixture::new();
        fx.script([MAG, MAG].concat());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.darks = 1;
        }
        let (_, arg) = cast(&mut fx, 3134, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [magic(1, Element::Dark, 2.0), magic(1, Element::Dark, 1.35)].concat());
        assert_eq!(fx.t.w.actor(mob).map(|a| a.darks), Ok(0));
        assert_ne!(arg.skill.map(|k| k.id()), Some(100));
    }
}
