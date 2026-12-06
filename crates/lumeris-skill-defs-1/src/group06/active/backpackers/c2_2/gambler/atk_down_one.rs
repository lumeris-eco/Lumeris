//! Gambler skill: lowers one target's attack.
//! Registered ids: 2348.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 6] = [
    ("AtkDownOne_max_atk1", |s| &mut s.max_atk1_skill),
    ("AtkDownOne_max_atk2", |s| &mut s.max_atk2_skill),
    ("AtkDownOne_max_atk3", |s| &mut s.max_atk3_skill),
    ("AtkDownOne_min_atk1", |s| &mut s.min_atk1_skill),
    ("AtkDownOne_min_atk2", |s| &mut s.min_atk2_skill),
    ("AtkDownOne_min_atk3", |s| &mut s.min_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0, 99) < 20 + 10 * lv` puts the "AtkDownOne" buff on `d` for `70000 - 10000 * lv` ms.
/// RNG: one `rnd(0, 99)` draw (no `can_addition_apply`, no boss or resist check).
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 70000 - 10000 * i32::from(lv);
    let rate = 20 + 10 * i32::from(lv);
    if w.rnd(0, 99) < rate {
        // the roll passed
        let b = default_buff(arg.skill.clone(), "AtkDownOne", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
        additions::apply(w, d, b);
    }
}

/// `-(atk_bs * (0.1 + 0.1 * lv)) as i32` on max/min atk 1-3.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |s| s.level);
    let p = 0.1f32 + 0.1f32 * f32::from(lv);
    let Some((max, min)) = w.resolve(a).map(|m| (f32::from(m.actor.status.max_atk_bs), f32::from(m.actor.status.min_atk_bs))) else { return };
    let (max, min) = (cast_i32_f32(max * p).wrapping_neg(), cast_i32_f32(min * p).wrapping_neg());
    let v = [max, max, max, min, min, min];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the penalties back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    fn atk(fx: &SkillFixture) -> [i16; 6] {
        let s = &fx.t.w.actor(fx.mob).expect("mob").status;
        [s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill]
    }

    /// lv 1: rate 30, draw 29 applies "AtkDownOne" for 60000 ms; max_atk_bs 100 → -20, min_atk_bs 50 → -10;
    /// reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn atk_down_one_lv1_trace() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk_bs = 100;
            a.status.min_atk_bs = 50;
        }
        fx.script([29]);
        let e = entry(2348);
        let mut arg = fx.arg(2348, 1, fx.pc, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 1, ..arg.skill.unwrap_or_default() });
        let pc = fx.pc;
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AtkDownOne".into(), target: mob, life: 60000 }]);
        assert_eq!(atk(&fx), [-20, -20, -20, -10, -10, -10]);
        fx.t.advance(60_001).await;
        assert_eq!(atk(&fx), [0; 6]);
        fx.check_clean("2348");
    }

    /// Draw 30 is not below rate 30: nothing.
    #[test]
    fn atk_down_one_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script([30]);
        fx.cast(entry(2348), fx.pc, fx.mob, 1);
        fx.rng_args();
        assert!(fx.trace().is_empty());
    }
}
