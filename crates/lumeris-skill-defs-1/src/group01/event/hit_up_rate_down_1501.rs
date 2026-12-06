//! Event skill 1501: hit up.
//! Registered ids: 1501.

use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive; despite the name there is no rate-down. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_passive_skill(arg.skill.clone(), "HitUpRateDown", true);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

fn add(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.hit_ranged_skill = x.status.hit_ranged_skill.wrapping_add(v);
        x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_add(v);
    }
}

/// Melee and ranged hit +15.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, 15);
}

/// Melee and ranged hit -15.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, -15);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn hit_up_rate_down_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 1501).expect("1501 registered");
        let pc = fx.pc;
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "HitUpRateDown".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let hits = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.hit_ranged_skill, a.status.hit_melee_skill));
        assert_eq!(hits(&fx), Ok((15, 15)));
        additions::remove(fx.w(), pc, "HitUpRateDown");
        assert_eq!(hits(&fx), Ok((0, 0)));
        fx.check_clean("1501");
    }
}
