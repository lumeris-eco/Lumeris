//! Blacksmith partner skill 6101: ranged hit-rate buff.
//! Registered ids: 6101.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("PetMacLHitUp_hit_ranged", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Cast by the partner: puts the "PetMacLHitUp" buff on `d` for `35000-5000*lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 35000 - 5000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "PetMacLHitUp", lifetime, lifetime, beh));
}

/// `hit_ranged_skill += hit_ranged * (0.1+0.1*lv)`, computed in f32 and cast to i32.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let v = cast_i32_f32(f32::from(st.hit_ranged) * (0.1f32 + 0.1f32 * lv));
    let [(k, f)] = FIELDS;
    var_stat::start(w, a, c, &[(k, f, v)]);
}

/// Takes the bonus back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 on the mob (hit_ranged 100): 30000 ms, hit_ranged_skill +20.
    #[test]
    fn pet_mac_l_hit_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pa, mob) = (fx.partner, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.hit_ranged = 100;
        }
        proc(&mut fx, 6101, pa, mob, 1);
        assert_eq!(fx.trace(), [apply("PetMacLHitUp", mob, 30000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(status(&fx, mob).hit_ranged_skill, 20);
        fx.check_clean("6101 lv1");
    }
}
