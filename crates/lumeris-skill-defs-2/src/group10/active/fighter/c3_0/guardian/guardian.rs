//! Guardian skill 3363: Guardian, a defence buff that ends when the caster moves.
//! Registered ids: 3363.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const RATE: [f32; 6] = [0.0, 0.5, 0.55, 0.6, 0.7, 0.8];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the default buff "Guardian" on the caster for `(30 + 30 * lv) * 1000` ms with a 1000 ms update that ends
/// it on movement. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = (30 + 30 * i32::from(lv)) * 1000;
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Guardian", life, 1000, beh));
}

/// Start of a cancel-on-move buff: stores the current position in "Save_X"/"Save_Y".
pub(crate) fn save_pos(w: &World, a: ActorKey, c: &mut AdditionCore) {
    if let Some(x) = w.resolve(a) {
        c.set_var("Save_X", i32::from(x.actor.x));
        c.set_var("Save_Y", i32::from(x.actor.y));
    }
}

/// Update of a cancel-on-move buff: once the actor has left the saved cell, the buff ends in place (running `end`),
/// then MainSkillPowerUp3RD is cleared and an extra BUFF_CHANGE goes to the viewers but not to the actor itself.
pub(crate) fn cancel_on_move(w: &mut World, a: ActorKey, c: &mut AdditionCore, end: fn(&mut World, ActorKey, &mut AdditionCore)) {
    let moved = w.resolve(a).is_some_and(|x| {
        x.actor.x != cast_i16(c.var("Save_X")) || x.actor.y != cast_i16(c.var("Save_Y"))
    });
    if moved {
        additions::end_self(w, a, c, end);
        flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
        bc(w, a, false);
    }
}

/// Saves the position, then adds `def_add * RATE[lv]` and `mdef_add * RATE[lv]` to the skill bonuses and raises
/// MainSkillPowerUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    save_pos(w, a, c);
    // a level above 5 is past the table and adds nothing
    let Some(&rate) = RATE.get(lv_index(c)) else { return };
    let Ok(x) = w.actor(a) else { return };
    let def = cast_i32_f32(f32::from(x.status.def_add) * rate);
    let mdef = cast_i32_f32(f32::from(x.status.mdef_add) * rate);
    c.set_var("Guardian_def", def);
    c.set_var("Guardian_mdef", mdef);
    add(w, a, |s| &mut s.def_add_skill, def);
    add(w, a, |s| &mut s.mdef_add_skill, mdef);
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Reverts both stored bonuses, clears MainSkillPowerUp3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_add_skill, c.var("Guardian_def").wrapping_neg());
    add(w, a, |s| &mut s.mdef_add_skill, c.var("Guardian_mdef").wrapping_neg());
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

/// Ends the buff once the caster moves; see `cancel_on_move`.
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    cancel_on_move(w, a, c, end);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    /// lv 1, def_add 100: +50 for 60 s; moving ends it on the next 1 s update.
    #[tokio::test(start_paused = true)]
    async fn guardian_lv1_trace_and_move_cancel() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.def_add = 100;
        }
        assert_eq!(cast(&mut fx, 3363, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Guardian".into(), target: pc, life: 60000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_add_skill), Ok(50));
        fx.t.advance(1000).await;
        assert!(additions::has(&fx.t.w, pc, "Guardian"), "standing still keeps it");
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 100;
        }
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, pc, "Guardian"));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_add_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }
}
