//! Bounty Hunter skill 2269: raises defence and lowers avoid.
//! Registered ids: 2269.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 4] = [
    ("DefUpAvoDown_avo_range_down", |s| &mut s.avoid_ranged_skill),
    ("DefUpAvoDown_avo_melee_down", |s| &mut s.avoid_melee_skill),
    ("DefUpAvoDown_def_add_add", |s| &mut s.def_add_skill),
    ("DefUpAvoDown_def_add", |s| &mut s.def_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "DefUpAvoDown" buff on `d` for `(45-5*lv)*1000` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = (45 - 5 * i32::from(lv)) * 1000;
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "DefUpAvoDown", lifetime, lifetime, beh));
}

/// Lowers ranged and melee avoid by `avoid*0.1*lv` and raises `def_add` and `def` by `x*(0.1+0.1*lv)`, all in f32
/// truncated to i32; sets `DefUp`/`DefRateUp` and broadcasts the buffs.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Ok(st) = w.actor(a).map(|x| &x.status) else { return };
    let k = 0.1f32 + 0.1f32 * lv;
    let v = [
        -cast_i32_f32(f32::from(st.avoid_ranged) * 0.1f32 * lv),
        -cast_i32_f32(f32::from(st.avoid_melee) * 0.1f32 * lv),
        cast_i32_f32(f32::from(st.def_add) * k),
        cast_i32_f32(f32::from(st.def) * k),
    ];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::DefUp, true);
        x.buff.set(BuffFlag::DefRateUp, true);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Reverts the stat changes, clears `DefUp`/`DefRateUp` and broadcasts the buffs.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::DefUp, false);
        x.buff.set(BuffFlag::DefRateUp, false);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 2 on a mob (avoid 100/50, def 30, def_add 10): avoid -20/-10, def_add +3, def +9; reverted.
    #[tokio::test(start_paused = true)]
    async fn def_up_avo_down_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.avoid_ranged, a.status.avoid_melee, a.status.def, a.status.def_add) = (100, 50, 30, 10);
        }
        let mut arg = fx.arg(2269, 2, mob, mob);
        arg.skill = Some(sk(2269, 2));
        fx.t.step(|w| proc(w, mob, mob, &mut arg, 2));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "DefUpAvoDown".into(), target: mob, life: 35000 }]);
        let st = |fx: &SkillFixture| {
            fx.t.w.actor(mob).map(|a| {
                let s = &a.status;
                (s.avoid_ranged_skill, s.avoid_melee_skill, s.def_add_skill, s.def_skill, a.buff.test(BuffFlag::DefUp))
            })
        };
        assert_eq!(st(&fx), Ok((-20, -10, 3, 9, true)));
        fx.t.advance(35_001).await;
        assert_eq!(st(&fx), Ok((0, 0, 0, 0, false)));
    }
}
