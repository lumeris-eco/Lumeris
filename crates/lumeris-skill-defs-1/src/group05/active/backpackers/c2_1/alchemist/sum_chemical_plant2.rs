//! Alchemist skill 3344: the summoned chemical plant bursts and leaves.
//! Registered ids: 3344.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::{area, summon};
use lumeris_skill::prelude::*;

use super::sum_chemical_plant::stale_plants;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Auto-cast follow-up of 3343: valid targets within 150 of `d` (`area::targets`) →
/// `physical_attack_2(list, 1.0+3.0*lv)` from the caster's stats; then the plant leaves the caster's slaves and
/// the map. RNG: [`physical_attack_2` draws].
// The plant is the caster's slave spawned from mob 10580004, not just its first slave; other slaves are left alone.
// Without a plant nothing happens.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&plant) = stale_plants(w, s).first() else { return };
    let factor = 1.0f32 + 3.0f32 * f32::from(lv);
    let list = area::targets(w, s, d, 150, true);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
    summon::delete_slave(w, s, plant);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumeris_db::actor::{Actor, ActorMob};
    use lumeris_db::mob::data::MobData;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;
    use crate::group05::active::backpackers::c2_1::alchemist::sum_chemical_plant::PLANT_MOB;

    fn slave(fx: &mut SkillFixture, id: u32) -> ActorKey {
        let data = MobData { id, ..MobData::default() };
        let mut a = Actor::Mob(Box::new(ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() }));
        (a.map_id, a.x, a.y, a.hp) = (FIXTURE_MAP, 0, 0, 1);
        let w = &mut fx.t.w;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.actor_mut(pc) {
            p.slaves.push(k);
        }
        k
    }

    /// lv 1: a physical attack k 4.0 around the mob, then the plant (second slave, behind a box) is deleted; the box
    /// stays.
    #[test]
    fn sum_chemical_plant2_lv1_trace() {
        let mut fx = SkillFixture::new();
        let bx = slave(&mut fx, 90010037);
        let plant = slave(&mut fx, PLANT_MOB);
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        tu_proc(&mut fx, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Area { center: MOB_POS, r: 150, n: 3 }, physl(1, 4.0)]);
        assert!(fx.t.w.resolve(plant).is_none());
        assert_eq!(fx.t.w.actor(pc).map(|p| p.slaves.clone()).ok(), Some(vec![bx]));
        fx.check_clean("3344 lv1");
    }

    /// With no slaves at all there is no plant, and nothing happens.
    #[test]
    fn sum_chemical_plant2_without_plant() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        tu_proc(&mut fx, pc, mob);
        assert!(fx.trace().is_empty());
    }

    fn tu_proc(fx: &mut SkillFixture, pc: ActorKey, mob: ActorKey) {
        crate::group05::active::advance_novice::joker::joker_none::tu::proc(fx, 3344, pc, mob, 1);
    }

    /// security: a new 3343 cast deletes the caster's stale plant (its 3344 link never ran); other slaves stay.
    #[test]
    fn sum_chemical_plant_deletes_stale_plant() {
        let mut fx = SkillFixture::new();
        let bx = slave(&mut fx, 90010037);
        let plant = slave(&mut fx, PLANT_MOB);
        fx.script([1, 1]);
        let (pc, mob) = (fx.pc, fx.mob);
        crate::group05::active::advance_novice::joker::joker_none::tu::proc(&mut fx, 3343, pc, mob, 1);
        assert!(fx.t.w.resolve(plant).is_none());
        assert!(fx.t.w.resolve(bx).is_some());
    }
}
