//! Agopolis Uptown South and West Drawbridges: the gate guards, the West Drawbridge service NPCs (guild merchant,
//! warehouse, item boxes, ticket machines, trash cans, revival warrior) and the Western Army commander's office.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{Knights, Neko_01, Neko_06, World_01};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown gate guards ------------------------------------------------------------------------------------------

const UPTOWN: u32 = 10023000;
/// Held instead of the pass flag, it opens the gate as well.
const GATE_ITEM: u32 = 10042801;
const BRIBE: i64 = 100;

/// The lines and the Uptown entry point of one gate guard.
struct Gate {
    /// Dialog title; `None` uses the NPC name.
    title: Option<&'static str>,
    entry: (u8, u8),
    beep: &'static str,
    welcome_opts: [&'static str; 3],
    bribe_opts: [&'static str; 2],
    passage_title: &'static str,
    passages: [&'static str; 4],
    secret: &'static str,
    how_to_join: &'static str,
    cannot_join: Knights,
    why_ignored: &'static str,
    again: &'static str,
    greeting: &'static str,
    listen_title: &'static str,
    listen_opts: [&'static str; 2],
    no_pass: &'static str,
    explanation: &'static str,
}

const SOUTH_GATE: Gate = Gate {
    title: None,
    entry: (127, 218),
    beep: "Beep!!!!$R;Forbidden... forbidden$R;$RPossession state cannot pass through$R;$PHmm......$R;This is a restricted area$R;To prevent possessions from passing through,$R;a special checkpoint has been set up$R;$PPossession Pass$R refers to passing through places that normally cannot be passed,$R;while in possession state$R;$It's a very convenient technique,$R;but......$R;$PSigh......$R;Now that you know, please go back$R;",
    welcome_opts: ["Enter Upper City", "Thanks for your work", "Don't enter"],
    bribe_opts: ["Slip out 100 gold without being noticed", "Don't give"],
    passage_title: "Which passage to take?",
    passages: [
        "Through the back of the East Gate",
        "Through the back of the West Gate",
        "Through the back of the South Gate",
        "Through the back of the North Gate",
    ],
    secret: "The way to enter the Upper City is a secret,$R;don't tell anyone!$R;",
    how_to_join: "Do you really want to join the mixed Knights?$R;$RThen of course you should join our strongest South Army!$R;$PHmm...$R;Then let me tell you how to get the permit$R;Going down from this stage$R;leads to the Acropolis Lower City$R;Got it?$R;Walk a bit south of the Lower City center$R;and you'll find an elderly lady$R;$PShe is hailed as$R;the Elder, the doctor of all things in the Lower City,$R;go find her! She'll tell you a few things,$R;it'll help you, just remember not to be rude.$R;",
    cannot_join: Knights::ToldCannotJoinSouthArmy,
    why_ignored: "The commander won't see you? Of course$R;$RIf you were famous, he might see you,$R he's probably afraid you're a spy from some country$R;$PIf you want to raise your reputation here,$R you have to spread your name first,$R start with something simple$R;$PHelping people, or being entrusted with tasks,$R can raise your fame$R;$RWhen you're famous, even just a little,$R the commander will of course meet you$R;$PBecause the Knights are always short of manpower$R;",
    again: "It's you again, how annoying$R;Only those who hold the Acropolis Upper City$R;citizen pass can enter here$R;$RCome back after you get the permit$R;",
    greeting: "Welcome to the world's largest trading city$R;Acropolis$R;$PThe layout of this street is a bit special,$R;$RFirst-time visitors often get lost,$R;let me give you a brief explanation$R;",
    listen_title: "Listen to explanation?",
    listen_opts: ["Skip", "I want to listen"],
    no_pass: "Sorry, without a permit$R;you can't enter, please go back$R;",
    explanation: "Acropolis sits on a huge lake$R;$ROn all four sides east, west, south and north, there are huge drawbridges$R;Where you're standing now is the South Gate$R;There are similar places on the$R east, west and north sides too$R;Looking at the map you can see,$R this city is symmetrical north-south-east-west$R;$PIt's also divided into above-ground and underground levels$R;$RInside the gate I'm guarding$R;the wide street is called Upper City$R;and underground is the Lower City$R;$PHow to get to the Lower City?$R;Go around the corner on my right or left side$R;and you'll see a staircase$R;Just follow the stairs down$R;$PAnyway, without a permit, the Upper City can't be entered$R;Which means you can't enter either$R;$RNow go on, head back$R;",
};

const WEST_GATE: Gate = Gate {
    title: Some("Upper City West Gate Guard"),
    entry: (37, 128),
    beep: "Beep!!!!$R;Forbidden... forbidden$R;$RPossession state cannot pass through$R;$PHmm...$R;This is a no-entry zone$R;To prevent possessions from passing,$R;a special checkpoint has been set up$R;$PPossession Pass$R refers to passing through$R;places normally inaccessible while possessed$R;$It's a very convenient technique,$R;however...$R;$PSigh...$R;Now that you know, please go back$R;",
    welcome_opts: ["Enter Upper City", "Thanks for your hard work", "Don't enter"],
    bribe_opts: ["Slip 100 Gold without being seen", "Don't pay"],
    passage_title: "Which passage will you take?",
    passages: [
        "Through the East Gate back path",
        "Through the West Gate back path",
        "Through the South Gate back path",
        "Through the North Gate back path",
    ],
    secret: "The way into the Upper City is a secret,$R;don't tell anyone else!$R;",
    how_to_join: "Do you really want to join the Mixed Knights Order?$R;$RThen of course you should join our strongest Western Army!$R;$PHmm...$R;Then let me tell you how to get the permit$R;Go down these stairs$R;and you'll reach the Acropolis Lower City$R;Got it?$R;Walk a bit south from the Lower City center$R;and you'll find an elderly lady$R;$PShe's known as$R;the Lower City's elder, master of all things,$R;look for her! She'll tell you what you need,$R;it'll help you. Just don't be rude.$R;",
    cannot_join: Knights::ToldCannotJoinWestArmy,
    why_ignored: "The commander won't see you? Of course not$R;$RIf you were famous, maybe he would,$Rhe probably thinks you're a spy from some country$R;$PIf you want to build your reputation here,$Ryou'll have to spread your name first,$Rstart with simple things$R;$PHelping people, or taking on quests,$Rcan raise your fame$R;$ROnce you're known, even a little,$Rthe commander will surely meet you$R;$PThe Knights Order is always short on hands$R;",
    again: "You again, how annoying$R;Only those holding an Acropolis$R;Upper City citizenship can enter$R;$RCome back when you have the permit$R;",
    greeting: "Welcome to the world's largest trading city$R;Acropolis$R;$PThis street has a peculiar layout,$R;$Rfirst-time visitors often get lost,$R;let me give you a brief explanation$R;",
    listen_title: "Listen to the explanation?",
    listen_opts: ["Skip it", "I'd like to listen"],
    no_pass: "Sorry, without an Upper City permit$R;you cannot enter, please go back$R;",
    explanation: "Acropolis sits on a vast lake$R;$RWith giant drawbridges on all four sides$R;Where you stand now is the West side$R;There are similar gates$Rin the east, south, and north$R;Looking at the map, you'll see$Rthe city is symmetrical in all directions$R;$PIt's also split into upper and lower levels$R;$RInside this gate I'm guarding$R;the wide streets are called the Upper City$R;and below it is the Lower City$R;$PHow to get to the Lower City?$R;Go around the corner to my left or right$R;and you'll see a staircase$R;Just follow the stairs down$R;$PWithout a permit, you can't enter the Upper City anyway$R;Which means you can't get in either$R;$RGo on, head back$R;",
};

/// Uptown South Gate Guard (10000023), Uptown South Drawbridge (map 10023300): checks the Uptown pass, explains the
/// Knights Order and shows the back paths for 100 gold.
pub const SOUTH_GATE_GUARD: EventDef =
    event_def(10000023, "Script.M10023300.S10000023", EventKind::Npc, south_gate_guard);

fn south_gate_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, &SOUTH_GATE))
}

/// A line of the gate guard, under its title.
fn gate_say(ctx: &mut ScriptCtx, g: &Gate, msg: &str) -> ScriptResult {
    match g.title {
        Some(t) => ctx.say_t(131, msg, t),
        None => ctx.say(131, msg),
    }
}

/// The PC may pass the gate: it holds the gate item or has the Uptown pass flag.
fn may_pass(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let flag = ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::GotUptownPass))?;
    Ok(flag || ctx.count_item(GATE_ITEM)? >= 1)
}

async fn gate_guard(ctx: &mut ScriptCtx, g: &'static Gate) -> ScriptResult {
    if ctx.count_item(GATE_ITEM)? >= 1 {
        return gate_pass(ctx, g).await;
    }
    let (how, considering, cannot_join, why, pass, no_pass) = ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        (
            m.test_flag(Knights::ToldHowToJoinOrder),
            m.test_flag(Knights::ConsideringJoiningOrder),
            m.test_flag(g.cannot_join),
            m.test_flag(Knights::ToldWhyCommanderIgnores),
            m.test_flag(Knights::GotUptownPass),
            m.test_flag(Knights::ToldNoPass),
        )
    })?;
    if how && !pass {
        return gate_say(ctx, g, g.secret);
    }
    if considering && !how && !pass {
        gate_say(ctx, g, g.how_to_join)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldHowToJoinOrder, true));
    }
    if cannot_join && !why {
        gate_say(ctx, g, g.why_ignored)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldWhyCommanderIgnores, true));
    }
    if !pass && no_pass {
        return gate_say(ctx, g, g.again);
    }
    if !pass {
        gate_say(ctx, g, g.greeting)?;
        match ctx.select(g.listen_title, "", &g.listen_opts).await? {
            1 => gate_say(ctx, g, g.no_pass)?,
            2 => gate_say(ctx, g, g.explanation)?,
            _ => return Ok(()),
        }
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldNoPass, true));
    }
    gate_pass(ctx, g).await
}

/// Stops a possessing PC with the alarm; true when it was stopped.
fn possession_alarm(ctx: &mut ScriptCtx, g: &Gate) -> Result<bool, ScriptError> {
    if ctx.possessioned_count()? == 0 {
        return Ok(false);
    }
    ctx.play_sound(2225, false, 100, 50)?;
    gate_say(ctx, g, g.beep)?;
    Ok(true)
}

/// The gate for a PC with a pass: below 100 gold it opens at once, otherwise the guard offers the back paths.
async fn gate_pass(ctx: &mut ScriptCtx, g: &Gate) -> ScriptResult {
    let (x, y) = g.entry;
    if ctx.pc_mut(|pc| pc.gold())? < BRIBE {
        if possession_alarm(ctx, g)? {
            return Ok(());
        }
        return ctx.warp(UPTOWN, x, y);
    }
    match ctx.select("Welcome to Acropolis!", "", &g.welcome_opts).await? {
        1 => {
            if possession_alarm(ctx, g)? {
                return Ok(());
            }
            // security: the pass is checked again after the menu, so a pass item dropped meanwhile opens nothing
            if !may_pass(ctx)? {
                return Ok(());
            }
            ctx.warp(UPTOWN, x, y)
        }
        2 => {
            if ctx.select("I know everything...", "", &g.bribe_opts).await? != 1 {
                return Ok(());
            }
            // security: the gold is checked and taken in one step after the menu, so gold spent meanwhile pays nothing
            let paid = ctx.pc_mut(|pc| {
                let gold = pc.gold();
                if gold < BRIBE {
                    return false;
                }
                pc.set_gold(gold - BRIBE);
                true
            })?;
            if !paid {
                return Ok(());
            }
            match ctx.select(g.passage_title, "", &g.passages).await? {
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

// ---- Uptown West Drawbridge --------------------------------------------------------------------------------------

/// Beginner Guide (11000533), Uptown West Drawbridge (map 10023200): no dialog.
pub const BEGINNER_GUIDE: EventDef = event_def(11000533, "Script.M10023200.S11000533", EventKind::Npc, nothing);

const OLD_COIN: u32 = 10009551;

/// Coin-Collecting Boy (11001081), Uptown West Drawbridge (map 10023200): trades an old coin for a treasure draw.
pub const COIN_COLLECTING_BOY: EventDef =
    event_def(11001081, "Script.M10023200.S11001081", EventKind::Npc, coin_collecting_boy);

fn coin_collecting_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(OLD_COIN)? >= 1 {
            ctx.say_npc_t(0, 0, "You have an old coin!$R;Want to trade it?$R;", "")?;
            if ctx.select("Trade?", "", &["Trade", "Don't trade"]).await? == 1 {
                // security: the coin is taken after the menu and before the draw; without it the script ends
                ctx.take_item(OLD_COIN, 1)?;
                return ctx.give_random_treasure("gudai1");
            }
        }
        ctx.say_npc_t(0, 0, "I'm collecting old coins...$R;...$R;", "")
    })
}

/// Guild Merchant (11000625), Uptown West Drawbridge (map 10023200): shop 1, bank, free warehouse and the
/// Token Jewel service.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000625, "Script.M10023200.S11000625", EventKind::Npc, guild_merchant_west);

fn guild_merchant_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 1, 0, WarehousePlace::Acropolis))
}

const MERCHANT: &str = "Guild Merchant";

/// The guild merchant menu: buy and sell at `shop`, the bank, the warehouse at `place` for `fee` gold and the
/// Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee_text = if fee > 0 { format!("{fee} gold") } else { "free".to_string() };
    let ware = format!("Use warehouse ({fee_text})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", &ware, "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            let paid = ctx.pc_mut(|pc| {
                let gold = pc.gold();
                if gold < fee {
                    return false;
                }
                pc.set_gold(gold - fee);
                true
            })?;
            if paid {
                ctx.open_ware_house(place).await?;
            } else {
                ctx.say_t(131, "Not enough funds!$R;", MERCHANT)?;
            }
        }
        6 => lumeris_scripts::bases::token_jewel_service(ctx).await?,
        _ => {}
    }
    ctx.say_t(131, "Welcome back next time!$R;", MERCHANT)
}

const GOLD_MEDAL: u32 = 10009700;

/// Item Box (12001000), Uptown West Drawbridge (map 10023200): a Gold Medal for a treasure draw.
pub const ITEM_BOX_1: EventDef = event_def(12001000, "Script.M10023200.S12001000", EventKind::Npc, item_box);

/// Item Box (12001001), Uptown West Drawbridge (map 10023200): a Gold Medal for a treasure draw.
pub const ITEM_BOX_2: EventDef = event_def(12001001, "Script.M10023200.S12001001", EventKind::Npc, item_box);

fn item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "What amazing items will it have?$R;Such an exciting Item Box!$R;", "Item Box")?;
        if ctx.select("Which medal will you offer?", "", &["1 Gold Medal", "Not interested"]).await? != 1 {
            return Ok(());
        }
        if ctx.count_item(GOLD_MEDAL)? < 1 {
            return ctx.say_npc_t(0, 131, "No Gold Medal$R;", "Item Box");
        }
        ctx.play_sound(2060, false, 100, 50)?;
        let group = match ctx.select("What kind of handle?", "", &["'Cute'", "'Cool'", "'Practical'"]).await? {
            1 | 3 => "GOLD_A1",
            2 => "GOLD_A2",
            _ => return Ok(()),
        };
        ctx.play_sound(2429, false, 100, 50)?;
        ctx.wait(1000)?;
        // security: the medal is taken before the draw, after the menu; without it the script ends
        ctx.take_item(GOLD_MEDAL, 1)?;
        ctx.give_random_treasure(group)?;
        ctx.say_npc_t(0, 131, "Got an item!$R;", "Item Box")
    })
}

/// Item Ticket Exchanger (12001012), Uptown West Drawbridge (map 10023200): explains item tickets; the exchange
/// itself is not available.
pub const ITEM_TICKET_EXCHANGER_1: EventDef =
    event_def(12001012, "Script.M10023200.S12001012", EventKind::Npc, item_ticket_exchanger);

/// Item Ticket Exchanger (12001013), Uptown West Drawbridge (map 10023200): explains item tickets; the exchange
/// itself is not available.
pub const ITEM_TICKET_EXCHANGER_2: EventDef =
    event_def(12001013, "Script.M10023200.S12001013", EventKind::Npc, item_ticket_exchanger);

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

/// Open Storage Merchant (13000115), Uptown West Drawbridge (map 10023200): the Acropolis warehouse.
pub const OPEN_STORAGE: EventDef = event_def(13000115, "Script.M10023200.S13000115", EventKind::Npc, open_storage);

fn open_storage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Welcome to the open-air warehouse. What would you like to do?", "", &["Use warehouse", "Nothing"]).await? == 1 {
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}

/// Revival Warrior (11000348), Uptown West Drawbridge (map 10023200): sets the save point and registers a Warp Key
/// E destination.
pub const REVIVAL_WARRIOR: EventDef =
    event_def(11000348, "Script.M10023200.S11000348", EventKind::Npc, revival_warrior_west);

/// The warrior's save spot, drawn once per server run from x 2..=8, y 123..=131.
static WEST_WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn revival_warrior_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WEST_WARRIOR_SPOT.get() {
            Some(&spot) => spot,
            None => {
                let spot = (ctx.random(2, 8)? as u8, ctx.random(123, 131)? as u8);
                *WEST_WARRIOR_SPOT.get_or_init(|| spot)
            }
        };
        revival_warrior(ctx, 10023200, x, y).await
    })
}

/// Character string var holding the Warp Key E destinations as `map:x:y` entries joined by `;`.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// The registered Warp Key E destinations, first entry per map, malformed entries skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse::<u32>(), f[1].parse::<u8>(), f[2].parse::<u8>())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Adds `map` as a Warp Key E destination unless it is already registered.
fn register_warp_key_point(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

/// The revival warrior: save point and Warp Key E registration at `map` (`x`, `y`).
async fn revival_warrior(ctx: &mut ScriptCtx, map: u32, x: u8, y: u8) -> ScriptResult {
    const TITLE: &str = "Resurrection Warrior";
    let save_map = ctx.pc_mut(|pc| pc.save_map)?;
    let old_save = ctx.get_map_name(save_map)?;
    let new_save = ctx.get_map_name(map)?;
    if old_save.is_empty() {
        ctx.set_home_point(map, x, y)?;
        ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
        return ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE);
    }
    let (saved_here, registered) =
        ctx.pc_mut(|pc| (pc.save_map == map, warp_key_points(pc).iter().any(|p| p.0 == map)))?;
    let op_save = if saved_here { "Already saved here".to_string() } else { format!("Save here ('{new_save}')") };
    let op_warp = if registered { "Already a Warp Key E point" } else { "Register as Warp Key E point" };
    ctx.say_t(
        131,
        &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"),
        TITLE,
    )?;
    match ctx.select(&format!("What to do at '{new_save}'?"), "", &[&op_save, op_warp, "Nothing"]).await? {
        1 if !saved_here => {
            ctx.set_home_point(map, x, y)?;
            ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE)
        }
        2 if !registered => {
            ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
            ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", TITLE)
        }
        _ => Ok(()),
    }
}

/// Trash Can (12000006), Uptown West Drawbridge (map 10023200): takes unwanted items through the trade window.
pub const TRASH_CAN_1: EventDef = event_def(12000006, "Script.M10023200.S12000006", EventKind::Npc, trash_can);

/// Trash Can (12000008), Uptown West Drawbridge (map 10023200): takes unwanted items through the trade window.
pub const TRASH_CAN_2: EventDef = event_def(12000008, "Script.M10023200.S12000008", EventKind::Npc, trash_can);

const WHISKERS: u32 = 10035610;

/// The trash can: the first-use explanation, Momo's shard for the Anzu quest, the Momo quest hints, then the trade
/// window that discards what is handed over.
fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, anzu_shard, momo_start, momo_hint) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let veteran = pc.fame() > 9 && pc.level() > 19;
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && veteran,
                !a.test_flag(Neko_01::MomokoQuestDone) && !a.test_flag(Neko_01::GotUnknownWhiskers) && veteran,
            )
        })?;
        if !used {
            return trash_first_use(ctx).await;
        }
        if anzu_shard {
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
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_06::GotMomokoShard, true));
        }
        if momo_start {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if momo_hint {
            momo_whiskers(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        let name = npc_name(ctx.event_id);
        ctx.npc_trade(&name).await?;
        Ok(())
    })
}

/// A 9 in 100 chance to find the Whiskers of Unknown Object while the Momo quest runs.
fn momo_whiskers(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.random(1, 100)? >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by GotUnknownWhiskers set in the same step
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

/// The first use of a trash can: the explanation, then the trade window.
async fn trash_first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?,
        2 => {}
        _ => return Ok(()),
    }
    let name = npc_name(ctx.event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

/// Uptown West Gate Guard (10000013), Uptown West Drawbridge (map 10023200): checks the Uptown pass, explains the
/// Knights Order and shows the back paths for 100 gold.
pub const WEST_GATE_GUARD: EventDef = event_def(10000013, "Script.M10023200.S10000013", EventKind::Npc, west_gate_guard);

fn west_gate_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(gate_guard(ctx, &WEST_GATE))
}

// ---- Western Army Manor: Commander's Office ----------------------------------------------------------------------

/// Commander Office Guard (11000034), Western Army Manor Commander's Office (map 30101000): no dialog.
pub const COMMANDER_OFFICE_GUARD: EventDef =
    event_def(11000034, "Script.M30101000.S11000034", EventKind::Npc, nothing);

const COMMANDER: &str = "Western Knight Order Commander";
const LEATHER_ARMOR: u32 = 60400000;
const ORDER_CARD: u32 = 10041400;
const UPTOWN_PASS: u32 = 10042800;
const STRONG_ARMY: &str = "Is that so?... Our army is very strong,$Rcome back when you change your mind.$R;";
const WAITING: &str = "Is that so? Then I'll be waiting$R;Come find me anytime$R;";

/// West Army Knight Commander (11000038), Western Army Manor Commander's Office (map 30101000): enlists the PC in
/// the Western Army and rewards members with more than 29 fame.
pub const WEST_ARMY_COMMANDER: EventDef =
    event_def(11000038, "Script.M30101000.S11000038", EventKind::Npc, west_army_commander);

fn west_army_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (member, armor, fame, heard, joined, name) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Knights::JoinedWestArmy),
                m.test_flag(Knights::GotOrderLeatherArmor),
                pc.fame(),
                m.test_flag(Knights::HeardWestArmyExplanation),
                m.test_flag(Knights::JoinedOrder),
                pc.name.clone(),
            )
        })?;
        if member {
            if !armor && fame > 29 {
                return leather_armor(ctx);
            }
            ctx.say_t(131, &format!("{name}?$R;Good timing!$R;"), COMMANDER)?;
            if ctx.select("What would you like to do?", "", &["Quest counter", "Nothing"]).await? == 2 {
                ctx.say_t(131, "I'll be ready whenever you need me!$R;", COMMANDER)?;
            }
            return Ok(());
        }
        if fame < 1 {
            ctx.say_t(131, "I am$Rthe Western Army Commander of the Acronia Mixed Knights Order$R;Our army is...$R;$P...??$R;$PYou haven't been in this city long, have you?$R;$RAm I right?$RYou can't fool my eyes$R;$RWe do recruit mercenaries.$RBut we don't need anyone of unknown origin$R;Build up your reputation in this city first, then come back$R;", COMMANDER)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldCannotJoinWestArmy, true));
        }
        if !heard && !joined {
            ctx.say_t(131, "Young one!$RI am Apolonis, the Western Army Commander$R;of the Acronia Mixed Knights Order$R;Our order needs young people like you!$R;", COMMANDER)?;
            let opts = ["Join the Western Army", "Listen to a story about the Knights Order", "Don't listen"];
            return match ctx.select("What would you like to do?", "", &opts).await? {
                1 => confirm_join(ctx).await,
                2 => {
                    ctx.say_t(131, "The Acronia Mixed Knights Order$Rwas formed to protect the city of freedom: Acropolis$R;$RIt's a coalition force sent by the world's four great nations$R;$PThe West Gate is managed by us,$Rthe Mogo Republic$R;$RBesides us, the Mixed Knights Order has$Rthe Eastern, Southern, and Northern Armies, four in total$R;Of course, we Western Army are the strongest.$R;$PAnd there's a perk to joining!$RMembers receive Mogo citizenship.$R;$PWith citizenship, you can travel freely in Mogo$RMogan's resources are quite profitable!$R;$PSo! How about joining our Western Army?$R;", COMMANDER)?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Knights::HeardOrderExplanation, true);
                        pc.c_mask.set_flag(Knights::HeardWestArmyExplanation, true);
                    })?;
                    want_to_join(ctx, WAITING).await
                }
                3 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
                _ => Ok(()),
            };
        }
        if !joined && heard {
            ctx.say_t(131, "Oh, it's you$R;How about it?$RReady to join our Knights Order?$R;", COMMANDER)?;
            return want_to_join(ctx, "Is that so? Then I'll be waiting for you$R;Come find me anytime$R;").await;
        }
        ctx.say_t(131, "I am$Rthe Western Army Commander of the Acronia Mixed Knights Order$R;We are the strongest among the armies.$R;", COMMANDER)
    })
}

/// The leather armor reward for a Western Army member with more than 29 fame.
fn leather_armor(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You've been working diligently lately$R;I've heard about it$R;$RHere, take this as a reward$R;$PThis is a military armor$R;I think you'll like it$R;Pretty cool!$R;", COMMANDER)?;
    // security: the armor is given only when it fits the bag, and the once-flag is set with it
    if ctx.check_inventory(LEATHER_ARMOR, 1)? {
        // gift: once per character, guarded by GotOrderLeatherArmor set in the same step
        ctx.give_item(LEATHER_ARMOR, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotOrderLeatherArmor, true))?;
        return ctx.say_t(131, "Got 'Western Army Leather Armor'$R;", COMMANDER);
    }
    ctx.say_t(131, "...$R;$PYour bag is too full, I can't give it to you$R;$RPlease drop some items or make space, then come back$R;", COMMANDER)
}

/// "Want to join?": join, decline or think it over (`waiting` is the think-it-over line).
async fn want_to_join(ctx: &mut ScriptCtx, waiting: &str) -> ScriptResult {
    match ctx.select("Want to join?", "", &["Join", "Don't join", "Think about it first"]).await? {
        1 => {
            ctx.say_t(131, "Oh? You're really joining!?$R;", COMMANDER)?;
            confirm_join(ctx).await
        }
        2 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
        3 => {
            ctx.say_t(131, waiting, COMMANDER)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
        }
        _ => Ok(()),
    }
}

/// "Do you really want to join the Western Army?" and the signing.
async fn confirm_join(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Join", "Don't join", "Think about it"];
    match ctx.select("Do you really want to join the Western Army?", "", &opts).await? {
        1 => {
            ctx.say_t(131, "Good!$RThat's the spirit!$RNow sign this document!$R;", COMMANDER)?;
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.say_t(131, "Received the document$R;", COMMANDER)?;
            match ctx.select("Will you sign?", "", &["Sign", "Give up after all"]).await? {
                1 => enlist(ctx),
                2 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
                _ => Ok(()),
            }
        }
        2 => ctx.say_t(131, STRONG_ARMY, COMMANDER),
        3 => {
            ctx.say_t(131, WAITING, COMMANDER)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
        }
        _ => Ok(()),
    }
}

/// Signs the PC up: the order card, the Acropolis pass and the membership flags.
fn enlist(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: membership is checked again after the signing menu, so the card and pass are handed out once
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::JoinedOrder) || pc.c_mask.test_flag(Knights::JoinedWestArmy))? {
        return Ok(());
    }
    ctx.say_t(131, "Hmm... excellent!$R;$RFrom now on,$Ryou are an apprentice corps member of$Rthe Acronia Mixed Knights Order Western Army$R;$PFirst, take this$R;", COMMANDER)?;
    // gift: once per character, guarded by JoinedWestArmy and JoinedOrder set in the same step
    ctx.give_item(ORDER_CARD, 1, 0, 0)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "$RGot 'Mogo Knights Order Card'$R;", COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedWestArmy, true))?;
    ctx.say_t(131, "This is your proof of$Rmembership in the Mixed Knights Order Western Army.$R;It also represents Mogo citizenship$R;$PAnd here's your Acropolis pass$R;", COMMANDER)?;
    // gift: once per character, guarded by JoinedWestArmy and JoinedOrder set in the same step
    ctx.give_item(UPTOWN_PASS, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Got$R'Acropolis Pass'$R;", COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotUptownPass, true))?;
    ctx.say_t(131, "Soon our army will receive missions.$RTrain hard for now$R;$RI look forward to seeing you in action.$R;", COMMANDER)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedOrder, true))
}

pub static EVENTS: &[EventDef] = &[
    SOUTH_GATE_GUARD,
    BEGINNER_GUIDE,
    COIN_COLLECTING_BOY,
    GUILD_MERCHANT,
    ITEM_BOX_1,
    ITEM_BOX_2,
    ITEM_TICKET_EXCHANGER_1,
    ITEM_TICKET_EXCHANGER_2,
    OPEN_STORAGE,
    REVIVAL_WARRIOR,
    TRASH_CAN_1,
    TRASH_CAN_2,
    WEST_GATE_GUARD,
    COMMANDER_OFFICE_GUARD,
    WEST_ARMY_COMMANDER,
];
