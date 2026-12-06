//! Plurality Arrow: several arrows at one target.
//! Registered ids: 2148.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::item::delete_item;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

const NUMDOWN_MIN: [i32; 6] = [0, 3, 4, 4, 5, 5];
const TIMES: [usize; 6] = [0, 3, 4, 5, 5, 5];

/// `(stack, slot)` of a left-hand ARROW under a right-hand BOW.
fn arrows(w: &World, s: ActorKey) -> Option<(u16, u32)> {
    if hand(w, s, EquipSlot::RightHand) != Some(ItemType::BOW) || hand(w, s, EquipSlot::LeftHand) != Some(ItemType::ARROW) {
        return None;
    }
    w.pc(s).ok()?.inventory.equipment(EquipSlot::LeftHand).map(|i| (i.stack, i.slot))
}

/// No BOW → -5; no left-hand ARROW → -34; `numdown = rnd(min[lv], min[lv])`; stack < numdown → -55.
/// RNG: one `rnd(min[lv], min[lv])` (always min[lv]).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if hand(w, s, EquipSlot::RightHand) != Some(ItemType::BOW) {
        return -5;
    }
    let Some((stack, _)) = arrows(w, s) else { return -34 };
    // a level above 5 refuses the cast
    let Some(&n) = NUMDOWN_MIN.get(usize::from(arg.skill.as_ref().map_or(0, |k| k.level))) else { return -5 };
    let n = w.rnd(n, n);
    if i32::from(stack) >= n { 0 } else { -55 }
}

/// A PC with a bow and ≥ numdown arrows deletes one arrow numdown times; `physical_attack_2([d] × times[lv], weapon
/// element, 1.2)`. RNG: [`physical_attack_2` draws per hit].
// numdown is this cast's own `min[lv]` (the draw `rnd(m, m)` always returns m), never shared state, so another PC's
// `try_cast` cannot change it
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(&n), Some(&times)) = (NUMDOWN_MIN.get(usize::from(lv)), TIMES.get(usize::from(lv))) else { return };
    if let Some((stack, slot)) = arrows(w, s)
        && i32::from(stack) >= n
    {
        for _ in 0..n {
            delete_item(w, s, slot, 1, false);
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &vec![d; times], arg, e, 1.2);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn plurality_arrow_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2148, pc, mob, 1), -5);
    }

    #[test]
    fn plurality_arrow_mob_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS.into_iter().chain(MOB_PHYS).chain(MOB_PHYS));
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2148, mob, pc, 1);
        assert_eq!(fx.trace(), [Tr::Phys { n: 3, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }]);
        assert_eq!(fx.rng_args().len(), 12);
        fx.check_clean("2148");
    }

    /// The hit count and arrow cost come from this cast's level only.
    #[test]
    fn plurality_arrow_edge_numdown_per_cast() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2148, mob, pc, 3);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 5, .. }));
        proc_only(&mut fx, 2148, mob, pc, 7);
        assert!(fx.trace().is_empty());
    }
}
