//! MobStrVitAgiDownOne: lowers the target's STR, AGI and VIT.
//! Registered ids: 7750.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 3] = [
    ("MobStrVitAgiDownOne_str", |s| &mut s.str_skill),
    ("MobStrVitAgiDownOne_agi", |s| &mut s.agi_skill),
    ("MobStrVitAgiDownOne_vit", |s| &mut s.vit_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `can_addition_apply(d, "MobStrVitAgiDownOne", 30)` (the by-name check) → the `MobStrVitAgiDownOne` buff
/// for 24000 ms on `d`. RNG: one `rnd(0, 99)` roll (none on a boss).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // the one roll
    if can_addition_apply(w, s, d, "MobStrVitAgiDownOne", 30) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        let b = default_buff(arg.skill.clone(), "MobStrVitAgiDownOne", 24000, 24000, beh);
        additions::apply(w, d, b);
    }
}

/// str -11, agi -18, vit -12.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = [-11, -18, -12];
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
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn stats(fx: &SkillFixture, k: ActorKey) -> [i16; 3] {
        fx.t.w.actor(k).map(|a| [a.status.str_skill, a.status.agi_skill, a.status.vit_skill]).unwrap_or_default()
    }

    /// Draw 29 < 30: str -11, agi -18, vit -12 for 24000 ms, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn mob_str_vit_agi_down_one_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([29]);
        cast(&mut fx, 7750, pc, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobStrVitAgiDownOne".into(), target: mob, life: 24000 }]);
        assert_eq!(stats(&fx, mob), [-11, -18, -12]);
        fx.t.advance(24_001).await;
        assert_eq!(stats(&fx, mob), [0; 3]);
        fx.check_clean("7750");
    }

    /// A boss target: false without a draw.
    #[test]
    fn mob_str_vit_agi_down_one_boss_no_draw() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        boss(&mut fx, mob);
        fx.script([]);
        cast(&mut fx, 7750, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
