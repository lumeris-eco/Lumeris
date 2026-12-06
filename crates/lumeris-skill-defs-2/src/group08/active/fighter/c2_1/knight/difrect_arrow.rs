//! Knight buff that raises the ranged dodge of the target.
//! Registered ids: 2041.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

const FIELDS: [(&str, var_stat::Field); 1] = [("DifrectArrow_avoid_ranged", |s| &mut s.avoid_ranged_skill)];

/// Always castable.
// intentional: no shield is required
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the `1000*(35-5*lv)` ms "DifrectArrow" buff on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 1000 * (35 - 5 * i32::from(lv));
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "DifrectArrow", life, life, beh));
}

/// `avoid_ranged_skill += 10+10*lv` and sets `LongDodgeUp`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 10 + 10 * i32::from(lv(c));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
    set_flag(w, a, BuffFlag::LongDodgeUp, true);
    bc(w, a);
}

/// Removes the bonus and clears `LongDodgeUp`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::LongDodgeUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn difrect_arrow_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2041, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DifrectArrow".into(), target: pc, life: 30000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).avoid_ranged_skill, 20);
        assert!(flag(&fx, pc, BuffFlag::LongDodgeUp));
        fx.t.advance(30_001).await;
        assert_eq!(st(&fx, pc).avoid_ranged_skill, 0);
        fx.check_clean("2041");
    }
}
