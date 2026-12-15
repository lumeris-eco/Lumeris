//! Item events, engine group 22: dungeon floor tools. The Magic Compass points to the floor exit on the Infinite
//! Corridor from B42F; the Private Dungeon Maker is spent at a dimension dungeon entry (map_teleport_point_1.rs), so
//! from the bag it only says so. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const MAGIC_COMPASS: u32 = 10056600;
/// The compass works from this Infinite Corridor floor down.
const COMPASS_MIN_FLOOR: u32 = 42;
/// Infinite Corridor stairs events; on each floor the odd one leads down (portals.rs, MapInfo.zip).
const CORRIDOR_STAIRS: std::ops::RangeInclusive<u32> = 10000501..=10000599;

/// The basement floor of an Infinite Corridor map name such as "Endless Corridor B42F".
fn corridor_floor(name: &str) -> Option<u32> {
    let rest = &name[name.find("Corridor B")? + "Corridor B".len()..];
    rest[..rest.find('F')?].parse().ok()
}

/// Magic Compass (90000647), item 10056600: on an Infinite Corridor floor from B42F, and not while possessing,
/// shows the user an arrow to the stairs down; the compass is used up. On a floor without a known exit nothing
/// happens and the compass is kept.
pub const S90000647: EventDef = event_def(90000647, "Script.ItemSpecific.S90000647", EventKind::Item, magic_compass);

fn magic_compass(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.possession_target != 0)? {
            // guess: the refusal text
            return ctx.say_t(0, "This cannot be used while possessing.", "");
        }
        let (floor, exit) = ctx.with(|w, h| {
            let Some(info) = w.pc(h.pc).ok().and_then(|p| w.maps.get(&p.map_id)).map(|m| m.info) else {
                return (None, None);
            };
            let exit = info
                .events
                .iter()
                .filter(|(id, _)| CORRIDOR_STAIRS.contains(*id) && *id % 2 == 1)
                .find_map(|(_, cells)| cells.first().copied());
            (corridor_floor(&info.name), exit)
        })?;
        if floor.is_none_or(|f| f < COMPASS_MIN_FLOOR) {
            // guess: the refusal text
            return ctx.say_t(0, "This can only be used on B42F$Rof the Infinite Corridor or deeper.", "");
        }
        let Some((x, y)) = exit else {
            // guess: the text on a floor whose exit is not known
            return ctx.say_t(0, "The needle spins and points nowhere.", "");
        };
        ctx.take_item(MAGIC_COMPASS, 1)?;
        // guess: the client navigation arrow stands in for the circle and arrow; no circle effect id is known
        ctx.navigate(x, y)
    })
}

/// Private Dungeon Maker (90000355), items 20050133, 20050597, 20051476: spent when entering a dimension dungeon;
/// used from the bag it only explains that and is kept.
pub const S90000355: EventDef =
    event_def(90000355, "Script.ItemSpecific.S90000355", EventKind::Item, private_dungeon_maker);

fn private_dungeon_maker(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    // guess: the text
    Box::pin(async move { ctx.say_t(0, "Use this when entering a Dimension Dungeon$Rto make a private dungeon.", "") })
}

pub static EVENTS: &[EventDef] = &[S90000647, S90000355];

#[cfg(test)]
mod tests {
    use super::corridor_floor;

    #[test]
    fn corridor_floor_reads_the_map_name() {
        assert_eq!(corridor_floor("Endless Corridor B42F"), Some(42));
        assert_eq!(corridor_floor("Infinite Corridor B69F (Hidden Layer)"), Some(69));
        assert_eq!(corridor_floor("Endless Corridor (Back Layer)"), None);
        assert_eq!(corridor_floor("Sun Tower 1F"), None);
    }
}
