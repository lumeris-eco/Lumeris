//! Element Circle: raises one field element by 50 on the 3x3 cells around the cast cell for a while.
//! Registered ids: 3012, 3024, 3035, 3048, 3080, 3092, 7586, 7587, 7588, 7589, 7590, 7591.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class};
use lumeris_map_core::combat::damage::element::{field_cell, set_field_element};
use lumeris_map_core::world::spatial::check_actor_skill_in_range;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// -17 with a blocking placement within 100 of the cast cell, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _element: Element, _mob_use: bool) -> i32 {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return 0 };
    let Some((x, y)) = area::ground(w, s, arg) else { return 0 };
    if check_actor_skill_in_range(w, map_id, x, y, 100) { -17 } else { 0 }
}

/// Mob use is always level 5. Gives the caster a circle buff named "<Element>ElementCircle" for 25000 + 5000 * lv
/// ms, centred on the cast cell of the caster's map. No placement, no packet. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let life = 25000 + 5000 * i32::from(lv);
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    // the element's variant name, e.g. "FireElementCircle"
    let name = format!("{element:?}ElementCircle");
    let mut b = default_buff(arg.skill.clone(), &name, life, life, Default::default());
    b.class = Class::Custom("ElementCircleBuff");
    b.beh = vec![Box::new(CircleBuff { element, center: (arg.x, arg.y), map_id, prefix: name, added: Vec::new() })];
    additions::apply(w, s, b);
}

/// The circle buff: the 3x3 cells around the centre.
struct CircleBuff {
    element: Element,
    center: (u8, u8),
    map_id: u32,
    prefix: String,
    /// `(x, y, amount)` actually added at start.
    added: Vec<(u8, u8, u8)>,
}

impl CircleBuff {
    /// The cells of the 3x3 square inside the map.
    // cells are bounded by the map size, not just by 0..255
    fn cells(&self, w: &World) -> Vec<(u8, u8)> {
        let Some(info) = w.maps.get(&self.map_id).map(|m| m.info) else { return Vec::new() };
        let (cx, cy) = (i32::from(self.center.0), i32::from(self.center.1));
        let mut v = Vec::new();
        for x in cx - 1..=cx + 1 {
            for y in cy - 1..=cy + 1 {
                if let (Ok(x), Ok(y)) = (u8::try_from(x), u8::try_from(y))
                    && u16::from(x) < info.width
                    && u16::from(y) < info.height
                {
                    v.push((x, y));
                }
            }
        }
        v
    }

    fn key(&self, x: u8, y: u8) -> String {
        format!("{}{x:03}{y:03}", self.prefix)
    }
}

impl Behavior for CircleBuff {
    /// Stores each cell's element value in the variable `prefix + xxx + yyy` (3-digit x and y), then adds 50.
    // the add saturates at 255 instead of wrapping above 205
    fn start(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        for (x, y) in self.cells(w) {
            let v = field_cell(w, self.map_id, x, y, self.element).unwrap_or(0);
            c.set_var(&self.key(x, y), i32::from(v));
            let nv = v.saturating_add(50);
            set_field_element(w, self.map_id, x, y, self.element, nv);
            self.added.push((x, y, nv - v));
        }
    }
    /// Takes back from each cell what this circle added.
    // subtracting the added amount (instead of restoring the snapshot) keeps overlapping circles from leaving +50
    // behind
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        for (x, y, n) in std::mem::take(&mut self.added) {
            let v = field_cell(w, self.map_id, x, y, self.element).unwrap_or(0);
            set_field_element(w, self.map_id, x, y, self.element, v.saturating_sub(n));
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
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// Fire lv 2 (3012) at the PC's cell: "FireElementCircle" 35000 on the caster, 9 snapshot variables.
    #[tokio::test(start_paused = true)]
    async fn element_circle_fire_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        set_elem(&mut fx, Element::Fire, 7);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast_at_pc(&mut fx, 3012, pc, mob, 2).0, 0);
        assert_eq!(fx.trace(), [apply("FireElementCircle", pc, 35000)]);
        let (x, y) = PC_CELL;
        let key = format!("FireElementCircle{:03}{:03}", x + 1, y - 1);
        assert_eq!(additions::variable(&fx.t.w, pc, "FireElementCircle", &key), Some(7));
        let map = fx.t.w.actor(pc).map(|a| a.map_id).unwrap_or_default();
        assert_eq!(field_cell(&fx.t.w, map, x + 1, y - 1, Element::Fire), Some(57));
        assert_eq!(field_cell(&fx.t.w, map, x + 2, y, Element::Fire), Some(7));
        assert!(fx.rng_args().is_empty());
        fx.t.advance(35_001).await;
        assert!(!additions::has(&fx.t.w, pc, "FireElementCircle"));
        assert_eq!(field_cell(&fx.t.w, map, x + 1, y - 1, Element::Fire), Some(7));
        fx.check_clean("3012");
    }

    /// The mob ids are level 5 (50000 ms); a corner cell keeps the square inside the map.
    #[test]
    fn element_circle_mob_use_corner() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let e = entry(7591);
        let mut a = arg(&fx, 7591, 1, mob, pc);
        (a.x, a.y) = (0, 0);
        fx.t.step(|w| (e.proc)(w, mob, pc, &mut a, 1));
        assert_eq!(fx.trace(), [apply("DarkElementCircle", mob, 50000)]);
        for k in ["DarkElementCircle000000", "DarkElementCircle001001"] {
            assert_eq!(additions::variable(&fx.t.w, mob, "DarkElementCircle", k), Some(0));
        }
    }

    /// Two overlapping circles ending out of order give the field back; 230 + 50 saturates at 255 and each end takes
    /// back only what its circle added.
    #[test]
    fn element_circle_overlap_and_saturate() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let map = fx.t.w.actor(pc).map(|a| a.map_id).unwrap_or_default();
        set_field_element(&mut fx.t.w, map, 11, 10, Element::Dark, 230);
        let e = entry(7591);
        for k in [mob, pc] {
            let mut a = arg(&fx, 7591, 1, k, k);
            (a.x, a.y) = (10, 10);
            fx.t.step(|w| (e.proc)(w, k, k, &mut a, 1));
        }
        assert_eq!(field_cell(&fx.t.w, map, 10, 10, Element::Dark), Some(100));
        assert_eq!(field_cell(&fx.t.w, map, 11, 10, Element::Dark), Some(255));
        fx.t.step(|w| additions::remove(w, mob, "DarkElementCircle"));
        assert_eq!(field_cell(&fx.t.w, map, 10, 10, Element::Dark), Some(50));
        assert_eq!(field_cell(&fx.t.w, map, 11, 10, Element::Dark), Some(230));
        fx.t.step(|w| additions::remove(w, pc, "DarkElementCircle"));
        assert_eq!(field_cell(&fx.t.w, map, 10, 10, Element::Dark), Some(0));
        assert_eq!(field_cell(&fx.t.w, map, 11, 10, Element::Dark), Some(230));
    }

    /// The cast check gives -17 next to a placement.
    #[test]
    fn element_circle_try_cast_blocked() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let map = fx.t.w.actor(pc).map(|a| a.map_id).unwrap_or_default();
        let sk = lumeris_db::skill::Skill::default();
        lumeris_skill::kit::ground::place(&mut fx.t.w, sk, pc, map, 10050, 10050, lumeris_map_core::world::HandlerKind::Null, 0);
        assert_eq!(cast_at_pc(&mut fx, 3012, pc, pc, 1).0, -17);
    }
}
