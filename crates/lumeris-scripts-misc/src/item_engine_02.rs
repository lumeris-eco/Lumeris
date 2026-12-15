//! Item events, engine group 02: partner looks. The heart-mate costumes, the Nekomata Hearts for Catty (Kuro), the
//! Mitama great souls, the Eco-bo / Sandrat / Matanga Alma items and the Catty Spirit (Sharu). The new look is the
//! used item's picture (item.csv column 169, its pet id), saved on the partner item; the Magic Stylist on Tiny Island
//! puts a costume back. Sources: see the item source notes.

use lumeris_db::gd;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};
use lumeris_scripts::base_event;

/// The picture an item gives its partner (item.csv column 169).
fn pict_of(item: u32) -> u32 {
    gd().items.items.get(item).map_or(0, |d| d.pet_id)
}

fn name_of(item: u32) -> String {
    gd().items.items.get(item).map_or_else(String::new, |d| d.name.trim().to_owned())
}

/// The used item when it is one of `items` (variants sharing the event), else the first.
fn used_of(ctx: &mut ScriptCtx, items: &[u32]) -> Result<u32, lumeris_map_core::script::ScriptError> {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    Ok(if items.contains(&used) { used } else { items[0] })
}

/// Dresses the summoned partner (one of `partners`) in the look of the used item (one of `items`), which is used up.
/// A partner already in another look must go back first (Magic Stylist), so no costume is lost.
async fn dress(ctx: &mut ScriptCtx, partners: &'static [u32], items: &'static [u32]) -> ScriptResult {
    let item = used_of(ctx, items)?;
    // security: an event started without the item changes nothing
    if ctx.count_item(item)? < 1 {
        return Ok(());
    }
    let pict = pict_of(item);
    let name = name_of(item);
    let Some((partner, cur)) = ctx.partner_look()?.filter(|l| partners.contains(&l.0)) else {
        let who = name_of(partners[0]);
        return ctx.say_t(0, &format!("{name} can only be used$R;while {who} is your partner.$R;"), "");
    };
    if cur == pict {
        return ctx.say_t(0, &format!("{} is already wearing it.$R;", name_of(partner)), "");
    }
    if cur != 0 {
        return ctx.say_t(
            0,
            "Your partner is already dressed up.$R;Visit the Magic Stylist on Tiny Island$R;to change it back first.$R;",
            "",
        );
    }
    // security: the item is taken first (the take fails without it); no await follows until the look is set
    ctx.take_item(item, 1)?;
    if !ctx.set_partner_look(partners, 0, pict)? {
        ctx.give_item(item, 1, 0, 0)?;
        return Ok(());
    }
    ctx.show_effect(4112)?;
    ctx.say_t(0, &format!("{} changed its look!$R;", name_of(partner)), "")
}

// ---- Nekomata Hearts for Catty (Kuro) -------------------------------------------------------------------------------

const CATTY_KURO: &[u32] = &[10017914];
const KURO_HEARTS: &[u32] = &[
    20050209, 20050221, 20050233, 20050246, 20050259, 20050272, 20050285, 20050299, 20050312, 20050325, 20050338,
    20050351, 20050364, 20050378, 20050391, 20050404, 20050417, 20050430, 20050443, 20050456, 20050469, 20050482,
    20050495, 20050508, 20050521,
];

/// Nekomata Heart (Kuro) and the other Kuro hearts (90000595), items 20050209 ... 20050521: the worn Catty (Kuro)
/// 10017914 takes that heart's outfit (look only), refused while it already wears one; the heart is used up. Same rule
/// as the other Nekomata heart colours (90000585-90000594).
pub const S90000595: EventDef = base_event!(90000595, "Script.ItemSpecific.S90000595", Item, kuro_heart());

async fn kuro_heart(ctx: &mut ScriptCtx) -> ScriptResult {
    let heart = used_of(ctx, KURO_HEARTS)?;
    // security: the heart is checked before the pet changes and taken with no await in between
    if ctx.count_item(heart)? < 1 {
        return Ok(());
    }
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => ctx.say(131, "No cat spirit equipped$R;"),
        Some((id, _)) if !CATTY_KURO.contains(&id) => ctx.say(131, "This cat spirit cannot equip that item$R;"),
        Some((_, p)) if p != 0 => ctx.say(131, "This cat spirit already has an item equipped$R;"),
        Some((id, _)) => {
            ctx.pet_show_replace(pict_of(heart))?;
            ctx.take_item(heart, 1)?;
            ctx.say_npc_t(0, 0, &format!("{} has been equipped successfully.", name_of(id)), "")
        }
    }
}

// ---- Heart-mate costumes ---------------------------------------------------------------------------------------------

/// Mutsuki Shaman Heart (Blue) (90000621), item 10128001, for Mutsuki Shaman Heart 10128000 / 10128002.
pub const S90000621: EventDef = base_event!(
    90000621,
    "Script.ItemSpecific.S90000621",
    Item,
    dress(&[10128000, 10128002], &[10128001])
);
/// Kisaragi Thieves Heart (Navy Blue) (90000650), item 10128401, for Kisaragi Thieves Heart 10128400 / 10128402.
pub const S90000650: EventDef = base_event!(
    90000650,
    "Script.ItemSpecific.S90000650",
    Item,
    dress(&[10128400, 10128402], &[10128401])
);
/// Yayoi Kung Fu Heart (Dress) (90000677), item 10128701, for Yayoi Kung Fu Heart 10128700 / 10128702.
pub const S90000677: EventDef = base_event!(
    90000677,
    "Script.ItemSpecific.S90000677",
    Item,
    dress(&[10128700, 10128702], &[10128701])
);
/// Uzuki Children Heart (Battle) (90000705), item 10130301, for Uzuki Children Heart 10130300 / 10130302.
pub const S90000705: EventDef = base_event!(
    90000705,
    "Script.ItemSpecific.S90000705",
    Item,
    dress(&[10130300, 10130302], &[10130301])
);
/// Satsuki Fairy Heart (Rose) (90000733), item 10131601, for Satsuki Fairy Heart 10131600 / 10131620.
pub const S90000733: EventDef = base_event!(
    90000733,
    "Script.ItemSpecific.S90000733",
    Item,
    dress(&[10131600, 10131620], &[10131601])
);
/// Minazuki Elegant Heart (White) (90000597), item 10131901, for Minazuki Elegant Heart 10131900 / 10131902.
pub const S90000597: EventDef = base_event!(
    90000597,
    "Script.ItemSpecific.S90000597",
    Item,
    dress(&[10131900, 10131902], &[10131901])
);
/// Fumitsuki Pretty Heart (Tentacle Release) (90000603), item 10132501, for Fumitsuki Pretty Heart 10132500 /
/// 10132502.
pub const S90000603: EventDef = base_event!(
    90000603,
    "Script.ItemSpecific.S90000603",
    Item,
    dress(&[10132500, 10132502], &[10132501])
);
/// Hazuki Cyber Heart (Suit) (90000633), item 10133101, for Hazuki Cyber Heart 10133100 / 10133102.
pub const S90000633: EventDef = base_event!(
    90000633,
    "Script.ItemSpecific.S90000633",
    Item,
    dress(&[10133100, 10133102], &[10133101])
);
/// Shimotsuki Fable Heart (White) (90000668), item 10136301, for Shimotsuki Fable Heart 10136300 / 10136302.
pub const S90000668: EventDef = base_event!(
    90000668,
    "Script.ItemSpecific.S90000668",
    Item,
    dress(&[10136300, 10136302], &[10136301])
);
/// Rougetsu Destruction Demon Heart (90000673), item 10136701, for Rougetsu Fencer Heart 10136700 / 10136702.
pub const S90000673: EventDef = base_event!(
    90000673,
    "Script.ItemSpecific.S90000673",
    Item,
    dress(&[10136700, 10136702], &[10136701])
);

// ---- Alma costumes and the Catty Spirit ------------------------------------------------------------------------------

/// Eco Acronia Academy Uniform / ECO Friend Clothing (90000803), items 10164001 / 10164002, for Eco Bo Alma 10164000.
pub const S90000803: EventDef = base_event!(
    90000803,
    "Script.ItemSpecific.S90000803",
    Item,
    dress(&[10164000], &[10164001, 10164002])
);

/// Moonstone / Matanga Alma's Favorite Glasses (90000808), items 10166901 / 10167201: Sandrat Alma 10166900 / 10166902
/// changes colour, Matanga Alma 10167200 / 10167202 puts the glasses on.
pub const S90000808: EventDef = base_event!(90000808, "Script.ItemSpecific.S90000808", Item, alma_808());

async fn alma_808(ctx: &mut ScriptCtx) -> ScriptResult {
    if used_of(ctx, &[10166901, 10167201])? == 10167201 {
        dress(ctx, &[10167200, 10167202], &[10167201]).await
    } else {
        dress(ctx, &[10166900, 10166902], &[10166901]).await
    }
}

/// Catty Spirit (Sharu) (90000925), item 10175400: Nekomata Heart (Sharu) takes its back-carried form (look only:
/// AI, weight and capacity stay). guess: Catty Heart (Sharu) 10175300 counts as well as 10175301.
pub const S90000925: EventDef = base_event!(
    90000925,
    "Script.ItemSpecific.S90000925",
    Item,
    dress(&[10175300, 10175301], &[10175400])
);

// ---- Mitama great souls ----------------------------------------------------------------------------------------------

/// (soul item, Mitama partner item); the second partner item of each Mitama is the partner item + 2.
const SOULS: &[(u32, u32)] = &[
    (10152601, 10152600),
    (10153401, 10153400),
    (10153801, 10153800),
    (10154201, 10154200),
    (10154601, 10154600),
    (10155801, 10155800),
    (10156101, 10156100),
    (10156601, 10156600),
    (10156901, 10156900),
    (10157501, 10157500),
    (10158101, 10158100),
    (10158401, 10158400),
    (10176001, 10176000),
];

/// Mitama great souls (90000752), items 10152601 ... 10176001: switch the matching summoned Mitama between its
/// normal and transformed look. The soul is kept. guess: the transform counts as unlocked from partner level 50 (or
/// once reborn); the unlock at the Partner Hermit is not tracked separately.
pub const S90000752: EventDef = base_event!(90000752, "Script.ItemSpecific.S90000752", Item, mitama_soul());

async fn mitama_soul(ctx: &mut ScriptCtx) -> ScriptResult {
    let souls: Vec<u32> = SOULS.iter().map(|s| s.0).collect();
    let soul = used_of(ctx, &souls)?;
    // security: nothing changes without the soul
    if ctx.count_item(soul)? < 1 {
        return Ok(());
    }
    let Some(&(_, base)) = SOULS.iter().find(|s| s.0 == soul) else { return Ok(()) };
    let partners = [base, base + 2];
    let pict = pict_of(soul);
    let Some((_, cur)) = ctx.partner_look()?.filter(|l| partners.contains(&l.0)) else {
        let msg = format!("{} can only be used$R;while {} is your partner.$R;", name_of(soul), name_of(base));
        return ctx.say_t(0, &msg, "");
    };
    let to = if cur == pict { 0 } else { pict };
    if !ctx.set_partner_look(&partners, 50, to)? {
        return ctx.say_t(0, "Your partner cannot take that form yet.$R;", "");
    }
    ctx.show_effect(4112)
}

pub static EVENTS: &[EventDef] = &[
    S90000595, S90000621, S90000650, S90000677, S90000705, S90000733, S90000597, S90000603, S90000633, S90000668,
    S90000673, S90000752, S90000803, S90000808, S90000925,
];
