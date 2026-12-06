//! Follow-up of the Harvest skill Mistletoe Shooting: a holy heal on the players, partners and pets around the
//! target.
//! Registered ids: 2548.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Keeps the PCs, partners and pets of `list` (the Mistletoe heal lists).
pub(crate) fn pc_partner_pet(w: &World, list: Vec<ActorKey>) -> Vec<ActorKey> {
    list.into_iter()
        .filter(|&k| w.resolve(k).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Partner | ActorType::Pet)))
        .collect()
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The PCs, partners and pets within 200 of `d` (`d` included) take
/// `magic_attack_8(list, IgnoreAll, Holy, {0,-0.6,-1.48,-3.96,-5.355,-9.28}[lv])` (a negative factor heals). There is
/// no mob-use variant.
/// RNG: [magic attack draws per target].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&factor) = [0f32, -0.6, -1.48, -3.96, -5.355, -9.28].get(usize::from(lv)) else { return };
    let list = pc_partner_pet(w, area::area(w, d, 200, true));
    magic_attack_8(w, s, &list, arg, DefType::IgnoreAll, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    /// lv 1 centred on the PC: the PC and the partner (100 away) are healed; the mob is not in the list.
    #[test]
    fn mistletoe_shooting_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 0, 0, 0]);
        let pc = fx.pc;
        run(&mut fx, 2548, 1, pc, pc);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Magic { n: 2, element: Element::Holy as u8, k: -0.6 }, Tr::Remove { name: "Relement".into() }]);
        fx.check_clean("2548");
    }
}
