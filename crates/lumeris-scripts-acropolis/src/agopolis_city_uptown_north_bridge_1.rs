//! Acropolis Uptown drawbridges: the North and South Drawbridge NPCs and the Southern Army commander's office.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{Knights, Neko_01, Neko_06, World_01};

/// An NPC that only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Shared: Open-Air Warehouse Merchant ------------------------------------------------------------------------

fn open_storage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Welcome to the open-air warehouse. What would you like to do?", "", &["Use warehouse", "Nothing"]).await? == 1 {
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}

// ---- Shared: Item Ticket Exchanger ------------------------------------------------------------------------------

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

// ---- Shared: Trash Can ------------------------------------------------------------------------------------------

const WHISKERS: u32 = 10035610;

/// The trash can: a first-use guide, the Momoko scenes of the Katy series, then an NPC trade that discards what the
/// player hands over.
fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momoko_shard, quest1, quest2) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let (fame, level) = (pc.fame(), pc.level());
            (
                c.test_flag(World_01::UsedTrashCan),
                a.test_flag(Neko_06::AnzuQuestStarted)
                    && !a.test_flag(Neko_06::GotAnzu)
                    && a.test_flag(Neko_01::MomokoQuestDone)
                    && c.test_flag(Neko_06::LearnedRecoveryMethod)
                    && !c.test_flag(Neko_06::GotMomokoShard),
                !a.test_flag(Neko_01::MomokoQuestStarted) && !a.test_flag(Neko_01::MomokoQuestDone) && fame > 9 && level > 19,
                !a.test_flag(Neko_01::MomokoQuestDone)
                    && !a.test_flag(Neko_01::GotUnknownWhiskers)
                    && fame > 9
                    && level > 19,
            )
        })?;
        if !used {
            return first_use(ctx).await;
        }
        if momoko_shard {
            return recover_momoko(ctx);
        }
        if quest1 {
            return momoko_crying(ctx);
        }
        if quest2 {
            whiskers_flash(ctx)?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] = pc.c_int["Disposition"].wrapping_add(1))?;
        let name = npc_name(ctx.event_id);
        ctx.npc_trade(&name).await?;
        Ok(())
    })
}

async fn first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    let name = npc_name(ctx.event_id);
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            ctx.npc_trade(&name).await?;
        }
        2 => {
            ctx.npc_trade(&name).await?;
        }
        _ => {}
    }
    Ok(())
}

/// Anzu quest: Momoko's heart is found in the trash can.
fn recover_momoko(ctx: &mut ScriptCtx) -> ScriptResult {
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

/// Momoko quest start: a cry from the trash can.
fn momoko_crying(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
    ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
    ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
    ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ")
}

/// Momoko quest: a 9 in 100 chance to find the Whiskers of Unknown Object, once per account.
fn whiskers_flash(ctx: &mut ScriptCtx) -> ScriptResult {
    let roll = ctx.random(1, 100)?;
    if roll >= 10 || !ctx.check_inventory(WHISKERS, 1)? {
        return Ok(());
    }
    ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
    ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per account, guarded by GotUnknownWhiskers set in this same step
    ctx.give_item(WHISKERS, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
    ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")
}

// ---- Shared: Resurrection Warrior -------------------------------------------------------------------------------

const WARP_KEY_POINTS: &str = "WarpKeyPoints";
const WARRIOR: &str = "Resurrection Warrior";

/// The Warp Key E destinations stored as `map:x:y` entries joined by `;`, one per map.
fn warp_points(raw: &str) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for e in raw.split(';') {
        let f: Vec<&str> = e.split(':').collect();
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

/// Adds `map` as a Warp Key E destination unless that map is already registered.
fn register_warp_point(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_points(&pc.c_str[WARP_KEY_POINTS]);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

/// The warrior's spot, drawn once per server run inside `x` and `y` (both inclusive).
fn warrior_spot(ctx: &mut ScriptCtx, cell: &'static OnceLock<(u8, u8)>, x: (i32, i32), y: (i32, i32)) -> Result<(u8, u8), ScriptError> {
    if let Some(&p) = cell.get() {
        return Ok(p);
    }
    let p = (ctx.random(x.0, x.1)? as u8, ctx.random(y.0, y.1)? as u8);
    Ok(*cell.get_or_init(|| p))
}

/// Sets the save point and registers the spot as a Warp Key E destination.
async fn resurrection_warrior(ctx: &mut ScriptCtx, map: u32, (x, y): (u8, u8)) -> ScriptResult {
    let save_map = ctx.pc_mut(|pc| pc.save_map)?;
    let old_save = ctx.get_map_name(save_map)?;
    let new_save = ctx.get_map_name(map)?;
    if old_save.is_empty() {
        ctx.set_home_point(map, x, y)?;
        ctx.pc_mut(|pc| register_warp_point(pc, map, x, y))?;
        return ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), WARRIOR);
    }
    let (saved_here, warp_registered) = ctx.pc_mut(|pc| {
        (pc.save_map == map, warp_points(&pc.c_str[WARP_KEY_POINTS]).iter().any(|p| p.0 == map))
    })?;
    let op_save = if saved_here { "Already saved here".to_owned() } else { format!("Save here ('{new_save}')") };
    let op_warp = if warp_registered { "Already a Warp Key E point" } else { "Register as Warp Key E point" };
    ctx.say_t(131, &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"), WARRIOR)?;
    match ctx.select(&format!("What to do at '{new_save}'?"), "", &[op_save.as_str(), op_warp, "Nothing"]).await? {
        1 if !saved_here => {
            ctx.set_home_point(map, x, y)?;
            ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), WARRIOR)
        }
        2 if !warp_registered => {
            ctx.pc_mut(|pc| register_warp_point(pc, map, x, y))?;
            ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", WARRIOR)
        }
        _ => Ok(()),
    }
}

// ---- Uptown North Drawbridge (10023400) -------------------------------------------------------------------------

const NORTH_ITEM_BOX_TEXT: &str = "Such an exciting Item Box!$R;$RUnder maintenance$R;Please use the device in front of$R;the 'Knights Order Palace' on the north or south side$R;";

/// Item Box (12001002), Uptown North Drawbridge (map 10023400): out of service.
pub const NORTH_ITEM_BOX_1: EventDef = event_def(12001002, "Script.M10023400.S12001002", EventKind::Npc, north_item_box);
/// Item Box (12001003), Uptown North Drawbridge (map 10023400): out of service.
pub const NORTH_ITEM_BOX_2: EventDef = event_def(12001003, "Script.M10023400.S12001003", EventKind::Npc, north_item_box);

fn north_item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 131, NORTH_ITEM_BOX_TEXT, "Item Box") })
}

/// Item Ticket Exchanger (12001014), Uptown North Drawbridge (map 10023400): explains the item tickets.
pub const NORTH_TICKET_EXCHANGER_1: EventDef = event_def(12001014, "Script.M10023400.S12001014", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchanger (12001015), Uptown North Drawbridge (map 10023400): explains the item tickets.
pub const NORTH_TICKET_EXCHANGER_2: EventDef = event_def(12001015, "Script.M10023400.S12001015", EventKind::Npc, ticket_exchanger);

/// Open-Air Warehouse Merchant (13000117), Uptown North Drawbridge (map 10023400): opens the Acropolis warehouse.
pub const NORTH_OPEN_STORAGE: EventDef = event_def(13000117, "Script.M10023400.S13000117", EventKind::Npc, open_storage);

/// Resurrection Warrior (11000350), Uptown North Drawbridge (map 10023400): save point and Warp Key E point.
pub const NORTH_RESURRECTION_WARRIOR: EventDef =
    event_def(11000350, "Script.M10023400.S11000350", EventKind::Npc, north_resurrection_warrior);

static NORTH_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn north_resurrection_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let spot = warrior_spot(ctx, &NORTH_SPOT, (128, 132), (7, 8))?;
        resurrection_warrior(ctx, 10023400, spot).await
    })
}

/// Trash Can (12000013), Uptown North Drawbridge (map 10023400): discards items through an NPC trade.
pub const NORTH_TRASH_CAN_1: EventDef = event_def(12000013, "Script.M10023400.S12000013", EventKind::Npc, trash_can);
/// Trash Can (12000015), Uptown North Drawbridge (map 10023400): discards items through an NPC trade.
pub const NORTH_TRASH_CAN_2: EventDef = event_def(12000015, "Script.M10023400.S12000015", EventKind::Npc, trash_can);

/// Uptown North Gate Guard (10000033), Uptown North Drawbridge (map 10023400): lets pass holders into the Uptown,
/// sells back-path passages for 100 gold and points knight-order hopefuls to the Downtown elder.
pub const NORTH_GATE_GUARD: EventDef = event_def(10000033, "Script.M10023400.S10000033", EventKind::Npc, north_gate_guard);

const GATE_GUARD: &str = "Upper City North Gate Guard";
const FORGED_PASS: u32 = 10042801;
const POSSESSION_BLOCKED: &str = "Beep!!!!$R;Forbidden... forbidden$R;$RPossession state cannot pass through$R;$PHmm...$R;This is a no-entry zone$R;To prevent possessions from passing,$R;a special checkpoint has been set up$R;$PPossession Pass$R refers to passing through$R;places normally inaccessible while possessed$R;$It's a very convenient technique,$R;however...$R;$PSigh...$R;Now that you know, please go back$R;";

fn north_gate_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(FORGED_PASS)? >= 1 {
            return gate_menu(ctx).await;
        }
        let (told_how, has_pass, considering, told_north, told_why, told_no_pass) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Knights::ToldHowToJoinOrder),
                c.test_flag(Knights::GotUptownPass),
                c.test_flag(Knights::ConsideringJoiningOrder),
                c.test_flag(Knights::ToldCannotJoinNorthArmy),
                c.test_flag(Knights::ToldWhyCommanderIgnores),
                c.test_flag(Knights::ToldNoPass),
            )
        })?;
        if told_how && !has_pass {
            return ctx.say_t(131, "The way into the Upper City is a secret,$R;don't tell anyone else!$R;", GATE_GUARD);
        }
        if considering && !told_how && !has_pass {
            ctx.say_t(131, "Do you really want to join the Mixed Knights Order?$R;$RThen of course you should join our strongest Northern Army!$R;$PHmm...$R;Then let me tell you how to get the permit$R;Go down these stairs$R;and you'll reach the Acropolis Lower City$R;Got it?$R;Walk a bit south from the Lower City center$R;and you'll find an elderly lady$R;$PShe's known as$R;the Lower City's elder, master of all things,$R;look for her! She'll tell you what you need,$R;it'll help you. Just don't be rude.$R;", GATE_GUARD)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldHowToJoinOrder, true));
        }
        if told_north && !told_why {
            ctx.say_t(131, "The commander won't see you? Of course not$R;$RIf you were famous, maybe he would,$Rhe probably thinks you're a spy from some country$R;$PIf you want to build your reputation here,$Ryou'll have to spread your name first,$Rstart with simple things$R;$PHelping people, or taking on quests,$Rcan raise your fame$R;$ROnce you're known, even a little,$Rthe commander will surely meet you$R;$PThe Knights Order is always short on hands$R;", GATE_GUARD)?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldWhyCommanderIgnores, true));
        }
        if !has_pass && told_no_pass {
            return ctx.say_t(131, "You again, how annoying$R;Only those holding an Acropolis$R;Upper City citizenship can enter$R;$RCome back when you have the permit$R;", GATE_GUARD);
        }
        if !has_pass {
            ctx.say_t(131, "Welcome to the world's largest trading city$R;Acropolis$R;$PThis street has a peculiar layout,$R;$Rfirst-time visitors often get lost,$R;let me give you a brief explanation$R;", GATE_GUARD)?;
            match ctx.select("Listen to the explanation?", "", &["Skip it", "I'd like to listen"]).await? {
                1 => {
                    ctx.say_t(131, "Sorry, without an Upper City permit$R;you cannot enter, please go back$R;", GATE_GUARD)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldNoPass, true))?;
                }
                2 => {
                    ctx.say_t(131, "Acropolis sits on a vast lake$R;$RWith giant drawbridges on all four sides$R;Where you stand now is the North Gate$R;There are similar gates$Rin the south, west, and east$R;Looking at the map, you'll see$Rthe city is symmetrical in all directions$R;$PIt's also split into upper and lower levels$R;$RInside this gate I'm guarding$R;the wide streets are called the Upper City$R;and below it is the Lower City$R;$PHow to get to the Lower City?$R;Go around the corner to my left or right$R;and you'll see a staircase$R;Just follow the stairs down$R;$PWithout a permit, you can't enter the Upper City anyway$R;Which means you can't get in either$R;$RGo on, head back$R;", GATE_GUARD)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldNoPass, true))?;
                }
                _ => {}
            }
            return Ok(());
        }
        gate_menu(ctx).await
    })
}

/// Turns a possessed PC away with the checkpoint alarm; true when it did.
fn possession_blocked(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if ctx.possessioned_count()? == 0 {
        return Ok(false);
    }
    ctx.play_sound(2225, false, 100, 50)?;
    ctx.say_t(131, POSSESSION_BLOCKED, GATE_GUARD)?;
    Ok(true)
}

/// The gate for pass holders: a PC under 100 gold walks straight in, others may also buy a back-path passage.
async fn gate_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gold())? < 100 {
        if possession_blocked(ctx)? {
            return Ok(());
        }
        return ctx.warp(10023000, 128, 37);
    }
    match ctx.select("Welcome to Acropolis!", "", &["Enter Upper City", "Thanks for your hard work", "Don't enter"]).await? {
        1 => {
            if possession_blocked(ctx)? {
                return Ok(());
            }
            // security: the pass is checked again after the menu, so a pass item handed away meanwhile opens nothing
            if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::GotUptownPass))? && ctx.count_item(FORGED_PASS)? < 1 {
                return Ok(());
            }
            ctx.warp(10023000, 128, 37)
        }
        2 => {
            if ctx.select("I know everything...", "", &["Slip 100 Gold without being seen", "Don't pay"]).await? != 1 {
                return Ok(());
            }
            // security: the gold is re-read after the menus and taken in the same step; under 100 gold buys nothing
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

// ---- Southern Army Mansion Commander's Office (30102000) --------------------------------------------------------

/// Commander Office Guard (11000035), Southern Army Mansion Commander's Office (map 30102000): no dialog.
pub const COMMANDER_OFFICE_GUARD: EventDef = event_def(11000035, "Script.M30102000.S11000035", EventKind::Npc, nothing);

/// Marsha (11001835), Southern Army Mansion Commander's Office (map 30102000): no dialog.
pub const MARSHA: EventDef = event_def(11001835, "Script.M30102000.S11001835", EventKind::Npc, nothing);

/// South Army Knight Commander (11000039), Southern Army Mansion Commander's Office (map 30102000): enlists the PC
/// in the South Army (certificate and Acropolis pass) and rewards a famous member with leather armor.
pub const SOUTH_ARMY_COMMANDER: EventDef =
    event_def(11000039, "Script.M30102000.S11000039", EventKind::Npc, south_army_commander);

const LEATHER_ARMOR: u32 = 60500000;
const ORDER_CERTIFICATE: u32 = 10041500;
const ACROPOLIS_PASS: u32 = 10042800;
const NOT_JOINING: &str = "Is that so? ...Our army is very strong,$R when you change your mind, come back.$R;";
const THINK_ABOUT_IT: &str = "Is that so? Then I'll be waiting$R;Come find me anytime$R;";
const JOIN_OPTS: [&str; 3] = ["Join", "Don't join", "Think about it"];
const APPRENTICE_ACRONIA: &str = "Mmm... very good!$R;$RFrom now on,$R you are an apprentice member$R of the Acronia Mixed Knight Order South Army$R;$PFirst, take this$R;";
const APPRENTICE_ACROPOLIS: &str = "Mmm... very good!$R;$RFrom now on,$R you are an apprentice member$R of the Acropolis Mixed Knight Order South Army$R;$PFirst, take this$R;";

fn south_army_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (joined_south, got_armor, fame, heard_south, joined, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Knights::JoinedSouthArmy),
                c.test_flag(Knights::GotOrderLeatherArmor),
                pc.fame(),
                c.test_flag(Knights::HeardSouthArmyExplanation),
                c.test_flag(Knights::JoinedOrder),
                pc.name.clone(),
            )
        })?;
        if joined_south {
            if !got_armor && fame > 29 {
                return leather_armor(ctx);
            }
            ctx.say(131, &format!("{name}?$R;Glad you came!$R;"))?;
            if ctx.select("What will you do?", "", &["Quest Service Desk", "Do Nothing"]).await? == 2 {
                ctx.say(131, "Want to take on a quest?$R;")?;
            }
            return Ok(());
        }
        if fame < 1 {
            ctx.say(131, "I am$R the South Army Commander of the Acronia Mixed Knight Order$R;Our army is...$R;$P...??$R;$PYou haven't been in this city long, have you?$R;$RAm I right?$R Nothing escapes my eyes$R;$RAlthough our army recruits mercenaries,$R we don't need people of unknown background$R;First raise your fame in this city, then come back$R;")?;
            return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ToldCannotJoinSouthArmy, true));
        }
        if !heard_south && !joined {
            ctx.say(131, "Young one!$R I am the Acronia Knight Order South Commander$R;Gernio$R;Our knight order needs young people like you!$R;")?;
            return match ctx.select("What will you do?", "", &["Join the South Army", "Hear about the Knight Order", "Don't listen"]).await? {
                1 => confirm_join(ctx, APPRENTICE_ACRONIA).await,
                2 => {
                    ctx.say(131, "The Acronia Mixed Knight Order$R is a coalition force dispatched by the world's 4 major nations$R;$Rto protect the free city of Acropolis,$R;$PThe South Gate is governed by us,$R the Republic of Iansaus$R;$RThe Mixed Knight Order has 4 armies in total: us, plus the East, West, and North armies$R;The strongest of course is our South Army.$R;$PJoining also has perks!$R Members get$R Iansaus citizenship.$R;$RWith citizenship you can come and go freely in$R Iansaus.$R Iansaus produces the best weapons!$R;$PSo! Join our South Army? How about it?$R;")?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Knights::HeardOrderExplanation, true);
                        pc.c_mask.set_flag(Knights::HeardSouthArmyExplanation, true);
                    })?;
                    want_to_join(ctx, APPRENTICE_ACROPOLIS).await
                }
                3 => ctx.say(131, NOT_JOINING),
                _ => Ok(()),
            };
        }
        if !joined && heard_south {
            ctx.say(131, "It's you again$R;Well? $RAre you ready to join our knight order?$R;")?;
            return want_to_join(ctx, APPRENTICE_ACRONIA).await;
        }
        ctx.say(131, "I am$R the South Army Commander of the Acronia Mixed Knight Order$R;We are the strongest of all the armies.$R;")
    })
}

/// The armor reward for a South Army member with fame 30 or more.
fn leather_armor(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Looks like you've been working hard lately$R;I've heard about it$R;$RHere, take this as a reward$R;$PIt's military armor$R;I think you'll like it$R;Pretty handsome!$R;")?;
    // gift: once per character, guarded by GotOrderLeatherArmor set right after when the armor arrived
    ctx.give_item(LEATHER_ARMOR, 1, 0, 0)?;
    if ctx.count_item(LEATHER_ARMOR)? >= 1 {
        ctx.say(131, "Obtained \"South Army Leather Armor\"$R;")?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotOrderLeatherArmor, true));
    }
    ctx.say(131, "...$R;$PYou have too much luggage, I can't give it to you$R;$RPlease drop or reduce some items, then come back$R;")
}

/// "Want to join?": join, decline or think about it.
async fn want_to_join(ctx: &mut ScriptCtx, apprentice: &str) -> ScriptResult {
    match ctx.select("Want to join?", "", &JOIN_OPTS).await? {
        1 => {
            ctx.say(131, "Oh! Really joining!?$R;")?;
            confirm_join(ctx, apprentice).await
        }
        2 => ctx.say(131, NOT_JOINING),
        3 => think_about_it(ctx),
        _ => Ok(()),
    }
}

fn think_about_it(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, THINK_ABOUT_IT)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ConsideringJoiningOrder, true))
}

/// "Really want to join the South Army?", then the signing.
async fn confirm_join(ctx: &mut ScriptCtx, apprentice: &str) -> ScriptResult {
    match ctx.select("Really want to join the South Army?", "", &JOIN_OPTS).await? {
        1 => {
            ctx.say(131, "Good!$R That's the spirit!$R Now sign this document!$R;")?;
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.say(131, "Got the document$R;")?;
            match ctx.select("Want to sign?", "", &["Sign", "Give up"]).await? {
                1 => sign_up(ctx, apprentice),
                2 => ctx.say(131, NOT_JOINING),
                _ => Ok(()),
            }
        }
        2 => ctx.say(131, NOT_JOINING),
        3 => think_about_it(ctx),
        _ => Ok(()),
    }
}

/// Enlists the PC: the knight order certificate and the Acropolis pass.
fn sign_up(ctx: &mut ScriptCtx, apprentice: &str) -> ScriptResult {
    // security: membership is re-read after the menus, so a PC that joined an army meanwhile gets nothing twice
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::JoinedOrder))? {
        return Ok(());
    }
    ctx.say(131, apprentice)?;
    // gift: once per character, guarded by JoinedOrder set in this same step
    ctx.give_item(ORDER_CERTIFICATE, 1, 0, 0)?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say_npc(0, 131, "Obtained$R \"Iansaus Knight Order Certificate\"$R;")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedSouthArmy, true))?;
    ctx.say(131, "This is your$R proof of membership in the Mixed Knight Order South Army.$R;$RIt is also your Iansaus citizenship,$R take good care of it$R;$PAnd here's the Acropolis pass.$R;")?;
    // gift: once per character, guarded by JoinedOrder set in this same step
    ctx.give_item(ACROPOLIS_PASS, 1, 0, 0)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 31, "Obtained$R \"Acropolis Pass\"$R;")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::GotUptownPass, true))?;
    ctx.say(131, "Soon our army will get a mission.$R Train hard first$R;$RI look forward to your performance.$R;")?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::JoinedOrder, true))
}

// ---- Uptown South Drawbridge (10023300) -------------------------------------------------------------------------

/// Beginner Guide (11000534), Uptown South Drawbridge (map 10023300): no dialog.
pub const SOUTH_BEGINNER_GUIDE: EventDef = event_def(11000534, "Script.M10023300.S11000534", EventKind::Npc, nothing);

/// Guild Merchant (11000626), Uptown South Drawbridge (map 10023300): shop 1, bank, free warehouse and Token Jewels.
pub const SOUTH_GUILD_MERCHANT: EventDef =
    event_def(11000626, "Script.M10023300.S11000626", EventKind::Npc, south_guild_merchant);

fn south_guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 1, 0, WarehousePlace::Acropolis))
}

const MERCHANT: &str = "Guild Merchant";

/// The guild merchant menu: shop `shop`, bank, the warehouse at `place` for `fee` gold and the Token Jewel service.
async fn guild_merchant(ctx: &mut ScriptCtx, shop: u32, fee: i64, place: WarehousePlace) -> ScriptResult {
    let fee_text = if fee > 0 { format!("{fee} gold") } else { "free".to_owned() };
    let ware = format!("Use warehouse ({fee_text})");
    let opts = ["Buy", "Sell", "Bank deposit", "Bank withdraw", ware.as_str(), "'Token Jewel' service", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        3 => ctx.bank(true).await?,
        4 => ctx.bank(false).await?,
        5 => {
            let paid = ctx.pc_mut(|pc| {
                if pc.gold() < fee {
                    return false;
                }
                pc.set_gold(pc.gold() - fee);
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

const SOUTH_BOX_INTRO: &str = "What kind of amazing item could be inside?$R;What an exciting item box!$R;";
const COPPER_BADGE: u32 = 10009500;
const EMIL_BADGE: u32 = 10009550;

/// Item Box (12001006), Uptown South Drawbridge (map 10023300): a badge buys one treasure draw.
pub const SOUTH_ITEM_BOX_1: EventDef = event_def(12001006, "Script.M10023300.S12001006", EventKind::Npc, south_item_box);
/// Item Box (12001007), Uptown South Drawbridge (map 10023300): a badge buys one treasure draw.
pub const SOUTH_ITEM_BOX_2: EventDef = event_def(12001007, "Script.M10023300.S12001007", EventKind::Npc, south_item_box);

fn south_item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc(0, 131, SOUTH_BOX_INTRO)?;
        let (badge, missing) = match ctx.select("Which badge to insert?", "", &["Copper Badge", "Emil Badge", "Not interested"]).await? {
            1 => (COPPER_BADGE, "No copper badge$R;"),
            2 => (EMIL_BADGE, "No Emil badge$R;"),
            _ => return Ok(()),
        };
        if ctx.count_item(badge)? < 1 {
            return ctx.say_npc(0, 131, missing);
        }
        ctx.play_sound(2060, false, 100, 50)?;
        let group = match ctx.select("What kind of handle?", "", &["'Cute'", "'Cool'", "'Practical'"]).await? {
            1 => "COPPER_C1",
            2 => "COPPER_C2",
            3 => "COPPER_C3",
            _ => return Ok(()),
        };
        ctx.play_sound(2429, false, 100, 50)?;
        ctx.wait(1000)?;
        // security: the badge is re-checked after the menu and taken before the draw, so a badge dropped meanwhile
        // buys nothing
        if ctx.count_item(badge)? < 1 {
            return Ok(());
        }
        ctx.take_item(badge, 1)?;
        ctx.give_random_treasure(group)?;
        ctx.say_npc(0, 131, "Got an item!$R;")
    })
}

/// Item Ticket Exchanger (12001018), Uptown South Drawbridge (map 10023300): explains the item tickets.
pub const SOUTH_TICKET_EXCHANGER_1: EventDef = event_def(12001018, "Script.M10023300.S12001018", EventKind::Npc, ticket_exchanger);
/// Item Ticket Exchanger (12001019), Uptown South Drawbridge (map 10023300): explains the item tickets.
pub const SOUTH_TICKET_EXCHANGER_2: EventDef = event_def(12001019, "Script.M10023300.S12001019", EventKind::Npc, ticket_exchanger);

/// Open-Air Warehouse Merchant (13000116), Uptown South Drawbridge (map 10023300): opens the Acropolis warehouse.
pub const SOUTH_OPEN_STORAGE: EventDef = event_def(13000116, "Script.M10023300.S13000116", EventKind::Npc, open_storage);

/// Resurrection Warrior (11000349), Uptown South Drawbridge (map 10023300): save point and Warp Key E point.
pub const SOUTH_RESURRECTION_WARRIOR: EventDef =
    event_def(11000349, "Script.M10023300.S11000349", EventKind::Npc, south_resurrection_warrior);

static SOUTH_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn south_resurrection_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let spot = warrior_spot(ctx, &SOUTH_SPOT, (123, 129), (245, 253))?;
        resurrection_warrior(ctx, 10023300, spot).await
    })
}

/// Trash Can (12000010), Uptown South Drawbridge (map 10023300): discards items through an NPC trade.
pub const SOUTH_TRASH_CAN_1: EventDef = event_def(12000010, "Script.M10023300.S12000010", EventKind::Npc, trash_can);
/// Trash Can (12000012), Uptown South Drawbridge (map 10023300): discards items through an NPC trade.
pub const SOUTH_TRASH_CAN_2: EventDef = event_def(12000012, "Script.M10023300.S12000012", EventKind::Npc, trash_can);

pub static EVENTS: &[EventDef] = &[
    NORTH_ITEM_BOX_1,
    NORTH_ITEM_BOX_2,
    NORTH_TICKET_EXCHANGER_1,
    NORTH_TICKET_EXCHANGER_2,
    NORTH_OPEN_STORAGE,
    NORTH_RESURRECTION_WARRIOR,
    NORTH_TRASH_CAN_1,
    NORTH_TRASH_CAN_2,
    NORTH_GATE_GUARD,
    COMMANDER_OFFICE_GUARD,
    MARSHA,
    SOUTH_ARMY_COMMANDER,
    SOUTH_BEGINNER_GUIDE,
    SOUTH_GUILD_MERCHANT,
    SOUTH_ITEM_BOX_1,
    SOUTH_ITEM_BOX_2,
    SOUTH_TICKET_EXCHANGER_1,
    SOUTH_TICKET_EXCHANGER_2,
    SOUTH_OPEN_STORAGE,
    SOUTH_RESURRECTION_WARRIOR,
    SOUTH_TRASH_CAN_1,
    SOUTH_TRASH_CAN_2,
];
