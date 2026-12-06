//! Treasure Hunter skill 2342: Armor Remove, a weak hit that can strip a PC's chest armour.
//! Registered ids: 2342.

use lumeris_db::global::{ActorType, PossessionPosition};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::possession_cancel;
use lumeris_skill::prelude::*;

use super::catch::rope;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// Needs a rope (see `rope`), else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if rope(w, s) { 0 } else { -5 }
}

/// PC target: `rnd(0, 99) < 10 + 10 * lv` → `possession_cancel(d, Chest)`; then one `physical_attack_1` with the
/// weapon element at 0.01. RNG: `rnd(0, 99)` (PC target only) → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) && w.rnd(0, 99) < 10 + 10 * i32::from(lv) {
        possession_cancel(w, d, PossessionPosition::Chest);
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 0.01f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// Mob target: no possession draw, one physical attack at 0.01.
    #[test]
    fn armor_remove_mob_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2342), fx.pc, fx.mob, 3), 0);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 0.01, def_type: 0, overload: 1 }]);
        fx.check_clean("2342");
    }

    /// PC target (the caster, no possession): the rate draw `(0, 99)` comes before the attack.
    #[test]
    fn armor_remove_pc_draw() {
        let mut fx = SkillFixture::new();
        let (pc, e) = (fx.pc, entry(2342));
        // the PC's own atk range is `rnd(0, 0)`
        fx.script([0, 6, 10, 40, 0, 0]);
        let mut arg = fx.arg(2342, 1, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        assert_eq!(fx.trace().last(), Some(&Tr::Phys { n: 1, element: 0, atk_bonus: 0.01, def_type: 0, overload: 1 }));
    }

    #[test]
    fn armor_remove_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2342), fx.pc, fx.mob, 1), -5);
    }
}
