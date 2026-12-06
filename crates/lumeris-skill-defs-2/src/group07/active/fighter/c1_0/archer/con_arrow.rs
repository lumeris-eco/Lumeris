//! Archer skill ConArrow: two arrows at one target.
//! Registered ids: 2128.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_pc_bow_and_arrow;
use lumeris_map_core::events::SkillArgType;
use lumeris_map_core::item::delete_item;
use lumeris_skill::prelude::*;

/// No bow -5, no arrows -34, fewer than 2 arrows -55.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_bow_and_arrow(w, s, 2)
}

/// A PC with a bow and 2+ arrows loses two (one `delete_item` each); Attack, `delay_rate` 2, then
/// `physical_attack_2([d, d], weapon element, {_,0.9,1.0,1.1,1.2,1.3,2.2}[lv])`. RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_ok() && check_pc_bow_and_arrow(w, s, 2) == 0 {
        for _ in 0..2 {
            let Some(slot) = w.pc(s).ok().and_then(|p| p.inventory.equipment(EquipSlot::LeftHand)).map(|i| i.slot) else { break };
            delete_item(w, s, slot, 1, false);
        }
    }
    arg.arg_type = SkillArgType::Attack;
    let factor = match lv {
        1 => 0.9f32,
        2 => 1.0,
        3 => 1.1,
        4 => 1.2,
        5 => 1.3,
        6 => 2.2,
        _ => 0.0,
    };
    arg.delay_rate = 2.0;
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &[d, d], arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{phys, run, tc};

    #[test]
    fn con_arrow_try_cast_no_bow() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2128, 1, pc, mob), -5);
    }

    /// lv 6 from a mob caster (no arrows used): one physical attack on the target twice, k 2.2, `delay_rate` 2.
    #[test]
    fn con_arrow_lv6_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fx.t.w.rng_test.strict = false;
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 2128, 6, mob, pc);
        assert_eq!(fx.trace().first(), Some(&phys(2, 2.2, 2)));
        assert_eq!((arg.arg_type, arg.delay_rate), (SkillArgType::Attack, 2.0));
    }
}
