//! Element Shield: raises one element resistance of the target.
//! Registered ids: 3007, 3018, 3030, 3042, 3076, 3133, 7843.

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::{BuffFlag, body_element_up};
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const LIFE: [i32; 6] = [0, 15000, 35000, 60000, 100000, 150000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element, _is_monster: bool) -> i32 {
    0
}

/// The monster version forces level 5 and targets the caster. Every `<E>Shield` is removed, the six body flags
/// cleared, then `<E>Shield` is applied to `d` for `LIFE[level]` ({0,15,35,60,100,150} s).
/// RNG: none.
// a level above 5 applies nothing after the removals
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element, is_monster: bool) {
    let (lv, d) = if is_monster { (5, s) } else { (lv, d) };
    clear_shields(w, d);
    let Some(&life) = LIFE.get(usize::from(lv)) else { return };
    let mut b = default_buff(arg.skill.clone(), &format!("{element:?}Shield"), life, life, Default::default());
    b.beh = vec![Box::new(Shield(element))];
    additions::apply(w, d, b);
}

/// Removes Holy/Dark/Fire/Water/Wind/EarthShield (in that order) and clears the six `Body<E>ElementUp` flags without
/// a packet; shared with `element_bless`.
pub(crate) fn clear_shields(w: &mut World, d: ActorKey) {
    for e in [Element::Holy, Element::Dark, Element::Fire, Element::Water, Element::Wind, Element::Earth] {
        let name = format!("{e:?}Shield");
        if additions::has(w, d, &name) {
            additions::remove(w, d, &name);
        }
    }
    if let Ok(a) = w.actor_mut(d) {
        for &e in Element::ALL {
            if let Some(f) = body_element_up(e) {
                a.buff.set(f, false);
            }
        }
    }
}

/// `5 * (max(dual, main) - 1)` of soul skill `id` (`Skills2_1`/`Skills2_2` or the dual-job skills) when the PC has it.
fn soul(pc: &ActorPc, id: u32, list: SkillList, k: i32) -> Option<i32> {
    let main = match list {
        SkillList::Skills2_1 => &pc.skills2_1,
        _ => &pc.skills2_2,
    };
    let has = main.contains_key(&id) || pc.dual_job_skills.iter().any(|s| s.id() == id);
    has.then(|| k * (i32::from(lvmax(pc, id, &[list])) - 1))
}

pub(crate) fn flag(w: &mut World, a: ActorKey, f: Option<BuffFlag>, on: bool) {
    if let (Ok(x), Some(f)) = (w.actor_mut(a), f) {
        x.buff.set(f, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// The handlers, with their element.
struct Shield(Element);

impl Behavior for Shield {
    /// `5 * level`, plus the Soul of light (934, Holy) or Soul of darkness (935, Dark) bonus for a PC.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        let mut v = 5 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
        if let Ok(pc) = w.pc(a) {
            let bonus = match e {
                Element::Holy => soul(pc, 934, SkillList::Skills2_1, 5),
                _ => None,
            }
            .or_else(|| if e == Element::Dark { soul(pc, 935, SkillList::Skills2_2, 5) } else { None });
            v = v.wrapping_add(bonus.unwrap_or(0));
        }
        c.set_var("ElementShield", v);
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_add(v);
        }
        flag(w, a, body_element_up(e), true);
    }

    /// Takes the stored value back off; a shield other than Holy/Dark also ends `"Amplement"`.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        let v = i32::from(cast_i16(c.var("ElementShield")));
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[e] = x.status.elements_skill[e].wrapping_sub(v);
        }
        if e != Element::Dark && e != Element::Holy {
            additions::end_only(w, a, "Amplement");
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
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn lv_arg(fx: &SkillFixture, id: u32, lv: u8) -> SkillArg {
        let mut arg = fx.arg(id, lv, fx.pc, fx.pc);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        arg
    }

    /// 3007 (Fire) lv 3 on the PC: 60000 ms, fire +15, BodyFireElementUp; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn element_shield_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 3007).expect("3007 registered");
        let pc = fx.pc;
        let mut arg = lv_arg(&fx, 3007, 3);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(pc), &mut arg), 0);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 3));
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireShield".into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
        let fire = |fx: &SkillFixture| fx.t.w.actor(pc).ok().map(|a| (a.status.elements_skill[Element::Fire], a.buff.test(BuffFlag::BodyFireElementUp)));
        assert_eq!(fire(&fx), Some((15, true)));
        fx.t.advance(60_001).await;
        assert_eq!(fire(&fx), Some((0, false)));
        fx.check_clean("3007");
    }

    /// A Water shield replaces the Fire one (same names): Fire's end runs first.
    #[test]
    fn element_shield_replaces_other_element() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        for (id, lv) in [(3007, 1), (3030, 2)] {
            let e = ROWS.iter().find(|e| e.id == id).expect("registered");
            let mut arg = lv_arg(&fx, id, lv);
            fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, lv));
        }
        let a = fx.t.w.actor(pc).ok();
        let st = a.map(|a| (a.status.elements_skill[Element::Fire], a.status.elements_skill[Element::Water], a.buff.test(BuffFlag::BodyFireElementUp)));
        assert_eq!(st, Some((0, 10, false)));
        assert!(!additions::has(&fx.t.w, pc, "FireShield") && additions::has(&fx.t.w, pc, "WaterShield"));
    }

    /// 7843 (monster Fire): level forced to 5 (150000 ms) and the caster is the target; the value uses the arg's
    /// skill level (1 here), not the forced 5.
    #[test]
    fn element_shield_monster_self_level_5() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 7843).expect("7843 registered");
        let (mob, pc) = (fx.mob, fx.pc);
        let mut arg = lv_arg(&fx, 7843, 1);
        fx.t.step(|w| (e.proc)(w, mob, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireShield".into(), target: mob, life: 150000 }]);
        assert_eq!(fx.t.w.actor(mob).ok().map(|a| a.status.elements_skill[Element::Fire]), Some(5));
    }

    /// Holy with Soul of light (934) lv 3 in Skills2_1: 5*lv + 5*(3-1).
    #[test]
    fn element_shield_holy_soul_bonus() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            let data = std::sync::Arc::new(lumeris_db::skill::data::SkillData { id: 934, ..Default::default() });
            p.skills2_1.insert(934, Skill { data, level: 3, ..Skill::default() });
        }
        let e = ROWS.iter().find(|e| e.id == 3076).expect("3076 registered");
        let mut arg = lv_arg(&fx, 3076, 2);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 2));
        assert_eq!(fx.t.w.actor(pc).ok().map(|a| a.status.elements_skill[Element::Holy]), Some(20));
    }
}
