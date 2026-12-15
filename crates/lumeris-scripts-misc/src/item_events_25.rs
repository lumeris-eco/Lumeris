//! Item events, group 25: the Catty heart boxes and the choose-one enhancement and booster boxes.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Trades `box_item` for the item the player picks from `names` (same index in `items`); Cancel ends the use.
async fn choose_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    title: &'static str,
    names: &'static [&'static str],
    items: &'static [u32],
) -> ScriptResult {
    let mut opts = names.to_vec();
    opts.push("Cancel");
    let r = ctx.select("Choose an item to receive:", title, &opts).await?;
    let Some(&item) = usize::from(r).checked_sub(1).and_then(|i| items.get(i)) else {
        return Ok(());
    };
    // security: box and item change hands in one step after the menu, so a box dropped while the menu is open gives
    // nothing and a full bag keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(item, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Catty heart boxes: the heart for the picked Catty colour ----

/// Catty colours in heart item order (box id + 1 .. box id + 12).
const CATTY_NAMES: [&str; 12] = [
    "Momo", "Ai", "Midori", "Yamabuki", "Sumire", "Akane", "Anzu", "Sora", "Kurumi", "Wakana", "Shiro", "Kuro",
];

/// The 12 hearts that follow `box_item` in the item table.
const fn hearts(box_item: u32) -> [u32; 12] {
    let mut h = [0; 12];
    let mut i = 0;
    while i < 12 {
        h[i] = box_item + 1 + i as u32;
        i += 1;
    }
    h
}

const WONDER: [u32; 12] = hearts(20050418);
const NOSTALGIA: [u32; 12] = hearts(20050431);
const PRETTY_FRILL: [u32; 12] = hearts(20050444);
const EXORCIST: [u32; 12] = hearts(20050457);
const STEAMPUNK: [u32; 12] = hearts(20050470);
const FABLE: [u32; 12] = hearts(20050483);
const WITCH: [u32; 12] = hearts(20050496);
const BUTLER: [u32; 12] = hearts(20050509);

/// Catty Wonder Heart Box (90000652), item 20050418: one Wonder Heart (20050419-20050430) for the picked Catty.
pub const WONDER_HEART_BOX: EventDef = base_event!(
    90000652,
    "Script.ItemSpecific.S90000652",
    Item,
    choose_box(20050418, "Catty Wonder Heart Box", &CATTY_NAMES, &WONDER)
);
/// Catty Nostalgia Heart Box (90000653), item 20050431: one Nostalgia Heart (20050432-20050443) for the picked Catty.
pub const NOSTALGIA_HEART_BOX: EventDef = base_event!(
    90000653,
    "Script.ItemSpecific.S90000653",
    Item,
    choose_box(20050431, "Catty Nostalgia Heart Box", &CATTY_NAMES, &NOSTALGIA)
);
/// Catty Pretty Frill Heart Box (90000661), item 20050444: one Pretty Frill Heart (20050445-20050456) for the picked
/// Catty.
pub const PRETTY_FRILL_HEART_BOX: EventDef = base_event!(
    90000661,
    "Script.ItemSpecific.S90000661",
    Item,
    choose_box(20050444, "Catty Pretty Frill Heart Box", &CATTY_NAMES, &PRETTY_FRILL)
);
/// Catty Exorcist Heart Box (90000662), item 20050457: one Exorcist Heart (20050458-20050469) for the picked Catty.
pub const EXORCIST_HEART_BOX: EventDef = base_event!(
    90000662,
    "Script.ItemSpecific.S90000662",
    Item,
    choose_box(20050457, "Catty Exorcist Heart Box", &CATTY_NAMES, &EXORCIST)
);
/// Catty Steampunk Heart Box (90000667), item 20050470: one Steampunk Heart (20050471-20050482) for the picked Catty.
pub const STEAMPUNK_HEART_BOX: EventDef = base_event!(
    90000667,
    "Script.ItemSpecific.S90000667",
    Item,
    choose_box(20050470, "Catty Steampunk Heart Box", &CATTY_NAMES, &STEAMPUNK)
);
/// Catty Fable Heart Box (90000669), item 20050483: one Fable Heart (20050484-20050495) for the picked Catty.
pub const FABLE_HEART_BOX: EventDef = base_event!(
    90000669,
    "Script.ItemSpecific.S90000669",
    Item,
    choose_box(20050483, "Catty Fable Heart Box", &CATTY_NAMES, &FABLE)
);
/// Catty Witch Heart Box (90000672), item 20050496: one Witch Heart (20050497-20050508) for the picked Catty.
pub const WITCH_HEART_BOX: EventDef = base_event!(
    90000672,
    "Script.ItemSpecific.S90000672",
    Item,
    choose_box(20050496, "Catty Witch Heart Box", &CATTY_NAMES, &WITCH)
);
/// Catty Butler Heart Box (90000674), item 20050509: one Butler Heart (20050510-20050521) for the picked Catty.
pub const BUTLER_HEART_BOX: EventDef = base_event!(
    90000674,
    "Script.ItemSpecific.S90000674",
    Item,
    choose_box(20050509, "Catty Butler Heart Box", &CATTY_NAMES, &BUTLER)
);

// ---- Choose-one boxes ----

const KING_NAMES: [&str; 4] = [
    "King Life Crystal",
    "King Strength Crystal",
    "King Critical Crystal",
    "King Magic Crystal",
];
const KING_CRYSTALS: [u32; 4] = [10087400, 10087401, 10087402, 10087403];

/// Strengthening King BOX (90000713), item 20050540: one of the four King enhancement crystals.
pub const KING_BOX: EventDef = base_event!(
    90000713,
    "Script.ItemSpecific.S90000713",
    Item,
    choose_box(20050540, "Strengthening King BOX", &KING_NAMES, &KING_CRYSTALS)
);

const PLUS_300_NAMES: [&str; 2] = ["Experience 300", "Job Experience 300"];
const PLUS_300_ITEMS: [u32; 2] = [10086800, 10086900];

/// Plus 300 BOX (90000716), item 20050543: Experience 300 or Job Experience 300.
pub const PLUS_300_BOX: EventDef = base_event!(
    90000716,
    "Script.ItemSpecific.S90000716",
    Item,
    choose_box(20050543, "Plus 300 BOX", &PLUS_300_NAMES, &PLUS_300_ITEMS)
);

pub static EVENTS: &[EventDef] = &[
    WONDER_HEART_BOX,
    NOSTALGIA_HEART_BOX,
    PRETTY_FRILL_HEART_BOX,
    EXORCIST_HEART_BOX,
    STEAMPUNK_HEART_BOX,
    FABLE_HEART_BOX,
    WITCH_HEART_BOX,
    BUTLER_HEART_BOX,
    KING_BOX,
    PLUS_300_BOX,
];
