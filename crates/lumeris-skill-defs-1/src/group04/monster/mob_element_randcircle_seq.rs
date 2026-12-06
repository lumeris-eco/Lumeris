//! Monster skills: element random circle follow-up, an elemental magic hit at a random point near the caster.
//! Registered ids: 7669, 7670, 7671, 7672, 7673, 7674, 7675, 7676, 7677, 7678.

use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    0
}

/// A random point within ±200 of the caster, every valid target within 100 of it, then
/// `magic_attack_6(list, element, 3.0)`; `arg.d_actor = 0xFFFFFFFF`, `arg.x/y` = the point's cell.
/// RNG: `w.rnd(x - 200, x + 200)`, `w.rnd(y - 200, y + 200)` → [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, element: Element) {
    let Some((sx, sy, map_id)) = w.resolve(s).map(|a| (i32::from(a.actor.x), i32::from(a.actor.y), a.actor.map_id)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    // point x
    let x = cast_i16(w.rnd(sx - 200, sx + 200));
    // point y
    let y = cast_i16(w.rnd(sy - 200, sy + 200));
    let list = area::targets_xy(w, s, x, y, 100);
    magic_attack_6(w, s, &list, arg, element, 3.0);
    arg.d_actor = 0xFFFF_FFFF;
    arg.x = pos_x16to8(x, info.width);
    arg.y = pos_y16to8(y, info.height);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::relement;

    /// The point lands on the PC; PC and partner (100 below) are valid for the mob: one magic hit of k 3.0 over two;
    /// args carry the cell.
    #[test]
    fn mob_element_randcircle_seq_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let mut arg = fx.arg(7669, 1, mob, pc);
        fx.script([PC_POS.0.into(), PC_POS.1.into(), 0, 0]);
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1, Element::Fire));
        let (x, y) = (i32::from(MOB_POS.0), i32::from(MOB_POS.1));
        assert_eq!(fx.rng_args(), [(x - 200, x + 200), (y - 200, y + 200), (0, 0), (0, 0)]);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { center: PC_POS, r: 100, .. }), "{tr:?}");
        assert_eq!(tr[1..], [Tr::Magic { n: 2, element: Element::Fire as u8, k: 3.0 }, relement()]);
        let info = fx.t.w.maps[&fx.t.w.actor(mob).unwrap().map_id].info;
        assert_eq!((arg.x, arg.y, arg.d_actor), (pos_x16to8(PC_POS.0, info.width), pos_y16to8(PC_POS.1, info.height), 0xFFFF_FFFF));
    }
}
