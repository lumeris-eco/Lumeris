//! Mystery Group Fortress: the Fortress Tavern cafe owner, the forge clerk, the black market, the furniture
//! craftsman, the guild merchant, the gang members, the revival warrior and trash cans, Officer Bru's medicine and mask
//! errands at the headquarters, and the Magic Guild Headquarters lobby in Norton.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcJob;
use lumeris_db::item::{EquipSlot, WarehousePlace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult, npc_name};
use lumeris_scripts::flags::{AYEFlags, FGarden, JJJRFlags, MZTYSFlags, Neko_01, Neko_06, World_01, Wsj};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Fortress Tavern: Cafe Owner (11000668) ----------------------------------------------------------------------

/// Cafe Owner (11000668), Fortress Tavern (map 30010007): shop 4, quest counter 6 and tavern rumours.
pub const CAFE_OWNER: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "No need for help right now$R;Why not go on an adventure first$R;",
        least_quest_point: 1,
        quest_failed: "Failed, huh...$R;$PIf you don't think you can handle it$R;better not take it on$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RWhen you finish the quest$R;come back and report to me$R;",
        got_transport_quest: "Yeah, the items are too heavy$R;so if you can't transport them all at once$R;deliver them in batches!;",
        quest_completed: "Well done! Quest succeeded!$R;Come collect your reward!$R;",
        transport: "Did you collect them all?;",
        quest_canceled: "...Joking around now? Hmph!$R;",
        quest_too_easy: "Hmm... but for someone like you$R;this might be too easy$R;$RThat doesn't matter, does it?$R;",
        quest_too_hard: "Want to take on a more difficult quest$R;instead?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000668, "Script.M30010007.S11000668", EventKind::Npc, cafe_owner)
};

fn cafe_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        let opts = ["Buy", "Sell", "Quest Counter", "Receive Information", "Do Nothing"];
        match ctx.select("...Don't cause trouble in the shop", "", &opts).await? {
            1 => {
                ctx.open_shop_buy(4).await?;
                ctx.say(131, "Come again!$R;")
            }
            2 => ctx.open_shop_sell(4).await,
            3 => {
                // intentional: the intro shows only once the flag is already set, so it never appears
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(MZTYSFlags::FirstQuest))? {
                    ctx.say(131, "Want to take on a quest?$R;At the tavern,$Rno matter your job or how much experience you have,$R;you can take on all kinds of quests$R;$RSome of them are quite tough$R;so be careful$R;")?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::FirstQuest, true))?;
                }
                ctx.handle_quest(6).await
            }
            4 => {
                if ctx.random(1, 2)? == 1 {
                    return ctx.say(131, "South of this island is the City of Darkness.$R;$RIt seems to have once been a beautiful city$R;but it suddenly fell to ruin......$R;$PThey say some kind of ritual failed$R;and so it became like this...$R;Just rumors though, so who knows if it's true$R;$RThey say the ghost of a dead woman still appears there$R;$RSo don't go in carelessly$R;");
                }
                ctx.say(131, "Heard that in the poison thicket east of the city$R;there's a secret cave entrance$R;$RThey say that cave$R;leads to the jungle sanctuary$R;Want to go check it out yourself?$R;")
            }
            _ => Ok(()),
        }
    })
}

// ---- Fortress Forge: Weapon Smithy Clerk (11000687) --------------------------------------------------------------

/// Weapon Smithy Clerk (11000687), Fortress Forge (map 30013002): crafts weapons, armor, metal and arrows.
pub const WEAPON_SMITHY_CLERK: EventDef =
    event_def(11000687, "Script.M30013002.S11000687", EventKind::Npc, weapon_smithy_clerk);

fn weapon_smithy_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the greeting shows only once the flag is already set, so it never appears
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(MZTYSFlags::TalkedToWeaponShopClerk))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::TalkedToWeaponShopClerk, true))?;
            ctx.say(131, "Yo!$R;Come on over$R;$RThis is the only blacksmith shop in Faist$R;We refine metal and craft weapons$R;from the materials you bring in$R;$PIf there's something you want made, just say the word$R;Tell me now and I'll make it for free$R;")?;
        }
        let opts = ["Make Weapon", "Make Armor", "Refine Metal", "Make Arrows", "Do Nothing"];
        match ctx.select("What would you like to make?", "", &opts).await? {
            1 => {
                let opts = ["Craft Weapon", "Craft Wand", "Craft Bow", "Cancel"];
                match ctx.select("What would you like to craft?", "", &opts).await? {
                    1 => ctx.synthese(2010, 10, false).await,
                    2 => ctx.synthese(2021, 5, false).await,
                    3 => ctx.synthese(2034, 5, false).await,
                    _ => Ok(()),
                }
            }
            2 => ctx.synthese(2017, 5, false).await,
            3 => ctx.synthese(2051, 3, false).await,
            4 => ctx.synthese(2035, 5, false).await,
            _ => Ok(()),
        }
    })
}

// ---- Fushigi Gang Fortress: Black Market Clerks (11000660-11000663) ----------------------------------------------

/// Black Market Clerk (11000660), Fushigi Gang Fortress (map 10054000): shop 128.
pub const BLACK_MARKET_660: EventDef = event_def(11000660, "Script.M10054000.S11000660", EventKind::Npc, black_market_660);

fn black_market_660(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Hey, I'll sell it to you cheap, take a look before you go!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(128).await?;
                ctx.say(131, "...You know where this came from$R without me telling you, right?$R;")
            }
            2 => {
                ctx.open_shop_sell(128).await?;
                ctx.say(131, "Heh heh heh......$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Black Market Clerk (11000661), Fushigi Gang Fortress (map 10054000): shop 131.
pub const BLACK_MARKET_661: EventDef = event_def(11000661, "Script.M10054000.S11000661", EventKind::Npc, black_market_661);

fn black_market_661(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Be careful, don't break it!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(131).await?;
                ctx.say(131, "Don't tell anyone you bought it here.$R;")
            }
            2 => {
                ctx.open_shop_sell(131).await?;
                ctx.say(131, "Come again!$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Black Market Clerk (11000662), Fushigi Gang Fortress (map 10054000): shop 130.
pub const BLACK_MARKET_662: EventDef = event_def(11000662, "Script.M10054000.S11000662", EventKind::Npc, black_market_662);

fn black_market_662(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("...Hoo hoo hoo", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(130).await?;
                ctx.say(131, "Heh heh heh$R;Wonder if this experiment was a success?$R;")
            }
            2 => {
                ctx.open_shop_sell(130).await?;
                ctx.say(131, "Heh heh!$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Black Market Clerk (11000663), Fushigi Gang Fortress (map 10054000): shop 129.
pub const BLACK_MARKET_663: EventDef = event_def(11000663, "Script.M10054000.S11000663", EventKind::Npc, black_market_663);

fn black_market_663(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("...", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(129).await?;
                ctx.say(131, "When you're done, get going.$R;")
            }
            2 => {
                ctx.open_shop_sell(129).await?;
                ctx.say(131, "When you're done, get going.$R;")
            }
            3 => ctx.say(131, "Hey, open your hands$R;$POkay, you're not carrying anything$R;$RAlright, you can go$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Fushigi Gang Fortress: Furniture Craftsman (11000795) -------------------------------------------------------

const GARDEN_KEY: u32 = 10022700;
pub const COTTAGE: u32 = 30001200;

/// Furniture Craftsman (11000795), Fushigi Gang Fortress (map 10054000): furniture shop 155; gives a Flying Garden
/// owner one Cottage.
pub const FURNITURE_CRAFTSMAN: EventDef =
    event_def(11000795, "Script.M10054000.S11000795", EventKind::Npc, furniture_craftsman);

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, key, got) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::TalkedToFurnitureCrafter),
                pc.a_mask.test_flag(FGarden::GotGardenKey),
                pc.a_mask.test_flag(JJJRFlags::GotSmallHouse),
            )
        })?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToFurnitureCrafter, true))?;
            ctx.say(131, "Customer!$R;This must be your first visit, right?$R;$RI'm the top-class furniture craftsman$R;for Flying Garden items$R;If you like these things,$Rcome by often!$R;")?;
            if ctx.select("What would you like to do?", "", &["Buy Furniture", "Do Nothing"]).await? == 1 {
                ctx.open_shop_buy(155).await?;
            }
            return Ok(());
        }
        if key && !got && ctx.count_item(GARDEN_KEY)? >= 1 {
            ctx.say(131, "Wow, that's a 'Flying Garden Key'.$R;$RThat means you own a Flying Garden$R;So young, and already so capable!$R;When I was your age,$R;I was still wandering around aimlessly$R;Young people these days are amazing$R;$PSo this big brother$R;will give a gift to a capable little brother$R;$RIt's a gift,$R;but not just some trivial little thing$R;$PHaha, the gift I'm giving you$R;is one 'Cottage'!!$R;")?;
            if ctx.check_inventory(COTTAGE, 1)? {
                ctx.say(131, "A 'Cottage' is quite heavy, can you carry it?$R;")?;
                if ctx.select("What would you like to do?", "", &["Sort items first", "Receive the cottage"]).await? == 2 {
                    // security: the cottage is claimed once; a second dialog that waited on this menu gets nothing
                    if ctx.pc_mut(|pc| pc.a_mask.test_flag(JJJRFlags::GotSmallHouse))? {
                        return Ok(());
                    }
                    ctx.pc_mut(|pc| pc.a_mask.set_flag(JJJRFlags::GotSmallHouse, true))?;
                    // gift: one cottage per Flying Garden owner; GotSmallHouse is set with the give
                    ctx.give_item(COTTAGE, 1, 0, 0)?;
                    ctx.say(131, "For remodeling, demolition, or buying furniture$R;welcome to our shop!$R;")?;
                    ctx.play_sound(2040, false, 100, 50)?;
                    ctx.say(131, "Got 'Cottage'$R;")?;
                }
                return Ok(());
            }
            return ctx.say(131, "Go reduce your luggage and come back.$R;");
        }
        ctx.say(131, "Furniture, won't you take a look at the furniture?$R;Prices are the same as 20 years ago!$R;")?;
        if ctx.select("What would you like to do?", "", &["Buy Furniture", "Do Nothing"]).await? == 1 {
            ctx.open_shop_buy(155).await?;
        }
        Ok(())
    })
}

// ---- Fushigi Gang Fortress: Guild Merchant (11000063) ------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000063), Fushigi Gang Fortress (map 10054000): shop 132, bank, the Republic of Far East
/// warehouse for 100 gold and Token Jewels.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000063, "Script.M10054000.S11000063", EventKind::Npc, guild_merchant_fortress);

fn guild_merchant_fortress(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 132, 100, WarehousePlace::RepublicOfFarEast))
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

// ---- Fushigi Gang Fortress: Mystery Group Members (11000656-11000659) --------------------------------------------

/// Mystery Group Member (11000656), Fushigi Gang Fortress (map 10054000): guards the lookout.
pub const MEMBER_656: EventDef = event_def(11000656, "Script.M10054000.S11000656", EventKind::Npc, member_lookout);

/// Mystery Group Member (11000657), Fushigi Gang Fortress (map 10054000): guards the lookout.
pub const MEMBER_657: EventDef = event_def(11000657, "Script.M10054000.S11000657", EventKind::Npc, member_lookout);

fn member_lookout(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Don't interfere with the surveillance.$R;") })
}

/// Mystery Group Member (11000658), Fushigi Gang Fortress (map 10054000): warns against trouble inside.
pub const MEMBER_658: EventDef = event_def(11000658, "Script.M10054000.S11000658", EventKind::Npc, member_658);

fn member_658(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Don't cause trouble inside.$R;") })
}

/// Mystery Group Member (11000659), Fushigi Gang Fortress (map 10054000): greets visitors at the headquarters.
pub const MEMBER_659: EventDef = event_def(11000659, "Script.M10054000.S11000659", EventKind::Npc, member_659);

fn member_659(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the headquarters of the Mystery Gang.$R;Once you come in... you're done for! Heh heh heh...$R;")
    })
}

// ---- Fushigi Gang Fortress: Revival Warrior (11000667) -----------------------------------------------------------

const WARRIOR_TITLE: &str = "Resurrection Warrior";
const WARRIOR_MAP: u32 = 10054000;
/// Where the save point lands: drawn once per server run, x in 186..=187 and y in 135..=139.
static WARRIOR_POS: OnceLock<(u8, u8)> = OnceLock::new();
/// The Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// Revival Warrior (11000667), Fushigi Gang Fortress (map 10054000): sets the save point and registers the spot as a
/// Warp Key E destination.
pub const REVIVAL_WARRIOR: EventDef = event_def(11000667, "Script.M10063100.S11000667", EventKind::Npc, revival_warrior);

fn revival_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_POS.get() {
            Some(&p) => p,
            None => {
                let p = (ctx.random(186, 187)? as u8, ctx.random(135, 139)? as u8);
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

// ---- Fushigi Gang Fortress: Trash Cans (12000116, 12000117) ------------------------------------------------------

const WHISKERS: u32 = 10035610;

/// Trash Can (12000116), Fushigi Gang Fortress (map 10054000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_116: EventDef = event_def(12000116, "Script.M10054000.S12000116", EventKind::Npc, trash_can);

/// Trash Can (12000117), Fushigi Gang Fortress (map 10054000): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_117: EventDef = event_def(12000117, "Script.M10054000.S12000117", EventKind::Npc, trash_can);

/// The NPC trade window of this trash can; whatever the player hands over is destroyed.
async fn discard(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = npc_name(ctx.event_id);
    ctx.npc_trade(&name).await?;
    Ok(())
}

fn trash_can(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (used, momo, quest1, quest2) = ctx.pc_mut(|pc| {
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
            return first_use(ctx).await;
        }
        if momo {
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
        if quest1 {
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::MomokoQuestStarted, true))?;
            ctx.say_npc_t(0, 65535, "Meow!$R;", " ")?;
            ctx.say_npc_t(0, 65535, "...?!$R;", " ")?;
            return ctx.say_npc_t(0, 65535, "Where is that crying coming from...?$R;", " ");
        }
        if quest2 && ctx.random(1, 100)? < 10 && ctx.check_inventory(WHISKERS, 1)? {
            ctx.say_npc_t(0, 65535, "...?$R;", " ")?;
            ctx.say_npc_t(0, 65535, "What was that flash...?$R;", " ")?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the whiskers come once; GotUnknownWhiskers is set with the give and blocks this branch
            ctx.give_item(WHISKERS, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_01::GotUnknownWhiskers, true))?;
            ctx.say_npc_t(0, 65535, "Obtained 'Whiskers of Unknown Object'!$R;", " ")?;
        }
        ctx.pc_mut(|pc| pc.c_int["Disposition"] += 1)?;
        discard(ctx).await
    })
}

async fn first_use(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::UsedTrashCan, true))?;
    ctx.say_npc_t(0, 65535, "This is the 'trash bin'.$R;To keep this world clean,$R;please throw trash into the bin.$R;$RGod is watching over you anytime, anywhere.$R;", " ")?;
    match ctx.select("Would you like to see the instructions?", "", &["View", "Skip"]).await? {
        1 => {
            ctx.say_npc_t(0, 65535, "You can throw anything into the trash bin.$R;$REven special items that normally cannot be discarded$R;can be thrown into the trash bin.$R;$PDiscarded items$R;can NEVER be recovered.$R;$RBe careful when discarding items!$R;$PIf you consider it trash,$R;even if it was originally expensive,$R;it's just trash.$R;$PTrash can be thrown away through the trade window.$R;$PDrag the items you want to discard to the trade window,$R;press 'Confirm' and 'Trade'.$R;", " ")?;
            discard(ctx).await
        }
        2 => discard(ctx).await,
        _ => Ok(()),
    }
}

// ---- Fushigi Gang Headquarters: Officer Bru (11000768) -----------------------------------------------------------

pub const MEDICINE: u32 = 10000306;
pub const RIDDLE_MASK: u32 = 50025080;
/// The Mystery Gang masks that mark a comrade.
const GANG_MASKS: [u32; 2] = [50025000, 50026800];
const COUNTING_ON_YOU: &str = "Then I'm counting on you$R;$RBe sure to deliver it to Yoko on Saint Maiden Island$R;";
const TOO_HEAVY: &str = "But your luggage seems too heavy$R;That won't do$R;";
const JOIN_TALK: &str = "Heh heh,$R;Looks like you know a thing or two about our Mystery Gang,$R;So, would you like to take part in our activities?$R;";
const GANG_SPEECH: &str = "We are the Mystery Gang who love freedom$R;$RWe must not be bound by anything!$R;Rules are made to be broken!$R;$RThat is the meaning of the Mystery Gang's existence!$R;$PPerhaps you know about 'The Promise with the Ancient People'?$R;$RWhat is it?$R;It states that the sea is the realm of the merfolk$R;and that we cannot enter it$R;$PBecause of this promise,$R;this world has lost the habit of going to the sea$R;so boats are not used$R;we cannot swim freely in the sea$R;and there are no women in swimsuits either$R;$PSo we have decided to break that promise$R;We can definitely do it$R;$PBut......$R;$PThe problem is$R;someone broke that promise even before us$R;$RThey are the 'Pirates of Hell'$R;$PUgh... those pirate scum$R;$RAbsolutely unforgivable! Absolutely unforgivable!$R;How dare they break the promise before us$R;It's so infuriating!$R;$PSo we$R;are fighting the pirates to take over the sea$R;$PSo we hope you can help us in the fight$R;$RAs for the details$R;we'll talk about it once you accept the quest!$R;";

/// Officer Bru (11000768), Fushigi Gang Headquarters (map 30131001): sends the PC with medicine to Yoko, swaps the
/// returned Mystery Gang Mask for more medicine, and runs quest counter 27 for gang members.
pub const OFFICER_BRU: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        not_enough_quest_point: "Huh?$R;$RYour quest points seem insufficient$R;Sorry, could you come back tomorrow?$R;",
        quest_failed: "Failed? Boohoo......$R;",
        quest_completed: "Well done!$R;Looks like you have real talent.$R;",
        quest_canceled: "Cancel? Boo hoo!$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000768, "Script.M30131001.S11000768", EventKind::Npc, officer_bru)
};

fn officer_bru(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        let (handed, delivering_mask, got_mask, medicine_handed, delivering_medicine) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(MZTYSFlags::RiddleMaskHandedOver),
                c.test_flag(MZTYSFlags::DeliveringRiddleMask),
                c.test_flag(MZTYSFlags::GotRiddleMask),
                c.test_flag(MZTYSFlags::MedicineHandedOver),
                c.test_flag(MZTYSFlags::DeliveringMedicine),
            )
        })?;
        if !handed {
            if delivering_mask {
                return medicine_reminder(ctx);
            }
            if got_mask {
                // security: the mask is taken and the medicine given in one step; without the mask nothing happens
                if !ctx.exchange(&[(RIDDLE_MASK, 1)], &[(MEDICINE, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::DeliveringRiddleMask, true))?;
                return ctx.say(131, "Ah, this is it$R;My 'Mystery Gang Mask'!!$R;Thank goodness I have it back, this is great.$R;$RNow I don't have to worry about it being broken$R;I can go out now$R;$PSince I was worried about meeting pirates$R;without a mask$R;I haven't dared to go out$R;$POh right, don't I need to deliver another batch of medicine to Yoko?$R;$RYoko is a very important person to me$R;If she doesn't stay healthy, that would be a big problem!$R;");
            }
            if medicine_handed {
                return ctx.say(131, "You already delivered it for me?$R;Thank you so much$R;$RSo, did Yoko send anything back for me?$R;$PWhat... nothing?$R;$RThen I'm sorry, but could you$R;go back to where Yoko is and ask again$R;if there's anything for me?$R;");
            }
            if delivering_medicine {
                return medicine_reminder(ctx);
            }
            ctx.say(131, "Ah, what should I do?$R;Yoko is having health problems again$R;$PAnd now that thing is also gone$R;$RIf that breaks,$R;what am I going to do?$R;$POh, it's you, thank goodness!$R;$RCould you take this medicine$R;and deliver it to Yoko on Saint Maiden Island?$R;$PSince I can't go out right now$R;$RPlease$R;")?;
            if ctx.select("What to do?", "", &["Do it", "Don't"]).await? == 1 {
                ctx.say(131, "You'll really deliver it to her, right$R;What a fine fellow$R;$RIn this dangerous world$R;I still get to meet a good person like you$R;Thank you$R;")?;
                // security: a second dialog that waited on this menu does not hand out another medicine
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(MZTYSFlags::DeliveringMedicine))? {
                    return Ok(());
                }
                if ctx.check_inventory(MEDICINE, 1)? {
                    // gift: the errand medicine; DeliveringMedicine is set with the give and blocks this branch
                    ctx.give_item(MEDICINE, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::DeliveringMedicine, true))?;
                    return ctx.say(131, COUNTING_ON_YOU);
                }
                ctx.say(131, TOO_HEAVY)?;
            }
            return Ok(());
        }

        let head = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).map(|i| i.id))?;
        if head.is_some_and(|id| GANG_MASKS.contains(&id)) {
            if ctx.random(1, 2)? == 1 {
                return ctx.say(131, "Are you here to see the leader?$R;$RThe leader isn't here right now$R;He went out on patrol with the other officers$R;");
            }
            return ctx.say(131, "Comrade!$R;You came at the right time, come on in and rest!$R;");
        }
        ctx.say(131, "Heh heh$R;$RWearing mysterious masks$R;and living by their convictions, that's the Mystery Gang$R;$RI'm Bourou, an officer of the Mystery Gang.$R;")?;

        let (asked1, asked2) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(MZTYSFlags::AskedMystery1), pc.c_mask.test_flag(MZTYSFlags::AskedMystery2))
        })?;
        if asked2 {
            return quest_menu(ctx).await;
        }
        if asked1 {
            return join_offer(ctx).await;
        }
        ctx.say(131, "Coming here$R;does that mean you also want to join the Mystery Gang?$R;")?;
        if ctx.select("Want to join the Mystery Gang?", "", &["Don't want to join", "Want to join"]).await? != 2 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.level())? <= 63 {
            return ctx.say(131, "Sorry, you should go back$R;The Mystery Gang screens members by ability$R;We don't need the weak$R;");
        }
        ctx.say(131, "Sorry, you can't join the gang$R;$RTo join the Mystery Gang, one must pass$R;strict rules and exams, plus bloodline,$R;political reasons, connections, money......$R;$PAnyway, there are many conditions, so no go!!$R;$PBut I want to know$R;do you really know what kind of group$R;the Mystery Gang is?$R;")?;
        match ctx.select("Do you know?", "", &["I know", "I don't know"]).await? {
            1 => {
                ctx.show_effect_on(11000768, 4520)?;
                ctx.wait(2000)?;
                ctx.say(131, "What?$R;What's going on? Has there been a leak?$R;Impossible, right?$R;")
            }
            2 => join_offer(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The lost-medicine check while the errand runs: a replacement when the PC holds none, then the way to the island.
fn medicine_reminder(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(MEDICINE)? == 0 {
        ctx.say(131, "What? You lost the medicine?$R;Such a clumsy fellow$R;Here you go, don't lose it this time$R;")?;
        if ctx.check_inventory(MEDICINE, 1)? {
            // gift: a replacement only while the PC holds no medicine, so at most one is held
            ctx.give_item(MEDICINE, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::DeliveringMedicine, true))?;
            return ctx.say(131, COUNTING_ON_YOU);
        }
        ctx.say(131, TOO_HEAVY)?;
    }
    ctx.say(131, "What's the matter? To get to Saint Maiden Island$R;you can use the secret passage over there$R;$RPlease$R;")
}

/// The invitation once the PC admits not knowing the gang; joining opens the quest menu.
async fn join_offer(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::AskedMystery1, true))?;
    ctx.say(131, JOIN_TALK)?;
    if ctx.select("Want to join?", "", &["Join", "Don't join"]).await? == 1 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(MZTYSFlags::AskedMystery2, true))?;
        ctx.say(131, GANG_SPEECH)?;
        return quest_menu(ctx).await;
    }
    Ok(())
}

/// Quest counter 27 and the briefing for the gang's quests.
async fn quest_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("What is it?", "", &["Quest Counter", "Do Nothing"]).await? != 1 {
        return Ok(());
    }
    ctx.handle_quest(27).await?;
    let Some(quest) = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| q.id))? else {
        return Ok(());
    };
    if quest == 10031400 || quest == 10031401 {
        ctx.say(131, "To the northeast of this fortress$R;there's an island called Neutral Island$R;$RIn order to claim that island$R;we need you to clear out the monsters there$R;$PBut the pirates$R;seem to have their eyes on that island too$R;$RIf you spot those guys$R;be sure to teach them a good lesson!$R;")?;
    }
    if quest == 10031402 || quest == 10031403 {
        ctx.say(131, "To the northwest of this fortress$R;there's an island called Pirate Island$R;It's the island of our sworn enemies$R;$RGo to those guys' territory$R;give them a beating and come back!!$R;")?;
    }
    if quest == 10031404 {
        ctx.say(131, "Those fellows occasionally drop 'Blood Plates'$R;$RThat's the pirates' oath certificate$R;Just like our Mystery Gang's mask$R;$PObviously, this is very important to those fellows$R;Go and snatch it back!$R;$RPlease$R;")?;
    }
    ctx.say(131, "Then I'm counting on you$R;Use the secret road inside!$R;")
}

// ---- Magic Guild Headquarters Lobby (30163000) -------------------------------------------------------------------

const STAR_BERET: u32 = 50024100;

/// Boy Apprentice (11000234), Magic Guild Headquarters Lobby (map 30163000): points the Halloween quest to the
/// Barrier-Breaking Stone and talks about hidden rooms.
pub const BOY_APPRENTICE: EventDef = event_def(11000234, "Script.M30163000.S11000234", EventKind::Npc, boy_apprentice);

fn boy_apprentice(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::SentToApprentice))? {
            ctx.say_t(131, "A small room?$R;$RYes, indeed$R;There's one in this Magic Guild Headquarters.$R;$PNormally you can go there$R;via that warp,$R;but right now you can't.$R;$PWhy, you ask?$R;I don't know exactly, but it seems$R;a barrier was put up a while ago.$R;$RDo you want to get inside?$R;I don't think that's possible, is it?$R;$PIf you had a 'Barrier-Breaking Stone'$R;to break the barrier, that would do it.$R;$RBut, naturally, I don't have one$R;lying around like that.$R;$PAbout the Barrier-Breaking Stone,$R;you might find out by asking the magic shop$R;in town.$R;", "Apprentice Boy")?;
            return ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Wsj::BoundaryStone, true);
                pc.c_mask.set_flag(Wsj::SentToApprentice, false);
            });
        }
        if ctx.count_item(STAR_BERET)? >= 1 {
            return ctx.say(131, "Bought a 'Star Beret'?$R;Star berets are nice$R;$RI like red$R;Last time in Norton I asked the tailor lady$R;$Rto dye it for me$R;$PThat lady?$R;She said she wanted to go back to nature$R;and I don't know where she moved to$R;$RI wonder how she's doing$R;");
        }
        let (job, level) = ctx.pc_mut(|pc| (pc.job, pc.level()))?;
        let caster = [
            PcJob::WIZARD,
            PcJob::SORCERER,
            PcJob::SAGE,
            PcJob::SHAMAN,
            PcJob::ELEMENTER,
            PcJob::ENCHANTER,
            PcJob::VATES,
            PcJob::DRUID,
            PcJob::BARD,
            PcJob::WARLOCK,
            PcJob::GAMBLER,
            PcJob::NECROMANCER,
        ]
        .contains(&job);
        if caster {
            if level > 39 {
                return ctx.say(131, "This Magic Guild here$R;has many hidden rooms$R;$PBut they're under magic,$R;so a low-level mage like me$R;can't see them$R;$PMaybe you can see them$R;and find that room.$R;");
            }
            return ctx.say(131, "This Magic Guild here,$R;has many hidden rooms$R;But they're under magic,$R;so a low-level person like me$R;can't see them$R;$PYou probably can't see them either.$R;");
        }
        ctx.say(131, "......$R;I'm meditating, don't bother me$R;")
    })
}

/// Girl Apprentice (11000235), Magic Guild Headquarters Lobby (map 30163000): asks for silence.
pub const GIRL_APPRENTICE: EventDef =
    event_def(11000235, "Script.M30163000.S11000235", EventKind::Npc, girl_apprentice);

fn girl_apprentice(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Shh! Don't run around$R;This is the Magic Guild Headquarters lobby$R;$RTwo requests: first, silence; second, also silence$R;")
    })
}

/// Mirror of Oblivion (12001088), Magic Guild Headquarters Lobby (map 30163000): nothing happens.
pub const MIRROR_OF_OBLIVION_1: EventDef = event_def(12001088, "Script.M30163000.S12001088", EventKind::Npc, nothing);

/// Mirror of Oblivion (12001089), Magic Guild Headquarters Lobby (map 30163000): nothing happens.
pub const MIRROR_OF_OBLIVION_2: EventDef = event_def(12001089, "Script.M30163000.S12001089", EventKind::Npc, nothing);

pub static EVENTS: &[EventDef] = &[
    CAFE_OWNER,
    WEAPON_SMITHY_CLERK,
    BLACK_MARKET_660,
    BLACK_MARKET_661,
    BLACK_MARKET_662,
    BLACK_MARKET_663,
    FURNITURE_CRAFTSMAN,
    GUILD_MERCHANT,
    MEMBER_656,
    MEMBER_657,
    MEMBER_658,
    MEMBER_659,
    REVIVAL_WARRIOR,
    TRASH_CAN_116,
    TRASH_CAN_117,
    OFFICER_BRU,
    BOY_APPRENTICE,
    GIRL_APPRENTICE,
    MIRROR_OF_OBLIVION_1,
    MIRROR_OF_OBLIVION_2,
];
