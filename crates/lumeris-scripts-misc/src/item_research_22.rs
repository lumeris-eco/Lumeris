//! Item events, research group 22: the swimming-season empty bag and the yellow Hinata egg.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

// ---- Empty Bag (Event) ------------------------------------------------------------------------------------------

const EMPTY_BAG: u32 = 10132200;
const ICE_BAG: u32 = 10132300;
/// Cape Northerin (two maps share the name) and North Plateau: the cold places where the bag fills with snow.
const SNOW_MAPS: [u32; 3] = [10001000, 10001001, 10049000];

/// Used on a snow map, the empty bag becomes an ice bag; anywhere else nothing changes.
async fn fill_bag(ctx: &mut ScriptCtx) -> ScriptResult {
    let map = ctx.pc_mut(|pc| pc.base.map_id)?;
    if !SNOW_MAPS.contains(&map) {
        return Ok(());
    }
    // security: bag and ice bag change hands in one step, so without the bag nothing is given
    ctx.exchange(&[(EMPTY_BAG, 1)], &[(ICE_BAG, 1)])?;
    Ok(())
}

/// Empty Bag (Event) (90000600), item 10132200: used at Cape Northerin (10001000/10001001) or North Plateau
/// (10049000), it turns into Ice Bag (Event) 10132300 for the stray Tiny swimming-season quest. Other maps do nothing.
/// The whole map counts; the message shown on a wrong map is not known, so none is shown.
pub const S90000600: EventDef = base_event!(90000600, "Script.ItemSpecific.S90000600", Item, fill_bag());

// ---- Hinata Egg (Yellow) ----------------------------------------------------------------------------------------

const YELLOW_EGG: u32 = 10139000;
/// (item, weight): counts from a 200-egg player sample, no official rates exist.
const YELLOW_EGG_POOL: [(u32, i32); 7] = [
    (10138600, 49), // Mysterious Peach Blossom
    (10138500, 41), // Mysterious Lantern
    (10138800, 35), // Mysterious Feather (Yellow)
    (10009300, 22), // Marshmallow
    (10002800, 20), // Apple
    (10003300, 17), // Orange
    (10009200, 16), // Chocolate
];

/// Opens the egg: one item from the weighted pool.
async fn open_egg(ctx: &mut ScriptCtx) -> ScriptResult {
    let total: i32 = YELLOW_EGG_POOL.iter().map(|e| e.1).sum();
    let mut roll = ctx.random(0, total - 1)?;
    let mut item = YELLOW_EGG_POOL[YELLOW_EGG_POOL.len() - 1].0;
    for &(id, w) in &YELLOW_EGG_POOL {
        if roll < w {
            item = id;
            break;
        }
        roll -= w;
    }
    // security: egg and prize change hands in one step, so without the egg nothing is given and a full bag keeps it
    ctx.exchange(&[(YELLOW_EGG, 1)], &[(item, 1)])?;
    Ok(())
}

/// Hinata Egg (Yellow) (90000683), item 10139000: gives one item at random, weighted by a 200-egg player sample
/// (out of 200): Mysterious Peach Blossom 49, Mysterious Lantern 41, Mysterious Feather (Yellow) 35, Marshmallow 22,
/// Apple 20, Orange 17, Chocolate 16. The egg is used up.
pub const S90000683: EventDef = base_event!(90000683, "Script.ItemSpecific.S90000683", Item, open_egg());

pub static EVENTS: &[EventDef] = &[S90000600, S90000683];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_weights_match_the_sample() {
        assert_eq!(YELLOW_EGG_POOL.iter().map(|e| e.1).sum::<i32>(), 200);
    }
}
