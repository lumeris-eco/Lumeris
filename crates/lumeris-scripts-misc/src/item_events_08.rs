//! Reward boxes: the Dominion World Memory Boxes and the farm book Another Complete Boxes.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

const PICK: &str = "Choose one item.";

/// Offers `sets` (menu label, items given together); the pick and the box change hands in one step.
async fn pick_set(
    ctx: &mut ScriptCtx,
    box_item: u32,
    title: &'static str,
    sets: &'static [(&'static str, &'static [u32])],
) -> ScriptResult {
    // security: nothing opens without the box
    if ctx.count_item(box_item)? < 1 {
        return Ok(());
    }
    let mut opts: Vec<&str> = sets.iter().map(|s| s.0).collect();
    opts.push("Cancel");
    let r = ctx.select(PICK, title, &opts).await?;
    let Some(&(_, items)) = usize::from(r).checked_sub(1).and_then(|i| sets.get(i)) else {
        return Ok(());
    };
    let give: Vec<(u32, u16)> = items.iter().map(|&id| (id, 1)).collect();
    // security: box and contents change hands in one step after the menu, so a box dropped while the menu is open
    // or a full bag gives nothing and keeps the box
    if !ctx.exchange(&[(box_item, 1)], &give)? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Dominion World Memory Boxes ----------------------------------------------------------------------------------

const DOMINION_BRONZE_ITEM: u32 = 10049078;

/// Dominion World Memory Box (Bronze) (90000507), item 10049078: gives Esperance (Top) and Oblige (Top).
pub const DOMINION_MEMORY_BRONZE: EventDef =
    event_def(90000507, "Script.ItemSpecific.S90000507", EventKind::Item, dominion_bronze);

fn dominion_bronze(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: box and both tops change hands in one step, so a full bag keeps the box
        if !ctx.exchange(&[(DOMINION_BRONZE_ITEM, 1)], &[(60137100, 1), (60137200, 1)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

/// Dominion World Memory Box (Silver) (90000508), item 10049079: pick the Dominion set (Ancient Circlet, Esperance
/// top and bottom) or the DEM set (Ancient Gear, Oblige top and bottom).
pub const DOMINION_MEMORY_SILVER: EventDef = base_event!(
    90000508,
    "Script.ItemSpecific.S90000508",
    Item,
    pick_set(
        10049079,
        "Dominion World Memory Box (Silver)",
        &[("Dominion Set", &[50117200, 60137100, 50221200]), ("DEM Set", &[50117300, 60137200, 50221300])]
    )
);

// ---- Farm book Another Complete Boxes: pick one of eight ----------------------------------------------------------

/// Vegetable 1 Another Complete Box (90000614), item 10049084: one Classic Worker Shirt or Wood Deck with Parasol.
pub const VEGETABLE_1_ANOTHER: EventDef = base_event!(
    90000614,
    "Script.ItemSpecific.S90000614",
    Item,
    pick_set(
        10049084,
        "Vegetable 1 Another Complete Box",
        &[
            ("Classic Worker Shirt (Red)", &[60006601]),
            ("Classic Worker Shirt (Blue)", &[60006602]),
            ("Classic Worker Shirt (Purple)", &[60006603]),
            ("Classic Worker Shirt (Green)", &[60006604]),
            ("Wood Deck with Parasol (Blue)", &[31080751]),
            ("Wood Deck with Parasol (Pink)", &[31080752]),
            ("Wood Deck with Parasol (Yellow)", &[31080753]),
            ("Wood Deck with Parasol (Green)", &[31080754]),
        ]
    )
);

/// Vegetable 2 Another Complete Box (90000615), item 10049085: one C.E. Jacket or houseplant furniture.
pub const VEGETABLE_2_ANOTHER: EventDef = base_event!(
    90000615,
    "Script.ItemSpecific.S90000615",
    Item,
    pick_set(
        10049085,
        "Vegetable 2 Another Complete Box",
        &[
            ("C.E. Jacket (White)", &[60006701]),
            ("C.E. Jacket (Purple)", &[60006702]),
            ("C.E. Jacket (Red)", &[60006703]),
            ("C.E. Jacket (Black)", &[60006704]),
            ("Simple Tree 1", &[31103100]),
            ("Simple Tree 2", &[31103200]),
            ("Resort-Style Houseplant", &[31103300]),
            ("Vegetable Basket", &[31142900]),
        ]
    )
);

/// Vegetable 3 Another Complete Box (90000616), item 10049086: one Etrange One-Piece or furniture.
pub const VEGETABLE_3_ANOTHER: EventDef = base_event!(
    90000616,
    "Script.ItemSpecific.S90000616",
    Item,
    pick_set(
        10049086,
        "Vegetable 3 Another Complete Box",
        &[
            ("Etrange One-Piece (Purple)", &[60139301]),
            ("Etrange One-Piece (Red)", &[60139302]),
            ("Etrange One-Piece (Light Blue)", &[60139303]),
            ("Etrange One-Piece (White)", &[60139304]),
            ("Small Stack of Books", &[31061500]),
            ("Large Stack of Books", &[31061600]),
            ("Street Stall Cart", &[31119800]),
            ("Dried Fish", &[31143000]),
        ]
    )
);

/// Vegetable 4 Another Complete Box (90000617), item 10049087: one Tea Picking Outfit (Top) or seat furniture.
pub const VEGETABLE_4_ANOTHER: EventDef = base_event!(
    90000617,
    "Script.ItemSpecific.S90000617",
    Item,
    pick_set(
        10049087,
        "Vegetable 4 Another Complete Box",
        &[
            ("Tea Picking Outfit (Top, Red)", &[60139401]),
            ("Tea Picking Outfit (Top, Purple)", &[60139403]),
            ("Tea Picking Outfit (Top, Green)", &[60139402]),
            ("Tea Picking Outfit (Top, Light Blue)", &[60139404]),
            ("Whitewood Bench", &[31091000]),
            ("Simple Stool", &[31091100]),
            ("Simple Long Stool", &[31091200]),
            ("Luxury Sofa", &[31091300]),
        ]
    )
);

/// Fruit 1 Another Complete Box (90000618), item 10049088: one Classic Worker Boots or furniture.
pub const FRUIT_1_ANOTHER: EventDef = base_event!(
    90000618,
    "Script.ItemSpecific.S90000618",
    Item,
    pick_set(
        10049088,
        "Fruit 1 Another Complete Box",
        &[
            ("Classic Worker Boots (Red)", &[50222201]),
            ("Classic Worker Boots (Blue)", &[50222202]),
            ("Classic Worker Boots (Purple)", &[50222203]),
            ("Classic Worker Boots (Green)", &[50222204]),
            ("Partition Fence", &[31061700]),
            ("Trash Can (Green)", &[31061800]),
            ("Trash Can (Navy)", &[31061900]),
            ("Baobab Tree", &[31103400]),
        ]
    )
);

/// Fruit 2 Another Complete Box (90000619), item 10049089: one Nikka Pants or bench.
pub const FRUIT_2_ANOTHER: EventDef = base_event!(
    90000619,
    "Script.ItemSpecific.S90000619",
    Item,
    pick_set(
        10049089,
        "Fruit 2 Another Complete Box",
        &[
            ("Nikka Pants (White)", &[50222701]),
            ("Nikka Pants (Purple)", &[50222702]),
            ("Nikka Pants (Red)", &[50222703]),
            ("Nikka Pants (Black)", &[50222704]),
            ("Simple Bench (Blue)", &[31091500]),
            ("Simple Bench (Wood Carved)", &[31091600]),
            ("Northern Bench (Blue)", &[31091700]),
            ("Northern Bench (Red)", &[31091800]),
        ]
    )
);

/// Fruit 3 Another Complete Box (90000620), item 10049090: one Etrange Bonnet Hat or Hydrangea.
pub const FRUIT_3_ANOTHER: EventDef = base_event!(
    90000620,
    "Script.ItemSpecific.S90000620",
    Item,
    pick_set(
        10049090,
        "Fruit 3 Another Complete Box",
        &[
            ("Etrange Bonnet Hat (Purple)", &[50118801]),
            ("Etrange Bonnet Hat (Red)", &[50118802]),
            ("Etrange Bonnet Hat (Light Blue)", &[50118803]),
            ("Etrange Bonnet Hat (White)", &[50118804]),
            ("Hydrangea (Purple)", &[31102301]),
            ("Hydrangea (Blue)", &[31102302]),
            ("Hydrangea (White)", &[31102303]),
            ("Hydrangea (Pink)", &[31102304]),
        ]
    )
);

/// Fruit 4 Another Complete Box (90000626), item 10049091: one Headscarf or furniture.
pub const FRUIT_4_ANOTHER: EventDef = base_event!(
    90000626,
    "Script.ItemSpecific.S90000626",
    Item,
    pick_set(
        10049091,
        "Fruit 4 Another Complete Box",
        &[
            ("Headscarf (Light Blue)", &[50118901]),
            ("Headscarf (Purple)", &[50118902]),
            ("Headscarf (Red)", &[50118903]),
            ("Headscarf (Green)", &[50118904]),
            ("El Ciel Pillar", &[31062000]),
            ("Long Table", &[31081500]),
            ("Dresser Chair", &[31091900]),
            ("Seaweed Drying Rack", &[31143100]),
        ]
    )
);

/// Grain 1 Another Complete Box (90000627), item 10049092: one Mercurius Smock or furniture.
pub const GRAIN_1_ANOTHER: EventDef = base_event!(
    90000627,
    "Script.ItemSpecific.S90000627",
    Item,
    pick_set(
        10049092,
        "Grain 1 Another Complete Box",
        &[
            ("Mercurius Smock (Light Blue)", &[60138301]),
            ("Mercurius Smock (Orange)", &[60138302]),
            ("Mercurius Smock (Yellow)", &[60138303]),
            ("Mercurius Smock (Purple)", &[60138304]),
            ("Large Mirror", &[31062200]),
            ("Reception Table", &[31081600]),
            ("South Bench", &[31091400]),
            ("Stock Storage Area", &[31119900]),
        ]
    )
);

/// Grain 2 Another Complete Box (90000628), item 10049093: one Underground Tabi or Round Rug.
pub const GRAIN_2_ANOTHER: EventDef = base_event!(
    90000628,
    "Script.ItemSpecific.S90000628",
    Item,
    pick_set(
        10049093,
        "Grain 2 Another Complete Box",
        &[
            ("Underground Tabi (White)", &[50222801]),
            ("Underground Tabi (Purple)", &[50222802]),
            ("Underground Tabi (Red)", &[50222803]),
            ("Underground Tabi (Black)", &[50222804]),
            ("Round Rug (Blue)", &[31130121]),
            ("Round Rug (Purple)", &[31130122]),
            ("Round Rug (Green)", &[31130123]),
            ("Round Rug (Pink)", &[31130124]),
        ]
    )
);

/// Grain 3 Another Complete Box (90000629), item 10049094: one Etrange Shoes or furniture.
pub const GRAIN_3_ANOTHER: EventDef = base_event!(
    90000629,
    "Script.ItemSpecific.S90000629",
    Item,
    pick_set(
        10049094,
        "Grain 3 Another Complete Box",
        &[
            ("Etrange Shoes (Black)", &[50223301]),
            ("Etrange Shoes (Red)", &[50223302]),
            ("Etrange Shoes (Brown)", &[50223303]),
            ("Etrange Shoes (White)", &[50223304]),
            ("Laundry Basket", &[31062100]),
            ("Mysterious Fossil", &[31062300]),
            ("Attraction Chair", &[31092000]),
            ("Milk Bottle Refrigerator", &[31143200]),
        ]
    )
);

/// Grain 4 Another Complete Box (90000630), item 10049095: one Tea Picking Outfit (Bottom) or furniture.
pub const GRAIN_4_ANOTHER: EventDef = base_event!(
    90000630,
    "Script.ItemSpecific.S90000630",
    Item,
    pick_set(
        10049095,
        "Grain 4 Another Complete Box",
        &[
            ("Tea Picking Outfit (Bottom, Red)", &[50223401]),
            ("Tea Picking Outfit (Bottom, Green)", &[50223402]),
            ("Tea Picking Outfit (Bottom, Purple)", &[50223403]),
            ("Tea Picking Outfit (Bottom, Light Blue)", &[50223404]),
            ("Bookshelf", &[31062500]),
            ("Large Bookshelf", &[31062400]),
            ("Large Double-Sided Bookshelf", &[31062600]),
            ("Fortune-Telling Table", &[31081700]),
        ]
    )
);

pub static EVENTS: &[EventDef] = &[
    DOMINION_MEMORY_BRONZE,
    DOMINION_MEMORY_SILVER,
    VEGETABLE_1_ANOTHER,
    VEGETABLE_2_ANOTHER,
    VEGETABLE_3_ANOTHER,
    VEGETABLE_4_ANOTHER,
    FRUIT_1_ANOTHER,
    FRUIT_2_ANOTHER,
    FRUIT_3_ANOTHER,
    FRUIT_4_ANOTHER,
    GRAIN_1_ANOTHER,
    GRAIN_2_ANOTHER,
    GRAIN_3_ANOTHER,
    GRAIN_4_ANOTHER,
];
