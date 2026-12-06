//! Bounty Hunter skill 2353: a defence buff on the caster's possession host.
//! Registered ids: 2353.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

use super::slash::at;

const LIFETIMES: [i32; 6] = [0, 15000, 30000, 50000, 70000, 90000];
const FIELDS: [(&str, var_stat::Field); 1] = [("SolidBody_def", |s| &mut s.def_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `arg.d_actor`, then puts the "SolidBody" buff for `LIFETIMES[lv]` ms on the caster's possession host.
/// RNG: none.
// A non-PC caster is its own host.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.d_actor = 0;
    let real = get_possessed_actor(w, s);
    let life = at(&LIFETIMES, lv).unwrap_or(0);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "SolidBody", life, life, beh));
}

/// Raises def by `def*(0.02+0.02*lv)` (f32, truncated to i32), sets the `SolidBody` flag and broadcasts the buffs.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Ok(def) = w.actor(a).map(|x| f32::from(x.status.def)) else { return };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, cast_i32_f32(def * (0.02f32 + 0.02f32 * lv)))]);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::SolidBody, true);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Reverts the def change, clears the `SolidBody` flag and broadcasts the buffs.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::SolidBody, false);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 4 on a partner caster with def 100: +9 def (0.02+0.08 = 0.099999994 in f32, truncated), the flag; reverted
    /// after 70 s.
    #[tokio::test(start_paused = true)]
    async fn solid_body_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = fx.partner;
        if let Ok(a) = fx.t.w.actor_mut(p) {
            a.status.def = 100;
        }
        let mut arg = fx.arg(2353, 4, p, p);
        arg.skill = Some(sk(2353, 4));
        fx.t.step(|w| proc(w, p, p, &mut arg, 4));
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SolidBody".into(), target: p, life: 70000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(p).map(|a| (a.status.def_skill, a.buff.test(BuffFlag::SolidBody)));
        assert_eq!(st(&fx), Ok((9, true)));
        fx.t.advance(70_001).await;
        assert_eq!(st(&fx), Ok((0, false)));
    }
}
