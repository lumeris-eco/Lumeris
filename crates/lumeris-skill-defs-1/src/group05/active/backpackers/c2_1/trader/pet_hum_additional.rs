//! Trader pet follow-up skill: picks the pet attack for the skill level.
//! Registered ids: 6403.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

const SKILL_IDS: [u32; 6] = [0, 6407, 6408, 6409, 6410, 6411];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: queues an auto-cast of `SKILL_IDS[lv]` (6407..6411) at `lv`. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&id) = SKILL_IDS.get(usize::from(lv)) else { return };
    arg.auto_cast.push(create_auto_cast_info(id, lv, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn pet_hum_additional_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        let arg = proc(&mut fx, 6403, pa, mob, 2);
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.level)).collect::<Vec<_>>(), [(6408, 2)]);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("6403 lv2");
    }
}
