//! Item events, engine group 14: Elekitel Lab Card and Lab Tickets. The Lab Card (not used up) opens the card
//! window with the character's lab class, name, Lab Points and class cap. A Lab Ticket is used up and adds the
//! number in its name to the Lab Points, up to the class cap (Part-timer 4999, Spelunker 9999, Elekitel Rider
//! 14999, Ruin Diver 19999).
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// The Lab Card.
const LAB_CARD: u32 = 10043086;

/// Lab Card, item 10043086: shows the card.
pub const S90000099: EventDef = event_def(90000099, "Script.ItemSpecific.S90000099", EventKind::Item, lab_card);

macro_rules! tickets {
    ($($name:ident, $f:ident, $ev:literal, $item:literal, $pts:literal;)*) => {
        $(
            #[doc = concat!("Lab Ticket ", $pts, ", item ", $item, ".")]
            pub const $name: EventDef =
                event_def($ev, concat!("Script.ItemSpecific.S", $ev), EventKind::Item, $f);
            fn $f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
                Box::pin(ticket(ctx, $item, $pts))
            }
        )*
        pub static EVENTS: &[EventDef] = &[S90000099, $($name),*];
    };
}

tickets! {
    S90000101, ticket_15, 90000101, 10047500, 15;
    S90000102, ticket_20, 90000102, 10047501, 20;
    S90000103, ticket_30, 90000103, 10047502, 30;
    S90000104, ticket_40, 90000104, 10047503, 40;
    S90000105, ticket_50, 90000105, 10047504, 50;
    S90000106, ticket_60, 90000106, 10047505, 60;
    S90000107, ticket_80, 90000107, 10047506, 80;
    S90000108, ticket_100, 90000108, 10047507, 100;
    S90000109, ticket_120, 90000109, 10047508, 120;
    S90000110, ticket_150, 90000110, 10047509, 150;
    S90000111, ticket_250, 90000111, 10047510, 250;
}

fn lab_card(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.show_lab_card() })
}

/// Takes the ticket and adds its points, then shows the card with the new total.
async fn ticket(ctx: &mut ScriptCtx, item: u32, points: u32) -> ScriptResult {
    // guess: the points go onto the Lab Card, so a ticket needs the card in the inventory
    if ctx.count_item(LAB_CARD)? < 1 {
        return ctx.system_text("You need a Lab Card to use this ticket.");
    }
    let before = ctx.lab_points()?;
    // guess: at the class cap the ticket is kept instead of being wasted
    if before >= ctx.lab_cap()? {
        return ctx.system_text("Your Lab Points are at the limit of your lab class.");
    }
    ctx.take_item(item, 1)?;
    let total = ctx.add_lab_points(points)?;
    ctx.system_text(&format!("Gained {} Lab Points. (Total: {total})", total - before))?;
    ctx.show_lab_card()
}
