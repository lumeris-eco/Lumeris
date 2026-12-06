//! Machinery skill: robot missile (uses one missile item).
//! Registered ids: 2326.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet, take_item};
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// The missile item of `robot_amobm` and the robot salvo fire skill.
pub(crate) const MISSILE: u32 = 10026800;

/// The robot check of the Machinery skills: the PC has a pet and it is of type "MACHINE_RIDE_ROBOT"; callers
/// return -54 on either failure.
pub(crate) fn robot(w: &World, s: ActorKey) -> bool {
    get_pet(w, s).and_then(|p| w.resolve(p)).is_some_and(|p| check_mob_type(&p.actor, "MACHINE_RIDE_ROBOT"))
}

/// A robot pet else -54; a PC caster must hand in one missile (0), none → -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !robot(w, s) {
        return -54;
    }
    if w.pc(s).is_err() {
        return 0;
    }
    if take_item(w, s, MISSILE, 1) {
        return 0;
    }
    -2
}

/// `physical_attack_1` on `d` with the weapon element, factor `1.0 + 0.3 * lv`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.3f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use lumeris_db::actor::{Actor, ActorMob, ActorPet};
    use lumeris_db::data::gd;
    use lumeris_map_core::combat::skill_util::count_item;
    use lumeris_db::item::{ContainerType, Item};
    use lumeris_db::mob::{MobData, MobType};
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::insert_actor;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// Gives the fixture PC a pet of `ty`.
    pub(crate) fn pet(fx: &mut SkillFixture, ty: MobType) {
        let data = MobData { mob_type: ty, ..MobData::default() };
        let base = ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() };
        let k = insert_actor(fx.w(), Actor::Pet(Box::new(ActorPet { base, ..ActorPet::default() })), HandlerKind::Pet);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.pet = Some(k);
        }
    }

    pub(crate) fn robot_pet(fx: &mut SkillFixture) {
        pet(fx, MobType::MACHINE_RIDE_ROBOT);
    }

    fn missiles(fx: &mut SkillFixture, n: u16) {
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            let _ = p.inventory.add_item(ContainerType::Body, Item { id: MISSILE, stack: n, ..Item::default() }, &gd().items.items);
        }
    }

    #[test]
    fn robot_amobm_lv1_trace() {
        let mut fx = SkillFixture::new();
        robot_pet(&mut fx);
        missiles(&mut fx, 2);
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2326), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.3, def_type: 0, overload: 1 }]);
        assert_eq!(count_item(&fx.t.w, fx.pc, MISSILE), 1);
        fx.check_clean("2326");
    }

    #[test]
    fn robot_amobm_try_cast_codes() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2326), fx.pc, fx.mob, 1), -54, "no pet");
        pet(&mut fx, MobType::MACHINE_RIDE);
        assert_eq!(fx.cast(entry(2326), fx.pc, fx.mob, 1), -54, "not a robot");
        let mut fx = SkillFixture::new();
        robot_pet(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(2326), fx.pc, fx.mob, 1), -2, "no missile");
    }
}
