//! Item events, group 13: the railgun bullet magazine.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Unpacks one `pack` into `n` of `ammo`.
async fn unpack(ctx: &mut ScriptCtx, pack: u32, ammo: u32, n: u16) -> ScriptResult {
    // security: magazine and bullets change hands in one step; a missing magazine or a full bag changes nothing
    ctx.exchange(&[(pack, 1)], &[(ammo, n)])?;
    Ok(())
}

/// Magazine (Railgun Bullet) (90000500), item 10123700: unpacks 100 Railgun Bullets (10122000).
pub const S90000500: EventDef = base_event!(
    90000500,
    "Script.ItemSpecific.S90000500",
    Item,
    unpack(10123700, 10122000, 100)
);

pub static EVENTS: &[EventDef] = &[S90000500];
