//! Attract March (Bard): charms a monster into following the caster, or fells a hostile PC outright.
//! Registered ids: 3322.

use std::any::Any;

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class};
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::{can_addition_apply, check_valid_attack_target};
use lumeris_map_core::events::on_die;
use lumeris_skill::kit::default_buff;
use lumeris_skill::mob_ai::set_master;
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs strings (see `strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

fn is_type(w: &World, a: ActorKey, t: ActorType) -> bool {
    w.resolve(a).is_some_and(|x| x.actor.actor_type() == t)
}

/// `can_addition_apply(s, d, "AttractMarch", 20 * lv - 10)`: on success a PC dies outright (HP 0, `on_die`, DIE
/// flag); anything else gets the "AttractMarch" charm buff for `5000 + 1000 * lv` ms (a mob follows the caster).
/// RNG: one draw `next(0, 99)` (`can_addition_apply`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 5000 + 1000 * i32::from(lv);
    let rate = 20 * i32::from(lv) - 10;
    let pc = is_type(w, d, ActorType::Pc);
    // security: only a PC that is a valid attack target can be killed; a party member, or any PC in town or outside
    // PvP, is left alone
    if pc && !check_valid_attack_target(w, s, d) {
        return;
    }
    // the chance draw
    if !can_addition_apply(w, s, d, "AttractMarch", rate) {
        return;
    }
    if pc {
        if let Ok(a) = w.actor_mut(d) {
            a.hp = 0;
        }
        on_die(w, d);
        arg.affected_actors.push(d);
        arg.init();
        if let Some(f) = arg.flag.first_mut() {
            *f = flag::DIE;
        }
    } else {
        let mut b = default_buff(arg.skill.clone(), "AttractMarch", life, life, Default::default());
        b.class = Class::Custom("AttractMarchBuff");
        b.beh = vec![Box::new(Charm { master: s })];
        additions::apply(w, d, b);
    }
}

/// The charm: a MOB's AI master is the caster while it lasts.
struct Charm {
    master: ActorKey,
}

impl Behavior for Charm {
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if is_type(w, a, ActorType::Mob) {
            set_master(w, a, Some(self.master));
        }
    }
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if is_type(w, a, ActorType::Mob) {
            set_master(w, a, None);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 2 on the mob: rate 30, draw 29 → AttractMarch 7000 on the mob.
    #[tokio::test(start_paused = true)]
    async fn attract_march_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3322, pc, mob, 2).0, -5);
        give_strings(&mut fx);
        fx.script([29]);
        assert_eq!(cast(&mut fx, 3322, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(fx.trace().contains(&apply("AttractMarch", mob, 7000)));
        fx.t.advance(7_001).await;
        assert!(!additions::has(&fx.t.w, mob, "AttractMarch"));
        fx.check_clean("3322");
    }

    /// A mob casting on the PC (a valid target): HP 0 and the DIE flag.
    #[test]
    fn attract_march_kills_valid_pc() {
        let mut fx = SkillFixture::new();
        fx.script([0, 99]); // chance roll, then the `on_die` auto-revive roll
        let (mob, pc) = (fx.mob, fx.pc);
        let arg = proc_only(&mut fx, 3322, mob, pc, 5);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(0));
        assert_eq!(arg.flag.first(), Some(&flag::DIE));
    }

    /// security: an ally PC (the partner's owner targeting itself) is no valid target: no draw, nobody dies.
    #[test]
    fn attract_march_ally_pc_not_killed() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 3322, pc, pc, 5);
        assert!(fx.rng_args().is_empty());
        assert_ne!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(0));
    }
}
