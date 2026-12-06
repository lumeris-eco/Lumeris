//! Scout skill CriUp: critical rate up.
//! Registered ids: 2001.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

const FIELDS: [(&str, var_stat::Field); 1] = [("CriUp", |s| &mut s.cri_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears the SKILL packet target and puts the "CriUp" buff (`10000-1000*(lv-1)` ms) on the possession host.
/// RNG: none.
// A non-PC caster is its own host, so it buffs itself.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 10000 - 1000 * (i32::from(lv) - 1);
    arg.d_actor = 0;
    let r = get_possessed_actor(w, s);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, r, default_buff(arg.skill.clone(), "CriUp", life, life, beh));
}

/// `cri_skill += 10*lv`, CriticalRateUp on, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 10 * i32::from(lv(c));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
    set_flag(w, a, BuffFlag::CriticalRateUp, true);
    bc(w, a);
}

/// Takes the bonus back, CriticalRateUp off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::CriticalRateUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2: 9000 ms, cri_skill +20, the SKILL packet target cleared.
    #[tokio::test(start_paused = true)]
    async fn cri_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 2001, pc, mob, 2);
        assert_eq!((r, arg.d_actor), (0, 0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "CriUp".into(), target: pc, life: 9000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).cri_skill, 20);
        assert!(flag(&fx, pc, BuffFlag::CriticalRateUp));
        fx.t.advance(9001).await;
        assert_eq!(st(&fx, pc).cri_skill, 0);
        fx.check_clean("2001");
    }
}
