//! Monster skills 7849-7854: an elemental blessing that replaces any earlier one.
//! Registered ids: 7849, 7850, 7851, 7852, 7853, 7854.

use lumeris_db::buff::{BuffFlag, body_element_up};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// The six elements and their display names, in element order.
const NAMES: [(Element, &str); 6] =
    [(Element::Fire, "Fire"), (Element::Water, "Water"), (Element::Wind, "Wind"), (Element::Earth, "Earth"), (Element::Holy, "Holy"), (Element::Dark, "Dark")];

fn name_of(e: Element) -> &'static str {
    NAMES.iter().find(|n| n.0 == e).map_or("Neutral", |n| n.1)
}

/// The element of a `"<Elem>Rise"` addition, read from its name (the handlers get only the addition).
fn element_of(c: &AdditionCore) -> Option<Element> {
    let n = c.name.strip_suffix("Rise")?;
    NAMES.iter().find(|x| x.1 == n).map(|x| x.0)
}

/// Returns -1 when the target already has `"<Elem>Rise"`.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, element: Element) -> i32 {
    let name = format!("{}Rise", name_of(element));
    if d.is_some_and(|d| additions::has(w, d, &name)) { -1 } else { 0 }
}

/// On `d`: removes the six `*Shield` additions, clears the six `Body*ElementUp` flags, zeroes `elements_skill` of
/// Earth, Water, Fire, Wind, Dark and Holy, then puts the 50000 ms `"<Elem>Rise"` buff on. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, element: Element) {
    for n in ["HolyShield", "DarkShield", "FireShield", "WaterShield", "WindShield", "EarthShield"] {
        if additions::has(w, d, n) {
            additions::remove(w, d, n);
        }
    }
    let Ok(x) = w.actor_mut(d) else { return };
    for f in [BuffFlag::BodyDarkElementUp, BuffFlag::BodyEarthElementUp, BuffFlag::BodyFireElementUp, BuffFlag::BodyWaterElementUp, BuffFlag::BodyWindElementUp, BuffFlag::BodyHolyElementUp] {
        x.buff.set(f, false);
    }
    for e in [Element::Earth, Element::Water, Element::Fire, Element::Wind, Element::Dark, Element::Holy] {
        x.status.elements_skill[e] = 0;
    }
    let name = format!("{}Rise", name_of(element));
    let b = default_buff(arg.skill.clone(), &name, 50000, 50000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Records `ElementRise_<Elem>` = 50, adds 50 to `elements_skill[e]` capped at 100, caps
/// `attack_elements_skill[e]` at 100 and sets the `Body<Elem>ElementUp` flag.
// intentional: no `BuffChange` is broadcast
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(e) = element_of(c) else { return };
    let key = format!("ElementRise_{}", name_of(e));
    c.set_var(&key, 50);
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    s.elements_skill[e] = s.elements_skill[e].wrapping_add(50).min(100);
    s.attack_elements_skill[e] = s.attack_elements_skill[e].min(100);
    if let Some(f) = body_element_up(e) {
        x.buff.set(f, true);
    }
}

/// Subtracts the recorded value (as i16), floors both arrays at 0 and clears the flag.
// intentional: when a later bless has zeroed this element, the subtraction still runs and is floored at 0
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(e) = element_of(c) else { return };
    let key = format!("ElementRise_{}", name_of(e));
    let v = i32::from(cast_i16(c.var(&key)));
    c.vars.retain(|(k, _)| *k != key);
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    s.elements_skill[e] = s.elements_skill[e].wrapping_sub(v).max(0);
    s.attack_elements_skill[e] = s.attack_elements_skill[e].max(0);
    if let Some(f) = body_element_up(e) {
        x.buff.set(f, false);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// 7849 (Fire) on the mob holding Water 30: Water zeroed, Fire 50 and BodyFireElementUp for 50000 ms; at the end
    /// Fire 0, flag off.
    #[tokio::test(start_paused = true)]
    async fn mob_element_bless_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.elements_skill[Element::Water] = 30;
        }
        fx.script([]);
        cast(&mut fx, 7849, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "FireRise".into(), target: mob, life: 50000 }]);
        let a = fx.t.w.actor(mob).expect("mob");
        assert_eq!((a.status.elements_skill[Element::Fire], a.status.elements_skill[Element::Water]), (50, 0));
        assert!(a.buff.test(BuffFlag::BodyFireElementUp));
        fx.t.advance(50_001).await;
        let a = fx.t.w.actor(mob).expect("mob");
        assert_eq!(a.status.elements_skill[Element::Fire], 0);
        assert!(!a.buff.test(BuffFlag::BodyFireElementUp));
        fx.check_clean("7849");
    }

    /// Every registration maps to its element's `<Elem>Rise`; `try_cast` returns -1 once present.
    #[test]
    fn mob_element_bless_ids_and_try_cast() {
        for (id, name) in [(7849, "FireRise"), (7850, "WindRise"), (7851, "WaterRise"), (7852, "EarthRise"), (7853, "HolyRise"), (7854, "DarkRise")] {
            let mut fx = SkillFixture::new();
            let mob = fx.mob;
            fx.script([]);
            cast(&mut fx, id, mob, mob, 1);
            assert_eq!(adds(&fx, mob), [name]);
            let e = entry(id);
            let mut arg = fx.arg(id, 1, mob, mob);
            assert_eq!(fx.t.step(|w| (e.try_cast)(w, mob, Some(mob), &mut arg)), -1);
        }
    }

    /// A second bless of another element zeroes the first one's value but keeps its addition; this is intentional.
    #[test]
    fn mob_element_bless_other_rise_only_zeroed() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        cast(&mut fx, 7849, mob, mob, 1);
        cast(&mut fx, 7851, mob, mob, 1);
        let a = fx.t.w.actor(mob).expect("mob");
        assert_eq!((a.status.elements_skill[Element::Fire], a.status.elements_skill[Element::Water]), (0, 50));
        assert_eq!(adds(&fx, mob), ["FireRise", "WaterRise"]);
    }
}
