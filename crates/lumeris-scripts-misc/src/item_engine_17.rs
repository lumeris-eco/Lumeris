//! Item events, engine group 17: timed look changes.
//!
//! Snake Charm: the 2013 New Year charm turns the user into a monster form for 3 minutes, like the other zodiac
//! charms (sources: see the item source notes). marionette.csv holds the zodiac forms in year order (Rabbit
//! 10025058, Dragon 10025059, then 10025060, Horse 10025061 ...); 10025060 lasts 180 s and its picture 15440300 is in
//! the snake monster family (15440000 Pot Sneaky, 15440100 Venomous Snakey), so it is the snake form.
//!
//! Suspicious Mushroom: eating it grows a mushroom on the head for a random time, with no other effect
//! (sources: see the item source notes). The look is the `Mushroom` buff flag.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

const SNAKE_CHARM: u32 = 10038700;
const SNAKE_FORM: u32 = 10025060;

/// Snake Charm (90000625), item 10038700: turns into the snake form (marionette 10025060) for 180 s.
pub const S90000625: EventDef = base_event!(90000625, "Script.ItemSpecific.S90000625", Item, snake_charm());

async fn snake_charm(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the charm is taken before the change, and the take fails without one
    ctx.take_item(SNAKE_CHARM, 1)?;
    ctx.marionette_activate(SNAKE_FORM, false, true)
}

/// Suspicious Mushroom (90000004), item 10007003: a mushroom grows on the head for a random time. The food is used up
/// by the item use itself.
pub const S90000004: EventDef = base_event!(90000004, "Script.ItemSpecific.S90000004", Item, suspicious_mushroom());

async fn suspicious_mushroom(ctx: &mut ScriptCtx) -> ScriptResult {
    // guess: 1 to 5 minutes; the sources only say the time is random
    let secs = ctx.random(60, 300)?;
    ctx.head_mushroom(secs * 1000)
}

pub static EVENTS: &[EventDef] = &[S90000625, S90000004];
