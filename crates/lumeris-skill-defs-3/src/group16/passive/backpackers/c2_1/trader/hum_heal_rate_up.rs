//! Human heal rate up (Trader passive): raises the HP recovery of a human pet.
//! Registered ids: 6450.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level, pet_of};

const HUM_HEAL_RATE_UPS: [i16; 6] = [0, 14, 16, 20, 25, 33];
const KEY: &str = "PetAtkupSelf_aspd";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A HUMAN pet gets the always-active passive "HumHealRateUp"; otherwise nothing. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((pet, true)) = pet_of(w, s, "HUMAN") else { return };
    apply_passive(w, pet, arg, "HumHealRateUp", true, start, end);
}

/// Stores `v = HUM_HEAL_RATE_UPS[lv]` under the `"PetAtkupSelf_aspd"` key and adds it to hp_recover_skill.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level past the table ends the handler here and adds nothing
    let Some(&v) = HUM_HEAL_RATE_UPS.get(usize::from(level(c))) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    c.set_var(KEY, i32::from(v));
    x.status.hp_recover_skill = x.status.hp_recover_skill.wrapping_add(v);
}

/// Takes the stored value back from hp_recover_skill; `aspd_skill` is never touched.
// the same field as `start`, so refreshes never let the pet's hp_recover grow or its aspd drift down
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.hp_recover_skill = x.status.hp_recover_skill.wrapping_sub(cast_i16(c.var(KEY)));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, run, st};

    /// HUMAN pet, lv 3: pet hp_recover_skill +20. A non-HUMAN pet: nothing.
    #[test]
    fn hum_heal_rate_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        add_pet(&mut fx, MobType::ANIMAL, 100);
        run(&mut fx, 6450, pc, pc, 3);
        assert!(fx.trace().is_empty());
        let pet = add_pet(&mut fx, MobType::HUMAN_BOSS, 100);
        run(&mut fx, 6450, pc, pc, 3);
        assert_eq!(fx.trace(), [Tr::Apply { name: "HumHealRateUp".into(), target: pet, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pet).hp_recover_skill, 20);
        fx.check_clean("6450");
    }

    /// Refreshes neither grow hp_recover nor lower aspd; removal restores both.
    #[test]
    fn hum_heal_rate_up_end_restores_hp_recover() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let pet = add_pet(&mut fx, MobType::HUMAN, 100);
        for _ in 0..3 {
            run(&mut fx, 6450, pc, pc, 5);
        }
        assert_eq!((st(&fx, pet).hp_recover_skill, st(&fx, pet).aspd_skill), (33, 0));
        additions::remove(&mut fx.t.w, pet, "HumHealRateUp");
        assert_eq!((st(&fx, pet).hp_recover_skill, st(&fx, pet).aspd_skill), (0, 0));
    }
}
