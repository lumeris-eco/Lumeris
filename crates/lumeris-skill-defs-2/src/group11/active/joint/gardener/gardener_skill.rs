//! Gardener skill 2449: Gardener Skill, cuts the plants around the caster.
//! Registered ids: 2449.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::combat::skill_util::check_mob_type;
use lumeris_skill::kit::area;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One fixed attack of 10 with the weapon element on the plant mobs of `area::area(s, 100)`, with no attack target
/// check. RNG: [`fix_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let plants: Vec<ActorKey> = area::area(w, s, 100, false)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob && check_mob_type(&x.actor, "plant")))
        .collect();
    let e = weapon_element(w, s);
    fix_attack_2(w, s, &plants, arg, e, 10.0);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::{MobData, MobType};

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// Only the plant next to the caster is hit (fixed 10).
    #[test]
    fn gardener_skill_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let (x, y) = fx.t.w.actor(pc).map(|a| (a.x, a.y)).unwrap_or_default();
        mob_data_at(&mut fx, MobData { mob_type: MobType::PLANT, ..MobData::default() }, x + 50, y);
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        assert_eq!(cast(&mut fx, 2449, pc, pc, 1).0, 0);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Fix { dmg: 10 }), "{tr:?}");
    }
}
