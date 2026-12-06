//! Skill 2002: ATK Up, a timed max attack buff.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::lv;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::a_storm_sword::{bc, set_flag};

const VALUES: [i16; 7] = [0, 5, 9, 13, 17, 20, 100];
const MAX_ATK: [Field; 3] = [|s| &mut s.max_atk1_skill, |s| &mut s.max_atk2_skill, |s| &mut s.max_atk3_skill];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg.d_actor = 0` (no target entry); `default_buff(d, "ATKUp", (280 - 20 * lv) s)`. RNG: none.
// intentional: the lifetime gets shorter as the level rises (client-visible)
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.d_actor = 0;
    let life = (280 - 20 * i32::from(lv)) * 1000;
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "ATKUp", life, life, beh));
}

/// `max_atk1/2/3_skill += VALUES[lv]`, sets MaxAtkUp, broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // a level above 6 ends the start here without a bonus
    let Some(&v) = VALUES.get(usize::from(lv(c))) else { return };
    c.set_var("ATK", i32::from(v));
    add_i16(w, a, &MAX_ATK, i32::from(v));
    set_flag(w, a, BuffFlag::MaxAtkUp, true);
    bc(w, a);
}

/// Takes the bonus back, clears MaxAtkUp, broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add_i16(w, a, &MAX_ATK, c.var("ATK").wrapping_neg());
    set_flag(w, a, BuffFlag::MaxAtkUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use super::super::a_storm_sword::fx::*;
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn atk_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 2002, pc, mob, 2);
        assert_eq!((r, a.d_actor), (0, 0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "ATKUp".into(), target: mob, life: 240_000 }]);
        assert!(fx.rng_args().is_empty());
        let s = st(&fx, mob);
        assert_eq!((s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill), (9, 9, 9));
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::MaxAtkUp)));
        fx.t.advance(240_001).await;
        assert_eq!(st(&fx, mob).max_atk1_skill, 0);
        assert!(!fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::MaxAtkUp)));
        fx.check_clean("2002");
    }
}
