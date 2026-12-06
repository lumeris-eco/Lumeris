//! Evil Soul: a self buff (on the possessed host, if any) that sets the "EvilSoul" factor.
//! Registered ids: 3330.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{at, bc, buff, flag};

const FACTOR: [i32; 6] = [0, 20, 40, 60, 80, 95];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Gives the possessed host (or the caster) the "EvilSoul" buff for 10000 + 10000 * lv ms. No random draws.
// only a PC caster gets the buff; any other caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let host = get_possessed_actor(w, s);
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(
        w,
        host,
        buff(arg, "EvilSoul", 10000 + 10000 * i32::from(lv), beh),
    );
}

/// Sets the variable "EvilSoul" to `{0,20,40,60,80,95}[lv]` and the `EvilSpirit` flag, then the buff-change broadcast.
// a level above 5 sets nothing (neither the variable nor the flag)
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(v) = at(&FACTOR, lv_index(c)) else { return };
    c.set_var("EvilSoul", v);
    flag(w, a, BuffFlag::EvilSpirit, true);
    bc(w, a, true);
}

/// Drops the variable and the flag, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "EvilSoul");
    flag(w, a, BuffFlag::EvilSpirit, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions;

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 4 on the caster (no possession): 50 s, variable 80, `EvilSpirit`; cleared at the end; no draw.
    #[tokio::test(start_paused = true)]
    async fn evil_soul_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3330, 4, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("EvilSoul", pc, 50_000)]);
        assert_eq!(
            additions::variable(&fx.t.w, pc, "EvilSoul", "EvilSoul"),
            Some(80)
        );
        assert!(buff_on(&fx, pc, BuffFlag::EvilSpirit));
        fx.t.advance(50_001).await;
        assert!(!buff_on(&fx, pc, BuffFlag::EvilSpirit));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3330 lv4");
    }

    /// A non-PC caster does nothing.
    #[test]
    fn evil_soul_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        let (p, mob) = (fx.partner, fx.mob);
        run(&mut fx, 3330, 1, p, mob);
        assert!(fx.trace().is_empty());
    }
}
