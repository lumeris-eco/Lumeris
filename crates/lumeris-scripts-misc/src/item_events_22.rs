//! Item events, group 22: automata pumpkin cloaks, the Pumpkin Cloak Box and the heartmate costume boxes.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::base_event;

const PICK: &str = "Choose one item.";

// ---- Automata pumpkin cloaks -------------------------------------------------------------------------------------

/// Dresses the worn automata `pet` in picture `pict`, then takes the cloak `cloak`.
async fn automata_cloak(ctx: &mut ScriptCtx, pet: u32, pict: u32, cloak: u32) -> ScriptResult {
    // security: the cloak is checked before the automata changes, so an event started without it changes nothing
    if ctx.count_item(cloak)? <= 0 {
        return Ok(());
    }
    if dress(ctx, pet, pict)? {
        ctx.take_item(cloak, 1)?;
    }
    Ok(())
}

fn dress(ctx: &mut ScriptCtx, pet: u32, pict: u32) -> Result<bool, ScriptError> {
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => ctx.say(131, "No automata equipped$R;")?,
        Some((id, _)) if id != pet => ctx.say(131, "This automata cannot wear that item$R;")?,
        Some((_, p)) if p != 0 => ctx.say(131, "This automata already has an item equipped$R;")?,
        Some((id, _)) => {
            let name = lumeris_db::gd().items.items.base(id).name.clone();
            ctx.pet_show_replace(pict)?;
            ctx.say_npc_t(0, 0, &format!("{name} has been equipped successfully."), "")?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Pumpkin Cloak for Topaz (90000519), item 20050174: dresses Automata (Topaz) 10080102 in its pumpkin cloak.
pub const S90000519: EventDef =
    base_event!(90000519, "Script.ItemSpecific.S90000519", Item, automata_cloak(10080102, 10260081, 20050174));
/// Pumpkin Cloak for Sapphire (90000520), item 20050175: dresses Automata (Sapphire) 10080103 in its pumpkin cloak.
pub const S90000520: EventDef =
    base_event!(90000520, "Script.ItemSpecific.S90000520", Item, automata_cloak(10080103, 10260082, 20050175));
/// Pumpkin Cloak for Diamond (90000521), item 20050176: dresses Automata (Diamond) 10080104 in its pumpkin cloak.
pub const S90000521: EventDef =
    base_event!(90000521, "Script.ItemSpecific.S90000521", Item, automata_cloak(10080104, 10260083, 20050176));

// ---- Choose-one boxes --------------------------------------------------------------------------------------------

/// Offers `items` (menu label, item id); the pick and the box change hands in one step.
async fn pick_one(
    ctx: &mut ScriptCtx,
    box_item: u32,
    title: &'static str,
    items: &'static [(&'static str, u32)],
) -> ScriptResult {
    // security: nothing opens without the box
    if ctx.count_item(box_item)? < 1 {
        return Ok(());
    }
    let mut opts: Vec<&str> = items.iter().map(|s| s.0).collect();
    opts.push("Cancel");
    let r = ctx.select(PICK, title, &opts).await?;
    let Some(&(_, item)) = usize::from(r).checked_sub(1).and_then(|i| items.get(i)) else {
        return Ok(());
    };
    // security: box and pick change hands in one step after the menu, so a box dropped while the menu is open gives
    // nothing and a full bag keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(item, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Pumpkin Cloak Box (90000522), item 20050177: pick one of the 12 Nekomata and automata pumpkin cloaks.
pub const S90000522: EventDef = base_event!(
    90000522,
    "Script.ItemSpecific.S90000522",
    Item,
    pick_one(
        20050177,
        "Pumpkin Cloak Box",
        &[
            ("Pumpkin Cloak for Catty", 20050165),
            ("Pumpkin Cloak for Catty (Kurumi/Wakana)", 20050166),
            ("Pumpkin Cloak for Catty (Kuro)", 20050167),
            ("Pumpkin Cloak for Catty (Shiro)", 20050168),
            ("Pumpkin Cloak for Catty (Mike)", 20050169),
            ("Pumpkin Cloak for Catty (Tora)", 20050170),
            ("Pumpkin Cloak for Catty (Alice)", 20050171),
            ("Pumpkin Cloak for Amethyst", 20050172),
            ("Pumpkin Cloak for Ruby", 20050173),
            ("Pumpkin Cloak for Topaz", 20050174),
            ("Pumpkin Cloak for Sapphire", 20050175),
            ("Pumpkin Cloak for Diamond", 20050176),
        ]
    )
);

/// Emil's Hunter Heart BOX (90000531), item 20050180: pick one of Emil's four Snow Country costume items.
pub const S90000531: EventDef = base_event!(
    90000531,
    "Script.ItemSpecific.S90000531",
    Item,
    pick_one(
        20050180,
        "Emil's Hunter Heart BOX",
        &[
            ("Snow Country Coat (Emil)", 60130950),
            ("Snow Country Boots (Emil)", 50209250),
            ("Snow Country Hood (Emil)", 50115250),
            ("Cantera (Emil)", 60087001),
        ]
    )
);

/// R'lyeh's Spoiled Heart Box (90000532), item 20050181: pick one of R'lyeh's four Sweet Frill costume items.
pub const S90000532: EventDef = base_event!(
    90000532,
    "Script.ItemSpecific.S90000532",
    Item,
    pick_one(
        20050181,
        "R'lyeh's Spoiled Heart Box",
        &[
            ("Sweet Frill Dress(F) (R'lyeh)", 60131550),
            ("Sweet Frill Hat (R'lyeh)", 50115550),
            ("Sweet Long Boots (R'lyeh)", 50202650),
            ("Lollipop (R'lyeh)", 60087201),
        ]
    )
);

/// Marsha's Ninja Heart Box (90000533), item 20050182: pick one of Marsha's four covert costume items.
pub const S90000533: EventDef = base_event!(
    90000533,
    "Script.ItemSpecific.S90000533",
    Item,
    pick_one(
        20050182,
        "Marsha's Ninja Heart Box",
        &[
            ("Stealth Mask (Marsha)", 50104901),
            ("Stealth Scarf (Marsha)", 50092581),
            ("Covert Costume Top (Marsha)", 60132001),
            ("Covert Costume Bottom (Marsha)", 50217901),
        ]
    )
);

/// Titus's Peaceful Heart Box (90000534), item 20050183: pick one of Titus's four flower seller costume items.
pub const S90000534: EventDef = base_event!(
    90000534,
    "Script.ItemSpecific.S90000534",
    Item,
    pick_one(
        20050183,
        "Titus's Peaceful Heart Box",
        &[
            ("Flower Seller's Glasses (Titus)", 50045550),
            ("Flower Seller's Uniform (Top) (Titus)", 60132750),
            ("Flower Seller's Uniform (Bottom) (Titus)", 50218450),
            ("Flower Seller's Shoes (Titus)", 50017252),
        ]
    )
);

/// Tita's Adventure Heart BOX (90000535), item 20050184: pick one of Tita's four pirate costume items.
pub const S90000535: EventDef = base_event!(
    90000535,
    "Script.ItemSpecific.S90000535",
    Item,
    pick_one(
        20050184,
        "Tita's Adventure Heart BOX",
        &[
            ("Pirate King Coat (Blue)", 60133201),
            ("Pirate King Bottom (Blue)", 50219301),
            ("Pirate King Boots (Blue)", 50209750),
            ("Pirate Hat (Blue)", 50116201),
        ]
    )
);

/// Belial's Guardian Heart BOX (90000536), item 20050185: pick one of Belial's four tomb keeper costume items.
pub const S90000536: EventDef = base_event!(
    90000536,
    "Script.ItemSpecific.S90000536",
    Item,
    pick_one(
        20050185,
        "Belial's Guardian Heart BOX",
        &[
            ("Tomb Keeper Jacket (Belial)", 60135650),
            ("Tomb Keeper Long Boots (Belial)", 50219750),
            ("Silver Gun Holster (Belial)", 50076702),
            ("Silver Bracelet (Belial)", 60032201),
        ]
    )
);

/// Lux's Escort Heart BOX (90000537), item 20050186: pick one of Lux's four night-colored costume items.
pub const S90000537: EventDef = base_event!(
    90000537,
    "Script.ItemSpecific.S90000537",
    Item,
    pick_one(
        20050186,
        "Lux's Escort Heart BOX",
        &[
            ("Night-Colored Robe (Lux)", 60135901),
            ("Night-Colored Cloak (Lux)", 50093085),
            ("Night-colored Turban (Lux)", 50112850),
            ("Bird Cage Lamp (Lux)", 31120501),
        ]
    )
);

/// Lili's Valkyrie Heart Box (90000538), item 20050187: pick one of Lili's four valkyrie costume items.
pub const S90000538: EventDef = base_event!(
    90000538,
    "Script.ItemSpecific.S90000538",
    Item,
    pick_one(
        20050187,
        "Lili's Valkyrie Heart Box",
        &[
            ("Valkyrie Circlet (Lili)", 50117003),
            ("Valkyrie Dress (Lili)", 60136490),
            ("Valkyrie Boots (Lili)", 50220690),
            ("Gungnir (Lili)", 60062490),
        ]
    )
);

/// R'lyeh's Little Witch Heart Box (90000539), item 20050188: pick one of R'lyeh's four enamel leather costume items.
pub const S90000539: EventDef = base_event!(
    90000539,
    "Script.ItemSpecific.S90000539",
    Item,
    pick_one(
        20050188,
        "R'lyeh's Little Witch Heart Box",
        &[
            ("Enamel Leather Hat (R'lyeh)", 50117502),
            ("Enamel Leather Dress (R'lyeh)", 60137690),
            ("Combed Leather Boots (R'lyeh)", 50221690),
            ("Bunny Broom (R'lyeh)", 60086490),
        ]
    )
);

pub static EVENTS: &[EventDef] = &[
    S90000519, S90000520, S90000521, S90000522, S90000531, S90000532, S90000533, S90000534, S90000535, S90000536,
    S90000537, S90000538, S90000539,
];
