//! Item events, research group 01: the Additional Seed.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const ADDITIONAL_SEED: u32 = 10005650;

/// Mysterious Cat Ears: Akane, Cat Ears: Akane, Cat Tail (Akane).
const SEED_REWARDS: [u32; 3] = [50031258, 50031257, 61020459];

/// Additional Seed (90000165), item 10005650: using it gives one of three Akane cat items at random. The 2008-08-21
/// update notice lists the three without rates, so each has an equal 1/3 chance.
pub const ADDITIONAL_SEED_EVENT: EventDef =
    event_def(90000165, "Script.ItemSpecific.S90000165", EventKind::Item, additional_seed);

fn additional_seed(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pick = SEED_REWARDS[ctx.random(0, 2)? as usize];
        // security: seed and reward change hands in one step, so a missing seed or a full bag gives nothing
        if !ctx.exchange(&[(ADDITIONAL_SEED, 1)], &[(pick, 1)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[ADDITIONAL_SEED_EVENT];
