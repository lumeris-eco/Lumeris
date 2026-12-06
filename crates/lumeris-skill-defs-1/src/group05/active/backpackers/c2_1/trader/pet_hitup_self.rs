//! Trader pet follow-up skill: hit up.
//! Registered ids: 6405.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("PetAtkupSelf_hit_melee", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: the "PetHitupSelf" buff for `10000 - 1000 * lv` ms on the cast target. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 - 1000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PetHitupSelf", lifetime, lifetime, beh));
}

/// `hit_melee_skill += hit_melee * 8 * lv` (wrapping i32 math).
// intentional: the multiplier is absurdly large and the i16 field truncates it; the client shows the result
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let v = i32::from(st.hit_melee).wrapping_mul(8).wrapping_mul(lv);
    let [(k, f)] = FIELDS;
    var_stat::start(w, a, c, &[(k, f, v)]);
}

/// Takes the bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 2 on a target with hit_melee 10: 8000 ms, hit_melee_skill +160.
    #[test]
    fn pet_hitup_self_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.hit_melee = 10;
        }
        proc(&mut fx, 6405, pa, mob, 2);
        assert_eq!(fx.trace(), [apply("PetHitupSelf", mob, 8000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(status(&fx, mob).hit_melee_skill, 160);
        fx.check_clean("6405 lv2");
    }
}
