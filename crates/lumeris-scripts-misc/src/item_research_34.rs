//! Item events, research group 34: the five Automata Heart costumes.
//!
//! Each heart turns the matching equipped Automata into its heartmate look; the official guide says the matching
//! Automata must be equipped. Refusal and success texts are not documented and follow the automata pumpkin cloaks.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Gives the worn automata `pet` the heartmate look `pict`, then takes the heart `heart`.
async fn automata_heart(ctx: &mut ScriptCtx, pet: u32, pict: u32, heart: u32) -> ScriptResult {
    // security: the heart is checked before the automata changes, so an event started without it changes nothing
    if ctx.count_item(heart)? <= 0 {
        return Ok(());
    }
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => ctx.say(131, "No automata equipped$R;")?,
        Some((id, _)) if id != pet => ctx.say(131, "This automata cannot wear that item$R;")?,
        Some((_, p)) if p != 0 => ctx.say(131, "This automata already has an item equipped$R;")?,
        Some((id, _)) => {
            let name = lumeris_db::gd().items.items.base(id).name.clone();
            ctx.pet_show_replace(pict)?;
            ctx.say_npc_t(0, 0, &format!("{name} has been equipped successfully."), "")?;
            ctx.take_item(heart, 1)?;
        }
    }
    Ok(())
}

/// Automata Heart (Amethyst) (90001021), item 20051510: Automata (Amethyst) 10080100 takes heartmate look 10262000.
pub const S90001021: EventDef =
    base_event!(90001021, "Script.ItemSpecific.S90001021", Item, automata_heart(10080100, 10262000, 20051510));
/// Automata Heart (Ruby) (90001022), item 20051511: Automata (Ruby) 10080101 takes heartmate look 10263000.
pub const S90001022: EventDef =
    base_event!(90001022, "Script.ItemSpecific.S90001022", Item, automata_heart(10080101, 10263000, 20051511));
/// Automata Heart (Topaz) (90001023), item 20051512: Automata (Topaz) 10080102 takes heartmate look 10264000.
pub const S90001023: EventDef =
    base_event!(90001023, "Script.ItemSpecific.S90001023", Item, automata_heart(10080102, 10264000, 20051512));
/// Automata Heart (Sapphire) (90001024), item 20051513: Automata (Sapphire) 10080103 takes heartmate look 10268000.
pub const S90001024: EventDef =
    base_event!(90001024, "Script.ItemSpecific.S90001024", Item, automata_heart(10080103, 10268000, 20051513));
/// Automata Heart (Diamond) (90001025), item 20051514: Automata (Diamond) 10080104 takes heartmate look 10269000.
pub const S90001025: EventDef =
    base_event!(90001025, "Script.ItemSpecific.S90001025", Item, automata_heart(10080104, 10269000, 20051514));

pub static EVENTS: &[EventDef] = &[S90001021, S90001022, S90001023, S90001024, S90001025];
