//! Element Weapon: gives the target's attacks an element bonus.
//! Registered ids: 3008, 3019, 3031, 3043, 3075, 3088.

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::weapon_element_up;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior};
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::element_shield::flag;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    0
}

/// Nothing while `d` has `"YugenKeiyaku"`; otherwise every `<E>Weapon` is removed (Fire/Water/Wind/Earth/Dark/Holy),
/// the six weapon flags cleared, then `<E>Weapon` is applied to `d` for 50000 ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, element: Element) {
    if additions::has(w, d, "YugenKeiyaku") {
        return;
    }
    for e in [Element::Fire, Element::Water, Element::Wind, Element::Earth, Element::Dark, Element::Holy] {
        let name = format!("{e:?}Weapon");
        if additions::has(w, d, &name) {
            additions::remove(w, d, &name);
        }
    }
    if let Ok(a) = w.actor_mut(d) {
        for &e in Element::ALL {
            if let Some(f) = weapon_element_up(e) {
                a.buff.set(f, false);
            }
        }
    }
    let mut b = default_buff(arg.skill.clone(), &format!("{element:?}Weapon"), 50000, 50000, Default::default());
    b.beh = vec![Box::new(Weapon(element))];
    additions::apply(w, d, b);
}

/// `(has, max(dual, main))` of skill `id`, `main` read from `list` only.
fn known(pc: &ActorPc, id: u32, list: SkillList) -> Option<i32> {
    let main = match list {
        SkillList::Skills2_1 => &pc.skills2_1,
        _ => &pc.skills2_2,
    };
    let has = main.contains_key(&id) || pc.dual_job_skills.iter().any(|s| s.id() == id);
    has.then(|| i32::from(lvmax(pc, id, &[list])))
}

/// The PC bonus: Soul of light (934, Holy) or Soul of darkness (935, Dark) `25 + 5 * lv`, else the element's own
/// mastery `5 * lv` (main level from `Skills2_1` only).
fn pc_bonus(pc: &ActorPc, e: Element) -> i32 {
    let id = match e {
        Element::Earth => 939,
        Element::Water => 937,
        Element::Fire => 936,
        Element::Wind => 938,
        Element::Holy => 940,
        Element::Dark => 941,
        Element::Neutral => 0,
    };
    let soul = match e {
        Element::Holy => known(pc, 934, SkillList::Skills2_1),
        Element::Dark => known(pc, 935, SkillList::Skills2_2),
        _ => None,
    };
    match soul {
        Some(lv) => 25 + 5 * lv,
        None => known(pc, id, SkillList::Skills2_1).map_or(0, |lv| 5 * lv),
    }
}

/// The handlers, with their element.
struct Weapon(Element);

impl Behavior for Weapon {
    /// `5 + 4 * level` plus the PC bonus, kept in the `ElementWeapon` variable.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        let mut v = 5 + 4 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
        if let Ok(pc) = w.pc(a) {
            v += pc_bonus(pc, e);
        }
        c.set_var("ElementWeapon", v);
        if let Ok(x) = w.actor_mut(a) {
            x.status.attack_elements_skill[e] = x.status.attack_elements_skill[e].wrapping_add(v);
        }
        flag(w, a, weapon_element_up(e), true);
    }

    /// Removes `"YugenKeiyaku"` first, then takes the stored value back off.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let e = self.0;
        if additions::has(w, a, "YugenKeiyaku") {
            additions::remove(w, a, "YugenKeiyaku");
        }
        let v = c.var("ElementWeapon");
        if let Ok(x) = w.actor_mut(a) {
            x.status.attack_elements_skill[e] = x.status.attack_elements_skill[e].wrapping_sub(v);
        }
        flag(w, a, weapon_element_up(e), false);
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
    use std::sync::Arc;

    use lumeris_db::buff::BuffFlag;
    use lumeris_db::skill::Skill;
    use lumeris_db::skill::data::SkillData;
    use lumeris_map_core::combat::additions::FnBehavior;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn cast(fx: &mut SkillFixture, id: u32, lv: u8) {
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let pc = fx.pc;
        let mut arg = fx.arg(id, lv, pc, pc);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        assert_eq!((e.try_cast)(fx.w(), pc, Some(pc), &mut arg), 0);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, lv));
    }

    fn learn(fx: &mut SkillFixture, id: u32, lv: u8) {
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            p.skills2_1.insert(id, Skill { data: Arc::new(SkillData { id, ..Default::default() }), level: lv, ..Skill::default() });
        }
    }

    fn atk(fx: &SkillFixture, e: Element) -> Option<i32> {
        fx.t.w.actor(fx.pc).ok().map(|a| a.status.attack_elements_skill[e])
    }

    /// 3008 (Fire) lv 4: 50000 ms, fire attack 5+16 = 21, WeaponFireElementUp; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn element_weapon_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        cast(&mut fx, 3008, 4);
        let pc = fx.pc;
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireWeapon".into(), target: pc, life: 50000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(atk(&fx, Element::Fire), Some(21));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::WeaponFireElementUp)));
        fx.t.advance(50_001).await;
        assert_eq!(atk(&fx, Element::Fire), Some(0));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::WeaponFireElementUp)));
        fx.check_clean("3008");
    }

    /// Fire mastery 936 lv 3 adds 15; Soul of light 934 lv 2 on Holy adds 25+10 instead of the Holy mastery.
    #[test]
    fn element_weapon_pc_bonuses() {
        let mut fx = SkillFixture::new();
        learn(&mut fx, 936, 3);
        cast(&mut fx, 3008, 1);
        assert_eq!(atk(&fx, Element::Fire), Some(9 + 15));
        learn(&mut fx, 934, 2);
        learn(&mut fx, 940, 5);
        cast(&mut fx, 3075, 1);
        assert_eq!(atk(&fx, Element::Fire), Some(0), "replaced");
        assert_eq!(atk(&fx, Element::Holy), Some(9 + 35));
    }

    /// With `YugenKeiyaku` on the target nothing happens.
    #[test]
    fn element_weapon_yugen_keiyaku_blocks() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let y = default_buff(None, "YugenKeiyaku", 10000, 10000, FnBehavior::default());
        additions::apply(fx.w(), pc, y);
        fx.trace();
        cast(&mut fx, 3019, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(atk(&fx, Element::Wind), Some(0));
    }
}
