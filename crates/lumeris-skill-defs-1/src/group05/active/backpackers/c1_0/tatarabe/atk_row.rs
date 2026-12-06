//! Tatarabe skill 2185: lowers a monster's attack.
//! Registered ids: 2185.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 6] = [
    ("AtkRow_max_atk1_add", |s| &mut s.max_atk1_skill),
    ("AtkRow_max_atk2_add", |s| &mut s.max_atk2_skill),
    ("AtkRow_max_atk3_add", |s| &mut s.max_atk3_skill),
    ("AtkRow_min_atk1_add", |s| &mut s.min_atk1_skill),
    ("AtkRow_min_atk2_add", |s| &mut s.min_atk2_skill),
    ("AtkRow_min_atk3_add", |s| &mut s.min_atk3_skill),
];

/// A PC target → -12, else 0.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.and_then(|d| w.resolve(d)).is_some_and(|m| m.actor.actor_type() == ActorType::Pc) { -12 } else { 0 }
}

/// Puts the "AtkRow" buff on `d` for `70000 - 10000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 70000 - 10000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "AtkRow", lifetime, lifetime, beh));
}

/// Max and min atk 1-3 each get `-(atk_bs * 0.1 * lv)` (truncated to i32), stored on the addition.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let f = 0.1f32 * f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let max = -cast_i32_f32(f32::from(st.max_atk_bs) * f);
    let min = -cast_i32_f32(f32::from(st.min_atk_bs) * f);
    let list: Vec<_> = FIELDS.iter().zip([max, max, max, min, min, min]).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the stored values: each max field from its max delta, each min field from its min delta, so no stat is
/// left changed.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    fn atk(fx: &SkillFixture, k: lumeris_db::ids::ActorKey) -> (i16, i16) {
        let st = status(fx, k);
        (st.max_atk1_skill, st.min_atk1_skill)
    }

    /// lv 2 on the mob (atk_bs 100/50): "AtkRow" for 50000 ms, max -20, min -10.
    #[test]
    fn atk_row_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk_bs = 100;
            a.status.min_atk_bs = 50;
        }
        assert_eq!(cast(&mut fx, 2185, pc, mob, 2).0, 0);
        assert_eq!(fx.trace(), [apply("AtkRow", mob, 50000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(atk(&fx, mob), (-20, -10));
        fx.check_clean("2185 lv2");
    }

    /// The end restores both max and min atk.
    #[tokio::test(start_paused = true)]
    async fn atk_row_end_restores_max_and_min() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk_bs = 100;
            a.status.min_atk_bs = 50;
        }
        cast(&mut fx, 2185, pc, mob, 1);
        fx.t.advance(60_001).await;
        assert_eq!(atk(&fx, mob), (0, 0));
    }

    /// A PC target: -12.
    #[test]
    fn atk_row_try_cast_pc_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2185, pc, pc, 1).0, -12);
    }
}
