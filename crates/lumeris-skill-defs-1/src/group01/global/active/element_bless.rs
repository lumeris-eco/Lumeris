//! Element Bless: an element resistance buff that shares the `<E>Shield` names with `element_shield`.
//! Registered ids: 3107, 3108, 3109, 3110, 3111, 3112.

use lumeris_db::buff::body_element_up;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::element_shield::{clear_shields, flag};

const LIFE: [i32; 6] = [0, 60000, 70000, 80000, 90000, 100000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element, _is_monster: bool) -> i32 {
    0
}

/// `is_monster` forces level 5 (no registered row sets it). Every `<E>Shield` is removed, the six body flags cleared,
/// then `<E>Shield` is applied to `d` for `LIFE[level]` (60..100 s), sharing the `element_shield` names.
/// RNG: none.
// a level above 5 applies nothing after the removals
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element, is_monster: bool) {
    let lv = if is_monster { 5 } else { lv };
    clear_shields(w, d);
    let Some(&life) = LIFE.get(usize::from(lv)) else { return };
    let mut b = default_buff(arg.skill.clone(), &format!("{element:?}Shield"), life, life, Default::default());
    b.beh = vec![Box::new(Bless(element))];
    additions::apply(w, d, b);
}

/// The handlers, with their element.
struct Bless(Element);

impl Behavior for Bless {
    /// `elements_skill[E] += 10 * level`, kept in the `ElementShield` variable; raises the body flag.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        let v = 10 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
        c.set_var("ElementShield", v);
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_add(v);
        }
        flag(w, a, body_element_up(e), true);
    }

    /// Takes the stored value back off and clears the body flag.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        let v = i32::from(cast_i16(c.var("ElementShield")));
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_sub(v);
        }
        flag(w, a, body_element_up(e), false);
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// 3110 (Earth) lv 2 on the mob: 70000 ms, earth +20, BodyEarthElementUp; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn element_bless_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 3110).expect("3110 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(3110, 2, pc, mob);
        arg.skill = Some(Skill { level: 2, ..arg.skill.unwrap_or_default() });
        assert_eq!((e.try_cast)(fx.w(), pc, Some(mob), &mut arg), 0);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.trace(), [Tr::Apply { name: "EarthShield".into(), target: mob, life: 70000 }]);
        assert!(fx.rng_args().is_empty());
        let earth = |fx: &SkillFixture| fx.t.w.actor(mob).ok().map(|a| (a.status.elements_skill[Element::Earth], a.buff.test(BuffFlag::BodyEarthElementUp)));
        assert_eq!(earth(&fx), Some((20, true)));
        fx.t.advance(70_001).await;
        assert_eq!(earth(&fx), Some((0, false)));
        fx.check_clean("3110");
    }

    #[test]
    fn element_bless_level_6_applies_nothing() {
        let mut fx = SkillFixture::new();
        let e = ROWS.iter().find(|e| e.id == 3107).expect("3107 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(3107, 6, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 6));
        assert!(!additions::has(&fx.t.w, pc, "FireShield"));
    }
}
