//! Assassin skill Concentricity: trades defence for critical rate.
//! Registered ids: 2069, 7739.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Puts the "Concentricity" buff (`15000+15000*lv` ms, lv 5 for the mob variant) on the possession host of a PC
/// (clearing the SKILL packet target), else on s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let life = 15000 + 15000 * i32::from(lv);
    let r = if w.pc(s).is_ok() {
        arg.d_actor = 0;
        get_possessed_actor(w, s)
    } else {
        s
    };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, r, default_buff(arg.skill.clone(), "Concentricity", life, life, beh));
}

/// `v = def * 0.3` truncated to i16, `def_skill -= v`, `cri_skill += 30` (both wrapping); DefDown and
/// CriticalRateUp on.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let v = cast_i16_f32(f32::from(x.status.def) * 0.3f32);
    c.set_var("Concentricity", i32::from(v));
    x.status.def_skill = x.status.def_skill.wrapping_sub(v);
    x.status.cri_skill = x.status.cri_skill.wrapping_add(30);
    set_flag(w, a, BuffFlag::DefDown, true);
    set_flag(w, a, BuffFlag::CriticalRateUp, true);
    bc(w, a);
}

/// Flags off, `cri_skill -= 30`, `def_skill += v` (both wrapping), BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::DefDown, false);
    set_flag(w, a, BuffFlag::CriticalRateUp, false);
    let v = lumeris_map_core::combat::numcast::cast_i16(c.var("Concentricity"));
    if let Ok(x) = w.actor_mut(a) {
        x.status.cri_skill = x.status.cri_skill.wrapping_sub(30);
        x.status.def_skill = x.status.def_skill.wrapping_add(v);
    }
    c.vars.retain(|(k, _)| k != "Concentricity");
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn concentricity_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").status.def = 100;
        let (r, arg) = cast(&mut fx, 2069, pc, pc, 1);
        assert_eq!((r, arg.d_actor), (0, 0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "Concentricity".into(), target: pc, life: 30000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!((st(&fx, pc).def_skill, st(&fx, pc).cri_skill), (-30, 30));
        fx.t.advance(30_001).await;
        assert_eq!((st(&fx, pc).def_skill, st(&fx, pc).cri_skill), (0, 0));
    }

    /// Mob variant (7739): level forced to 5 → 90000 ms on the mob itself.
    #[test]
    fn concentricity_mob_use() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7739, mob, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Concentricity".into(), target: mob, life: 90000 }]);
    }
}
