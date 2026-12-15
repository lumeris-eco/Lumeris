//! Item events, research group 30: the Nekomata (White) Wedding Dress.

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Catty (Shiro), the back-demon Nekomata the dress fits.
const CATTY_SHIRO: u32 = 10017923;
/// Nekomata (White) Wedding (Dress) picture.
const WEDDING_PICT: u32 = 10260068;
/// Wedding Dress for Catty (Shiro).
const WEDDING_DRESS: u32 = 20050153;

/// Same flow as the other Nekomata outfits: usable only while the matching Nekomata is worn without an outfit;
/// dresses it and uses up the dress. The Seamstress's house in Uptown takes the outfit off again.
async fn wedding_dress(ctx: &mut ScriptCtx) -> ScriptResult {
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => return ctx.say(131, "No cat spirit equipped$R;"),
        Some((id, _)) if id != CATTY_SHIRO => return ctx.say(131, "This cat spirit cannot equip that item$R;"),
        Some((_, p)) if p != 0 => return ctx.say(131, "This cat spirit already has an item equipped$R;"),
        Some(_) => {}
    }
    // security: the dress is taken before the pet changes; take_item fails when it is not held any more
    if ctx.count_item(WEDDING_DRESS)? <= 0 {
        return Ok(());
    }
    ctx.take_item(WEDDING_DRESS, 1)?;
    ctx.pet_show_replace(WEDDING_PICT)?;
    let name = lumeris_db::gd().items.items.base(CATTY_SHIRO).name.clone();
    ctx.say_npc_t(0, 0, &format!("{name} has been equipped successfully."), "")
}

fn on_wedding_dress(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(wedding_dress(ctx))
}

/// Wedding Dress for Catty (Shiro) (90000449), item use: dresses the White Nekomata in the wedding dress.
pub const S90000449: EventDef = event_def(90000449, "Script.ItemSpecific.S90000449", EventKind::Item, on_wedding_dress);

pub static EVENTS: &[EventDef] = &[S90000449];
