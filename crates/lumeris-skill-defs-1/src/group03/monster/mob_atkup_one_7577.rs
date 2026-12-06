//! Monster skill 7577: raises the attack of nearby mobs.
//! Registered ids: 7577.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every mob within 500 of the caster (no faction check), then the caster itself; each one without
/// "MobAtkupOne" gets that buff for 60000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut list: Vec<_> =
        area::area(w, s, 500, false).into_iter().filter(|&k| w.resolve(k).is_some_and(|a| a.actor.actor_type() == ActorType::Mob)).collect();
    list.push(s);
    for i in list {
        if !additions::has(w, i, "MobAtkupOne") {
            let b = default_buff(arg.skill.clone(), "MobAtkupOne", 60000, 60000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
            additions::apply(w, i, b);
        }
    }
}

fn add(w: &mut World, a: ActorKey, v: i16) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    for f in [
        &mut s.max_atk1_skill,
        &mut s.max_atk2_skill,
        &mut s.max_atk3_skill,
        &mut s.min_atk1_skill,
        &mut s.min_atk2_skill,
        &mut s.min_atk3_skill,
        &mut s.max_matk_skill,
    ] {
        *f = f.wrapping_add(v);
    }
}

/// +10 on max/min atk 1-3 and on max matk.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, 10);
}

/// Reverts `start` (-10 on the same fields).
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, -10);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn atk(fx: &SkillFixture, k: ActorKey) -> [i16; 8] {
        fx.t.w
            .actor(k)
            .map(|a| {
                let s = &a.status;
                [s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.max_matk_skill, s.min_matk_skill]
            })
            .unwrap_or_default()
    }

    /// A second mob in range and the caster get +10 (min matk untouched) for 60000 ms; PC and partner nothing.
    #[tokio::test(start_paused = true)]
    async fn mob_atkup_one_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let other = mob_at(&mut fx, 10250, 10050);
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([]);
        cast(&mut fx, 7577, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(
            fx.trace(),
            [Tr::Apply { name: "MobAtkupOne".into(), target: other, life: 60000 }, Tr::Apply { name: "MobAtkupOne".into(), target: mob, life: 60000 }]
        );
        assert_eq!(atk(&fx, mob), [10, 10, 10, 10, 10, 10, 10, 0]);
        assert_eq!(atk(&fx, other), [10, 10, 10, 10, 10, 10, 10, 0]);
        assert!(adds(&fx, pc).is_empty() && adds(&fx, partner).is_empty());
        fx.t.advance(60_001).await;
        assert_eq!(atk(&fx, mob), [0; 8]);
        assert_eq!(atk(&fx, other), [0; 8]);
        fx.check_clean("7577");
    }

    /// A mob already holding the buff is skipped (no refresh).
    #[test]
    fn mob_atkup_one_skips_holder() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7577, mob, pc, 1);
        fx.trace();
        cast(&mut fx, 7577, mob, pc, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(atk(&fx, mob)[0], 10);
    }
}
