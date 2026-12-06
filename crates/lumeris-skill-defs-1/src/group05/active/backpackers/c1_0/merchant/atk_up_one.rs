//! Merchant skill 2173: attack and magic attack buff.
//! Registered ids: 2173.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const MAX_ATK: [i32; 6] = [0, 2, 4, 6, 8, 10];
const MIN_ATK: [i32; 6] = [0, 5, 8, 12, 17, 23];
// one table serves both magic attack keys; the max and min values are the same
const MIN_MATK: [i32; 6] = [0, 1, 2, 3, 4, 5];

const FIELDS: [(&str, var_stat::Field); 8] = [
    ("AtkUpOne_max_atk1", |s| &mut s.max_atk1_skill),
    ("AtkUpOne_max_atk2", |s| &mut s.max_atk2_skill),
    ("AtkUpOne_max_atk3", |s| &mut s.max_atk3_skill),
    ("AtkUpOne_min_atk1", |s| &mut s.min_atk1_skill),
    ("AtkUpOne_min_atk2", |s| &mut s.min_atk2_skill),
    ("AtkUpOne_min_atk3", |s| &mut s.min_atk3_skill),
    ("AtkUpOne_max_matk", |s| &mut s.max_matk_skill),
    ("AtkUpOne_min_matk", |s| &mut s.min_matk_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "AtkUpOne" buff on `d` for `80000 - 2000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 80000 - 2000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "AtkUpOne", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Adds the level's attack values (level of the buff's skill) and stores them on the addition.
// a level outside 0..=5 adds nothing
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |s| s.level));
    let (Some(&max), Some(&min), Some(&matk)) = (MAX_ATK.get(lv), MIN_ATK.get(lv), MIN_MATK.get(lv)) else { return };
    let v = [max, max, max, min, min, min, matk, matk];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the stored values.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 2173).expect("2173 registered")
    }

    fn atk(fx: &SkillFixture, k: ActorKey) -> [i16; 8] {
        let s = &fx.t.w.actor(k).expect("actor").status;
        [s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.max_matk_skill, s.min_matk_skill]
    }

    /// lv 5 on the PC: buff 70000 ms; max_atk +10, min_atk +23, matk +5; no draw; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn atk_up_one_lv5_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mut arg = fx.arg(2173, 5, fx.pc, fx.pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 5, ..arg.skill.unwrap_or_default() });
        let (pc, e) = (fx.pc, entry());
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 5));
        assert_eq!(fx.trace(), [Tr::Apply { name: "AtkUpOne".into(), target: pc, life: 70000 }]);
        assert!(fx.rng_args().is_empty());
        let before = [0i16; 8];
        let up = atk(&fx, pc);
        assert_eq!(up.map(|v| v - before[0]), [10, 10, 10, 23, 23, 23, 5, 5]);
        fx.t.advance(70_001).await;
        assert!(!additions::has(&fx.t.w, pc, "AtkUpOne"));
        assert_eq!(atk(&fx, pc), before);
        fx.check_clean("2173 lv5");
    }
}
