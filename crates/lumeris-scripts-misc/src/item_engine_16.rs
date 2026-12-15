//! Item events, engine group 16: the Magic Mirror appearance stock. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::api::hair::{appearance_slots, stored_look, swap_appearance};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const MAGIC_MIRROR: u32 = 10125000;

/// Magic Mirror (90000526), item 10125000: a menu of the character's appearance stock slots. An empty slot stores the
/// current hair style, wig, hair colour and face; a used slot swaps its look with the current one. The mirror is kept.
pub const S90000526: EventDef =
    event_def(90000526, "Script.ItemSpecific.S90000526", EventKind::Item, magic_mirror);

fn magic_mirror(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MAGIC_MIRROR)? == 0 {
            return Ok(());
        }
        let rows = ctx.pc_mut(|pc| {
            (0..appearance_slots(pc))
                .map(|i| match stored_look(pc, i) {
                    Some(l) => format!(
                        "Slot {}: hair {}, wig {}, colour {}, face {}",
                        i + 1,
                        l.hair_style,
                        l.wig,
                        l.hair_color,
                        l.face
                    ),
                    None => format!("Slot {}: empty", i + 1),
                })
                .collect::<Vec<_>>()
        })?;
        let opts: Vec<&str> = rows.iter().map(String::as_str).collect();
        // guess: the menu title; the description only says the mirror spirit keeps the look under contract
        let choice = ctx.select_cancel("Mirror spirit: which look?", "", true, &opts).await?;
        let Some(i) = usize::from(choice).checked_sub(1).filter(|&i| i < opts.len()) else {
            return Ok(());
        };
        // the mirror may have left the inventory while the menu was open
        if ctx.count_item(MAGIC_MIRROR)? == 0 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| swap_appearance(pc, i))? {
            ctx.say_t(0, "The mirror spirit now keeps the look you had.", "")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000526];
