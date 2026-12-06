//! Hawkeye skill 3357: HIT Communion, a party hit-rate buff.
//! Registered ids: 3357.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, communion_proc, flag};

/// Needs a party; see `communion_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// The shared communion proc with the non-zero party id test, buff `"HITCommunion"`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    communion_proc(w, s, arg, "HITCommunion", true, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
}

/// Adds `100 + 20 * lv_index` to melee and ranged hit, raises HitUp3RD and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 100 + 20 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("HITCommunion", v);
    add(w, a, |s| &mut s.hit_melee_skill, v);
    add(w, a, |s| &mut s.hit_ranged_skill, v);
    flag(w, a, BuffFlag::HitUp3RD, true);
    bc(w, a, true);
}

/// Reverts both hit bonuses, clears HitUp3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("HITCommunion").wrapping_neg();
    add(w, a, |s| &mut s.hit_melee_skill, v);
    add(w, a, |s| &mut s.hit_ranged_skill, v);
    flag(w, a, BuffFlag::HitUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{entry, party, with_level};

    #[test]
    fn hit_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3357), fx.pc, fx.pc, 1), -12);
    }

    /// lv 5: hit +200 melee and ranged, reverted on removal.
    #[test]
    fn hit_communion_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        let mut arg = with_level(&fx, 3357, 5, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 5));
        assert_eq!(fx.trace(), [Tr::Apply { name: "HITCommunion".into(), target: pc, life: 600_000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.hit_melee_skill, a.status.hit_ranged_skill));
        assert_eq!(st(&fx), Ok((200, 200)));
        additions::remove(&mut fx.t.w, pc, "HITCommunion");
        assert_eq!(st(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
    }
}
