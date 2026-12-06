//! Trader pet follow-up skill: casts one random self buff (6404, 6405 or 6406).
//! Registered ids: 6401.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

const SKILL_IDS: [u32; 3] = [6404, 6405, 6406];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: queues an auto-cast of a random `SKILL_IDS` entry at `lv`.
/// RNG: one `rnd(0, 2)` draw (inclusive, so all three ids can come up).
pub fn proc(w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the one draw
    let i = w.rnd(0, 2);
    let Some(&id) = usize::try_from(i).ok().and_then(|i| SKILL_IDS.get(i)) else { return };
    arg.auto_cast.push(create_auto_cast_info(id, lv, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Draw 2 picks 6406 (`rnd(0, 2)` includes both bounds).
    #[test]
    fn pet_hum_customary_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([2]);
        let (pa, mob) = (fx.partner, fx.mob);
        let arg = proc(&mut fx, 6401, pa, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 2)]);
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.level)).collect::<Vec<_>>(), [(6406, 1)]);
        assert!(fx.trace().is_empty());
        fx.check_clean("6401 lv1");
    }
}
