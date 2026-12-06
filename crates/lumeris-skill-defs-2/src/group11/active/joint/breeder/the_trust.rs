//! Breeder skill 2442: The Trust, the pet plays a random motion.
//! Registered ids: 2442.

use lumeris_db::global::MotionType;
use lumeris_map_core::combat::skill_util::{get_pet, npc_motion};
use lumeris_skill::prelude::*;

const ACTIONS: [MotionType; 6] = [MotionType::BREAK, MotionType::JOY, MotionType::RELAX, MotionType::STAND, MotionType::NONE, MotionType::DOGEZA];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a pet, `npc_motion(pet, ACTIONS[rnd(0, 5)])` (a chat motion to the PCs within 10000 of the pet).
/// RNG: one draw `rnd(0, 5)`.
// `w.rnd(a, b)` is inclusive, so DOGEZA (index 5) is reachable
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(pet) = get_pet(w, s) else { return };
    // the only draw
    let i = w.rnd(0, 5);
    let m = usize::try_from(i).ok().and_then(|i| ACTIONS.get(i)).copied().unwrap_or(MotionType::NONE);
    npc_motion(w, pet, m);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobData;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;


    /// No pet: no draw; with a pet: one `(0, 5)` draw, 5 (DOGEZA) accepted.
    #[test]
    fn the_trust_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2442, pc, pc, 1).0, 0);
        assert!(fx.rng_args().is_empty());
        pet(&mut fx, MobData::default());
        fx.script([5]);
        proc_only(&mut fx, 2442, pc, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 5)]);
    }
}
