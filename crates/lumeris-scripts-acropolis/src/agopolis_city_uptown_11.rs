//! Acropolis Uptown: the Guide Robots, the Guild Merchants, the Item Boxes, the Item Ticket Exchange Machines
//! and the NPCs without dialog.

use futures::future::BoxFuture;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// An NPC that only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: Guide Robots (11000369-11000372) --------------------------------------------------------------------

const ROBOT: &str = "Guide Robot";
const WHERE: &str = "Where would you like to go?";
const GUILD_PALACE: (u8, u8, &str) = (128, 94, "Follow the arrow,$R;it will take you to the \"Guild Palace\".$R;");
const WHITE_TEMPLE: (u8, u8, &str) = (162, 128, "Follow the arrow,$R;it will take you to the \"White Temple\".$R;");
const BLACK_TEMPLE: (u8, u8, &str) = (94, 128, "Follow the arrow,$R;it will take you to the \"Black Temple\".$R;");
const TAILOR: (u8, u8, &str) = (86, 99, "Follow the arrow,$R;it will take you to \"Tailor Auntie's House\".$R;");
const GEM_SHOP: (u8, u8, &str) = (153, 99, "Follow the arrow,$R;it will take you to the \"Gem Shop\".$R;");

/// One Guide Robot: its own place, the first menu, the repeated menu and the four destinations.
struct Guide {
    npc: u32,
    about: &'static str,
    first: &'static [&'static str],
    again: &'static [&'static str],
    dests: [(u8, u8, &'static str); 4],
}

/// The robot points the way until the player picks option 5.
async fn guide(ctx: &mut ScriptCtx, g: &Guide) -> ScriptResult {
    ctx.say_npc_t(g.npc, 131, "Welcome to \"Acropolis\".$R;I am the \"Guide Robot\".$R;", ROBOT)?;
    ctx.say_npc_t(g.npc, 131, g.about, ROBOT)?;
    ctx.say_npc_t(g.npc, 131, "Want me to take you somewhere else?$R;", ROBOT)?;
    let mut selection = ctx.select(WHERE, "", g.first).await?;
    while selection != 5 {
        if let Some(&(x, y, text)) = g.dests.get(usize::from(selection).wrapping_sub(1)) {
            ctx.navigate(x, y)?;
            ctx.say_npc_t(g.npc, 131, text, ROBOT)?;
        }
        selection = ctx.select(WHERE, "", g.again).await?;
    }
    ctx.say_npc_t(g.npc, 131, "Such a shame.$R;", ROBOT)
}

const WHITE_GUIDE: Guide = Guide {
    npc: 11000369,
    about: "This is the \"White Temple\".$R;$PHere you can change your job to \"Priest\".$R;$ROnce you become a Priest you can take on job quests.$R;$PThe Priest is said to be a fitting class for Tedanians!$R;",
    first: &["Guild Palace", "Black Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
    again: &["Guild Palace", "Black Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
    dests: [GUILD_PALACE, BLACK_TEMPLE, TAILOR, GEM_SHOP],
};

const BLACK_GUIDE: Guide = Guide {
    npc: 11000370,
    about: "This is the \"Black Temple\".$R;$Here$P you can change your job to \"Dark Mage\".$R;$ROnce you become a Dark Mage you can take on job quests.$R;$PThe Dark Mage is said to be a fitting class for Dominion followers.$R;",
    first: &["Guild Palace", "White Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
    again: &["Guild Palace", "White Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
    dests: [GUILD_PALACE, WHITE_TEMPLE, TAILOR, GEM_SHOP],
};

/// The repeated menu lists six entries, so "Gem Shop" ends the tour there and "Cancel" asks again.
const TAILOR_GUIDE: Guide = Guide {
    npc: 11000371,
    about: "This is \"Tailor Auntie's House\".$R;$RShe sells dresses she's made herself.$R;$PJust bring the materials, $R;and whether it's clothing or food,$R;Auntie will make it for you.$R;",
    first: &["Guild Palace", "White Temple", "Black Temple", "Gem Shop", "Cancel"],
    again: &["Guild Palace", "White Temple", "Black Temple", "Tailor Auntie's House", "Gem Shop", "Cancel"],
    dests: [GUILD_PALACE, WHITE_TEMPLE, BLACK_TEMPLE, GEM_SHOP],
};

const GEM_GUIDE: Guide = Guide {
    npc: 11000372,
    about: "This is the \"Gem Shop\".$R;$RIt sells beautiful accessories perfect for gifts.$R;$PJust bring the materials, $R;and the owner will craft them right away.$R;$RGem cutting, fine work, etc.$R;are also done here.$R;",
    first: &["Guild Palace", "White Temple", "Black Temple", "Tailor Auntie's House", "Cancel"],
    again: &["Guild Palace", "White Temple", "Black Temple", "Tailor Auntie's House", "Cancel"],
    dests: [GUILD_PALACE, WHITE_TEMPLE, BLACK_TEMPLE, TAILOR],
};

/// Guide Robot (11000369), Uptown (map 10023000): points the way from the White Temple.
pub const GUIDE_ROBOT_369: EventDef = event_def(11000369, "Script.M10023000.S11000369", EventKind::Npc, white_guide);

fn white_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guide(ctx, &WHITE_GUIDE))
}

/// Guide Robot (11000370), Uptown (map 10023000): points the way from the Black Temple.
pub const GUIDE_ROBOT_370: EventDef = event_def(11000370, "Script.M10023000.S11000370", EventKind::Npc, black_guide);

fn black_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guide(ctx, &BLACK_GUIDE))
}

/// Guide Robot (11000371), Uptown (map 10023000): points the way from Tailor Auntie's House.
pub const GUIDE_ROBOT_371: EventDef = event_def(11000371, "Script.M10023000.S11000371", EventKind::Npc, tailor_guide);

fn tailor_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guide(ctx, &TAILOR_GUIDE))
}

/// Guide Robot (11000372), Uptown (map 10023000): points the way from the Gem Shop.
pub const GUIDE_ROBOT_372: EventDef = event_def(11000372, "Script.M10023000.S11000372", EventKind::Npc, gem_guide);

fn gem_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guide(ctx, &GEM_GUIDE))
}

// ---- Uptown: Guild Merchants (11000054, 11000618) ----------------------------------------------------------------

const MERCHANT: &str = "Guild Merchant";
/// Shop 1, a free warehouse in Acropolis.
const MERCHANT_SHOP: u32 = 1;
const WARE_FEE: i64 = 0;

/// Guild Merchant (11000054), Uptown (map 10023000): shop, bank, free warehouse and the Token Jewel service.
pub const GUILD_MERCHANT_54: EventDef =
    event_def(11000054, "Script.M10023000.S11000054", EventKind::Npc, guild_merchant);

/// Guild Merchant (11000618), Uptown (map 10023000): shop, bank, free warehouse and the Token Jewel service.
pub const GUILD_MERCHANT_618: EventDef =
    event_def(11000618, "Script.M10023000.S11000618", EventKind::Npc, guild_merchant);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let fee = if WARE_FEE > 0 { format!("{WARE_FEE} gold") } else { "free".to_owned() };
        let ware = format!("Use warehouse ({fee})");
        let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", &ware, "'Token Jewel' service", "Nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_shop_buy(MERCHANT_SHOP).await?,
            2 => ctx.open_shop_sell(MERCHANT_SHOP).await?,
            3 => ctx.bank(true).await?,
            4 => ctx.bank(false).await?,
            5 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < WARE_FEE {
                        return false;
                    }
                    pc.set_gold(pc.gold() - WARE_FEE);
                    true
                })?;
                if paid {
                    ctx.open_ware_house(WarehousePlace::Acropolis).await?;
                } else {
                    ctx.say_t(131, "Not enough funds!$R;", MERCHANT)?;
                }
            }
            6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
            _ => {}
        }
        ctx.say_t(131, "Welcome back next time!$R;", MERCHANT)
    })
}

/// Honest Man (11000074), Uptown (map 10023000): no dialog.
pub const HONEST_MAN: EventDef = event_def(11000074, "Script.M10023000.S11000074", EventKind::Npc, nothing);

// ---- Uptown: Item Boxes (12001024-12001031) ----------------------------------------------------------------------

/// The badge item box offers the Emil and Bronze Badge slots; neither gives anything.
fn badge_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 65535, "What amazing item could it be?$R;What an exciting item box!$R;", " ")?;
        match ctx.select("Which badge to insert?", "", &["Emil Badge", "Bronze Badge", "Not interested"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Bronze Badge!$R;", " ")
            }
            2 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Emil Badge!$R;", " ")
            }
            _ => Ok(()),
        }
    })
}

/// Item Box (12001024), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1024: EventDef = event_def(12001024, "Script.M10023000.S12001024", EventKind::Npc, badge_box);
/// Item Box (12001025), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1025: EventDef = event_def(12001025, "Script.M10023000.S12001025", EventKind::Npc, badge_box);
/// Item Box (12001026), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1026: EventDef = event_def(12001026, "Script.M10023000.S12001026", EventKind::Npc, badge_box);
/// Item Box (12001027), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1027: EventDef = event_def(12001027, "Script.M10023000.S12001027", EventKind::Npc, badge_box);
/// Item Box (12001028), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1028: EventDef = event_def(12001028, "Script.M10023000.S12001028", EventKind::Npc, badge_box);
/// Item Box (12001029), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1029: EventDef = event_def(12001029, "Script.M10023000.S12001029", EventKind::Npc, badge_box);
/// Item Box (12001030), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1030: EventDef = event_def(12001030, "Script.M10023000.S12001030", EventKind::Npc, badge_box);
/// Item Box (12001031), Uptown (map 10023000): badge item box, not in service.
pub const ITEM_BOX_1031: EventDef = event_def(12001031, "Script.M10023000.S12001031", EventKind::Npc, badge_box);

// ---- Uptown: Item Ticket Exchange Machines (12001032-12001039, 12001052) ------------------------------------------

/// The ticket exchange itself is not offered: the machine explains itself and reports a wrong number.
fn ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        match ctx.select("Welcome", "", &["Exchange Item Ticket", "View Instructions", "Nothing"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Wait a moment!$R;Before exchanging, please confirm$R;weight/volume/quantity carried,$R;exchange in the lightest state possible.$R;$RItems that cannot be received because$R;weight/volume/quantity exceeds the limit$R;will NOT have their item tickets restored,$R;please be careful!$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Incorrect number entered!$R;$RPlease enter the number again.$R;", " ")
            }
            2 => ctx.say_npc_t(0, 65535, "The 'Item Ticket Exchange Machine' uses 'Item Tickets'$R;to exchange for the items written on them.$R;$PInsert the item ticket you have$R;into the red arrow slot above,$R;being careful not to bend it.$R;$PThen enter the 'number' printed on the ticket,$R;and finally collect your item$R;from the glass box inside the machine.$R;", " "),
            _ => Ok(()),
        }
    })
}

/// Item Ticket Exchange Machine (12001032), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1032: EventDef =
    event_def(12001032, "Script.M10023000.S12001032", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001033), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1033: EventDef =
    event_def(12001033, "Script.M10023000.S12001033", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001034), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1034: EventDef =
    event_def(12001034, "Script.M10023000.S12001034", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001035), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1035: EventDef =
    event_def(12001035, "Script.M10023000.S12001035", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001036), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1036: EventDef =
    event_def(12001036, "Script.M10023000.S12001036", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001037), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1037: EventDef =
    event_def(12001037, "Script.M10023000.S12001037", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001038), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1038: EventDef =
    event_def(12001038, "Script.M10023000.S12001038", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001039), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1039: EventDef =
    event_def(12001039, "Script.M10023000.S12001039", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchange Machine (12001052), Uptown (map 10023000): instructions only; no exchange.
pub const TICKET_EXCHANGER_1052: EventDef =
    event_def(12001052, "Script.M10023000.S12001052", EventKind::Npc, ticket_exchanger);

// ---- Uptown: NPCs without dialog ---------------------------------------------------------------------------------

/// Little Hill (18000022), Uptown (map 10023000): no dialog.
pub const LITTLE_HILL: EventDef = event_def(18000022, "Script.M10023000.S18000022", EventKind::Npc, nothing);
/// Lurie (13000158), Uptown (map 10023000): no dialog.
pub const LURIE_158: EventDef = event_def(13000158, "Script.M10023000.S13000158", EventKind::Npc, nothing);
/// Lurie (13000185), Uptown (map 10023000): no dialog.
pub const LURIE_185: EventDef = event_def(13000185, "Script.M10023000.S13000185", EventKind::Npc, nothing);
/// Lurie (13000213), Uptown (map 10023000): no dialog.
pub const LURIE_213: EventDef = event_def(13000213, "Script.M10023000.S13000213", EventKind::Npc, nothing);
/// Martha (13000057), Uptown (map 10023000): no dialog.
pub const MARTHA_57: EventDef = event_def(13000057, "Script.M10023000.S13000057", EventKind::Npc, nothing);
/// Martha (13000078), Uptown (map 10023000): no dialog.
pub const MARTHA_78: EventDef = event_def(13000078, "Script.M10023000.S13000078", EventKind::Npc, nothing);
/// Martha (13000212), Uptown (map 10023000): no dialog.
pub const MARTHA_212: EventDef = event_def(13000212, "Script.M10023000.S13000212", EventKind::Npc, nothing);
/// Monster Stamp Board (12001066), Uptown (map 10023000): no dialog.
pub const MONSTER_STAMP_BOARD: EventDef =
    event_def(12001066, "Script.M10023000.S12001066", EventKind::Npc, nothing);
/// New Year Card Manager (13000037), Uptown (map 10023000): no dialog.
pub const NEW_YEAR_CARD_MANAGER: EventDef =
    event_def(13000037, "Script.M10023000.S13000037", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    GUIDE_ROBOT_369,
    GUIDE_ROBOT_370,
    GUIDE_ROBOT_371,
    GUIDE_ROBOT_372,
    GUILD_MERCHANT_54,
    GUILD_MERCHANT_618,
    HONEST_MAN,
    ITEM_BOX_1024,
    ITEM_BOX_1025,
    ITEM_BOX_1026,
    ITEM_BOX_1027,
    ITEM_BOX_1028,
    ITEM_BOX_1029,
    ITEM_BOX_1030,
    ITEM_BOX_1031,
    TICKET_EXCHANGER_1032,
    TICKET_EXCHANGER_1033,
    TICKET_EXCHANGER_1034,
    TICKET_EXCHANGER_1035,
    TICKET_EXCHANGER_1036,
    TICKET_EXCHANGER_1037,
    TICKET_EXCHANGER_1038,
    TICKET_EXCHANGER_1039,
    TICKET_EXCHANGER_1052,
    LITTLE_HILL,
    LURIE_158,
    LURIE_185,
    LURIE_213,
    MARTHA_57,
    MARTHA_78,
    MARTHA_212,
    MONSTER_STAMP_BOARD,
    NEW_YEAR_CARD_MANAGER,
];
