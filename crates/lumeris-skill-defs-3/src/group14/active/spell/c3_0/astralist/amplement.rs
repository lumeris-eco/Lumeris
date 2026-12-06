//! Amplement: strengthens the elements the party members already have, in attack and defence.
//! Registered ids: 3384.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::PartyId;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::world::spatial::get_actors_area;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{at, bc, buff, flag};

const LIFETIME: [i32; 6] = [0, 60000, 100000, 140000, 180000, 220000];
const EL_ADD: [i32; 6] = [0, 12, 14, 17, 21, 26];
const ELEMENTS: [(Element, &str); 4] = [
    (Element::Earth, "Earth"),
    (Element::Water, "Water"),
    (Element::Fire, "Fire"),
    (Element::Wind, "Wind"),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// In a party → every PC within 1200 of the caster (caster included, visible actors only) of the same party
/// (id ≠ 0), alive and not possessing; no party → the caster alone. The arg carries that list. Each gets "Amplement"
/// for `LIFETIME[lv]` ms; an existing one is ended and removed first. No random draws.
// A non-PC caster or a level above 5 does nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(life) = at(&LIFETIME, lv) else {
        return;
    };
    let Ok(party) = w.pc(s).map(|p| p.party_id) else {
        return;
    };
    let list = match party {
        Some(id) => get_actors_area(w, s, 1200, true, false)
            .into_iter()
            .filter(|&a| {
                w.pc(a).is_ok_and(|p| {
                    p.party_id == Some(id)
                        && id != PartyId(0)
                        && !p.buff.test(BuffFlag::Dead)
                        && p.possession_target == 0
                })
            })
            .collect(),
        None => vec![s],
    };
    arg.affected_actors.clone_from(&list);
    arg.init();
    for a in list {
        if additions::has(w, a, "Amplement") {
            additions::end_only(w, a, "Amplement");
            additions::remove(w, a, "Amplement");
        }
        let beh = FnBehavior {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        };
        additions::apply(w, a, buff(arg, "Amplement", life, beh));
    }
}

/// For Earth, Water, Fire and Wind, attack and defence each: when item + skill + iris > 0, adds `EL_ADD[lv]` to the
/// skill part (kept in a variable for the end); then sets FourElementImbue3RD.
// A level above 5 adds nothing.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(add) = at(&EL_ADD, lv_index(c)) else {
        return;
    };
    let Ok(x) = w.actor_mut(a) else { return };
    let st = &mut x.status;
    for (e, n) in ELEMENTS {
        let now = st.attack_elements_item[e]
            .wrapping_add(st.attack_elements_skill[e])
            .wrapping_add(st.attackelements_iris[e]);
        let v = if now > 0 { add } else { 0 };
        c.set_var(&format!("AmplementAttack{n}"), v);
        st.attack_elements_skill[e] = st.attack_elements_skill[e].wrapping_add(v);
    }
    for (e, n) in ELEMENTS {
        let now = st.elements_item[e]
            .wrapping_add(st.elements_skill[e])
            .wrapping_add(st.elements_iris[e]);
        let v = if now > 0 { add } else { 0 };
        c.set_var(&format!("Amplement{n}"), v);
        st.elements_skill[e] = st.elements_skill[e].wrapping_add(v);
    }
    flag(w, a, BuffFlag::FourElementImbue3RD, true);
    bc(w, a, true);
}

/// Takes the stored element bonuses back off and clears FourElementImbue3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        for (e, n) in ELEMENTS {
            st.attack_elements_skill[e] =
                st.attack_elements_skill[e].wrapping_sub(c.var(&format!("AmplementAttack{n}")));
            st.elements_skill[e] =
                st.elements_skill[e].wrapping_sub(c.var(&format!("Amplement{n}")));
        }
    }
    flag(w, a, BuffFlag::FourElementImbue3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_db::global::Element;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1, no party: the caster alone; Fire attack 5 → +12, Water defence 3 → +12, the rest 0; 60 s; reverted.
    #[tokio::test(start_paused = true)]
    async fn amplement_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.attack_elements_item[Element::Fire] = 5;
            a.status.elements_iris[Element::Water] = 3;
        }
        assert_eq!(cast(&mut fx, 3384, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("Amplement", pc, 60_000)]);
        let s = status(&fx, pc);
        assert_eq!(
            (
                s.attack_elements_skill[Element::Fire],
                s.elements_skill[Element::Water],
                s.elements_skill[Element::Fire]
            ),
            (12, 12, 0)
        );
        assert!(buff_on(&fx, pc, BuffFlag::FourElementImbue3RD));
        fx.t.advance(60_001).await;
        let s = status(&fx, pc);
        assert_eq!(
            (
                s.attack_elements_skill[Element::Fire],
                s.elements_skill[Element::Water]
            ),
            (0, 0)
        );
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3384 lv1");
    }

    /// In party 7: the caster is in its own area and gets it; a recast ends the old one first.
    #[test]
    fn amplement_party_recast() {
        let mut fx = SkillFixture::new();
        party(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 3384, 2, pc, mob);
        assert_eq!(fx.trace(), [apply("Amplement", pc, 100_000)]);
        cast(&mut fx, 3384, 2, pc, mob);
        assert_eq!(
            fx.trace(),
            [
                Tr::Remove {
                    name: "Amplement".into()
                },
                apply("Amplement", pc, 100_000)
            ]
        );
    }
}
