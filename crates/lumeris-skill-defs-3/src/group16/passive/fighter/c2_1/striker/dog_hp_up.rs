//! Striker skill 6350: max HP boost for the caster's animal pet.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::{cast_i32_u32, cast_u32, cast_u32_f32};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level, pet_of};

const HP_ADD_RATE: [f32; 6] = [0.0, 6.0, 6.0, 8.0, 8.0, 10.0];
const KEY: &str = "DogHpUp_MaxHP";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a pet, applies the passive "DogHpUp" on the pet, active only when it is an ANIMAL type. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((pet, animal)) = pet_of(w, s, "ANIMAL") else { return };
    apply_passive(w, pet, arg, "DogHpUp", animal, start, end);
}

/// `max * (1 + rate[lv])` in f32, truncated to u32: ×7/×7/×9/×9/×11, not a percentage.
// intentional: the table is applied as a multiplier, and the client's pet HP bar shows that value; reading it as
// `rate / 100` would change the skill's balance, so it stays a multiplier
fn boosted(max: u32, lv: u8) -> Option<u32> {
    let rate = HP_ADD_RATE.get(usize::from(lv))?;
    Some(cast_u32_f32(max as f32 * (1.0 + rate)))
}

/// Stores the current MaxHP under "DogHpUp_MaxHP", sets MaxHP to `boosted`, then sends `HpmpspUpdate` to the pet's
/// viewers.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    // a level past the table leaves MaxHP unchanged
    let Some(new) = boosted(x.max_hp, level(c)) else { return };
    c.set_var(KEY, cast_i32_u32(x.max_hp));
    x.max_hp = new;
    broadcast(w, EventType::HpmpspUpdate, None, a, true);
}

/// Takes back exactly what `start` added (`boosted - original`), then sends `HpmpspUpdate`.
// security: removing only the added amount keeps repeated refreshes from compounding the pet's MaxHP without bound
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let orig = cast_u32(c.var(KEY));
    let Some(new) = boosted(orig, level(c)) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    x.max_hp = x.max_hp.saturating_sub(new.saturating_sub(orig));
    broadcast(w, EventType::HpmpspUpdate, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, run};

    fn max_hp(fx: &SkillFixture, k: ActorKey) -> Option<u32> {
        fx.t.w.actor(k).map(|a| a.max_hp).ok()
    }

    /// ANIMAL pet, MaxHP 100: lv 1 → 700 (×7), lv 5 → 1100 (×11). No pet: nothing.
    #[test]
    fn dog_hp_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 6350, pc, pc, 1);
        assert!(fx.trace().is_empty());
        let pet = add_pet(&mut fx, MobType::ANIMAL, 100);
        run(&mut fx, 6350, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DogHpUp".into(), target: pet, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(max_hp(&fx, pet), Some(700));
        fx.check_clean("6350");
        assert_eq!(boosted(100, 5), Some(1100));
        assert_eq!(boosted(100, 3), Some(900));
    }

    /// A re-proc (same-name replace) does not multiply the boosted value again: it stays at ×7 and removal restores
    /// 100.
    #[test]
    fn dog_hp_up_does_not_compound() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let pet = add_pet(&mut fx, MobType::ANIMAL, 100);
        for _ in 0..3 {
            run(&mut fx, 6350, pc, pc, 1);
            assert_eq!(max_hp(&fx, pet), Some(700));
        }
        additions::remove(&mut fx.t.w, pet, "DogHpUp");
        assert_eq!(max_hp(&fx, pet), Some(100));
    }
}
