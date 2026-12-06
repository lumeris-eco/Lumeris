//! Marionest skill 981: Mariostate Up, a passive magic attack bonus.
//! Registered ids: 981.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::default_passive_skill};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] =
    [("MariostateUp_max_matk", |s| &mut s.max_matk_skill), ("MariostateUp_min_matk", |s| &mut s.min_matk_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "MariostateUp" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_passive_skill(arg.skill.clone(), "MariostateUp", true);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// Adds `matk * 0.05 * level`, truncated to i32, to max/min matk.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let p = 0.05f32 * f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some((max, min)) = w.resolve(a).map(|m| (m.actor.status.max_matk, m.actor.status.min_matk)) else { return };
    let v = [cast_i32_f32(f32::from(max) * p), cast_i32_f32(f32::from(min) * p)];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the added values back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::cast_lv;

    /// lv 1: 5% of matk 200/60 → +10/+3.
    #[test]
    fn mariostate_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.max_matk, a.status.min_matk) = (200, 60);
        }
        fx.script([]);
        assert_eq!(cast_lv(&mut fx, 981, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MariostateUp".into(), target: pc, life: 0 }]);
        let get = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.max_matk_skill, a.status.min_matk_skill));
        assert_eq!(get(&fx), Ok((10, 3)));
        additions::remove(&mut fx.t.w, pc, "MariostateUp");
        assert_eq!(get(&fx), Ok((0, 0)));
        fx.check_clean("981");
    }
}
