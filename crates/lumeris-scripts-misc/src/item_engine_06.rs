//! Item events, engine group 06: DEM cost-limit medals and EXP-percent fishing medals. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// CL gained by base level bracket: Lv80 or less, 81-90, 91-100, 101-110.
fn by_level(level: u8, cl: [i16; 4]) -> i16 {
    match level {
        0..=80 => cl[0],
        81..=90 => cl[1],
        91..=100 => cl[2],
        _ => cl[3],
    }
}

/// Raises a DEM's CL by its level bracket; the medal is used up when some CL was gained (any excess over the max CL
/// is lost). A non-DEM or a DEM at the max CL keeps the medal.
async fn machine_medal(ctx: &mut ScriptCtx, item: u32, cl: [i16; 4]) -> ScriptResult {
    let level = ctx.pc_mut(|p| p.level())?;
    // the item is checked first, so a used-up stack cannot raise the CL for free
    if ctx.count_item(item)? > 0 && ctx.add_cl(by_level(level, cl))? > 0 {
        ctx.take_item(item, 1)?;
    }
    Ok(())
}

/// Dominion Machine Soldier Medal (90000505), item 20050163: DEM only, CL +4 / +3 / +2 / +1.
pub const S90000505: EventDef =
    event_def(90000505, "Script.ItemSpecific.S90000505", EventKind::Item, machine_soldier);

fn machine_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(machine_medal(ctx, 20050163, [4, 3, 2, 1]))
}

/// Dominion Machine Dragon Medal (90000506), item 20050164: DEM only, CL +5 / +4 / +3 / +2.
pub const S90000506: EventDef =
    event_def(90000506, "Script.ItemSpecific.S90000506", EventKind::Item, machine_dragon);

fn machine_dragon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(machine_medal(ctx, 20050164, [5, 4, 3, 2]))
}

/// A fishing medal: `pct` percent of the base EXP to the next level, or `cl` CL for a DEM. The medal is used up when
/// something was gained; at the level or CL cap it stays.
async fn fishing_medal(ctx: &mut ScriptCtx, item: u32, pct: u64, cl: i16) -> ScriptResult {
    if ctx.count_item(item)? == 0 {
        return Ok(());
    }
    let dem = ctx.pc_mut(|p| p.race == PcRace::Dem)?;
    let gained = if dem { ctx.add_cl(cl)? > 0 } else { ctx.grant_exp_percent_to_next(pct)? };
    if gained {
        ctx.take_item(item, 1)?;
    }
    Ok(())
}

/// Lower Fishing Medal (90000545), item 20050192: 10% of the base EXP to the next level, a DEM CL +1.
pub const S90000545: EventDef = event_def(90000545, "Script.ItemSpecific.S90000545", EventKind::Item, fishing_low);

fn fishing_low(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(fishing_medal(ctx, 20050192, 10, 1))
}

/// Mid Fishing Medal (90000546), item 20050193: 20% of the base EXP to the next level, a DEM CL +2.
pub const S90000546: EventDef = event_def(90000546, "Script.ItemSpecific.S90000546", EventKind::Item, fishing_mid);

fn fishing_mid(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(fishing_medal(ctx, 20050193, 20, 2))
}

/// High Fishing Medal (90000547), item 20050194: 30% of the base EXP to the next level, a DEM CL +3.
pub const S90000547: EventDef = event_def(90000547, "Script.ItemSpecific.S90000547", EventKind::Item, fishing_high);

fn fishing_high(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(fishing_medal(ctx, 20050194, 30, 3))
}

pub static EVENTS: &[EventDef] = &[S90000505, S90000506, S90000545, S90000546, S90000547];
