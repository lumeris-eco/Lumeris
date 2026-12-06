//! Monster skill 7890: mutation, switches the caster to one random element.
//! Registered ids: 7890.

use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::bc;

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Zero every skill element, then one random element to 100 (permanent), BUFF_CHANGE.
/// RNG: `w.rnd(1, 100)`: 1-20 Fire, 21-40 Water, 41-60 Wind, 61-80 Earth, else Dark.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    // every element has a slot in `elements_skill`
    if let Ok(x) = w.actor_mut(s) {
        x.status.elements_skill.0 = [0; 7];
    }
    // element roll
    let e = match w.rnd(1, 100) {
        1..=20 => Element::Fire,
        21..=40 => Element::Water,
        41..=60 => Element::Wind,
        61..=80 => Element::Earth,
        _ => Element::Dark,
    };
    if let Ok(x) = w.actor_mut(s) {
        x.status.elements_skill[e] = 100;
    }
    bc(w, s, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::reg::ROWS;

    #[test]
    fn mutation_trace() {
        let e = ROWS.iter().find(|e| e.id == 7890).unwrap();
        for (v, el) in [(1, Element::Fire), (21, Element::Water), (60, Element::Wind), (80, Element::Earth), (100, Element::Dark)] {
            let mut fx = SkillFixture::new();
            let (mob, pc) = (fx.mob, fx.pc);
            fx.t.w.actor_mut(mob).unwrap().status.elements_skill[Element::Holy] = 5;
            fx.script([v]);
            fx.mob_cast(e, mob, pc, 1);
            assert_eq!(fx.rng_args(), [(1, 100)]);
            let st = &fx.t.w.actor(mob).unwrap().status;
            assert_eq!(st.elements_skill[el], 100, "{v}");
            assert_eq!(st.elements_skill.0.iter().sum::<i32>(), 100, "{v}");
        }
    }
}
