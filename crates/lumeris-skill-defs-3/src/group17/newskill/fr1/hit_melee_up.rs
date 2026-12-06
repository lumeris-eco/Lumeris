//! Hit Melee Up: a timed melee hit-rate buff.
//! Registered ids: 2000.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{bc, set_flag};

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Sets `d_actor` to the caster's id; `default_buff(d, "HitMeleeUp", 180 s)`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = s.id.0;
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "HitMeleeUp", 180_000, 180_000, beh));
}

/// `hit_melee_skill += 5 * level`, the ShortHitUp flag, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 5 * i32::from(lv(c));
    c.set_var("HitMeleeUp", v);
    add_i16(w, a, &[|s| &mut s.hit_melee_skill], v);
    set_flag(w, a, BuffFlag::ShortHitUp, true);
    bc(w, a);
}

/// Reverts the stored bonus, drops the "HitMeleeUp" var, clears ShortHitUp and sends BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add_i16(w, a, &[|s| &mut s.hit_melee_skill], c.var("HitMeleeUp").wrapping_neg());
    c.vars.retain(|(k, _)| k != "HitMeleeUp");
    set_flag(w, a, BuffFlag::ShortHitUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn hit_melee_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 2000, pc, mob, 3);
        assert_eq!((r, a.d_actor), (0, pc.id.0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "HitMeleeUp".into(), target: mob, life: 180_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, mob).hit_melee_skill, 15);
        fx.t.advance(180_001).await;
        assert_eq!(st(&fx, mob).hit_melee_skill, 0);
        fx.check_clean("2000");
    }
}
