//! Oratio: lowers the light resistance of valid targets around the caster (60% chance each).
//! Registered ids: 27058.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::area::area;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::assumptio::effect_on;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each actor within 1500 of s: a roll `rnd(1, 100)` (every actor, before the target test); valid and
/// `roll <= 60` → a 300000 ms `default_buff` "Oratio" on act applied twice, then show-effect 5445 on act at
/// `(arg.x, arg.y)` from s. RNG: one roll per area actor, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area(w, s, 1500, true) {
        // the roll is drawn for every actor, valid or not
        let numd = w.rnd(1, 100);
        if check_valid_attack_target(w, s, act) && numd <= 60 {
            // intentional (client-visible): applying the buff twice gives start, end, start; the second apply takes an
            // identical fresh buff (same packets and final state)
            for _ in 0..2 {
                let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
                additions::apply(w, act, default_buff(arg.skill.clone(), "Oratio", 300_000, 300_000, beh));
            }
            effect_on(w, s, act, 5445, arg.x, arg.y);
        }
    }
}

/// Sends `text` as a system message when `a` is a PC with a session.
fn message(w: &mut World, a: ActorKey, text: &str) {
    if let Some(sid) = w.pc(a).ok().and_then(|_| w.session_of(a)) {
        send_system_text(w, sid, text);
    }
}

/// Tells a PC, sets `BodyLightElementDown` and broadcasts the buff state.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    message(w, a, "Light resistance reduced");
    set_flag(w, a, BuffFlag::BodyLightElementDown, true);
    bc(w, a);
}

/// Tells a PC, clears `BodyLightElementDown` and broadcasts the buff state.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    message(w, a, "Light resistance restored");
    set_flag(w, a, BuffFlag::BodyLightElementDown, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::common::test_flag;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{run, tr};

    fn cast(draw: i32) -> (SkillFixture, Vec<Tr>) {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = area(&fx.t.w, mob, 1500, true).len();
        fx.script(vec![draw; n]);
        run(&mut fx, 27058, mob, pc, 1);
        assert_eq!(fx.rng_args(), vec![(1, 100); n], "one draw per area actor");
        let t = tr(&mut fx);
        (fx, t)
    }

    /// Mob caster, every roll = 60: the PC gets Oratio twice (start, end, start), the flag stays on.
    #[test]
    fn oratio_trace() {
        let (mut fx, t) = cast(60);
        let pc = fx.pc;
        let apply = Tr::Apply { name: "Oratio".into(), target: pc, life: 300_000 };
        assert_eq!(t.iter().filter(|x| **x == apply).count(), 2);
        assert!(test_flag(&fx.t.w, pc, BuffFlag::BodyLightElementDown));
        fx.check_clean("27058");
    }

    /// Every roll = 61: nothing applied.
    #[test]
    fn oratio_roll_fails() {
        let (fx, t) = cast(61);
        assert!(t.is_empty());
        assert!(!test_flag(&fx.t.w, fx.pc, BuffFlag::BodyLightElementDown));
    }

    /// Area [s (invalid), m1, m2] with draws [10, 61, 60]: m1 untouched; m2 gets start BC, end BC, start BC,
    /// then show-effect 5445.
    #[test]
    fn oratio_area() {
        let mut fx = SkillFixture::new();
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        let list = area(&fx.t.w, mob, 1500, true);
        assert_eq!(list.len(), 3);
        assert!(list.contains(&mob) && list.contains(&pc) && list.contains(&partner));
        let valid: Vec<_> = list.iter().copied().filter(|&a| a != mob).collect();
        let (m1, m2) = (valid[0], valid[1]);
        let draws: Vec<i32> = list.iter().map(|&a| if a == mob { 10 } else if a == m1 { 61 } else { 60 }).collect();
        fx.script(draws);
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 27058, mob, pc, 1);
        let t = tr(&mut fx);
        let apply = |k| Tr::Apply { name: "Oratio".into(), target: k, life: 300_000 };
        assert!(!t.contains(&apply(m1)));
        assert_eq!(t.iter().filter(|x| **x == apply(m2)).count(), 2);
        assert!(test_flag(&fx.t.w, m2, BuffFlag::BodyLightElementDown));
        let ops: Vec<u16> = fx.t.ops(sid).into_iter().filter(|&o| o == 0x157C || o == 0x0600).collect();
        assert_eq!(ops, [0x157C, 0x157C, 0x157C, 0x0600], "start BC, end BC, start BC, SHOW_EFFECT");
    }
}
