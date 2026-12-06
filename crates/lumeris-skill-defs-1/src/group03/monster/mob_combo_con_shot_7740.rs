//! Monster skill 7740: queues six follow-up shots.
//! Registered ids: 7740.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// The body shared with skill 7742: six `create_auto_cast_info(id, level, 700)` entries appended to `auto_cast`.
pub(crate) fn combo(arg: &mut SkillArg, id: u32, lv: u8) {
    for _ in 0..6 {
        arg.auto_cast.push(create_auto_cast_info(id, lv, 700, 0xFF, 0xFF));
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues six auto-casts of skill 7741. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    combo(arg, 7741, lv);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_combo_con_shot_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        let arg = cast(&mut fx, 7740, mob, pc, 3);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        let got: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay, a.x, a.y)).collect();
        assert_eq!(got, [(7741, 3, 700, 0xFF, 0xFF); 6]);
        fx.check_clean("7740");
    }
}
