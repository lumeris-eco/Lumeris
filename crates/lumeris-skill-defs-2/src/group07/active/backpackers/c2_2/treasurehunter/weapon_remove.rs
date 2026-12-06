//! Treasure Hunter skill 2341: Weapon Remove, a weak hit that can strip a PC's weapon.
//! Registered ids: 2341.

use lumeris_db::global::PossessionPosition;
use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{is_equipment_right, possession_cancel};
use lumeris_skill::prelude::*;

/// A rope in the right hand, or anything in RIGHT_HAND2 (the check of the neighbouring whip skills).
pub(crate) fn rope_or_right_hand2(w: &World, s: ActorKey) -> bool {
    is_equipment_right(w, s, &[ItemType::ROPE]) || right_hand2(w, s)
}

/// Anything in RIGHT_HAND2; a non-PC has no inventory and reads false.
pub(crate) fn right_hand2(w: &World, s: ActorKey) -> bool {
    w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty())
}

/// Rope or RIGHT_HAND2, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if rope_or_right_hand2(w, s) { 0 } else { -5 }
}

/// PC target: `rnd(0, 99) < 10 + 10 * lv` → `possession_cancel(d, RightHand)`; then one `physical_attack_1` with the
/// weapon element at 0.01.
/// RNG: PC target only: `rnd(0, 99)`, before the attack draws → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.01f32;
    if w.pc(d).is_ok() {
        let rate = 10 + 10 * i32::from(lv);
        if w.rnd(0, 99) < rate {
            possession_cancel(w, d, PossessionPosition::RightHand);
        }
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::reg::ROWS;

    /// The draws of one PC→mob `physical_attack_1` on the fixture: hit/avoid/crit/guard rolls a hit, atk 0..0,
    /// weapon wear `rnd(0, 6000)` = 6000 (no wear).
    pub(crate) fn phys_draws() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    pub(crate) fn entry(id: u32) -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    pub(crate) fn phys(n: usize, k: f32, overload: u8) -> Tr {
        Tr::Phys { n, element: Element::Neutral as u8, atk_bonus: k, def_type: 0, overload }
    }

    /// A cast arg carrying a skill of `lv` (the fixture data has no skills; handlers read the skill level).
    pub(crate) fn arg_lv(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(lumeris_db::skill::Skill { level: lv, ..arg.skill.unwrap_or_default() });
        arg
    }

    /// `try_cast` of `id` alone (no `proc`).
    pub(crate) fn tc(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        let mut arg = arg_lv(fx, id, lv, s, d);
        (entry(id).try_cast)(&mut fx.t.w, s, Some(d), &mut arg)
    }

    /// Runs `proc` of `id` once in a step.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut arg = arg_lv(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
    }

    /// PC with nothing in the right hand: -5.
    #[test]
    fn weapon_remove_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2341), fx.pc, fx.mob, 1), -5);
    }

    /// Mob target: no possession roll, one physical attack with k 0.01.
    #[test]
    fn weapon_remove_on_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2341, 1, pc, mob);
        assert_ne!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys(1, 0.01, 1)]);
        fx.check_clean("2341 mob");
    }

    /// PC target (a mob caster hits the PC): the possession roll `rnd(0, 99)` comes before the attack draws.
    #[test]
    fn weapon_remove_on_pc_rolls_first() {
        let mut fx = SkillFixture::new();
        fx.script([19]);
        fx.t.w.rng_test.strict = false;
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2341, 1, mob, pc);
        assert_eq!(fx.t.w.rng_test.args().first(), Some(&(0, 99)));
        assert_eq!(fx.trace().last(), Some(&phys(1, 0.01, 1)));
    }
}
