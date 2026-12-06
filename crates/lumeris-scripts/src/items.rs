//! Item-use events: the Mall Megaphone (an NPC-kind event), the Vacuum Bags and the Partner Act Cube (item-kind
//! events).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

pub const MEGAPHONE_ITEM: u32 = 16002600;

/// Mall Megaphone, event 90000266.
pub const MEGAPHONE: EventDef = event_def(90000266, "Script.S90000266", EventKind::Npc, megaphone);

fn megaphone(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // input type 4: the pet-rename box
        let text = ctx.input_box("Broadcast Content", 4).await?;
        if text.is_empty() {
            return Ok(());
        }
        // security: the megaphone is taken after the input wait and before the broadcast, and the take fails without
        // one, so dropping or trading it during the wait gives no free broadcast
        ctx.take_item(MEGAPHONE_ITEM, 1)?;
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.broadcast_whole_chat(&name, &text)
    })
}

/// Vacuum bag 90000112, "Vacuum Bag for Common Soldier".
pub const VACUUM_BAG_SOLDIER: EventDef = event_def(90000112, "Script.真空袋", EventKind::Item, vacuum_soldier);
/// Vacuum bag 90000113, "Vacuum Bag for General".
pub const VACUUM_BAG_GENERAL: EventDef = event_def(90000113, "Script.真空袋", EventKind::Item, vacuum_general);

fn vacuum_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(vacuum_bag(ctx, "WEAPON90", 10021600))
}

fn vacuum_general(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(vacuum_bag(ctx, "WEAPON90_rare", 10021601))
}

/// Take and give run in one segment, right after the item use that started the event.
async fn vacuum_bag(ctx: &mut ScriptCtx, group: &str, bag: u32) -> ScriptResult {
    // security: the bag is taken before the treasure is given, and the take fails without one, so an event started
    // without the bag gives no free items
    ctx.take_item(bag, 1)?;
    ctx.give_random_treasure(group)
}

/// Partner Act Cube skill learning, event 90000529.
pub const PARTNER_ACT_CUBE: EventDef = event_def(90000529, "Script.PartnerActCubeLearn", EventKind::Item, partner_act_cube);

fn partner_act_cube(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = ctx.pc_mut(|pc| {
            let id = pc.t_int["SkillBlockItemID"];
            if id != 0 {
                pc.t_int.remove("SkillBlockItemID");
            }
            id
        })?;
        if item == 0 || ctx.sid().is_none() {
            return Ok(());
        }
        ctx.on_partner_cube_learn(item as u32)?;
        Ok(())
    })
}
