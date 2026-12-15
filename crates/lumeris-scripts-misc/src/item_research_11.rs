//! Item events, research group 11: the 30DAYS pack boxes, the Anniversary BOX and the Wedding BOX.
//!
//! None of the random boxes had published rates, so every box gives each listed item with an equal chance.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Trades `box_item` for one item of `pool`, each with an equal chance.
async fn random_box(ctx: &mut ScriptCtx, box_item: u32, pool: &'static [u32]) -> ScriptResult {
    let pick = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    // security: box and prize change hands in one step, so a missing box or a full bag gives nothing
    if !ctx.exchange(&[(box_item, 1)], &[(pick, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Special BOX (90000030), item 10049053: one of the 9 limited outfits of the first 30DAYS pack (Black Rabbit Ears,
/// Purple School Uniform(F), Sailor Ribbon, Striped Knee-High Socks EX, White Military Uniform EX, Silver Mail EX,
/// Dominion Edge Armor EX, Titania Plate EX, Navy Plate Armor EX). No rates were published: equal 1/9 each.
pub const SPECIAL_BOX: EventDef = base_event!(
    90000030,
    "Script.ItemSpecific.S90000030",
    Item,
    random_box(
        10049053,
        &[50031309, 50001650, 50027000, 50011209, 60001851, 60001750, 60000550, 60000350, 60000451]
    )
);

/// Lucky Box (90000031), item 10049054: one of 8 (Blazer (M), Sailor Cap, the Black Tan pet, Giant Card, Chibi Card,
/// Skill Stone: Decoy, Skill Stone: Go!, Skill Stone: Cloaking). No rates were published: equal 1/8 each.
pub const LUCKY_BOX: EventDef = base_event!(
    90000031,
    "Script.ItemSpecific.S90000031",
    Item,
    random_box(10049054, &[50003552, 50027100, 10048950, 20050011, 20050012, 20050013, 20050014, 20050015])
);

/// Anniversary BOX (90000057), item 10049056: one item of the first anniversary (2006) list. The list changed every
/// year; the 2006 one is shipped because every entry exists in the item data. No rates were published: equal 1/20
/// each.
pub const ANNIVERSARY_BOX: EventDef = base_event!(
    90000057,
    "Script.ItemSpecific.S90000057",
    Item,
    random_box(
        10049056,
        &[
            10021800, // Pivot Marionette
            10009600, // Silver Medal
            10009700, // Gold Medal
            90000043, // Life Crystal
            90000044, // Strength Crystal
            90000045, // Magic Crystal
            90000046, // Critical Crystal
            10020706, // Celebrity Written Recommendation
            10020753, // Big Brother Hairstyle Recommendation
            10020755, // Dominion Shaggy cut Recommendation
            50022500, // Wolf Mask
            50025800, // Panda Mask
            60100351, // Robe: White
            60100352, // Robe: Black
            50010454, // White Jeans
            50010455, // Black Jeans
            61020500, // Rabbit Tail
            61020400, // White Cat Tail
            61020409, // Black Cat Tail
            50011200, // Striped Knee-High Socks
        ]
    )
);

const WEDDING_BOX_ITEM: u32 = 10049057;
const HAPPY_BOUQUET: u32 = 60042900;

/// Wedding BOX (90000077), item 10049057: gives the Happy Bouquet. The box first also held a Wedding Dress Exchange
/// Ticket for the June wedding event; from 2007-07-06 it gave the bouquet only, which is the behaviour kept here.
pub const WEDDING_BOX: EventDef = event_def(90000077, "Script.ItemSpecific.S90000077", EventKind::Item, wedding_box);

fn wedding_box(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: box and bouquet change hands in one step, so a missing box or a full bag gives nothing
        if !ctx.exchange(&[(WEDDING_BOX_ITEM, 1)], &[(HAPPY_BOUQUET, 1)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

/// Special BOX 2 (90000125), item 10049058: one of 8 (White Coat with Stethoscope, Pink Lab Coat, Traditional Nurse
/// Uniform(F), Traditional Nurse Cap, Traditional Nurse Shoes, Eyepatch (Gauze), Rescue Doggy, Emergency Light). No
/// rates were published: equal 1/8 each.
pub const SPECIAL_BOX_2: EventDef = base_event!(
    90000125,
    "Script.ItemSpecific.S90000125",
    Item,
    random_box(10049058, &[60109400, 60109401, 60109410, 50101700, 50200700, 50043700, 10061000, 50101800])
);

/// Fun BOX 2 (90000126), item 10049059: one of 8 (Legendary Card (Takoyaki Urchin), Legendary Card (Giant Mentai),
/// Straight Ball, Skill Stone (Tokyo Pigeon), Proud Golden Shachihoko, Bear Pennant, Skill Stone: Decoy, Skill Stone:
/// Cloaking). No rates were published: equal 1/8 each.
pub const FUN_BOX_2: EventDef = base_event!(
    90000126,
    "Script.ItemSpecific.S90000126",
    Item,
    random_box(10049059, &[20050043, 20050044, 61011000, 20050045, 31112400, 31130227, 20050013, 20050015])
);

pub static EVENTS: &[EventDef] =
    &[SPECIAL_BOX, LUCKY_BOX, ANNIVERSARY_BOX, WEDDING_BOX, SPECIAL_BOX_2, FUN_BOX_2];
