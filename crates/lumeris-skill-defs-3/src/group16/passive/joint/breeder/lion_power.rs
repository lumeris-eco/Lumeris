//! Breeder skill 1002: Lion Power, max HP boost for the caster's pet.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::{cast_i32_f32, cast_u32};
use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::Attached;

const KEY: &str = "Encouragement_MaxHP";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a pet, applies the always-active passive "LionPower" attached to the pet but stored on the caster (its
/// handlers act on the pet). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(pet) = get_pet(w, s) else { return };
    let mut b = default_passive_skill(arg.skill.clone(), "LionPower", true);
    b.core.attached = Some(pet);
    b.beh.push(Box::new(Attached { actor: pet, start, end }));
    additions::apply(w, s, b);
}

/// Pet MaxHP `+= MaxHP * 0.1` (f32, truncated), with the added amount stored as "Encouragement_MaxHP".
fn start(w: &mut World, pet: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(pet) else { return };
    let v = cast_i32_f32(x.max_hp as f32 * 0.1f32);
    c.set_var(KEY, v);
    x.max_hp = x.max_hp.wrapping_add(cast_u32(v));
}

/// Takes the stored amount back from the pet's MaxHP.
// security: removing exactly the stored delta keeps repeated refreshes from compounding the pet's MaxHP, and leaves
// hit_melee alone
fn end(w: &mut World, pet: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(pet) {
        x.max_hp = x.max_hp.saturating_sub(cast_u32(c.var(KEY)));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, run, st, traced};

    fn max_hp(fx: &SkillFixture, k: ActorKey) -> Option<u32> {
        fx.t.w.actor(k).map(|a| a.max_hp).ok()
    }

    /// Pet MaxHP 1234 → +123, stored on the PC. No pet: nothing.
    #[test]
    fn lion_power_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 1002, pc, pc, 1);
        assert!(fx.trace().is_empty());
        let pet = add_pet(&mut fx, MobType::ANIMAL, 1234);
        traced(&mut fx, 1002, 1, "LionPower", true);
        assert_eq!(max_hp(&fx, pet), Some(1357));
        assert!(!additions::has(&fx.t.w, pet, "LionPower"));
    }

    /// Three refreshes stay at +10% of the original, the pet's hit_melee is untouched, removal restores MaxHP.
    #[test]
    fn lion_power_does_not_compound() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let pet = add_pet(&mut fx, MobType::ANIMAL, 5000);
        for _ in 0..3 {
            run(&mut fx, 1002, pc, pc, 1);
            assert_eq!(max_hp(&fx, pet), Some(5500));
        }
        assert_eq!(st(&fx, pet).hit_melee_skill, 0);
        additions::remove(&mut fx.t.w, pc, "LionPower");
        assert_eq!(max_hp(&fx, pet), Some(5000));
    }

    /// The addition's actor is the pet: start and end run no `calc_status` on the PC (a stale PC MaxHP survives).
    #[test]
    fn lion_power_no_pc_calc_status() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        add_pet(&mut fx, MobType::ANIMAL, 5000);
        fx.t.w.actor_mut(pc).expect("pc").max_hp = 4321;
        run(&mut fx, 1002, pc, pc, 1);
        additions::remove(&mut fx.t.w, pc, "LionPower");
        assert_eq!(max_hp(&fx, pc), Some(4321));
    }
}
