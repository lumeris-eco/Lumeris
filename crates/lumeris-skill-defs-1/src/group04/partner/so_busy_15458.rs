//! Partner skill 15458: a 60 s DEF buff ("Warn") on the partner or its owner.
//! Registered ids: 15458.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, is_partner, owner, set_flag};

/// -1 while the caster has "Warn", else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Warn") { -1 } else { 0 }
}

/// Clears `arg.d_actor`; a partner caster picks itself (draw 1) or its owner (draw 2) and puts a 60000 ms "Warn"
/// buff on it. RNG: one `rnd(1, 2)`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let a = w.rnd(1, 2);
    // a non-partner caster still makes the draw and buffs itself
    let t = if !is_partner(w, s) {
        s
    } else if a == 2 {
        // the draw is inclusive, so 2 picks the owner
        match owner(w, s) {
            Some(o) => o,
            None => return,
        }
    } else {
        s
    };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, t, default_buff(arg.skill.clone(), "Warn", 60000, 60000, beh));
}

fn def(w: &mut World, a: ActorKey, v: i16, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_skill = x.status.def_skill.wrapping_add(v);
    }
    set_flag(w, a, BuffFlag::Warning, on);
    bc(w, a, true);
}

/// DEF +9 (remembered on the addition) and the warning flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("ST_LEFT_DEF", 9);
    def(w, a, 9, true);
}

/// Takes the remembered DEF back and clears the warning flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    def(w, a, lumeris_map_core::combat::numcast::cast_i16(c.var("ST_LEFT_DEF")).wrapping_neg(), false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn so_busy_trace() {
        let mut fx = SkillFixture::new();
        fx.script([1]);
        let (_, arg) = fcast!(fx, 15458, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(1, 2)]);
        assert_eq!(arg.d_actor, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Warn".into(), target: fx.partner, life: 60000 }]);
        assert_eq!(fx.t.w.actor(fx.partner).unwrap().status.def_skill, 9);
        let (r, _) = fcast!(fx, 15458, partner, mob, 1);
        assert_eq!(r, -1);
    }

    /// A PC caster keeps the draw and buffs itself.
    #[test]
    fn so_busy_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        fx.script([2]);
        fcast!(fx, 15458, pc, mob, 1);
        assert_eq!(fx.rng_args(), [(1, 2)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Warn".into(), target: fx.pc, life: 60000 }]);
    }
}
