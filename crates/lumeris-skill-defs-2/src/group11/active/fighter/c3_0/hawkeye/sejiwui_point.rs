//! Hawkeye skill 2530: Sejiwui Point, a hit and critical buff for every PC around the caster.
//! Registered ids: 2530.

use std::any::Any;

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, concrete::default_buff};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::{area, var_stat};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every online PC of `area::area(s, 400, true)` (the caster included, no party or enemy filter) gets the default
/// buff "SejiwuiPoint" for `30000 * level` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 30000 * i32::from(lv);
    for act in area::area(w, s, 400, true) {
        if w.pc(act).is_ok_and(|p| p.online) {
            let mut b = default_buff(arg.skill.clone(), "SejiwuiPoint", life);
            b.beh.push(Box::new(Sejiwui { caster: s }));
            additions::apply(w, act, b);
        }
    }
}

/// The start/end handlers; the caster is carried on each buff.
struct Sejiwui {
    caster: ActorKey,
}

impl Behavior for Sejiwui {
    /// `hit_melee_skill += (hit_melee * 0.02 * lv) as i32`, `cri_skill += 15 + 2 * lv` (caster) or `3 * lv`
    /// (others); raises SearchWeakPoint3RD and broadcasts BUFF_CHANGE.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let lv = i32::from(c.skill.as_ref().map_or(0, |k| k.level));
        let hit_melee = w.resolve(a).map_or(0, |x| x.actor.status.hit_melee);
        let hit = cast_i32_f32(f32::from(hit_melee) * 0.02f32 * lv as f32);
        let cri = if a == self.caster { 15 + 2 * lv } else { 3 * lv };
        var_stat::start(w, a, c, &[("SejiwuiPoint_hit", |s| &mut s.hit_melee_skill, hit), ("SejiwuiPoint_cri", |s| &mut s.cri_skill, cri)]);
        set_flag(w, a, BuffFlag::SearchWeakPoint3RD, true);
        bc_to(w, a, true);
    }

    /// Reverts both bonuses, clears SearchWeakPoint3RD and broadcasts BUFF_CHANGE.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        var_stat::end(w, a, c, &[("SejiwuiPoint_hit", |s| &mut s.hit_melee_skill), ("SejiwuiPoint_cri", |s| &mut s.cri_skill)]);
        set_flag(w, a, BuffFlag::SearchWeakPoint3RD, false);
        bc_to(w, a, true);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// lv 2 on the caster: cri +19, the flag on, 60 s; all of it reverts at the end.
    #[tokio::test(start_paused = true)]
    async fn sejiwui_point_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2530, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SejiwuiPoint".into(), target: pc, life: 60000 }]);
        assert_eq!(additions::variable(&fx.t.w, pc, "SejiwuiPoint", "SejiwuiPoint_cri"), Some(19));
        assert!(flag(&fx, pc, BuffFlag::SearchWeakPoint3RD));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.cri_skill), Ok(0));
        assert!(!flag(&fx, pc, BuffFlag::SearchWeakPoint3RD));
    }

    /// Mobs in the area get nothing; another caster's buff gives `3 * lv` cri.
    #[test]
    fn sejiwui_point_other_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2530, mob, mob, 3);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SejiwuiPoint".into(), target: pc, life: 90000 }]);
        assert_eq!(additions::variable(&fx.t.w, pc, "SejiwuiPoint", "SejiwuiPoint_cri"), Some(9));
    }
}
