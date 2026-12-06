//! Treasure Hunter skill 2339: Search Treasure, points the client at a nearby treasure box.
//! Registered ids: 2339.

use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::packets::script::{navigation, navigation_cancel};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::spatial::get_length_d;
use lumeris_skill::kit::area::area;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const RANGE: [i16; 4] = [0, 5000, 7000, 10000];
const BOXES: [MobType; 3] = [MobType::TREASURE_BOX_MATERIAL, MobType::CONTAINER_MATERIAL, MobType::TIMBER_BOX_MATERIAL];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "SearchTreasure" buff on the caster for `10000 * lv` ms, then looks at the living treasure boxes within
/// `RANGE[lv]`; the chosen 8-bit cell goes out in the navigation packet (0x1A2C, type 0). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 10000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "SearchTreasure", lifetime, lifetime, FnBehavior { end: Some(end), ..Default::default() });
    additions::apply(w, s, b);
    // a level past `RANGE` or a caster without a session stops here, after the buff
    let (Some(&r), Some(sid)) = (RANGE.get(usize::from(lv)), w.session_of(s)) else { return };
    let Some(width) = w.resolve(s).and_then(|a| w.maps.get(&a.actor.map_id)).map(|m| m.info.width) else { return };
    let (mut count, mut arr_x, mut arr_y, mut length) = (0, 255u8, 255u8, 255f64);
    for act in area(w, s, r, false) {
        let Some(a) = w.resolve(act) else { continue };
        let Some(bd) = a.actor.as_mob().and_then(|m| m.base_data.as_ref()) else { continue };
        if !BOXES.contains(&bd.mob_type) || a.actor.hp == 0 {
            continue;
        }
        count += 1;
        let (bx, by) = (pos_x16to8(a.actor.x, width), pos_y16to8(a.actor.y, width));
        // intentional: the distance is measured from cell (0, 0), not from the caster, and Y is converted with the
        // map width; the client's arrow follows this choice
        if bx <= arr_x && by <= arr_y {
            let d = get_length_d(0, 0, i16::from(bx), i16::from(by));
            if d <= length {
                (length, arr_x, arr_y) = (d, bx, by);
            }
        }
    }
    if count == 0 {
        send_system_text(w, sid, "No target within search range.");
        return;
    }
    // intentional: the 8-bit cell is converted 16→8 a second time before it is sent; the client expects this value
    w.send(sid, navigation(pos_x16to8(i16::from(arr_x), width), pos_y16to8(i16::from(arr_y), width), 0));
    send_system_text(w, sid, "Search state entered.");
}

/// Tells the client the search state is over and cancels the navigation arrow.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Some(sid) = w.session_of(a) else { return };
    send_system_text(w, sid, "Search state lifted.");
    w.send(sid, navigation_cancel());
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::mob_type;

    fn sent(fx: &mut SkillFixture) -> Vec<Vec<u8>> {
        fx.t.sent(fx.sid)
    }

    /// No box in range: buff, "No target" message, no navigation.
    #[test]
    fn search_treasure_no_box() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        sent(&mut fx);
        assert_eq!(fx.cast(entry(2339), fx.pc, fx.pc, 1), 0);
        assert!(matches!(fx.trace().first(), Some(Tr::Apply { name, life: 10000, .. }) if name == "SearchTreasure"));
        assert!(!sent(&mut fx).iter().any(|p| p.get(..2) == Some(&[0x1A, 0x2C])));
    }

    /// A box at the fixture mob's cell; the arrow is the box cell converted 16→8 a second time, type 0.
    #[test]
    fn search_treasure_double_conversion() {
        let mut fx = SkillFixture::new();
        mob_type(&mut fx, MobType::TREASURE_BOX_MATERIAL);
        fx.script([]);
        sent(&mut fx);
        let (mx, my) = fx.t.w.actor(fx.mob).map(|a| (a.x, a.y)).unwrap_or_default();
        let width = fx.t.w.maps.values().next().map_or(0, |m| m.info.width);
        let (bx, by) = (pos_x16to8(mx, width), pos_y16to8(my, width));
        assert_eq!(fx.cast(entry(2339), fx.pc, fx.pc, 1), 0);
        let nav: Vec<_> = sent(&mut fx).into_iter().filter(|p| p.get(..2) == Some(&[0x1A, 0x2C])).collect();
        let (x, y) = (pos_x16to8(i16::from(bx), width), pos_y16to8(i16::from(by), width));
        assert_eq!(nav, [vec![0x1A, 0x2C, x, y, 0]]);
        fx.check_clean("2339");
    }
}
