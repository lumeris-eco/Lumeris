//! Element factors of attacks and heals, and the per-cell field elements of a map.

use std::collections::HashMap;

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::global::{Element, ElementArray, pos_x16to8, pos_y16to8};
use lumeris_db::map::MapInfo;

use crate::combat::additions::Buff;
use crate::combat::skill_util::{SkillList, lvmax};
use crate::world::World;

/// Bonus row of `DEFAULT_BONUS` by `[attack element, defence element]` (indexed by `Element as usize`).
pub const EF_TYPE: [[usize; 7]; 7] = [
    [0, 0, 0, 0, 0, 0, 0],
    [0, 5, 2, 6, 0, 3, 7],
    [0, 6, 5, 0, 2, 3, 7],
    [0, 2, 0, 5, 5, 3, 7],
    [0, 0, 6, 2, 5, 3, 7],
    [0, 6, 6, 6, 6, 5, 1],
    [0, 4, 4, 4, 4, 6, 5],
];

/// Element factor by `[type, defence level]`; the type comes from `EF_TYPE`, the level from `def_element_level`.
#[rustfmt::skip]
pub const DEFAULT_BONUS: [[f32; 21]; 9] = [
    [0.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00],
    [0.00, 1.20, 1.30, 1.40, 1.50, 1.60, 1.70, 1.80, 1.90, 2.00, 2.15, 2.30, 2.45, 2.60, 2.75, 2.90, 3.05, 3.20, 3.35, 3.50, 3.80],
    [0.00, 1.20, 1.30, 1.40, 1.50, 1.60, 1.70, 1.80, 1.90, 2.00, 2.10, 2.20, 2.30, 2.40, 2.50, 2.65, 2.80, 2.95, 3.10, 3.30, 3.50],
    [0.00, 1.05, 1.10, 1.15, 1.20, 1.25, 1.30, 1.35, 1.40, 1.45, 1.50, 1.55, 1.60, 1.65, 1.70, 1.75, 1.80, 1.85, 1.90, 1.95, 2.00],
    [0.00, 1.05, 1.10, 1.15, 1.20, 1.25, 1.30, 1.35, 1.40, 1.45, 1.50, 1.55, 1.60, 1.65, 1.70, 1.75, 1.80, 1.85, 1.90, 1.95, 2.00],
    [0.00, 0.90, 0.80, 0.70, 0.60, 0.50, 0.40, 0.30, 0.20, 0.10, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    [0.00, 0.95, 0.90, 0.85, 0.80, 0.75, 0.70, 0.65, 0.60, 0.55, 0.50, 0.45, 0.40, 0.35, 0.30, 0.25, 0.20, 0.15, 0.10, 0.05, 0.00],
    [0.00, 0.97, 0.94, 0.91, 0.88, 0.85, 0.82, 0.79, 0.76, 0.73, 0.70, 0.67, 0.64, 0.61, 0.58, 0.55, 0.52, 0.49, 0.46, 0.43, 0.40],
    [0.00, 0.99, 0.96, 0.93, 0.90, 0.87, 0.84, 0.81, 0.79, 0.76, 0.73, 0.70, 0.67, 0.64, 0.61, 0.59, 0.56, 0.53, 0.50, 0.47, 0.44],
];

/// Defence element level: `< 10` → 1, then one level per 5 points, capped at 20.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
pub fn def_element_level(v: i32) -> usize {
    if v < 10 { 1 } else { ((v / 5) as usize).min(20) }
}

/// Element factor: the table value, plus `atk_value / 100` for types 1..=3 or `atk_value / 400` for type 4.
pub fn element_factor(atk_value: i32, def_value: i32, ty: usize) -> f32 {
    let mut f = DEFAULT_BONUS[ty.min(8)][def_element_level(def_value)];
    if ty == 4 {
        f += atk_value as f32 / 400.0;
    } else if (1..4).contains(&ty) {
        f += atk_value as f32 / 100.0;
    }
    f
}

/// Wrapping i32 sum of the element terms.
fn sum(parts: &[i32]) -> i32 {
    parts.iter().fold(0i32, |a, &b| a.wrapping_add(b))
}

/// Square root in f64, narrowed to f32 (not a float→int cast).
#[allow(clippy::cast_possible_truncation)]
fn sqrt_f32(x: f64) -> f32 {
    x.sqrt() as f32
}

/// The element with the largest `base + skill` value, in element order: strict, so ties keep the earlier element
/// and all <= 0 stays Neutral 0.
fn strongest(base: &ElementArray<i32>, skill: &ElementArray<i32>) -> (Element, i32) {
    let mut best = (Element::Neutral, 0);
    for &e in Element::ALL {
        let v = base[e].wrapping_add(skill[e]);
        if best.1 < v {
            best = (e, v);
        }
    }
    best
}

fn attack_element(s: &Actor, field: &dyn Fn(Element) -> i32) -> (Element, i32) {
    let (e, v) = match s {
        Actor::Pc(_) => {
            let (st, e) = (&s.status, s.weapon_element());
            (e, sum(&[st.attack_elements_item[e], st.attack_elements_skill[e], st.attackelements_iris[e]]))
        }
        _ => strongest(&s.attack_elements, &s.status.attack_elements_skill),
    };
    (e, v.wrapping_add(field(e)))
}

fn def_element(d: &Actor, field: &dyn Fn(Element) -> i32) -> (Element, i32) {
    let (e, v) = match d {
        Actor::Pc(_) => {
            let (st, e) = (&d.status, d.shield_element());
            (e, sum(&[st.elements_item[e], st.elements_skill[e], st.elements_iris[e]]))
        }
        _ => strongest(&d.elements, &d.status.elements_skill),
    };
    let mut r = (e, v.wrapping_add(field(e)));
    if d.status.additions.contains_key("WaterFrozenElement") {
        r = (Element::Water, 100);
    }
    if d.status.additions.contains_key("StoneFrozenElement") {
        r = (Element::Earth, 100);
    }
    r
}

/// The normal attack's element factor: `efcal(w, s, d, Neutral, 0, false)`.
pub fn element_bonus(w: &World, s: &Actor, d: &Actor) -> f32 {
    efcal(w, s, d, Element::Neutral, 0, false)
}

/// Element factor of `s` attacking (or healing, `heal`) `d` with `skill_element`; `skill_type` 0 physical, 1 magic.
/// Both tiles are read on d's map; a missing map gives field 0 at (0, 0).
pub fn efcal(w: &World, s: &Actor, d: &Actor, skill_element: Element, skill_type: u8, heal: bool) -> f32 {
    let map = d.map_id;
    let (mw, mh) = map_info(w, map).map_or((0, 0), |m| (m.width, m.height));
    let (sx, sy) = (pos_x16to8(s.x, mw), pos_y16to8(s.y, mh));
    let (dx, dy) = (pos_x16to8(d.x, mw), pos_y16to8(d.y, mh));
    let s_field = |e| field_elements(w, map, sx, sy, e);
    let d_field = |e| field_elements(w, map, dx, dy, e);
    let (mut ae, mut av) = attack_element(s, &s_field);
    let (mut de, mut dv) = def_element(d, &d_field);
    if matches!(s, Actor::Mob(m) if !m.another) {
        (ae, av) = (Element::Neutral, 100);
    }
    if skill_element != Element::Neutral {
        let (st, e) = (&s.status, skill_element);
        ae = e;
        av = sum(&[
            if skill_type == 1 { 100 } else { 0 },
            s.attack_elements[e],
            st.attack_elements_item[e],
            st.attack_elements_skill[e],
            st.attackelements_iris[e],
            s_field(e),
        ]);
    }
    if let Actor::Pc(pc) = s {
        use Element::*;
        for (id, e) in [(939, Earth), (936, Fire), (937, Water), (938, Wind), (940, Holy), (941, Dark)] {
            if pc.skills2_1.contains_key(&id) || pc.dual_job_skills.iter().any(|k| k.id() == id) {
                let lv = i32::from(lvmax(pc, id, &[SkillList::Skills2_1]));
                if ae == e {
                    av = av.min(200 + lv * 5);
                }
                // intentional: the attacker's contract skill also caps the defender's value
                if de == e {
                    dv = dv.min(100 + lv * 5);
                }
            }
        }
    }
    if skill_type == 1
        && !matches!(skill_element, Element::Neutral | Element::Holy | Element::Dark)
        && s.status.additions.contains_key("Astralist")
    {
        av = av.wrapping_add(buff_var(s, "Astralist", "Astralist"));
    }
    if s.status.additions.contains_key("DecreaseWeapon") {
        (ae, av) = (Element::Neutral, 0);
    }
    if d.status.additions.contains_key("DecreaseShield") {
        (de, dv) = (Element::Neutral, 0);
    }
    let mut res = if heal {
        let (el, it, ir) = (&d.elements, &d.status.elements_item, &d.status.elements_iris);
        let dark = sum(&[el[Element::Dark], it[Element::Dark], d_field(Element::Dark)]);
        if dark <= 100 {
            let holy = sum(&[el[Element::Holy], it[Element::Holy], ir[Element::Holy], d_field(Element::Holy)]);
            (1.0 + sqrt_f32(f64::from(holy) / 100.0)) * sqrt_f32(1.0 - f64::from(dark) / 100.0)
        } else {
            -sqrt_f32(f64::from(dark.wrapping_add(ir[Element::Dark])) / 100.0 - 1.0)
        }
    } else {
        element_factor(av, dv, EF_TYPE[ae as usize][de as usize])
    };
    if let Some(&v) = s.status.add_element.get(&(de as u8)) {
        res *= 1.0 + v as f32 / 100.0;
    }
    if let Some(&v) = d.status.sub_element.get(&(ae as u8)) {
        res *= 1.0 - v as f32 / 100.0;
    }
    res
}

/// Variable `key` of the buff `name`; 0 when the buff is missing, a placeholder, or has no such key.
fn buff_var(a: &Actor, name: &str, key: &str) -> i32 {
    a.status.additions.get(name).and_then(|x| x.as_any().downcast_ref::<Buff>()).map_or(0, |b| b.core.var(key))
}

/// Attack element and value without the field term (`efcal` adds it on d's map): PC → the weapon element and its
/// item + skill + iris value; others → the strict max of `attack_elements + attack_elements_skill`.
pub fn get_attack_element(s: &Actor) -> (Element, i32) {
    attack_element(s, &|_| 0)
}

/// Defence element and value without the field term: PC → the shield element and its item + skill + iris value;
/// others → the strict max of `elements + elements_skill`; `WaterFrozenElement` → Water 100,
/// `StoneFrozenElement` → Earth 100.
pub fn get_def_element(d: &Actor) -> (Element, i32) {
    def_element(d, &|_| 0)
}

/// Written field-element cells, keyed by the `MapInfo` id: the write goes to the map info, which an instance shares
/// with its template.
pub type FieldOverlay = HashMap<(u32, Element, u8, u8), u8>;

fn map_info(w: &World, map_id: u32) -> Option<&'static MapInfo> {
    w.maps.get(&map_id).map(|m| m.info).or_else(|| gd().maps.get_or_template(map_id))
}

/// The tile's field element value; 0 without the map or outside it.
pub fn field_elements(w: &World, map_id: u32, x: u8, y: u8, e: Element) -> i32 {
    field_cell(w, map_id, x, y, e).map_or(0, i32::from)
}

/// The tile's field element cell (written value, else the map's own): `None` without the map or outside it.
pub fn field_cell(w: &World, map_id: u32, x: u8, y: u8, e: Element) -> Option<u8> {
    let m = map_info(w, map_id)?;
    let base = m.element_at(e, x, y)?;
    Some(w.combat.field_elements.get(&(m.id, e, x, y)).copied().unwrap_or(base))
}

/// Writes the tile's field element cell; a cell outside the map is not written.
pub fn set_field_element(w: &mut World, map_id: u32, x: u8, y: u8, e: Element, v: u8) {
    let Some(m) = map_info(w, map_id) else { return };
    let f = &mut w.combat.field_elements;
    match m.element_at(e, x, y) {
        Some(base) if base == v => f.remove(&(m.id, e, x, y)),
        Some(_) => f.insert((m.id, e, x, y), v),
        None => None,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_levels() {
        assert_eq!(def_element_level(0), 1);
        assert_eq!(def_element_level(10), 2);
        assert_eq!(def_element_level(14), 2);
        assert_eq!(def_element_level(99), 19);
        assert_eq!(def_element_level(100), 20);
        assert_eq!(def_element_level(500), 20);
        assert_eq!(element_factor(0, 0, 0), 1.0);
        assert!((element_factor(100, 0, 1) - 2.2).abs() < 1e-6);
        assert!((element_factor(100, 0, 4) - 1.3).abs() < 1e-6);
    }
}
