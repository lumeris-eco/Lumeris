//! Trader pet follow-up skill: provocation.
//! Registered ids: 6409.

use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: `attract_mob(s, d)` with hate 1000. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    attract_mob(w, s, d, 1000);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::Tr;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn pet_provocation_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        proc(&mut fx, 6409, pa, mob, 1);
        assert!(fx.rng_args().is_empty());
        let tr = fx.trace();
        assert!(tr.iter().all(|t| matches!(t, Tr::Hate { mob: m, src, v: 1000 } if *m == mob && *src == pa)), "{tr:?}");
        fx.check_clean("6409 lv1");
    }
}
