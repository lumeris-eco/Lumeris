//! Dark Stalker skill 958: attack and defence bonus on a dark field.

use lumeris_map_core::combat::damage::element::field_cell;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 6] = [
    ("DarkProtect_min_atk1", |s| &mut s.min_atk1_skill),
    ("DarkProtect_min_atk2", |s| &mut s.min_atk2_skill),
    ("DarkProtect_min_atk3", |s| &mut s.min_atk3_skill),
    ("DarkProtect_min_matk", |s| &mut s.min_matk_skill),
    ("DarkProtect_def_add", |s| &mut s.def_add_skill),
    ("DarkProtect_mdef_add", |s| &mut s.mdef_add_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The dark field value at `(x, y)` on the caster's map is above 0; false without a map or outside it.
fn dark(w: &World, s: ActorKey, x: u8, y: u8) -> bool {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return false };
    field_cell(w, map_id, x, y, Element::Dark).is_some_and(|v| v > 0)
}

/// Applies the passive "DarkProtect" on the caster, active only when the dark field value at `(arg.x, arg.y)` is
/// above 0. RNG: none.
// intentional: `cast_passive_skills` passes x = y = 0, so this tests cell (0,0), not the PC's cell
// (gameplay-visible)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = dark(w, s, arg.x, arg.y);
    apply_passive(w, s, arg, "DarkProtect", active, start, end);
}

/// `5 + 3 * lv` on min_atk1-3 and min_matk, `5 + 2 * lv` on def_add and mdef_add.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 4 { 5 + 3 * lv } else { 5 + 2 * lv })).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced};

    #[test]
    fn dark_protect_trace() {
        let fx = SkillFixture::new();
        let on = dark(&fx.t.w, fx.pc, 0, 0);
        traced(&mut SkillFixture::new(), 958, 2, "DarkProtect", on);
        let f = |s: &lumeris_db::status::Status| {
            [s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.min_matk_skill, s.def_add_skill, s.mdef_add_skill]
        };
        round_trip(958, 2, "DarkProtect", (start, end), f, [11, 11, 11, 11, 9, 9]);
    }

    /// The cell tested is `(arg.x, arg.y)` = (0,0) from `cast_passive_skills`, whatever the PC's position.
    #[test]
    fn dark_protect_tests_cell_zero() {
        let fx = SkillFixture::new();
        let (x, y) = fx.t.w.actor(fx.pc).map(|a| (a.x, a.y)).expect("pc");
        assert_ne!((x, y), (0, 0));
        let mut arg = SkillArg::default();
        assert_eq!((arg.x, arg.y), (0, 0));
        arg.skill = crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::skill(958, 1);
        let mut fx = fx;
        let pc = fx.pc;
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        let want = dark(&fx.t.w, pc, 0, 0);
        assert_eq!(lumeris_map_core::combat::additions::get(&fx.t.w, pc, "DarkProtect").map(|b| b.core.activated), Some(want));
    }
}
