//! Monster skill Alter Fate: the caster takes on one random element.
//! Registered ids: 7859.

use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

/// No pre-cast check.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Draws `rnd(1, 100)`: 1-20 Fire, 21-40 Water, 41-60 Wind, 61-80 Earth, else Dark; zeroes `elements_skill` for
/// all seven elements and sets the drawn one to 100; BUFF_CHANGE (not to self). Permanent. RNG: one `rnd(1, 100)`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    if w.resolve(s).is_none() {
        return;
    }
    // element roll
    let rnd = w.rnd(1, 100);
    let e = match rnd {
        1..=20 => Element::Fire,
        21..=40 => Element::Water,
        41..=60 => Element::Wind,
        61..=80 => Element::Earth,
        _ => Element::Dark,
    };
    let Ok(a) = w.actor_mut(s) else { return };
    a.status.elements_skill.0 = [0; 7];
    a.status.elements_skill[e] = 100;
    broadcast(w, EventType::BuffChange, None, s, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Each band's edges, from a mob holding Holy 30: only the drawn element is left at 100.
    #[test]
    fn alter_fate_trace() {
        for (r, e) in [(1, Element::Fire), (20, Element::Fire), (21, Element::Water), (60, Element::Wind), (80, Element::Earth), (81, Element::Dark), (100, Element::Dark)] {
            let mut fx = SkillFixture::new();
            let (mob, pc) = (fx.mob, fx.pc);
            if let Ok(a) = fx.t.w.actor_mut(mob) {
                a.status.elements_skill[Element::Holy] = 30;
            }
            fx.script([r]);
            cast(&mut fx, 7859, mob, pc, 1);
            assert_eq!(fx.rng_args(), [(1, 100)]);
            let mut want = [0; 7];
            want[e as usize] = 100;
            assert_eq!(fx.t.w.actor(mob).map(|a| a.status.elements_skill.0), Ok(want));
            fx.check_clean("7859");
        }
    }
}
