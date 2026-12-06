//! Breeder skill 2443: Metamorphosis, the caster takes the look of its pet.
//! Registered ids: 2443.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::skill_util::{get_pet, is_ride_pet};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A toggle: a non-zero `trance_id` goes back to 0, else a non-ride pet gives its `pictid`; then char-info-update is
/// broadcast for an online caster either way. RNG: none.
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let pet = get_pet(w, s);
    let pict = pet.filter(|&p| !is_ride_pet(w, p)).and_then(|p| match w.resolve(p).map(|a| &a.actor) {
        Some(Actor::Pet(m)) => Some(m.base.base_data.as_ref().map_or(0, |b| b.pictid)),
        _ => None,
    });
    let Ok(pc) = w.pc_mut(s) else { return };
    if pc.trance_id != 0 {
        pc.trance_id = 0;
    } else if let Some(p) = pict {
        pc.trance_id = p;
    }
    if pc.online {
        broadcast(w, EventType::CharInfoUpdate, None, s, true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobData;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;


    fn trance(fx: &SkillFixture) -> u32 {
        fx.t.w.pc(fx.pc).map_or(9, |p| p.trance_id)
    }

    /// The pet's pictid, then back to 0.
    #[test]
    fn metamorphosis_toggle() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2443, pc, pc, 1).0, 0);
        assert_eq!(trance(&fx), 0);
        pet(&mut fx, MobData { pictid: 1234, ..MobData::default() });
        proc_only(&mut fx, 2443, pc, pc, 1);
        assert_eq!(trance(&fx), 1234);
        proc_only(&mut fx, 2443, pc, pc, 1);
        assert_eq!(trance(&fx), 0);
    }

    /// A mob caster does nothing.
    #[test]
    fn metamorphosis_mob_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        proc_only(&mut fx, 2443, mob, mob, 1);
        assert!(fx.trace().is_empty());
    }

    /// A ride pet gives no `trance_id` (`is_ride_pet`: "RIDE" after index 1 of the mob type).
    #[test]
    fn metamorphosis_ride_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        pet(&mut fx, MobData { pictid: 1234, mob_type: lumeris_db::mob::MobType::ANIMAL_RIDE, ..MobData::default() });
        proc_only(&mut fx, 2443, pc, pc, 1);
        assert_eq!(trance(&fx), 0);
    }
}
