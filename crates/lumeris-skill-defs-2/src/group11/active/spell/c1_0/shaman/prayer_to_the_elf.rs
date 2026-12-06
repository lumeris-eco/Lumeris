//! Shaman skill 3162: Prayer to the Elf, strengthens the strongest field element around the caster.
//! Registered ids: 3162.

use std::any::Any;

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::default_buff};
use lumeris_map_core::combat::damage::element::{field_cell, field_elements, set_field_element};
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::prelude::*;

/// -17 when a skill actor is within 250 of the ground cell.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return 0 };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return 0 };
    if check_actor_skill_in_range(w, map_id, pos_x8to16(arg.x, info.width), pos_y8to16(arg.y, info.height), 250) { -17 } else { 0 }
}

/// Finds the strictly highest field element at the caster's cell (the first wins a tie, in `Element::ALL` order); a
/// non-Neutral one gives the buff `"<Element>PrayerToTheElf"` for 60000 ms.
/// RNG: none.
// the element is local to each cast, so a cast that finds nothing never reuses an earlier caster's element
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let (cx, cy) = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let (mut value, mut elem) = (0, Element::Neutral);
    for &e in Element::ALL {
        let v = field_elements(w, map_id, cx, cy, e);
        if value < v {
            (value, elem) = (v, e);
        }
    }
    if elem != Element::Neutral {
        let prefix = format!("{elem:?}PrayerToTheElf");
        let mut b = default_buff(arg.skill.clone(), prefix.clone(), 60000);
        b.class = Class::Custom("PrayerToTheElfBuff");
        b.beh = vec![Box::new(PrayerBuff { element: elem, center: (cx, cy), map_id, prefix, add: 0 })];
        additions::apply(w, s, b);
    }
}

/// The buff over the 5×5 cells around the caster's cell.
struct PrayerBuff {
    element: Element,
    center: (u8, u8),
    map_id: u32,
    prefix: String,
    add: u8,
}

impl PrayerBuff {
    // only cells inside the map are touched (`field_cell` is `None` outside it)
    fn cells(&self, w: &World) -> Vec<(u8, u8, u8)> {
        let (cx, cy) = (i32::from(self.center.0), i32::from(self.center.1));
        let mut v = Vec::new();
        for x in cx - 2..=cx + 2 {
            for y in cy - 2..=cy + 2 {
                if let (Ok(x), Ok(y)) = (u8::try_from(x), u8::try_from(y))
                    && let Some(f) = field_cell(w, self.map_id, x, y, self.element)
                {
                    v.push((x, y, f));
                }
            }
        }
        v
    }
}

impl Behavior for PrayerBuff {
    /// Stores each cell's field value in the variable named `prefix` plus x and y as three digits each, then adds
    /// `lv * 10` as u8 with wrapping.
    fn start(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        // the level of the addition's skill, not the cast level
        self.add = c.skill.as_ref().map_or(0, |k| k.level).wrapping_mul(10);
        for (x, y, f) in self.cells(w) {
            c.set_var(&format!("{}{x:03}{y:03}", self.prefix), i32::from(f));
            set_field_element(w, self.map_id, x, y, self.element, f.wrapping_add(self.add));
        }
    }
    /// Takes the field back.
    // the end subtracts this buff's own delta (wrapping, the inverse of the start), so overlapping prayers ending out
    // of order leave the field as it was
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        for (x, y, f) in self.cells(w) {
            set_field_element(w, self.map_id, x, y, self.element, f.wrapping_sub(self.add));
        }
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
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    /// The fixture map has no field elements: Neutral wins, no buff; a second cast on a placed skill is -17.
    #[test]
    fn prayer_to_the_elf_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = arg_at_pc(&fx, 3162);
        assert_eq!(cast_with(&mut fx, arg, 3162, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        let arg = arg_at_pc(&fx, 3011);
        cast_with(&mut fx, arg, 3011, pc, mob, 1);
        let arg = arg_at_pc(&fx, 3162);
        assert_eq!(cast_with(&mut fx, arg, 3162, pc, mob, 1).0, -17);
    }

    /// Holy 30 at the caster's cell: "HolyPrayerToTheElf" 60000; lv 2 raises the 5×5 cells by 20 and snapshots
    /// them; two prayers ending out of order give the field back.
    #[tokio::test(start_paused = true)]
    async fn prayer_to_the_elf_overlap_restores_field() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (map, x, y) = fx.t.w.actor(pc).map(|a| (a.map_id, a.x, a.y)).unwrap_or_default();
        let info = fx.t.w.maps[&map].info;
        let (cx, cy) = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
        set_field_element(&mut fx.t.w, map, cx, cy, Element::Holy, 30);
        set_field_element(&mut fx.t.w, map, cx + 2, cy + 2, Element::Holy, 5);
        let at = |fx: &SkillFixture, dx: u8| field_cell(&fx.t.w, map, cx + dx, cy + dx, Element::Holy);
        proc_only(&mut fx, 3162, pc, mob, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "HolyPrayerToTheElf".into(), target: pc, life: 60000 }]);
        assert_eq!((at(&fx, 0), at(&fx, 2), at(&fx, 3)), (Some(50), Some(25), Some(0)));
        let key = format!("HolyPrayerToTheElf{:03}{:03}", cx + 2, cy + 2);
        assert_eq!(additions::variable(&fx.t.w, pc, "HolyPrayerToTheElf", &key), Some(5));
        proc_only(&mut fx, 3162, mob, pc, 1);
        assert_eq!(at(&fx, 0), Some(60));
        fx.t.step(|w| additions::remove(w, pc, "HolyPrayerToTheElf"));
        assert_eq!((at(&fx, 0), at(&fx, 2)), (Some(40), Some(15)));
        fx.t.step(|w| additions::remove(w, mob, "HolyPrayerToTheElf"));
        assert_eq!((at(&fx, 0), at(&fx, 2)), (Some(30), Some(5)));
    }
}
