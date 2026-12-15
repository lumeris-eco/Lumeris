//! Item events, engine group 19: buff and ailment items (Strange Mushroom, Wind Guardian Small and Medium, Hyper
//! Mana Guardian). Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

/// Strange Mushroom (90000003), item 10007002: one random outcome of five, equally likely: full recovery,
/// paralysis, poison, slow, or HP set to 1. The item is a food the item use itself takes; fed to someone else with
/// Food Throw, the outcome still lands on the user.
pub const S90000003: EventDef =
    event_def(90000003, "Script.ItemSpecific.S90000003", EventKind::Item, strange_mushroom);

/// guess: no source gives the ailment lengths; poison as the poison-on-hit status (15 s), paralysis and slow at
/// common skill lengths.
const POISON_MS: i32 = 15000;
const PARALYSE_MS: i32 = 5000;
const SLOW_MS: i32 = 10000;

fn strange_mushroom(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // guess: no source gives the weights; each of the five outcomes is equally likely
        match ctx.random(0, 4)? {
            0 => ctx.heal(),
            1 => ctx.paralyse(PARALYSE_MS),
            2 => ctx.poison(POISON_MS),
            3 => ctx.slow_foot(SLOW_MS),
            _ => ctx.set_hp(1),
        }
    })
}

/// Wind Guardian items and their damage cut in percent (item.csv column 69).
const WIND_GUARDIANS: [(u32, u32); 2] = [(10060200, 10), (10060201, 25)];
/// guess: no source gives the length of the Wind Guardian; 30 minutes like the other item-mall guardian items.
const WIND_GUARDIAN_MINUTES: u32 = 30;

/// Wind Guardian: Small (90000089), item 10060200: the user takes 10% less damage (physical and magic).
pub const S90000089: EventDef =
    event_def(90000089, "Script.ItemSpecific.S90000089", EventKind::Item, wind_guardian);
/// Wind Guardian: Medium (90000090), item 10060201: the user takes 25% less damage (physical and magic).
pub const S90000090: EventDef =
    event_def(90000090, "Script.ItemSpecific.S90000090", EventKind::Item, wind_guardian);

fn wind_guardian(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let Some(&(item, rate)) = WIND_GUARDIANS.iter().find(|g| g.0 == used) else {
            return Ok(());
        };
        if ctx.count_item(item)? == 0 {
            return Ok(());
        }
        // guess: no source says whether reuse stacks or refreshes; refusing while active keeps a stronger guardian
        // from being replaced by a weaker one
        if ctx.is_wind_guardian_active()? {
            return ctx.say_t(0, "The Wind Guardian is already protecting you.", "");
        }
        // security: the take fails without the item, so the effect is never free
        ctx.take_item(item, 1)?;
        ctx.give_wind_guardian(item, rate, WIND_GUARDIAN_MINUTES)
    })
}

const MANA_GUARDIAN: u32 = 16007400;

/// Hyper Mana Guardian (90000293), item 16007400: for 30 minutes a death in the Dominion world costs no EXP, for
/// every race. A second item adds 30 minutes to the running window.
pub const S90000293: EventDef =
    event_def(90000293, "Script.ItemSpecific.S90000293", EventKind::Item, mana_guardian);

fn mana_guardian(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MANA_GUARDIAN)? == 0 {
            return Ok(());
        }
        ctx.take_item(MANA_GUARDIAN, 1)?;
        ctx.give_mana_guardian(MANA_GUARDIAN, 30)
    })
}

pub static EVENTS: &[EventDef] = &[S90000003, S90000089, S90000090, S90000293];
