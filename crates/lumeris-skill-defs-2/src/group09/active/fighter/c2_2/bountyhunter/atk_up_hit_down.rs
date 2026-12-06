//! Bounty Hunter skill 2268: raises attack and lowers hit rate.
//! Registered ids: 2268.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 8] = [
    ("AtkUpHitDown_hit_range_down", |s| &mut s.hit_ranged_skill),
    ("AtkUpHitDown_hit_melee_down", |s| &mut s.hit_melee_skill),
    ("AtkUpHitDown_max_atk1_add", |s| &mut s.max_atk1_skill),
    ("AtkUpHitDown_max_atk2_add", |s| &mut s.max_atk2_skill),
    ("AtkUpHitDown_max_atk3_add", |s| &mut s.max_atk3_skill),
    ("AtkUpHitDown_min_atk1_add", |s| &mut s.min_atk1_skill),
    ("AtkUpHitDown_min_atk2_add", |s| &mut s.min_atk2_skill),
    ("AtkUpHitDown_min_atk3_add", |s| &mut s.min_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "AtkUpHitDown" buff on `d` for `(45-5*lv)*1000` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = (45 - 5 * i32::from(lv)) * 1000;
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "AtkUpHitDown", lifetime, lifetime, beh));
}

/// Lowers ranged and melee hit by `hit*(0.3*0.1*lv)` and raises every min/max atk by `atk_bs*(0.15*0.05*lv)`, both
/// in f32 with the constant product first and truncated to i32; sets `MinAtkUp`/`MaxAtkUp` and broadcasts the buffs.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Ok(st) = w.actor(a).map(|x| &x.status) else { return };
    let (hr, hm, max, min) = (f32::from(st.hit_ranged), f32::from(st.hit_melee), f32::from(st.max_atk_bs), f32::from(st.min_atk_bs));
    let (hk, ak) = (0.3f32 * 0.1f32 * lv, 0.15f32 * 0.05f32 * lv);
    let (max_add, min_add) = (cast_i32_f32(max * ak), cast_i32_f32(min * ak));
    let v = [-cast_i32_f32(hr * hk), -cast_i32_f32(hm * hk), max_add, max_add, max_add, min_add, min_add, min_add];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::MinAtkUp, true);
        x.buff.set(BuffFlag::MaxAtkUp, true);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Reverts the stat changes, clears `MinAtkUp`/`MaxAtkUp` and broadcasts the buffs.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::MinAtkUp, false);
        x.buff.set(BuffFlag::MaxAtkUp, false);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 5 on a mob with hit 100/100 and atk_bs 200/100: hit -15 (0.3*0.1*5 = 0.15000001 in f32), atk +7/+3; reverted.
    #[tokio::test(start_paused = true)]
    async fn atk_up_hit_down_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.hit_ranged, a.status.hit_melee, a.status.max_atk_bs, a.status.min_atk_bs) = (100, 100, 200, 100);
        }
        let mut arg = fx.arg(2268, 5, mob, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 5, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| proc(w, mob, mob, &mut arg, 5));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "AtkUpHitDown".into(), target: mob, life: 20000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.hit_ranged_skill, a.status.hit_melee_skill, a.status.max_atk3_skill, a.status.min_atk1_skill, a.buff.test(BuffFlag::MaxAtkUp)));
        assert_eq!(st(&fx), Ok((-15, -15, 7, 3, true)));
        fx.t.advance(20_001).await;
        assert_eq!(st(&fx), Ok((0, 0, 0, 0, false)));
    }
}
