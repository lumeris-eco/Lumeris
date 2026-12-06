//! Partner skill 9294: blow of friendship, a revive prompt and ally buff at a ground cell.
//! Registered ids: 9294.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{Step, bc, dead, flag, revive_prompt, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every actor within 200 of the ground cell that is not a valid attack target: a dead PC not TurningPurple gets
/// the revive prompt; then, without "BlowOfFriendship" and not undead, `default_buff("BlowOfFriendship", 120000)`
/// (TurningRed icon). RNG: none.
// intentional: the skill heals nobody; it only sends revive prompts and the buff
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let name = w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default();
    let msg = format!("Player {name} is requesting you to revive them");
    for act in area::area_xy(w, map_id, x, y, 200, true) {
        if check_valid_attack_target(w, s, act) {
            continue;
        }
        if dead(w, act) && !flag(w, act, BuffFlag::TurningPurple) && w.pc(act).is_ok() {
            // a PC without a session gets no prompt packets
            revive_prompt(w, act, lv, ("Revive", &name), &[Step::Bc, Step::Event, Step::Msg(&msg)]);
        }
        if !additions::has(w, act, "BlowOfFriendship") && !flag(w, act, BuffFlag::Undead) {
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            additions::apply(w, act, default_buff(arg.skill.clone(), "BlowOfFriendship", 120000, 120000, beh));
        }
    }
}

/// Buff start: sets TurningRed.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::TurningRed, true);
    bc(w, a, true);
}

/// Buff end: sets TurningRed again.
// intentional: the end handler also sets TurningRed to true, so the client keeps showing the icon
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::TurningRed, true);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;

    fn at_pc(fx: &mut SkillFixture, s: ActorKey) -> SkillArg {
        let info = fx.t.w.maps[&fx.t.w.actor(s).unwrap().map_id].info;
        let mut arg = fx.arg(9294, 1, s, s);
        arg.x = pos_x16to8(PC_POS.0, info.width);
        arg.y = pos_y16to8(PC_POS.1, info.height);
        arg
    }

    /// PC cast at its own cell: the PC itself and the partner are not attackable (buffed), the mob is (skipped).
    #[test]
    fn blow_of_friendship_trace() {
        let mut fx = SkillFixture::new();
        let (pc, pa) = (fx.pc, fx.partner);
        let mut arg = at_pc(&mut fx, pc);
        fx.script([]);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "BlowOfFriendship".into(), target: pc, life: 120000 },
                Tr::Apply { name: "BlowOfFriendship".into(), target: pa, life: 120000 },
            ]
        );
        assert!(flag(&fx.t.w, pc, BuffFlag::TurningRed));
    }

    /// No heal for the hurt ally, and the end handler leaves TurningRed set.
    #[test]
    fn blow_of_friendship_no_heal_stuck_icon() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).unwrap().hp = 10;
        let mut arg = at_pc(&mut fx, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.t.w.actor(pc).unwrap().hp, 10);
        fx.t.step(|w| additions::remove(w, pc, "BlowOfFriendship"));
        assert!(flag(&fx.t.w, pc, BuffFlag::TurningRed));
    }
}
