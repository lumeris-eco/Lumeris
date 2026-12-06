//! Shield and weapon element selection.

use crate::global::{Element, ElementArray};

/// Element with the largest positive total of the four arrays; ties keep the lower element, nothing positive gives
/// Neutral. Shield: `elements` + the status item/skill/iris elements; weapon: the `attack_elements` family.
pub fn pick_element(
    own: &ElementArray<i32>,
    item: &ElementArray<i32>,
    skill: &ElementArray<i32>,
    iris: &ElementArray<i32>,
) -> Element {
    let mut best = (Element::Neutral, 0);
    for &e in Element::ALL {
        let t = own[e].wrapping_add(item[e]).wrapping_add(skill[e]).wrapping_add(iris[e]);
        if best.1 < t {
            best = (e, t);
        }
    }
    best.0
}
