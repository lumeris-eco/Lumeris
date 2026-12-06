//! EquipChange: 10 s self buff that shifts 100 points of body element from holy to dark.
//! Registered ids: 27060.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::show_effect_by_actor;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// `elements[Holy] += holy; elements[Dark] += dark`, wrapping on overflow.
fn shift(w: &mut World, a: ActorKey, holy: i32, dark: i32) {
    if let Ok(x) = w.actor_mut(a) {
        x.elements[Element::Holy] = x.elements[Element::Holy].wrapping_add(holy);
        x.elements[Element::Dark] = x.elements[Element::Dark].wrapping_add(dark);
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A 10000 ms `default_buff` "EquipChange" on s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "EquipChange", 10000, 10000, beh));
}

/// Holy -100, dark +100, sets `BodyDarkElementUp` and broadcasts the buff state.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    shift(w, a, -100, 100);
    set_flag(w, a, BuffFlag::BodyDarkElementUp, true);
    bc(w, a);
}

/// Shows effect 5241, reverts the element shift, clears `BodyDarkElementUp` and broadcasts the buff state.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    show_effect_by_actor(w, a, 5241);
    shift(w, a, 100, -100);
    set_flag(w, a, BuffFlag::BodyDarkElementUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::common::test_flag;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    #[tokio::test(start_paused = true)]
    async fn equip_change_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let el = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.elements[Element::Holy], a.elements[Element::Dark]));
        let before = el(&fx).expect("pc");
        run(&mut fx, 27060, pc, pc, 1);
        assert_eq!(tr(&mut fx), [Tr::Apply { name: "EquipChange".into(), target: pc, life: 10000 }]);
        assert_eq!(el(&fx), Ok((before.0 - 100, before.1 + 100)));
        assert!(test_flag(&fx.t.w, pc, BuffFlag::BodyDarkElementUp));
        let sid = fx.sid;
        fx.t.ops(sid);
        fx.t.advance(10000).await;
        assert_eq!(el(&fx), Ok(before));
        assert!(!test_flag(&fx.t.w, pc, BuffFlag::BodyDarkElementUp));
        assert!(fx.t.ops(sid).contains(&0x0600), "effect 5241 at the end");
        assert!(fx.rng_args().is_empty());
        fx.check_clean("27060");
    }
}
