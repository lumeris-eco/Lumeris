//! Monster skill 7649: a single-target attack buff.
//! Registered ids: 7649.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 3] = [
    ("MobCircleAtkup_max_atk1", |s| &mut s.max_atk1_skill),
    ("MobCircleAtkup_max_atk2", |s| &mut s.max_atk2_skill),
    ("MobCircleAtkup_max_atk3", |s| &mut s.max_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 10000 ms "MobCircleAtkup" buff on `d`. RNG: none.
// intentional: a single-target buff despite "Circle" in its name
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MobCircleAtkup", 10000, 10000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Adds `max_atk_bs * 0.02`, truncated to i32, to each `max_atk1/2/3_skill`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor(a) else { return };
    let v = cast_i32_f32(f32::from(x.status.max_atk_bs) * 0.02f32);
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the amounts `start` recorded.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn atk(fx: &SkillFixture, k: ActorKey) -> [i16; 3] {
        fx.t.w.actor(k).map(|a| [a.status.max_atk1_skill, a.status.max_atk2_skill, a.status.max_atk3_skill]).unwrap_or_default()
    }

    /// Mob with max_atk_bs 500: +10 on the three max atk fields for 10000 ms, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn mob_circle_atkup_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk_bs = 500;
        }
        fx.script([]);
        cast(&mut fx, 7649, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobCircleAtkup".into(), target: mob, life: 10000 }]);
        assert_eq!(atk(&fx, mob), [10; 3]);
        fx.t.advance(10_001).await;
        assert_eq!(atk(&fx, mob), [0; 3]);
        fx.check_clean("7649");
    }
}
