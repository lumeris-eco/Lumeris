//! Item events, group 12: the Arti box, the spirit ball boxes, Fast Feet, the Toxicate swap and the reincarnation
//! stones.

use futures::future::BoxFuture;
use lumeris_db::item::types::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

const BAG_FULL: &str = "Your bag is too full.";

// ---- Box Received from Arti ---------------------------------------------------------------------------------------

const ARTI_BOX: u32 = 10073800;
const ARTI_WORKSHOP: u32 = 30003300;

/// Box Received from Arti (90000756), item 10073800: opens into Arti's Workshop (30003300).
pub const ARTI_BOX_EVENT: EventDef =
    event_def(90000756, "Script.ItemSpecific.S90000756", EventKind::Npc, arti_box);

fn arti_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: box and workshop change hands in one step; a full bag keeps the box
        if !ctx.exchange(&[(ARTI_BOX, 1)], &[(ARTI_WORKSHOP, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        Ok(())
    })
}

// ---- Okeanos / Rahab boxes ----------------------------------------------------------------------------------------

const OKEANOS_BOX: u32 = 10083900;
const RAHAB_BOX: u32 = 10083901;
const ORB_BLUE: u32 = 10011312;
const ORB_RED: u32 = 10011313;
const ORB_YELLOW: u32 = 10011314;

/// Okeanos Box (90000359), item 10083900: one Heretic Spirit Ball of choice, blue or yellow.
pub const OKEANOS_BOX_EVENT: EventDef =
    event_def(90000359, "Script.ItemSpecific.S90000359", EventKind::Npc, okeanos_box);
/// Rahab Box (90000360), item 10083901: one Heretic Spirit Ball of choice, red or yellow.
pub const RAHAB_BOX_EVENT: EventDef =
    event_def(90000360, "Script.ItemSpecific.S90000360", EventKind::Npc, rahab_box);

fn okeanos_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(orb_box(ctx, OKEANOS_BOX, [("Heretic Spirit Ball (Blue)", ORB_BLUE), ("Heretic Spirit Ball (Yellow)", ORB_YELLOW)]))
}

fn rahab_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(orb_box(ctx, RAHAB_BOX, [("Heretic Spirit Ball (Red)", ORB_RED), ("Heretic Spirit Ball (Yellow)", ORB_YELLOW)]))
}

/// Lets the player pick one of two spirit balls, then swaps the box for it.
async fn orb_box(ctx: &mut ScriptCtx, item: u32, opts: [(&'static str, u32); 2]) -> ScriptResult {
    if ctx.count_item(item)? < 1 {
        return Ok(());
    }
    let choice = ctx.select_cancel("Which one?", "", true, &[opts[0].0, opts[1].0]).await?;
    let Some(&(_, orb)) = usize::from(choice).checked_sub(1).and_then(|i| opts.get(i)) else { return Ok(()) };
    // security: after the menu the box is taken and the ball given in one step, which fails without the box
    if !ctx.exchange(&[(item, 1)], &[(orb, 1)])? {
        return ctx.say_t(0, BAG_FULL, "");
    }
    Ok(())
}

// ---- Fast Feet ----------------------------------------------------------------------------------------------------

const FAST_FEET: u32 = 10086700;

/// Fast Feet (90000381), item 10086700: move speed +100 (item row) for 48 hours.
pub const FAST_FEET_EVENT: EventDef =
    event_def(90000381, "Script.ItemSpecific.S90000381", EventKind::Npc, fast_feet);

fn fast_feet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the item is taken before the boost starts, and the take fails without it
        ctx.take_item(FAST_FEET, 1)?;
        ctx.give_speed_boost(FAST_FEET, 100, 48 * 60)?;
        ctx.show_effect(4131)?;
        ctx.play_sound(2162, false, 100, 50)
    })
}

// ---- Old Toxicate Potion ------------------------------------------------------------------------------------------

const OLD_TOXICATE: u32 = 10088700;
const TOXICATE: u32 = 10088701;

/// Old: Toxicate Potion (90000680), item 10088700: turns into the new Toxicate Potion (10088701).
pub const OLD_TOXICATE_EVENT: EventDef =
    event_def(90000680, "Script.ItemSpecific.S90000680", EventKind::Npc, old_toxicate);

fn old_toxicate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: old and new potion change hands in one step; a full bag keeps the old one
        if !ctx.exchange(&[(OLD_TOXICATE, 1)], &[(TOXICATE, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        Ok(())
    })
}

// ---- Reincarnation stones -----------------------------------------------------------------------------------------

const BOOST_STONE: u32 = 10089500;
const GOLDEN_STONE: u32 = 10089501;

/// Worn backling, the backling it becomes: Boost Papa (normal, light, dark) into Boost Grandpa.
const BOOST_STEPS: [(u32, u32); 3] = [(10057600, 10057601), (10057650, 10057652), (10057651, 10057653)];
/// Golden Boost into G-Boost Papa, and G-Boost Papa into G-Boost Grandpa (normal, light, dark).
const GOLDEN_STEPS: [(u32, u32); 6] = [
    (10049501, 10057603),
    (10049552, 10057656),
    (10049553, 10057657),
    (10057603, 10057604),
    (10057656, 10057658),
    (10057657, 10057659),
];

/// Booster Reincarnated Stone / Golden Boost Reincarnation Stone (90000423), items 10089500 and 10089501: turns
/// the worn boost backling into its next form.
pub const REINCARNATION_STONE: EventDef =
    event_def(90000423, "Script.ItemSpecific.S90000423", EventKind::Npc, reincarnation_stone);

fn reincarnation_stone(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let stone = if used == GOLDEN_STONE { GOLDEN_STONE } else { BOOST_STONE };
        let steps: &[(u32, u32)] = if stone == GOLDEN_STONE { &GOLDEN_STEPS } else { &BOOST_STEPS };
        let mut next = None;
        for &(from, to) in steps {
            if ctx.is_equipped(from)? {
                next = Some(to);
                break;
            }
        }
        let Some(to) = next else {
            return ctx.say_t(0, "Wear a backling this stone can reincarnate, then use it.", "");
        };
        if !ctx.check_inventory(to, 1)? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        // security: the stone is taken first and the take fails without it; no await follows until the swap is done
        ctx.take_item(stone, 1)?;
        if !ctx.take_equipment(EquipSlot::Back)? {
            return Err(ScriptError::Msg("worn backling vanished".into()));
        }
        ctx.give_item(to, 1, 0, 0)?;
        ctx.show_effect(4131)?;
        ctx.play_sound(2162, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[
    ARTI_BOX_EVENT,
    OKEANOS_BOX_EVENT,
    RAHAB_BOX_EVENT,
    FAST_FEET_EVENT,
    OLD_TOXICATE_EVENT,
    REINCARNATION_STONE,
];
