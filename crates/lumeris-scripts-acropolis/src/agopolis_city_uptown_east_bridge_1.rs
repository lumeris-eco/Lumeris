//! Acropolis Uptown East and North Bridges: the gift porter, guild merchants, item boxes, ticket machines, the
//! open-air warehouse, the revival warrior, trash cans, the east gate guard, the Northern Army commander's office and
//! the beginner guide.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcJob;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, npc_name};
use lumeris_scripts::flags::{FGarden, Knights, Neko_01, Neko_06, World_01};

// ---- Uptown East Drawbridge: Gift Porter (13000025) -------------------------------------------------------------

const TT: &str = "TT";

/// Floors and wallpapers of the cottage draw. intentional: the roll is 1..=30, so the last entry is never drawn.
const FLOORS: [(u32, &str); 31] = [
    (30050100, "Got the $CLClassic Style Floor$CD$R;"),
    (30050101, "Got the $CLCountry Style Floor$CD$R;"),
    (30050102, "Got the $CLGermanic Style Floor$CD$R;"),
    (30050103, "Got the $CLMetal Style Floor$CD$R;"),
    (30050104, "Got the $CLCool Style Floor$CD$R;"),
    (30050105, "Got the $CLTrendy Brick Floor$CD$R;"),
    (30050106, "Got the $CLFantasy Style Floor$CD$R;"),
    (30050107, "Got the $CLMarble Floor$CD$R;"),
    (30050108, "Got the $CLWood Grain Floor$CD$R;"),
    (30050110, "Got the $CLPremium Japanese Style Floor$CD$R;"),
    (30050111, "Got the $CLChristmas Eve Floor$CD$R;"),
    (30050112, "Got the $CLSnowfall Floor$CD$R;"),
    (30050113, "Got the $CLHeart Pattern Floor$CD$R;"),
    (30050114, "Got the $CLFriendship Style Floor$CD$R;"),
    (30050115, "Got the $CLKitty Convenience Store Floor$CD$R;"),
    (30040000, "Got the $CLClassic Style Wallpaper$CD$R;"),
    (30040001, "Got the $CLCountry Style Wallpaper$CD$R;"),
    (30040002, "Got the $CLGermanic Style Wallpaper$CD$R;"),
    (30040003, "Got the $CLMiner Style Wallpaper$CD$R;"),
    (30040004, "Got the $CLCool Style Wallpaper$CD$R;"),
    (30040005, "Got the $CLCute Style Wallpaper$CD$R;"),
    (30040006, "Got the $CLFantasy Style Wallpaper$CD$R;"),
    (30040007, "Got the $CLWild Style Wallpaper$CD$R;"),
    (30040008, "Got the $CLWood Grain Wallpaper$CD$R;"),
    (30040010, "Got the $CLPremium Japanese Style Wallpaper$CD$R;"),
    (30040011, "Got the $CLSnowfall Wallpaper$CD$R;"),
    (30040012, "Got the $CLHeart Pattern Wallpaper$CD$R;"),
    (30040013, "Got the $CLChildlike Style Wallpaper$CD$R;"),
    (30040014, "Got the $CLFriendship Style Wallpaper$CD$R;"),
    (30040015, "Got the $CLChildlike Style Wallpaper (Pink)$CD$R;"),
    (30040016, "Got the $CLKitty Convenience Store Wallpaper$CD$R;"),
];

/// Cottages of the common draw. intentional: the roll is 1..=13, so the last entry is never drawn.
const COTTAGES: [(u32, &str); 14] = [
    (30000000, "Got the $CLAcropolis Cottage$CD$R;"),
    (30000100, "Got the $CLCountry Cottage$CD$R;"),
    (30000200, "Got the $CLMogo Cottage$CD$R;"),
    (30000300, "Got the $CLEinsaus Cottage$CD$R;"),
    (30000400, "Got the $CLNorthern Cottage$CD$R;"),
    (30000500, "Got the $CLEastern Cottage$CD$R;"),
    (30000600, "Got the $CLTeddy Cottage$CD$R;"),
    (30000700, "Got the $CLIce and Snow Cottage$CD$R;"),
    (30000800, "Got the $CLGemstone Cottage$CD$R;"),
    (30000900, "Got the $CLCastle Cottage$CD$R;"),
    (30001000, "Got the $CLMagic Cottage$CD$R;"),
    (30001100, "Got the $CLBackpack Cottage$CD$R;"),
    (30001500, "Got the $CLEerie Castle Style Cottage$CD$R;"),
    (30001600, "Got the $CLOcean Cottage$CD$R;"),
];

/// Houses of the rare draw. intentional: the first roll is 1..=9, so this draw is never reached, and its own roll
/// of 1..=7 never reaches the last entry.
const RARE_HOUSES: [(u32, &str); 8] = [
    (30001300, "Got the $CLSleepy Sheep Cottage$CD$R;"),
    (30001400, "Got the $CLPastry Cottage$CD$R;"),
    (30001700, "Got the $CLForest Musician's House$CD$R;"),
    (30001800, "Got the $CLAncient Shrine$CD$R;"),
    (30001900, "Got the $CLNostalgic School$CD$R;"),
    (30002000, "Got the $CLThatched Roof House$CD$R;"),
    (30002100, "Got the $CLKitty Convenience Store$CD$R;"),
    (30002200, "Got the $CLWedding Chapel$CD$R;"),
];

/// Gift Porter (13000025), Uptown East Drawbridge (map 10023100): a greeting, and once per account on 2009-07-12
/// a level-based gift (garden key and cottages, or recovery cans and gold).
pub const GIFT_PORTER: EventDef = event_def(13000025, "Script.M10023100.S13000025", EventKind::Npc, gift_porter);

fn gift_porter(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to $CLSakura Dream - ECO$CD$R;", TT)?;
        let (got, level, fame) = ctx.pc_mut(|pc| (pc.a_int["FKT"], pc.level(), pc.fame()))?;
        if got == 1 || today("%Y%m%d") != "20090712" {
            return Ok(());
        }
        if level > 49 && fame > 29 {
            ctx.pc_mut(|pc| {
                pc.fgarden.get_or_insert_with(lumeris_db::econ::garden::FGarden::default);
            })?;
            // gift: once per account, guarded by `FKT` set below in this segment
            ctx.give_item(10022700, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(FGarden::GotGardenKey, true))?;
            ctx.say_t(131, "Got the $CLFlying Garden Key$CD$R;", TT)?;
            if level > 69 {
                let b = ctx.random(1, 9)?;
                if b <= 6 {
                    // gift: once per account, guarded by `FKT`
                    ctx.give_item(30001200, 1, 0, 0)?;
                    ctx.say_t(131, "Got a $CLCottage$CD$R;", TT)?;
                    let c = ctx.random(1, 30)?;
                    give_drawn(ctx, &FLOORS, c)?;
                } else if b <= 9 {
                    let c = ctx.random(1, 13)?;
                    give_drawn(ctx, &COTTAGES, c)?;
                } else {
                    let c = ctx.random(1, 7)?;
                    give_drawn(ctx, &RARE_HOUSES, c)?;
                }
            }
            ctx.pc_mut(|pc| pc.a_int["FKT"] = 1)?;
        } else if level > 29 && level < 50 {
            // gift: once per account, guarded by `FKT` set below in this segment
            ctx.give_item(10048701, 10, 0, 0)?;
            // gift: once per account, guarded by `FKT`
            ctx.give_item(10048702, 10, 0, 0)?;
            ctx.pc_mut(|pc| pc.set_gold(pc.gold() + 50000))?;
            ctx.say_t(131, "Got the $CLAdult ECO Recovery Can$CD$R;Got the $CLAdult ECO Recovery Can (Soda Flavor)$CD$R;Got $CL50000G$CD$R;", TT)?;
            ctx.pc_mut(|pc| pc.a_int["FKT"] = 1)?;
        } else if level < 30 {
            // gift: once per account, guarded by `FKT` set below in this segment
            ctx.give_item(10048701, 10, 0, 0)?;
            // gift: once per account, guarded by `FKT`
            ctx.give_item(10048702, 10, 0, 0)?;
            ctx.say_t(131, "Got the $CLAdult ECO Recovery Can$CD$R;Got the $CLAdult ECO Recovery Can (Soda Flavor)$CD$R;", TT)?;
            ctx.pc_mut(|pc| pc.a_int["FKT"] = 1)?;
        } else {
            ctx.say_t(131, "Your $CLfame$CD isn't enough,$Rgo do some quests to earn more.$R;", TT)?;
        }
        Ok(())
    })
}

/// Gives entry `c` (1-based) of a draw table with its message; a roll outside the table gives nothing.
fn give_drawn(ctx: &mut ScriptCtx, table: &[(u32, &str)], c: i32) -> ScriptResult {
    let Some(&(item, msg)) = usize::try_from(c - 1).ok().and_then(|i| table.get(i)) else { return Ok(()) };
    // gift: once per account, guarded by `FKT` set by the caller in this segment
    ctx.give_item(item, 1, 0, 0)?;
    ctx.say_t(131, msg, TT)
}

// ---- Guild Merchant (11000624, 11000627) --------------------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000624), Uptown East Drawbridge (map 10023100): shop, bank, free warehouse and Token Jewels.
pub const GUILD_MERCHANT_EAST: EventDef =
    event_def(11000624, "Script.M10023100.S11000624", EventKind::Npc, guild_merchant_acropolis);

fn guild_merchant_acropolis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 1, 0, WarehousePlace::Acropolis))
}

/// The guild merchant menu: buy and sell in `shop`, the bank, the warehouse at `place` for `ware_fee` gold, and the
/// Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, ware_fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee = if ware_fee > 0 { format!("{ware_fee} gold") } else { "free".to_string() };
    let ware = format!("Use warehouse ({fee})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", ware.as_str(), "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < ware_fee {
                    return false;
                }
                pc.set_gold(pc.gold() - ware_fee);
                true
            })?;
            if paid {
                ctx.open_ware_house(place).await?;
            } else {
                ctx.say_t(131, "Not enough funds!$R;", GUILD_MERCHANT_TITLE)?;
            }
        }
        6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
        _ => {}
    }
    ctx.say_t(131, "Welcome back next time!$R;", GUILD_MERCHANT_TITLE)
}

// ---- Uptown East Drawbridge: Item Box (12001004, 12001005) -------------------------------------------------------

const ITEM_BOX_TITLE: &str = "Item Box";

/// Item Box (12001004), Uptown East Drawbridge (map 10023100): a Bronze Medal buys one treasure draw.
pub const ITEM_BOX_BRONZE: EventDef = event_def(12001004, "Script.M10023100.S12001004", EventKind::Npc, item_box_bronze);

fn item_box_bronze(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(item_box(ctx, 10009500, "1 Bronze Medal", "No Bronze Medal$R;", ["COPPER_A1", "COPPER_A2", "COPPER_A3"]))
}

/// Item Box (12001005), Uptown East Drawbridge (map 10023100): a Silver Medal buys one treasure draw.
pub const ITEM_BOX_SILVER: EventDef = event_def(12001005, "Script.M10023100.S12001005", EventKind::Npc, item_box_silver);

fn item_box_silver(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(item_box(ctx, 10009600, "1 Silver Medal", "No Silver Medal$R;", ["SILVER_C1", "SILVER_C2", "SILVER_C3"]))
}

/// Offers `medal` for one draw from the treasure group of the chosen handle.
async fn item_box(ctx: &mut ScriptCtx, medal: u32, offer: &str, missing: &str, groups: [&str; 3]) -> ScriptResult {
    ctx.play_sound(2559, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "What amazing items will it have?$R;Such an exciting Item Box!$R;", ITEM_BOX_TITLE)?;
    if ctx.select("Which medal will you offer?", "", &[offer, "Not interested"]).await? != 1 {
        return Ok(());
    }
    if ctx.count_item(medal)? < 1 {
        return ctx.say_npc_t(0, 131, missing, ITEM_BOX_TITLE);
    }
    ctx.play_sound(2060, false, 100, 50)?;
    let pick = ctx.select("What kind of handle?", "", &["'Cute'", "'Cool'", "'Practical'"]).await?;
    let Some(group) = groups.get(usize::from(pick).wrapping_sub(1)) else { return Ok(()) };
    ctx.play_sound(2429, false, 100, 50)?;
    ctx.wait(1000)?;
    // security: the medal is taken before the draw, so a medal dropped during the select buys nothing
    ctx.take_item(medal, 1)?;
    ctx.give_random_treasure(group)?;
    ctx.say_npc_t(0, 131, "Got an item!$R;", ITEM_BOX_TITLE)
}

// ---- Uptown East Drawbridge: Item Ticket Exchanger (12001016, 12001017) -----------------------------------------

/// Item Ticket Exchanger (12001016), Uptown East Drawbridge (map 10023100): explains the ticket machine.
pub const TICKET_EXCHANGER_1: EventDef =
    event_def(12001016, "Script.M10023100.S12001016", EventKind::Npc, item_ticket_exchanger);

/// Item Ticket Exchanger (12001017), Uptown East Drawbridge (map 10023100): explains the ticket machine.
pub const TICKET_EXCHANGER_2: EventDef =
    event_def(12001017, "Script.M10023100.S12001017", EventKind::Npc, item_ticket_exchanger);

/// The ticket machine: the exchange itself has no input window, so it only explains.
fn item_ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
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

// ---- Uptown East Drawbridge: Open Storage Merchant (13000114) ---------------------------------------------------

/// Open Storage Merchant (13000114), Uptown East Drawbridge (map 10023100): opens the Acropolis warehouse.
pub const OPEN_STORAGE_MERCHANT: EventDef =
    event_def(13000114, "Script.M10023100.S13000114", EventKind::Npc, open_storage_merchant);

fn open_storage_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Use warehouse", "Nothing"];
        if ctx.select("Welcome to the open-air warehouse. What would you like to do?", "", &opts).await? == 1 {
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}

// ---- Uptown East Drawbridge: Revival Warrior (11000347) ----------------------------------------------------------

const WARRIOR_TITLE: &str = "Resurrection Warrior";
const WARRIOR_MAP: u32 = 10023100;
/// Where the save point lands: drawn once per server run in 245..=252 x 122..=132.
static WARRIOR_POS: OnceLock<(u8, u8)> = OnceLock::new();
/// The Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// Revival Warrior (11000347), Uptown East Drawbridge (map 10023100): sets the save point and registers the spot as
/// a Warp Key E destination.
pub const REVIVAL_WARRIOR: EventDef = event_def(11000347, "Script.M10023100.S11000347", EventKind::Npc, revival_warrior);

fn revival_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_POS.get() {
            Some(&p) => p,
            None => {
                let p = (ctx.random(245, 252)? as u8, ctx.random(122, 132)? as u8);
                *WARRIOR_POS.get_or_init(|| p)
            }
        };
        let save_map = ctx.pc_mut(|pc| pc.save_map)?;
        let old_save = ctx.get_map_name(save_map)?;
        let new_save = ctx.get_map_name(WARRIOR_MAP)?;
        let saved = format!("Save point set to$R;'{new_save}'!$R;");
        // first contact without a save point: set it at once
        if old_save.is_empty() {
            ctx.set_home_point(WARRIOR_MAP, x, y)?;
            ctx.pc_mut(|pc| warp_key_register(pc, WARRIOR_MAP, x, y))?;
            return ctx.say_t(131, &saved, WARRIOR_TITLE);
        }
        let (saved_here, registered) =
            ctx.pc_mut(|pc| (pc.save_map == WARRIOR_MAP, warp_key_registered(pc, WARRIOR_MAP)))?;
        let op_save = if saved_here { "Already saved here".to_string() } else { format!("Save here ('{new_save}')") };
        let op_warp = if registered { "Already a Warp Key E point" } else { "Register as Warp Key E point" };
        ctx.say_t(131, &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"), WARRIOR_TITLE)?;
        let title = format!("What to do at '{new_save}'?");
        match ctx.select(&title, "", &[op_save.as_str(), op_warp, "Nothing"]).await? {
            1 if !saved_here => {
                ctx.set_home_point(WARRIOR_MAP, x, y)?;
                ctx.say_t(131, &saved, WARRIOR_TITLE)
            }
            2 if !registered => {
                ctx.pc_mut(|pc| warp_key_register(pc, WARRIOR_MAP, x, y))?;
                ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", WARRIOR_TITLE)
            }
            _ => Ok(()),
        }
    })
}

/// The registered Warp Key E points in stored order; malformed entries and repeated maps are skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse(), f[1].parse(), f[2].parse())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

fn warp_key_registered(pc: &ActorPc, map: u32) -> bool {
    warp_key_points(pc).iter().any(|p| p.0 == map)
}

/// Adds `map` as a Warp Key E point unless it is already registered.
fn warp_key_register(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

// ---- Uptown East Drawbridge: Trash Can (12000014, 12000016) ------------------------------------------------------

/// Trash Can (12000014), Uptown East Drawbridge (map 10023100): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_1: EventDef = event_def(12000014, "Script.M10023100.S12000014", EventKind::Npc, trash_can);

/// Trash Can (12000016), Uptown East Drawbridge (map 10023100): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_2: EventDef = event_def(12000016, "Script.M10023100.S12000016", EventKind::Npc, trash_can);

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo_heart, momo_start, momo_open) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let big = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && big,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && big,
            )
        })?;
        if !used {
            return first_trash_can_use(ctx).await;
        }
        if momo_heart {
            return momo_heart_recovered(ctx);
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if momo_open {
            unknown_whiskers(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        trash_trade(ctx).await
    })
}

/// Opens the trade window; whatever is handed over is gone.
async fn trash_trade(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.here().event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// The first use: the rules of the trash bin, then the trade window.
async fn first_trash_can_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            trash_trade(ctx).await
        }
        2 => trash_trade(ctx).await,
        _ => Ok(()),
    }
}

/// Momo's heart is found in the trash bin during the Anzu quest.
fn momo_heart_recovered(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(990)?;
    ctx.show_effect(5058)?;
    ctx.wait(990)?;
    ctx.show_effect(5179)?;
    ctx.wait(1980)?;
    ctx.say_npc_t(0, 131, "(...Ah!$R;$RSomehow there's a nostalgic feeling...?!$R;$RThis presence... is Momo!!)$R;", " ")?;
    ctx.say_npc_t(0, 131, "Nyaaa~~~n!$R;", " ")?;
    ctx.wait(990)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(5940)?;
    ctx.say_npc_t(0, 131, "Recovered the heart of$R'Burdened Demon - Nekomata (Momo)'!$R;", " ")?;
    ctx.say_npc_t(0, 131, "Big sister!$R;", "Nekomata (Anzu)")?;
    ctx.say_npc_t(0, 131, "Anzu!?$R;$RHuh? ...What was I doing...?$R;$RWhy am I in a trash bin...$R;", "Nekomata (Momo)")?;
    ctx.say_npc_t(0, 131, "(...Thank goodness.)$R;", " ")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true))
}

/// A 9% chance per visit to find the whiskers of the unknown object, once per account.
fn unknown_whiskers(ctx: &mut ScriptCtx) -> ScriptResult {
    const WHISKERS: u32 = 10035610;
    if ctx.random(1, 99)? >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by `GotUnknownWhiskers` set above in this segment
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

// ---- Uptown East Drawbridge: Uptown East Gate Guard (10000003) --------------------------------------------------

const EAST_GUARD: &str = "Upper City East Gate Guard";
const FORGED_PASS: u32 = 10042801;
const NO_POSSESSION: &str = "Beep!!!!$R;Forbidden... forbidden$R;$RPossession state cannot pass through$R;$PHmm...$R;This is a no-entry zone$R;To prevent possessions from passing,$R;a special checkpoint has been set up$R;$PPossession Pass$R refers to passing through$R;places normally inaccessible while possessed$R;$It's a very convenient technique,$R;however...$R;$PSigh...$R;Now that you know, please go back$R;";

/// Uptown East Gate Guard (10000003), Uptown East Drawbridge (map 10023100): lets pass holders into the Upper City,
/// sells the back paths for 100 gold and points others to the Knights Order.
pub const EAST_GATE_GUARD: EventDef = event_def(10000003, "Script.M10023100.S10000003", EventKind::Npc, east_gate_guard);

fn east_gate_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(FORGED_PASS)? >= 1 {
            return gate_entry(ctx).await;
        }
        let k = ctx.pc_mut(|pc| pc.c_mask.clone())?;
        let has_pass = k.test_flag(Knights::GotUptownPass);
        if k.test_flag(Knights::ToldHowToJoinOrder) && !has_pass {
            return ctx.say_t(131, "The way into the Upper City is a secret,$R;don't tell anyone else!$R;", EAST_GUARD);
        }
        if k.test_flag(Knights::ConsideringJoiningOrder) && !k.test_flag(Knights::ToldHowToJoinOrder) && !has_pass {
            ctx.say_t(131, "Do you really want to join the Mixed Knights Order?$R;$RThen of course you should join our strongest Eastern Army!$R;$PHmm...$R;Then let me tell you how to get the permit$R;Go down these stairs$R;and you'll reach the Acropolis Lower City$R;Got it?$R;Walk a bit south from the Lower City center$R;and you'll find an elderly lady$R;$PShe's known as$R;the Lower City's elder, master of all things,$R;look for her! She'll tell you what you need,$R;it'll help you. Just don't be rude.$R;", EAST_GUARD)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldHowToJoinOrder, true));
        }
        if k.test_flag(Knights::ToldCannotJoinOrder) && !k.test_flag(Knights::ToldWhyCommanderIgnores) {
            ctx.say_t(131, "The commander won't see you? Of course not$R;$RIf you were famous, maybe he would,$Rhe probably thinks you're a spy from some country$R;$PIf you want to build your reputation here,$Ryou'll have to spread your name first,$Rstart with simple things$R;$PHelping people, or taking on quests,$Rcan raise your fame$R;$ROnce you're known, even a little,$Rthe commander will surely meet you$R;$PThe Knights Order is always short on hands$R;", EAST_GUARD)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldWhyCommanderIgnores, true));
        }
        if !has_pass && k.test_flag(Knights::ToldNoPass) {
            return ctx.say_t(131, "You again, how annoying$R;Only those holding an Acropolis$R;Upper City citizenship can enter$R;$RCome back when you have the permit$R;", EAST_GUARD);
        }
        if !has_pass {
            ctx.say_t(131, "Welcome to the world's largest trading city$R;Acropolis$R;$PThis street has a peculiar layout,$R;$Rfirst-time visitors often get lost,$R;let me give you a brief explanation$R;", EAST_GUARD)?;
            match ctx.select("Listen to the explanation?", "", &["Skip it", "I'd like to listen"]).await? {
                1 => {
                    ctx.say_t(131, "Sorry, without an Upper City permit$R;you cannot enter, please go back$R;", EAST_GUARD)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldNoPass, true))?;
                }
                2 => {
                    ctx.say_t(131, "Acropolis sits on a vast lake$R;$RWith giant drawbridges on all four sides$R;Where you stand now is the East Gate$R;There are similar gates$Rin the south, west, and north$R;Looking at the map, you'll see$Rthe city is symmetrical in all directions$R;$PIt's also split into upper and lower levels$R;$RInside this gate I'm guarding$R;the wide streets are called the Upper City$R;and below it is the Lower City$R;$PHow to get to the Lower City?$R;Go around the corner to my left or right$R;and you'll see a staircase$R;Just follow the stairs down$R;$PWithout a permit, you can't enter the Upper City anyway$R;Which means you can't get in either$R;$RGo on, head back$R;", EAST_GUARD)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldNoPass, true))?;
                }
                _ => {}
            }
            return Ok(());
        }
        gate_entry(ctx).await
    })
}

/// A pass holder: below 100 gold straight into the Upper City, otherwise the gate menu with the paid back paths.
async fn gate_entry(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gold())? < 100 {
        return enter_upper_city(ctx);
    }
    let opts = ["Enter Upper City", "Thanks for your hard work", "Don't enter"];
    match ctx.select("Welcome to Acropolis!", "", &opts).await? {
        1 => enter_upper_city(ctx),
        2 => {
            let opts = ["Slip 100 Gold without being seen", "Don't pay"];
            if ctx.select("I know everything...", "", &opts).await? != 1 {
                return Ok(());
            }
            // security: the 100 gold is checked again after the select, so the back path is never cheaper
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < 100 {
                    return false;
                }
                pc.set_gold(pc.gold() - 100);
                true
            })?;
            if !paid {
                return Ok(());
            }
            let opts = [
                "Through the East Gate back path",
                "Through the West Gate back path",
                "Through the South Gate back path",
                "Through the North Gate back path",
            ];
            match ctx.select("Which passage will you take?", "", &opts).await? {
                1 => ctx.warp(10023100, 224, 127),
                2 => ctx.warp(10023200, 31, 127),
                3 => ctx.warp(10023300, 128, 225),
                4 => ctx.warp(10023400, 127, 31),
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// Into the Upper City, unless the PC is possessing someone.
fn enter_upper_city(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.possessioned_count()? != 0 {
        ctx.play_sound(2225, false, 100, 50)?;
        return ctx.say_t(131, NO_POSSESSION, EAST_GUARD);
    }
    ctx.warp(10023000, 217, 127)
}

// ---- Northern Army Mansion Commander's Office (30103000) ---------------------------------------------------------

/// Commander Office Guard (11000036), Northern Army Mansion Commander's Office (map 30103000): no dialog.
pub const NORTH_OFFICE_GUARD: EventDef =
    event_def(11000036, "Script.M30103000.S11000036", EventKind::Npc, north_office_guard);

fn north_office_guard(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

const NORTH_COMMANDER_TITLE: &str = "Northern Knight Order Commander";
const NOT_JOINING: &str = "Is that so?... Our army is very strong,$Rcome back when you change your mind.$R;";
const THINK_IT_OVER: &str = "Is that so? Then I'll be waiting$R;Come find me anytime$R;";

/// North Army Knight Commander (11000040), Northern Army Mansion Commander's Office (map 30103000): enlists the PC
/// in the Northern Army with its card and the Acropolis pass, and gives members the leather armor.
pub const NORTH_COMMANDER: EventDef = event_def(11000040, "Script.M30103000.S11000040", EventKind::Npc, north_commander);

fn north_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (k, fame, name) = ctx.pc_mut(|pc| (pc.c_mask.clone(), pc.fame(), pc.name.clone()))?;
        let t = |f: Knights| k.test_flag(f);
        if t(Knights::JoinedNorthArmy) {
            if !t(Knights::GotOrderLeatherArmor) && fame > 29 {
                ctx.say_t(131, "You've been working diligently lately$R;I've heard about it$R;$RHere, take this as a reward$R;$PThis is a military armor$R;I think you'll like it$R;Pretty cool!$R;", NORTH_COMMANDER_TITLE)?;
                // security: the flag is set with the give, so a bag-full delivery to the warehouse cannot be repeated
                // gift: a once-only reward for fame, guarded by `Knights::GotOrderLeatherArmor`
                ctx.give_item(60600000, 1, 0, 0)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotOrderLeatherArmor, true))?;
                if ctx.count_item(60600000)? >= 1 {
                    return ctx.say_t(131, "Got 'Northern Army Leather Armor'$R;", NORTH_COMMANDER_TITLE);
                }
                return ctx.say_t(131, "...$R;$PYour bag is too full, I can't give it to you$R;$RPlease drop some items or make space, then come back$R;Come back next time$R;", NORTH_COMMANDER_TITLE);
            }
            ctx.say_t(131, &format!("{name}?$R;Good timing!$R;"), NORTH_COMMANDER_TITLE)?;
            // the quest counter choice ends the dialog
            if ctx.select("What would you like to do?", "", &["Quest counter", "Nothing"]).await? == 2 {
                ctx.say_t(131, "Want to take on a quest?$R;", NORTH_COMMANDER_TITLE)?;
            }
            return Ok(());
        }
        if fame < 1 {
            ctx.say_t(131, "I am$Rthe Northern Army Commander of the Acronia Mixed Knights Order$R;Our army is$R;$P...??$R;$PYou haven't been in this city long, have you?$R;$RAm I right?$RYou can't fool my eyes$R;$RWe do recruit mercenaries.$RBut we don't need anyone of unknown origin$R;Build up your reputation in this city first, then come back$R;", NORTH_COMMANDER_TITLE)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldCannotJoinNorthArmy, true));
        }
        if !t(Knights::HeardNorthArmyExplanation) && !t(Knights::JoinedOrder) {
            ctx.say_t(131, "Young one!$RI am Dany, the Northern Army Commander$R;of the Acronia Knights Order$R;Our order needs young people like you!$R;", NORTH_COMMANDER_TITLE)?;
            let opts = ["Join the Northern Army", "Listen to a story about the Knights Order", "Don't listen"];
            return match ctx.select("What would you like to do?", "", &opts).await? {
                1 => confirm_join(ctx, true).await,
                2 => {
                    ctx.say_t(131, "The Acronia Mixed Knights Order$Rwas formed to protect the city of freedom: Acropolis$R;$RIt's a coalition force sent by the world's four great nations$R;The North Gate is managed by us, the Northern Republic$R;Besides us, the Mixed Knights Order has$Rthe Eastern, Western, and Southern Armies, four in total$R;Of course, we Northern Army are the strongest.$R;Of course there are perks too!$RMembers receive Northern citizenship.$R;With citizenship, you can travel freely in the Northern lands.$RMagical items are easy to obtain in the north!$R;So! How about joining our Northern Army?$R;", NORTH_COMMANDER_TITLE)?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Knights::HeardOrderExplanation, true);
                        pc.c_mask.set_flag(Knights::HeardNorthArmyExplanation, true);
                    })?;
                    want_to_join(ctx, "Think about it first", false).await
                }
                3 => ctx.say_t(131, NOT_JOINING, NORTH_COMMANDER_TITLE),
                _ => Ok(()),
            };
        }
        if !t(Knights::JoinedOrder) && t(Knights::HeardNorthArmyExplanation) {
            ctx.say_t(131, "Oh, it's you$R;How about it?$RReady to join our Knights Order?$R;", NORTH_COMMANDER_TITLE)?;
            return want_to_join(ctx, "Think about it first", true).await;
        }
        ctx.say_t(131, "I am$Rthe Northern Army Commander of the Acronia Mixed Knights Order$R;We are the strongest among the armies.$R;", NORTH_COMMANDER_TITLE)
    })
}

/// "Want to join?": joining leads to the confirmation; `set_pass` is passed on to the signature.
async fn want_to_join(ctx: &mut ScriptCtx, think: &str, set_pass: bool) -> ScriptResult {
    match ctx.select("Want to join?", "", &["Join", "Don't join", think]).await? {
        1 => {
            ctx.say_t(131, "Oh! You're really joining!?$R;", NORTH_COMMANDER_TITLE)?;
            confirm_join(ctx, set_pass).await
        }
        2 => ctx.say_t(131, NOT_JOINING, NORTH_COMMANDER_TITLE),
        3 => {
            ctx.say_t(131, THINK_IT_OVER, NORTH_COMMANDER_TITLE)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
        }
        _ => Ok(()),
    }
}

/// The confirmation and the signature. Signing gives the order card and the Acropolis pass; `set_pass` also records
/// the pass in `Knights::GotUptownPass` (the path through the Knights Order story does not).
async fn confirm_join(ctx: &mut ScriptCtx, set_pass: bool) -> ScriptResult {
    let opts = ["Join", "Don't join", "Think about it"];
    match ctx.select("Do you really want to join the Northern Army?", "", &opts).await? {
        1 => {}
        2 => return ctx.say_t(131, NOT_JOINING, NORTH_COMMANDER_TITLE),
        3 => {
            ctx.say_t(131, THINK_IT_OVER, NORTH_COMMANDER_TITLE)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true));
        }
        _ => return Ok(()),
    }
    ctx.say_t(131, "Good!$RThat's the spirit!$RNow sign this document!$R;", NORTH_COMMANDER_TITLE)?;
    ctx.play_sound(2030, false, 100, 50)?;
    ctx.say_t(131, "Received the document$R;", NORTH_COMMANDER_TITLE)?;
    match ctx.select("Will you sign?", "", &["Sign", "Give up after all"]).await? {
        1 => {}
        2 => return ctx.say_t(131, NOT_JOINING, NORTH_COMMANDER_TITLE),
        _ => return Ok(()),
    }
    // security: membership is checked again after the last select, so the card and pass are given once
    let joined = ctx.pc_mut(|pc| {
        pc.c_mask.test_flag(Knights::JoinedOrder) || pc.c_mask.test_flag(Knights::JoinedNorthArmy)
    })?;
    if joined {
        return Ok(());
    }
    ctx.say_t(131, "Hmm... excellent!$R;$RFrom now on,$Ryou are an apprentice corps member of$Rthe Acronia Mixed Knights Order Northern Army$R;$PFirst, take this$R;", NORTH_COMMANDER_TITLE)?;
    // gift: once, guarded by `JoinedNorthArmy` and `JoinedOrder` set in this segment
    ctx.give_item(10041600, 1, 0, 0)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Got$R'Northern Knights Order Card'$R;", NORTH_COMMANDER_TITLE)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedNorthArmy, true))?;
    ctx.say_t(131, "This is your proof of$Rmembership in the Mixed Knights Order Northern Army.$R;$RIt's also Northern citizenship,$Rkeep it safe$R;$PAnd here's your Acropolis pass$R;", NORTH_COMMANDER_TITLE)?;
    // gift: once, guarded by `JoinedNorthArmy` and `JoinedOrder` set in this segment
    ctx.give_item(10042800, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Got$R'Acropolis Pass'$R;", NORTH_COMMANDER_TITLE)?;
    if set_pass {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotUptownPass, true))?;
    }
    ctx.say_t(131, "Soon our army will receive missions.$RTrain hard for now$R;$RI look forward to seeing you in action.$R;", NORTH_COMMANDER_TITLE)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedOrder, true))
}

// ---- Uptown North Drawbridge: Beginner Guide (11000535) ----------------------------------------------------------

const FIRST_JOBS: [PcJob; 12] = [
    PcJob::SWORDMAN,
    PcJob::FENCER,
    PcJob::SCOUT,
    PcJob::ARCHER,
    PcJob::WIZARD,
    PcJob::SHAMAN,
    PcJob::VATES,
    PcJob::WARLOCK,
    PcJob::TATARABE,
    PcJob::FARMASIST,
    PcJob::RANGER,
    PcJob::MERCHANT,
];
const SECOND_JOBS: [PcJob; 12] = [
    PcJob::BLADEMASTER,
    PcJob::KNIGHT,
    PcJob::ASSASSIN,
    PcJob::STRIKER,
    PcJob::SORCERER,
    PcJob::ELEMENTER,
    PcJob::DRUID,
    PcJob::CABALIST,
    PcJob::BLACKSMITH,
    PcJob::ALCHEMIST,
    PcJob::EXPLORER,
    PcJob::TRADER,
];

/// Beginner Guide (11000535), Uptown North Drawbridge (map 10023400): a quick first-to-second job change at job
/// level 30, two item shelves and a warp to the east drawbridge.
pub const BEGINNER_GUIDE: EventDef = event_def(11000535, "Script.M10023400.S11000535", EventKind::Npc, beginner_guide);

/// The second job of the PC's first job, when the first job reached job level 30.
fn quick_job_change(pc: &ActorPc) -> Option<PcJob> {
    let i = FIRST_JOBS.iter().position(|&j| j == pc.job)?;
    (pc.job_level1() >= 30).then_some(SECOND_JOBS[i])
}

fn beginner_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("What to do?", "", &["Job Change", "Buy Items & Teleport"]).await? {
            1 => {
                let (level, dest) = ctx.pc_mut(|pc| (pc.job_level1(), quick_job_change(pc)))?;
                if level < 30 {
                    return ctx.say(133, "Your Job level is not high enough!!$R");
                }
                if dest.is_none() || ctx.select("Are you here for the quick 2-1 job change?", "", &["Yes", "No"]).await? != 1 {
                    return Ok(());
                }
                // security: the job and job level are read again after the select
                let Some(dest) = ctx.pc_mut(|pc| quick_job_change(pc))? else { return Ok(()) };
                ctx.set_jexp(0)?;
                ctx.change_player_job(dest).await
            }
            2 => {
                let opts = ["First Item Shelf", "Second Item Shelf", "Teleport to East Drawbridge"];
                match ctx.select("Want to buy something?", "", &opts).await? {
                    1 => ctx.open_shop_buy(413).await,
                    2 => ctx.open_shop_buy(415).await,
                    3 => ctx.warp(10023100, 239, 127),
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

// ---- Uptown North Drawbridge: Guild Merchant (11000627) ----------------------------------------------------------

/// Guild Merchant (11000627), Uptown North Drawbridge (map 10023400): shop, bank, free warehouse and Token Jewels.
pub const GUILD_MERCHANT_NORTH: EventDef =
    event_def(11000627, "Script.M10023400.S11000627", EventKind::Npc, guild_merchant_acropolis);

pub static EVENTS: &[EventDef] = &[
    GIFT_PORTER,
    GUILD_MERCHANT_EAST,
    ITEM_BOX_BRONZE,
    ITEM_BOX_SILVER,
    TICKET_EXCHANGER_1,
    TICKET_EXCHANGER_2,
    OPEN_STORAGE_MERCHANT,
    REVIVAL_WARRIOR,
    TRASH_CAN_1,
    TRASH_CAN_2,
    EAST_GATE_GUARD,
    NORTH_OFFICE_GUARD,
    NORTH_COMMANDER,
    BEGINNER_GUIDE,
    GUILD_MERCHANT_NORTH,
];
