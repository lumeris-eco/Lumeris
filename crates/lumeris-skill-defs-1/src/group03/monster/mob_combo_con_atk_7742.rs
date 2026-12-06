//! Monster skill 7742: queues six follow-up melee hits.
//! Registered ids: 7742.

use lumeris_skill::prelude::*;

use crate::group03::monster::mob_combo_con_shot_7740::combo;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues six auto-casts of skill 7743. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    combo(arg, 7743, lv);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_combo_con_atk_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        let arg = cast(&mut fx, 7742, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        let got: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay, a.x, a.y)).collect();
        assert_eq!(got, [(7743, 1, 700, 0xFF, 0xFF); 6]);
        fx.check_clean("7742");
    }
}
