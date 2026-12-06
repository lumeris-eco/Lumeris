//! Astralist: a main-skill power-up that lasts while the caster stands still.
//! Registered ids: 3367.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, stand_still};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "Astralist" to the caster for 30000 + 30000 * lv ms with a 1000 ms update; moving cancels it. No random
/// draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 30000 + 30000 * i32::from(lv);
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        update: Some(update),
        ..Default::default()
    };
    additions::apply(
        w,
        s,
        default_buff(arg.skill.clone(), "Astralist", life, 1000, beh),
    );
}

/// Saves the position in `Save_X`/`Save_Y`, sets the variable "Astralist" to 200 + 20 * level and sets
/// MainSkillPowerUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stand_still::save_pos(w, a, c, "Save_X", "Save_Y");
    c.set_var("Astralist", 200 + 20 * i32::try_from(lv_index(c)).unwrap_or(0));
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Drops the "Astralist" variable and clears MainSkillPowerUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "Astralist");
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

/// When the holder has moved: runs the end handler and removes the buff, drops `Save_X`/`Save_Y`, then sends one
/// more BUFF_CHANGE that leaves out the holder.
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if stand_still::moved(w, a, c, "Save_X", "Save_Y") {
        stand_still::end_self(w, a, c, end);
        c.vars.retain(|(k, _)| k != "Save_X" && k != "Save_Y");
        bc(w, a, false);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1: 60 s, variable 220, MainSkillPowerUp3RD; moving ends it at the next 1 s update. No draw.
    #[tokio::test(start_paused = true)]
    async fn astralist_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3367, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("Astralist", pc, 60_000)]);
        assert_eq!(
            additions::variable(&fx.t.w, pc, "Astralist", "Astralist"),
            Some(220)
        );
        assert!(buff_on(&fx, pc, BuffFlag::MainSkillPowerUp3RD));
        fx.t.advance(1001).await;
        assert!(has(&fx, pc, "Astralist"));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 100;
        }
        fx.t.advance(1000).await;
        assert!(!has(&fx, pc, "Astralist"));
        assert!(!buff_on(&fx, pc, BuffFlag::MainSkillPowerUp3RD));
        assert!(fx.rng_args().is_empty());
    }
}
