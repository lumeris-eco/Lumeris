//! Royal Dealer skill Royal Dealer: pays gold for a main-skill power buff that lasts while the caster stands still.
//! Registered ids: 3371.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, stand_still};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::flag_bc;

/// Always castable; there is no gold check.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The gold cost of `lv`: `{0,0,100,250,500,1000}[lv]`; with skill 989 each becomes `base * (1 - 0.03 * lv of 989)`,
/// computed in f32 and truncated.
fn cost(l989: Option<u8>, lv: u8) -> Option<i64> {
    let base = *[0, 0, 100, 250, 500, 1000].get(usize::from(lv))?;
    Some(match l989 {
        #[allow(clippy::cast_precision_loss)]
        Some(l) => i64::from(cast_i32_f32(base as f32 * (1.0f32 - 0.03f32 * f32::from(l)))),
        None => i64::from(base),
    })
}

/// `gold -= cost` (the gold is always set, even when the cost is 0), then buff "RoyalDealer" of `30000+30000*lv` ms,
/// update period 1000 ms, on `s`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a non-PC caster (a partner act cube, a mob skill list) does nothing
    let Ok(pc) = w.pc(s) else { return };
    let has = pc.skills3.contains_key(&989) || pc.dual_job_skills.iter().any(|x| x.id() == 989);
    let l989 = has.then(|| lvmax(pc, 989, &[SkillList::Skills3]));
    // intentional: a level past the table ends the skill here
    let Some(c) = cost(l989, lv) else { return };
    if let Ok(p) = w.pc_mut(s) {
        let g = p.gold();
        p.set_gold(g - c);
    }
    let lifetime = 30000 + 30000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "RoyalDealer", lifetime, 1000, beh));
}

/// Saves the position (`"Save_X"`, `"Save_Y"`) and sets MainSkillPowerUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stand_still::save_pos(w, a, c, "Save_X", "Save_Y");
    flag_bc(w, a, BuffFlag::MainSkillPowerUp3RD, true, true);
}

/// Clears MainSkillPowerUp3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::MainSkillPowerUp3RD, false, true);
}

/// Once the caster has moved: ends the buff (a buff-change broadcast with `true`), removes it, clears the flag and
/// broadcasts the buff change a second time with `false`.
// intentional (client-visible): both broadcasts are sent
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if stand_still::moved(w, a, c, "Save_X", "Save_Y") {
        stand_still::end_self(w, a, c, end);
        if let Ok(x) = w.actor_mut(a) {
            x.buff.set(BuffFlag::MainSkillPowerUp3RD, false);
        }
        broadcast(w, EventType::BuffChange, None, a, false);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// Known cost values: with 989 the costs truncate in f32.
    #[test]
    fn royal_dealer_cost_vectors() {
        let row = |l| (2..=5).map(|lv| cost(l, lv).unwrap_or(-1)).collect::<Vec<_>>();
        assert_eq!(row(None), [100, 250, 500, 1000]);
        assert_eq!(row(Some(1)), [97, 242, 485, 970]);
        assert_eq!(row(Some(3)), [91, 227, 455, 910]);
        assert_eq!(row(Some(5)), [85, 212, 425, 850]);
        assert_eq!(row(Some(10)), [70, 175, 350, 700]);
        assert_eq!(cost(None, 1), Some(0));
    }

    /// lv 2 with 989 lv 1 and 1000 gold: 97 spent, buff 90 s; stepping off the cell ends it at the next 1 s update.
    #[tokio::test(start_paused = true)]
    async fn royal_dealer_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.set_gold(1000);
            p.skills3.insert(989, Skill { level: 1, ..Skill::default() });
        }
        assert_eq!(tc(&mut fx, 3371, 2, pc, pc), 0);
        run(&mut fx, 3371, 2, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "RoyalDealer".into(), target: pc, life: 90000 }]);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.gold()).ok(), Some(903));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::MainSkillPowerUp3RD)));
        fx.t.advance(1000).await;
        assert!(additions::has(&fx.t.w, pc, "RoyalDealer"), "standing still keeps it");
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 100;
        }
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, pc, "RoyalDealer"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::MainSkillPowerUp3RD)));
    }

    /// A partner caster does nothing.
    #[test]
    fn royal_dealer_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = fx.partner;
        run(&mut fx, 3371, 2, p, p);
        assert!(fx.trace().is_empty());
    }
}
