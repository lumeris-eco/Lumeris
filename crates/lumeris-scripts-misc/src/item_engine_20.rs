//! Item events, engine group 20: the recipe books. Using one opens the client recipe window with the character's
//! made-recipe record (a star on each recipe made, the next level page unlocked by the client at 2/3 made). Nothing
//! is consumed. The record is per character and kept without the book; every successful synthese adds to it. The
//! 2014-02-27 update merged all books into the Recipe Catalog 10029515, so every book opens the same window.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

fn recipe_book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_recipe_book() })
}

macro_rules! books {
    ($($id:literal),* $(,)?) => {
        pub static EVENTS: &[EventDef] = &[$(
            event_def($id, concat!("Script.ItemSpecific.S", $id), EventKind::Item, recipe_book),
        )*];
    };
}

// 90000007 Refiner Book 10029500 and Recipe Catalog 10029515; 90000008-90000020 books 10029501-10029513
// (metal, wood, machine, cooking, pharmacy, projectile, accessory, weapon, armor, bow, sewing, puppet, staff);
// 90000038 gardening 10029514.
books!(
    90000007, 90000008, 90000009, 90000010, 90000011, 90000012, 90000013, 90000014, 90000015, 90000016, 90000017,
    90000018, 90000019, 90000020, 90000038,
);
