//! Camp: pitches the PC's tent at the cast cell.
//! Registered ids: 712.

use lumeris_db::actor::ActorEventType;
use lumeris_db::item::SearchType;
use lumeris_db::map::info::MapFlags;
use lumeris_skill::kit::ground::place_event;
use lumeris_skill::prelude::*;

const TENT_ITEM: u32 = 10037900;
const TENT_EVENT: u32 = 0xF000_1233;

/// -37 without the tent item; on a walkable cell of a non-`HEALING` map without a tent the item loses 1 durability
/// and the cast proceeds; -18 with a tent up; -6 otherwise.
// intentional: durability drops here in `try_cast`, with no packet and no floor (0 wraps to 65535)
// a cast cell outside the map is -6
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Ok(pc) = w.pc(s) else { return -37 };
    let Some(slot) = pc.inventory.get_item_by(TENT_ITEM, SearchType::ItemId).map(|i| i.slot) else { return -37 };
    let tent = pc.tent_actor.is_some();
    let Some(info) = w.maps.get(&pc.map_id).map(|m| m.info) else { return -6 };
    let walkable = info.walkable_at(arg.x, arg.y).is_some_and(|v| v != 0);
    if walkable && !info.flags.test(MapFlags::HEALING) && !tent {
        if let Some(it) = w.pc_mut(s).ok().and_then(|p| p.inventory.get_item_mut(slot)) {
            it.durability = it.durability.wrapping_sub(1);
        }
        return 0;
    }
    if tent { -18 } else { -6 }
}

/// Places the PC's tent event actor at the cast cell. RNG: none.
// the title is plain concatenation, so a name containing braces is kept as typed
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(name) = w.pc(s).map(|p| p.name.clone()) else { return };
    let Some(k) = place_event(w, s, arg, TENT_EVENT, 2000, ActorEventType::Tent, format!("{name}'s tent")) else { return };
    if let Ok(p) = w.pc_mut(s) {
        p.tent_actor = Some(k);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::Actor;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn camp_try_cast_minus_37_without_tent_item() {
        let mut fx = SkillFixture::new();
        let e = ROWS.iter().find(|e| e.id == 712).expect("712 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), -37);
    }

    fn with_tent_item(fx: &mut SkillFixture) -> u32 {
        let pc = fx.pc;
        let item = lumeris_db::item::instance::Item { id: TENT_ITEM, durability: 0, stack: 1, ..Default::default() };
        let p = fx.w().pc_mut(pc).expect("pc");
        let items = &lumeris_db::data::gd().items.items;
        p.inventory.add_item(lumeris_db::item::ContainerType::Body, item, items).map_or(0, |a| a.slot)
    }

    /// Walkable fixture cell: durability 0 wraps to 65535 (no floor), the tent is placed with the PC's title.
    #[test]
    fn camp_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let slot = with_tent_item(&mut fx);
        let e = ROWS.iter().find(|e| e.id == 712).expect("712 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(712, 1, pc, pc);
        (arg.x, arg.y) = (128, 128);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(pc), &mut arg), 0);
        assert_eq!(fx.t.w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map(|i| i.durability), Some(u16::MAX));
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        let tent = fx.t.w.pc(pc).ok().and_then(|p| p.tent_actor).expect("tent placed");
        let a = fx.t.w.actor(tent).expect("tent actor");
        let name = fx.t.w.pc(pc).map(|p| p.name.clone()).unwrap_or_default();
        assert!(matches!(a, Actor::Event(ev) if ev.event_type == ActorEventType::Tent && ev.title() == format!("{name}'s tent")));
        assert_eq!((a.x, a.y, a.invisible), (50, -50, false));
        // a second cast with the tent up: -18
        assert_eq!((e.try_cast)(fx.w(), pc, Some(pc), &mut arg), -18);
        fx.check_clean("712");
    }

    /// A name with braces is kept as typed in the title.
    #[test]
    fn camp_name_with_braces() {
        let mut fx = SkillFixture::new();
        with_tent_item(&mut fx);
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            p.name = "{0}x}".into();
        }
        let e = ROWS.iter().find(|e| e.id == 712).expect("712 registered");
        let mut arg = fx.arg(712, 1, pc, pc);
        (arg.x, arg.y) = (128, 128);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        let tent = fx.t.w.pc(pc).ok().and_then(|p| p.tent_actor).expect("tent placed");
        assert!(matches!(fx.t.w.actor(tent), Ok(Actor::Event(ev)) if ev.title() == "{0}x}'s tent"));
    }
}
