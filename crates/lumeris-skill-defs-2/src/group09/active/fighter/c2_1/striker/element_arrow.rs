//! Striker element arrows: a Neutral shot that gives the target an element shield.
//! Registered ids: 2149, 2150, 2151, 2152.

use std::any::Any;

use lumeris_db::buff::{BuffFlag, body_element_up};
use lumeris_db::global::{ActorType, AttackType};
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{count_item, get_possessed_actor, is_equipment_right, take_item};
use lumeris_map_core::events::{EventType, SkillArgType};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::at;

const LIFE: [i32; 6] = [0, 10000, 12000, 14000, 16000, 18000];
const SHIELDS: [&str; 6] = ["HolyShield", "DarkShield", "FireShield", "WaterShield", "WindShield", "EarthShield"];
const BODY_UP: [BuffFlag; 6] = [
    BuffFlag::BodyDarkElementUp,
    BuffFlag::BodyEarthElementUp,
    BuffFlag::BodyFireElementUp,
    BuffFlag::BodyWaterElementUp,
    BuffFlag::BodyWindElementUp,
    BuffFlag::BodyHolyElementUp,
];

/// The arrow item of each element (0 for the others).
fn item_of(e: Element) -> u32 {
    match e {
        Element::Earth => 10026505,
        Element::Water => 10026504,
        Element::Fire => 10026500,
        Element::Wind => 10026507,
        _ => 0,
    }
}

/// The shield buff name: the element name followed by `Shield`.
fn shield_name(e: Element) -> &'static str {
    match e {
        Element::Fire => "FireShield",
        Element::Water => "WaterShield",
        Element::Wind => "WindShield",
        Element::Earth => "EarthShield",
        Element::Holy => "HolyShield",
        Element::Dark => "DarkShield",
        Element::Neutral => "NeutralShield",
    }
}

/// A bow on the (possession host's) right hand, else -5; one arrow item of the element is taken: none in stock
/// but that item held in the left hand → -55, none in stock otherwise → -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, element: Element) -> i32 {
    if !check_possible(w, s) {
        return -5;
    }
    let item = item_of(element);
    let left = w.pc(s).ok().and_then(|p| p.inventory.equipment(EquipSlot::LeftHand)).map(|i| i.id);
    if count_item(w, s, item) > 0 {
        take_item(w, s, item, 1);
        0
    } else if left == Some(item) {
        -55
    } else {
        -2
    }
}

/// True for a non-PC caster; a PC needs a bow on the right hand of its possession host (itself when not possessing).
fn check_possible(w: &World, s: ActorKey) -> bool {
    if w.resolve(s).is_none_or(|a| a.actor.actor_type() != ActorType::Pc) {
        return true;
    }
    let host = get_possessed_actor(w, s);
    is_equipment_right(w, host, &[ItemType::BOW])
}

/// A non-PC caster uses lv 5; ends the six element shields on `d` in `SHIELDS` order, clears the six body flags
/// (no buff-change broadcast); `arg_type = Active`, attack type STAB; one Neutral physical attack at 1.0;
/// then the "<Element>Shield" buff on `d` for `LIFE[lv]` ms. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element) {
    let lv = if w.resolve(s).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) { lv } else { 5 };
    for n in SHIELDS {
        if additions::has(w, d, n) {
            additions::remove(w, d, n);
        }
    }
    if let Ok(a) = w.actor_mut(d) {
        for f in BODY_UP {
            a.buff.set(f, false);
        }
    }
    arg.arg_type = SkillArgType::Active;
    arg.attack_type = AttackType::Stab as u8;
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.0);
    let life = at(&LIFE, lv).unwrap_or(0);
    let mut b = default_buff(arg.skill.clone(), shield_name(element), life);
    b.beh.push(Box::new(ElementShield { element }));
    additions::apply(w, d, b);
}

/// Start/end handlers of an element shield: +60 to the skill's element (stored, then taken back) and its body flag.
struct ElementShield {
    element: Element,
}

impl Behavior for ElementShield {
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        c.set_var("ElementShield", 60);
        let Ok(actor) = w.actor_mut(a) else { return };
        let v = &mut actor.status.elements_skill[self.element];
        *v = v.wrapping_add(60);
        if let Some(f) = body_element_up(self.element) {
            actor.buff.set(f, true);
        }
        broadcast(w, EventType::BuffChange, None, a, true);
    }
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let value = i32::from(lumeris_map_core::combat::numcast::cast_i16(c.var("ElementShield")));
        let Ok(actor) = w.actor_mut(a) else { return };
        let v = &mut actor.status.elements_skill[self.element];
        *v = v.wrapping_sub(value);
        if let Some(f) = body_element_up(self.element) {
            actor.buff.set(f, false);
        }
        broadcast(w, EventType::BuffChange, None, a, true);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// 2149 Fire lv 1 PC→mob: a Neutral physical attack at 1.0, then FireShield 10000 ms: Fire +60 and the body
    /// flag; reverted.
    #[tokio::test(start_paused = true)]
    async fn element_arrow_fire_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2149, 1, pc, mob);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1, Element::Fire));
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 1.0, 1), Tr::Apply { name: "FireShield".into(), target: mob, life: 10000 }]);
        let fire = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.elements_skill[Element::Fire], a.buff.test(BuffFlag::BodyFireElementUp)));
        assert_eq!(fire(&fx), Ok((60, true)));
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        fx.t.advance(10_001).await;
        assert_eq!(fire(&fx), Ok((0, false)));
        fx.check_clean("2149 lv1");
    }

    /// A mob caster uses lv 5 (18000 ms); an old WaterShield is ended first.
    #[test]
    fn element_arrow_mob_caster_is_lv5_and_replaces_shields() {
        let mut fx = SkillFixture::new();
        // mob→PC physical attack: hit, then the avoid roll succeeds (no more draws)
        fx.script([6, 10]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2150, 1, mob, pc);
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "WaterShield", 5000)));
        fx.trace();
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1, Element::Water));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Remove { name: "WaterShield".into() }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "WaterShield".into(), target: pc, life: 18000 }));
    }

    #[test]
    fn element_arrow_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2151), fx.pc, fx.mob, 1), -5);
    }
}
