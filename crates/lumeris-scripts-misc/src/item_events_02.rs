//! Item events, group 02: the Malkuth Pier ore list and the Iron City Tavern order sheet.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Ores the Ore Doctor (Malkuth Pier) asks for, one of each.
const ORES: &[(u32, &str)] = &[
    (10014600, "Pebble"),
    (10014650, "Solid Pebble"),
    (10008400, "Rock Salt"),
    (10015400, "Clay"),
    (10014750, "Flint"),
    (10015701, "Flame Iron"),
    (10015703, "Ice Iron"),
    (10015600, "Iron Lump"),
    (10015700, "Copper Lump"),
    (10015710, "Silver Lump"),
    (10015300, "Gold Lump"),
    (10019304, "Glass Material"),
    (10011201, "Flame Summonstone"),
    (10011203, "Water Summonstone"),
    (10011205, "Earth Summonstone"),
    (10011207, "Wind Summonstone"),
    (10011209, "Dark Summonstone"),
    (10011210, "Light Summonstone"),
];

/// Food the Cafe Clerk (Iron City Tavern) asks for, one of each.
const FOODS: &[(u32, &str)] = &[
    (10001600, "Fruit Juice"),
    (10004500, "Bacon"),
    (10007750, "Boiled Egg"),
    (10002208, "Mushroom Soup"),
    (10002205, "Pea Pottage"),
    (10006150, "Mushroom Bread"),
    (10006200, "Organic Breadfruit Nut"),
    (10033900, "Jam"),
    (10033902, "Grape Jam"),
    (10001700, "Organic Fruit Juice"),
    (10006550, "Delicious Kebab"),
    (10008850, "Special Stew"),
    (10008950, "Delicious Curry"),
    (10034400, "Carrot Stick"),
    (10004050, "Potato Salad"),
    (10006800, "Lettuce"),
    (10008451, "Cheese"),
    (10007100, "Pine Mushroom"),
    (10009450, "Chocolate Chip Biscuit"),
    (10037450, "Calcium Biscuit"),
    (10002350, "Sweet Coffee"),
    (10009300, "Marshmallow"),
];

/// Shows `list` as "name held/1" lines. The list item is kept: the quest NPC takes it on turn-in.
async fn show_list(ctx: &mut ScriptCtx, list: &[(u32, &str)], title: &str) -> ScriptResult {
    let mut text = String::new();
    for &(id, name) in list {
        let held = ctx.count_item(id)?.min(1);
        text.push_str(&format!("{name} {held}/1$R;"));
    }
    ctx.say_t(131, &text, title)
}

/// Ore Sample List (90000021), item 10020100: shows the ores the Ore Doctor wants and which are held.
pub const ORE_SAMPLE_LIST: EventDef = event_def(90000021, "Script.ItemSpecific.S90000021", EventKind::Item, ore_sample_list);

fn ore_sample_list(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { show_list(ctx, ORES, "Ore Sample List").await })
}

/// Order Sheet (90000022), item 10020101: shows the food the tavern customer ordered and which is held.
pub const ORDER_SHEET: EventDef = event_def(90000022, "Script.ItemSpecific.S90000022", EventKind::Item, order_sheet);

fn order_sheet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { show_list(ctx, FOODS, "Order Sheet").await })
}

pub static EVENTS: &[EventDef] = &[ORE_SAMPLE_LIST, ORDER_SHEET];
