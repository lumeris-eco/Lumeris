//! Vates skill Healing: a holy heal that damages undead mobs.
//! Registered ids: 3054, 9155, 9162.
//!
//! Also `heal_try_cast`, the cast check shared with Small Healing.

use lumeris_db::global::ActorType;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::mob_ai;
use lumeris_skill::prelude::*;

const FACTORS: [f32; 7] = [0.0, -1.0, -1.7, -2.3, -2.7, -3.0, -100.0];

/// The heal cast check: -7 while the caster has `"Spell"`, -14 on a Symbol mob.
pub(crate) fn heal_try_cast(w: &World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    if additions::has(w, s, "Spell") {
        return -7;
    }
    let symbol = d.is_some_and(|d| {
        w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) && mob_ai::obj(w, d).is_some_and(|o| o.has(ai_flag::SYMBOL))
    });
    if symbol { -14 } else { 0 }
}

/// See `heal_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    heal_try_cast(w, s, d)
}

/// Factor `FACTORS[lv] + cardinal_rank` (negative heals); an undead mob takes `-FACTORS[lv]` as damage, without
/// the Cardinal bonus. Holy, defence ignored. RNG: the magic-attack draws.
// a level above 6 has no factor; nothing happens
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&base) = FACTORS.get(usize::from(lv)) else { return };
    let mut factor = base + w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob && a.actor.status.undead) {
        factor = -base;
    }
    magic_attack_4(w, s, d, arg, DefType::IgnoreAll, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// lv 2 on self: a -1.7 heal.
    #[test]
    fn healing_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3054, pc, pc, 2).0, 0);
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.7 }));
    }

    /// An undead mob takes `+1.7`.
    #[test]
    fn healing_undead_damages() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.undead = true;
        }
        proc_only(&mut fx, 3054, pc, mob, 2);
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: 1.7 }));
    }

    #[test]
    fn healing_try_cast_spell_blocks() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3054, pc, Some(pc), 1), 0);
        fx.t.step(|w| additions::apply(w, pc, additions::concrete::default_buff(None, "Spell", 1000)));
        assert_eq!(try_only(&mut fx, 3054, pc, Some(pc), 1), -7);
    }

    /// Level 7 has no factor; nothing happens.
    #[test]
    fn healing_lv7_aborts() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 3054, pc, pc, 7);
        assert!(fx.trace().is_empty());
    }

    /// The event ids 9155 and 9162 run the same heal.
    #[test]
    fn healing_event_ids() {
        for id in [9155, 9162] {
            let mut fx = SkillFixture::new();
            fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
            let pc = fx.pc;
            assert_eq!(cast(&mut fx, id, pc, pc, 1).0, 0);
            assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -1.0 }), "{id}");
        }
    }
}
