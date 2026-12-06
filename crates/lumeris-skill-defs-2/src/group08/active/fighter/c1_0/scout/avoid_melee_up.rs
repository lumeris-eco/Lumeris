//! Scout skill AvoidMeleeUp: the "AvoidBurst" melee dodge buff.
//! Registered ids: 2004.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

const SAVO: [i32; 6] = [0, 6, 12, 18, 24, 30];
const FIELDS: [(&str, var_stat::Field); 1] = [("AvoidBurst", |s| &mut s.avoid_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "AvoidBurst" buff (`60000*lv` ms) on the possession host. RNG: none.
// A non-PC caster is its own host, so it buffs itself.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 60000 * i32::from(lv);
    let r = get_possessed_actor(w, s);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, r, default_buff(arg.skill.clone(), "AvoidBurst", lifetime, lifetime, beh));
}

/// `avoid_melee_skill += {0,6,12,18,24,30}[lv]`, ShortDodgeUp on, BUFF_CHANGE.
// Level 6 is past the table: the buff runs but adds nothing and sets no flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(&v) = SAVO.get(usize::from(lv(c))) else { return };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
    set_flag(w, a, BuffFlag::ShortDodgeUp, true);
    bc(w, a);
}

/// Takes the bonus back, ShortDodgeUp off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::ShortDodgeUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 3 on the PC: 180000 ms, avoid_melee_skill +18, ShortDodgeUp; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn avoid_melee_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2004, pc, mob, 3).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AvoidBurst".into(), target: pc, life: 180_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).avoid_melee_skill, 18);
        assert!(flag(&fx, pc, BuffFlag::ShortDodgeUp));
        fx.t.advance(180_001).await;
        assert_eq!(st(&fx, pc).avoid_melee_skill, 0);
        assert!(!flag(&fx, pc, BuffFlag::ShortDodgeUp));
        fx.check_clean("2004");
    }

    /// Level 6 is past the table: the buff is there but adds nothing.
    #[test]
    fn avoid_melee_up_lv6_index_out_of_range() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2004, pc, mob, 6);
        assert_eq!(st(&fx, pc).avoid_melee_skill, 0);
        assert!(!flag(&fx, pc, BuffFlag::ShortDodgeUp));
    }
}
