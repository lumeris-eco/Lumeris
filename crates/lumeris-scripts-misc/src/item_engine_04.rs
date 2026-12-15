//! Item events, engine group 04: per-character unlocks of the item 'change' button (condition flags of
//! item_transform.csv column 3). Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const UNLOCKED: &str = "This character has already unlocked it.";

/// Reinforced Exterior for Walking Robot (90000657), item 10134500: unlocks transform 62 (Bipedal Robot -> Bipedal
/// Robot (Reinforced Armor)), flag 8b28. Once per character; the item is used up.
pub const S90000657: EventDef =
    event_def(90000657, "Script.ItemSpecific.S90000657", EventKind::Item, robot_exterior);

fn robot_exterior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(unlock(ctx, 10134500, 0x8b28))
}

/// Late Autumn Maple (90000658), item 10133702: unlocks transform 61 (Kikuzuki Guardian Heart -> Nagatsuki
/// Guardian Heart), flag 8b27. Once per character; the item is used up.
pub const S90000658: EventDef =
    event_def(90000658, "Script.ItemSpecific.S90000658", EventKind::Item, autumn_maple);

fn autumn_maple(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(unlock(ctx, 10133702, 0x8b27))
}

/// Twin Heavenly Reincarnation (90000663), item 10136102: unlocks transform 82 (Kamia Exorcist Heart -> Kanna
/// Exorcist Heart), flag 8b35. Once per character; the item is used up.
pub const S90000663: EventDef =
    event_def(90000663, "Script.ItemSpecific.S90000663", EventKind::Item, twin_reincarnation);

fn twin_reincarnation(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(unlock(ctx, 10136102, 0x8b35))
}

/// Takes one `item` and unlocks `flag`, unless the flag is already unlocked (the item then stays).
async fn unlock(ctx: &mut ScriptCtx, item: u32, flag: u16) -> ScriptResult {
    if ctx.count_item(item)? == 0 {
        return Ok(());
    }
    if ctx.item_transform_unlocked(flag)? {
        return ctx.say_t(0, UNLOCKED, "");
    }
    // the item is taken before the flag is set, so a used-up stack unlocks nothing
    ctx.take_item(item, 1)?;
    ctx.unlock_item_transform(flag)?;
    ctx.say_t(0, "The item 'change' is now unlocked for this character.", "")
}

const WAR_GOD: u32 = 16014100;
/// The LV110 dimension weapon groups of item_transform.csv (transforms 27-46): menu label and condition flag. Each
/// group turns into one partner.
const WAR_GOD_TYPES: [(&str, u16); 12] = [
    ("Kamui: White Tiger, Takemikazuchi", 0x5f38),
    ("Riser: Dainsleif", 0x5f39),
    ("Terrier: Jibreel", 0x5f40),
    ("Keno: Orthros", 0x5f41),
    ("Camellia: Kreios, Ouroboros", 0x5f42),
    ("Canon: Tartaros, Leviathan", 0x5f43),
    ("Joshua: Brionac, Lindwurm", 0x5f44),
    ("Renett: Caduceus, Necronomicon", 0x5f45),
    ("Soleil: Artemis, Bahamut", 0x5f46),
    ("Griver: Salamandra, Yatagarasu", 0x5f47),
    ("Prish: Anafiel", 0x5f48),
    ("Flor: Soul Seraphim", 0x5f49),
];

/// War God Partner Awakening (90000366), item 16014100: the player picks one LV110 dimension weapon group, and this
/// character can turn those weapons into their partner and back from then on (the item 'change' button). One item
/// per group; a group already unlocked keeps the item.
pub const S90000366: EventDef =
    event_def(90000366, "Script.ItemSpecific.S90000366", EventKind::Item, war_god);

fn war_god(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(WAR_GOD)? == 0 {
            return Ok(());
        }
        let labels: Vec<&str> = WAR_GOD_TYPES.iter().map(|t| t.0).collect();
        // guess: the menu title; the official page only says the player picks the weapon type
        let choice = ctx.select_cancel("Which weapon type?", "", true, &labels).await?;
        let Some(&(_, flag)) = usize::from(choice).checked_sub(1).and_then(|i| WAR_GOD_TYPES.get(i)) else {
            return Ok(());
        };
        // security: the item is checked again after the menu, so one item cannot unlock two groups
        unlock(ctx, WAR_GOD, flag).await
    })
}

pub static EVENTS: &[EventDef] = &[S90000366, S90000657, S90000658, S90000663];
