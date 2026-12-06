//! Tatarabe skill 2071: a DEF stance that ends when the actor moves.
//! Registered ids: 2071.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, stand_still, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("PostureTortoiseDefUp", |s| &mut s.def_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "PostureTortoise" buff on `d` for `100000 * lv` ms, updated every 1000 ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 100000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PostureTortoise", lifetime, 1000, beh));
}

/// A move since the start ends the buff, then sends BUFF_CHANGE (to others only).
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if stand_still::moved(w, a, c, "Save_X", "Save_Y") {
        stand_still::end_self(w, a, c, end);
        c.vars.retain(|(k, _)| k != "Save_X" && k != "Save_Y");
        broadcast(w, EventType::BuffChange, None, a, false);
    }
}

/// Saves the position, `def_skill += 10 * lv`, sets `BuffFlag::DefUp`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stand_still::save_pos(w, a, c, "Save_X", "Save_Y");
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let [(k, f)] = FIELDS;
    var_stat::start(w, a, c, &[(k, f, 10 * lv)]);
    set_flag(w, a, true);
}

/// Reverts the DEF and clears the flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, false);
}

fn set_flag(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::DefUp, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 on the caster: "PostureTortoise" for 100000 ms, def_skill +10.
    #[test]
    fn posture_tortoise_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2071, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("PostureTortoise", pc, 100000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(status(&fx, pc).def_skill, 10);
        fx.check_clean("2071 lv1");
    }

    /// Moving ends it at the next tick and the DEF comes back.
    #[tokio::test(start_paused = true)]
    async fn posture_tortoise_ends_on_move() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 2071, pc, pc, 1);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 100;
        }
        fx.t.advance(1001).await;
        assert!(!additions::has(&fx.t.w, pc, "PostureTortoise"));
        assert_eq!(status(&fx, pc).def_skill, 0);
    }
}
