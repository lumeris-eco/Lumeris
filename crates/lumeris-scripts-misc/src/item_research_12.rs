//! Item events, research group 12: the download pack Beginner Boxes 2 and 3 and Special Box 3.
//!
//! Each box gives one of eight items at random. The official pack pages list the eight items and say only "one at
//! random" with no rates, so every item has an equal 1/8 chance.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Trades `box_item` for one entry of `pool`, each with an equal chance.
async fn open_box(ctx: &mut ScriptCtx, box_item: u32, pool: &[u32]) -> ScriptResult {
    let pick = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    // security: box and reward change hands in one step, so a missing box or a full bag gives nothing
    if !ctx.exchange(&[(box_item, 1)], &[(pick, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

const BEGINNER_BOX_2: u32 = 10049060;
/// Black Rabbit Ears, Striped Knee-High Socks EX, Face Goggle, Cowboy Mask, Replica Treasure Chest, Celebrity
/// Written Recommendation, Lemon Overknee, Bunny Ears (Lemon).
const BEGINNER_BOX_2_POOL: [u32; 8] = [50031309, 50011209, 50040300, 50040700, 10022150, 10020706, 50011222, 50031307];

/// Beginner Box 2 (90000127), item 10049060, from the 60-day pack sold from 2007-11-16: one of eight beginner fashion
/// items at random (equal chance, no rates published).
pub const BEGINNER_BOX_2_EVENT: EventDef =
    event_def(90000127, "Script.ItemSpecific.S90000127", EventKind::Item, beginner_box_2);

fn beginner_box_2(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(open_box(ctx, BEGINNER_BOX_2, &BEGINNER_BOX_2_POOL))
}

const SPECIAL_BOX_3: u32 = 10049063;
/// Chinese-style Mini Dress (F), Fiery Panda Kung Fu Suit, Sneakers (Yellow), Panda (ride pet), Dim Sum Set, Blue
/// Dragon Crescent Blade, Panda Desk, Panda Chair.
const SPECIAL_BOX_3_POOL: [u32; 8] = [60111500, 60111600, 50017307, 10064300, 31140800, 60024400, 31080800, 31090700];

/// Special BOX 3 (90000147), item 10049063, from the 30-day pack Ver.4 sold from 2008-05-07: one of eight limited
/// items at random (equal chance, no rates published).
pub const SPECIAL_BOX_3_EVENT: EventDef =
    event_def(90000147, "Script.ItemSpecific.S90000147", EventKind::Item, special_box_3);

fn special_box_3(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(open_box(ctx, SPECIAL_BOX_3, &SPECIAL_BOX_3_POOL))
}

const BEGINNER_BOX_3: u32 = 10049064;
/// Baby Tiny Pacifier (Sky Blue, Pink, Green), Bunny Tail (Lemon), Replica Treasure Chest, Celebrity Written
/// Recommendation, Lemon Overknee, Bunny Ears (Lemon).
const BEGINNER_BOX_3_POOL: [u32; 8] = [50042304, 50042312, 50042305, 61020507, 10022150, 10020706, 50011222, 50031307];

/// Beginner BOX 3 (90000148), item 10049064, from the 60-day pack Ver.2 sold from 2008-05-07: one of eight beginner
/// fashion items at random (equal chance, no rates published).
pub const BEGINNER_BOX_3_EVENT: EventDef =
    event_def(90000148, "Script.ItemSpecific.S90000148", EventKind::Item, beginner_box_3);

fn beginner_box_3(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(open_box(ctx, BEGINNER_BOX_3, &BEGINNER_BOX_3_POOL))
}

pub static EVENTS: &[EventDef] = &[BEGINNER_BOX_2_EVENT, SPECIAL_BOX_3_EVENT, BEGINNER_BOX_3_EVENT];
