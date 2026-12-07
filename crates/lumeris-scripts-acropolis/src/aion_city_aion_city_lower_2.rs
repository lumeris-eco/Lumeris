//! Iron City lower town: the dispatch unit, food and stall shops, townsfolk, the Tonka flying garden craftsman, trash
//! cans and the welcome bunny on the lower floor, plus the shop guild merchant, the weapon shop and smithy clerks and the
//! great factory gatling gun.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{AYEFlags, FKTBJ, Tinyis_Land_01};

use crate::agopolis_city_downtown_6::TRASH_CAN_01 as TRASH_CAN;

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

// ---- Iron City Lower Floor: Dispatch Unit (11000546) -------------------------------------------------------------

const DISPATCH_TITLE: &str = "Want an introduction?";
const DISPATCH_MENU: [&str; 8] =
    ["Shop", "Tavern", "Appraisal", "Weapon Shop", "Smithy", "Antique Shop", "Next Page", "Forget it"];

/// Dispatch Unit (11000546), Iron City Lower Floor (map 10066000): introduces the shops and dungeons and points the
/// way with the navigation arrow.
pub const DISPATCH_UNIT: EventDef = event_def(11000546, "Script.M10066000.S11000546", EventKind::Npc, dispatch_unit);

fn dispatch_unit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "We are the Reception and Dispatch Squad.$R;We know all the news about this city.$R;")?;
        let mut selection = ctx.select(DISPATCH_TITLE, "", &DISPATCH_MENU).await?;
        loop {
            match selection {
                1 => return ctx.say(131, "The shop with the big entrance next door$R;is the weapon shop$R;"),
                2 => {
                    ctx.say(131, "Now introducing the tavern$R;$RFollow the arrow to reach the tavern$R;")?;
                    return ctx.navigate(135, 145);
                }
                3 => {
                    ctx.say(131, "Now introducing the appraisal shop$R;$RFollow the arrow to reach the appraisal shop$R;")?;
                    return ctx.navigate(139, 145);
                }
                4 => {
                    ctx.say(131, "Now introducing the weapon shop$R;$RFollow the arrow to reach the weapon shop$R;")?;
                    return ctx.navigate(122, 51);
                }
                5 => {
                    ctx.say(131, "Now introducing the smithy$R;$RFollow the arrow to reach the smithy$R;")?;
                    return ctx.navigate(135, 62);
                }
                6 => {
                    ctx.say(131, "Now introducing the antique shop$R;$RFollow the arrow to reach the antique shop$R;")?;
                    return ctx.navigate(139, 62);
                }
                7 => {
                    let opts = ["Steel Factory", "Great Factory", "Southern Dungeon", "Power Control Center", "Back"];
                    match ctx.select("Where do you want to go?", "", &opts).await? {
                        1 => {
                            ctx.say(131, "Now introducing the Steel Factory$R;There are two entrances, you can enter from either side$R;$RFollow the arrow to reach the Steel Factory$R;")?;
                            return ctx.navigate(155, 59);
                        }
                        2 => {
                            ctx.say(131, "Now introducing the Great Factory$R;There are two entrances, you can enter from either side$R;$RFollow the arrow to reach the Great Factory$R;")?;
                            return ctx.navigate(156, 148);
                        }
                        3 => {
                            ctx.say(131, "Now introducing the Southern Dungeon$R;There are two entrances, you can enter from either side$R;$RFollow the arrow to reach the Southern Dungeon$R;")?;
                            return ctx.navigate(200, 81);
                        }
                        4 => {
                            return ctx.say(131, "Sorry$R;Ordinary people$R;cannot enter the Power Control Center$R;");
                        }
                        _ => {}
                    }
                    selection = ctx.select(DISPATCH_TITLE, "", &DISPATCH_MENU).await?;
                }
                // "Forget it", and any answer outside the menu, ends the dialog instead of asking forever
                _ => return Ok(()),
            }
        }
    })
}

// ---- Iron City Lower Floor: shops ---------------------------------------------------------------------------------

/// Food Shop Granny (11000571), Iron City Lower Floor (map 10066000): food shop 17 and cooking.
pub const FOOD_SHOP_GRANNY: EventDef =
    event_def(11000571, "Script.M10066000.S11000571", EventKind::Npc, food_shop_granny);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Come on over!", "", &["Buy", "Sell", "Order Cuisine", "Talk", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            4 => ctx.say(131, "Vegetables taste better when cooked$R;$RI cook with a lot of care$R;Come visit often$R;"),
            _ => Ok(()),
        }
    })
}

/// Open Stall Merchant (11000572), Iron City Lower Floor (map 10066000): shop 7.
pub const OPEN_STALL_MERCHANT: EventDef =
    event_def(11000572, "Script.M10066000.S11000572", EventKind::Npc, open_stall_merchant);

fn open_stall_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome, what are you looking for?", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(7).await?,
            2 => ctx.open_shop_sell(7).await?,
            _ => {}
        }
        ctx.say(131, "Come again!$R;")
    })
}

// ---- Iron City Lower Floor: townsfolk -----------------------------------------------------------------------------

/// Gala (11000316), Iron City Lower Floor (map 10066000): one line of talk.
pub const GALA: EventDef = event_def(11000316, "Script.M10066000.S11000316", EventKind::Npc, gala);

fn gala(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "What kind of story will I get today?$R;") })
}

/// Juan (11000324), Iron City Lower Floor (map 10066000): one line of talk.
pub const JUAN: EventDef = event_def(11000324, "Script.M10066000.S11000324", EventKind::Npc, juan);

fn juan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "(I have to stop him)$R;") })
}

/// Large factory owner (11000555), Iron City Lower Floor (map 10066000): talks about the monsters.
pub const LARGE_FACTORY_OWNER: EventDef =
    event_def(11000555, "Script.M10066000.S11000555", EventKind::Npc, large_factory_owner);

fn large_factory_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Are you also here to fight monsters?$R;$PIf there were no monsters$R;$Rit'd be a lot more comfortable$R;")
    })
}

/// Lucretia (11000323), Iron City Lower Floor (map 10066000): a compliment that depends on the PC's gender.
pub const LUCRETIA: EventDef = event_def(11000323, "Script.M10066000.S11000323", EventKind::Npc, lucretia);

fn lucretia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Male {
            ctx.say(131, "Brother, you're so handsome.$R;")
        } else {
            ctx.say(131, "Sister, you're so beautiful~.$R;")
        }
    })
}

/// Pepe (11000311), Iron City Lower Floor (map 10066000): one line of talk.
pub const PEPE: EventDef = event_def(11000311, "Script.M10066000.S11000311", EventKind::Npc, pepe);

fn pepe(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is the Southern Dungeon$R;") })
}

/// Raul (11000315), Iron City Lower Floor (map 10066000): one line of talk.
pub const RAUL: EventDef = event_def(11000315, "Script.M10066000.S11000315", EventKind::Npc, raul);

fn raul(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Tell me something else$R;") })
}

/// Storyteller (11000314), Iron City Lower Floor (map 10066000): tells the children the legend of the Flame Phoenix.
pub const STORYTELLER: EventDef = event_def(11000314, "Script.M10066000.S11000314", EventKind::Npc, storyteller);

fn storyteller(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Come, dear children$R;What story do you want to hear?$R;")?;
        ctx.say_npc(11000318, 131, "A story with a princess?$R;")?;
        ctx.say_npc(11000315, 131, "That's boring$R;Tell us the kind about defeating monsters$R;an exciting story$R;")?;
        ctx.say(131, "What story shall I tell$R;")?;
        if ctx.select("What story to hear?", "", &["Legend of the Flame Phoenix", "Don't listen"]).await? == 1 {
            ctx.say_npc(11000314, 131, "There is one whose form looks like a Flame Phoenix$R but is not a Flame Phoenix.$R;Whoever obtains his wings can open$R;$Rthe path of the Flame Phoenix.$R;$PThis is the legend of the Flame Phoenix$R;passed down from ancient times$R;")?;
        }
        Ok(())
    })
}

/// Timid Adventurer (11000312), Iron City Lower Floor (map 10066000): one line of talk.
pub const TIMID_ADVENTURER: EventDef =
    event_def(11000312, "Script.M10066000.S11000312", EventKind::Npc, timid_adventurer);

fn timid_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Ah, are you going in?$R;") })
}

/// Tom (11000317), Iron City Lower Floor (map 10066000): one line of talk.
pub const TOM: EventDef = event_def(11000317, "Script.M10066000.S11000317", EventKind::Npc, tom);

fn tom(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Tell more nice stories$R;") })
}

// ---- Iron City Lower Floor: Tonka Flying Garden Craftsman (11000802) ----------------------------------------------

pub const GARDEN_BASE: u32 = 10027300;
pub const GARDEN_WINCH: u32 = 10028200;
pub const STEERING_WHEEL: u32 = 10028900;
pub const CATALYST: u32 = 10027600;
pub const GARDEN_ENGINE: u32 = 10027900;

/// One flying garden part of the daily handout: its claim flag, item and the two lines said on receipt.
struct Part {
    flag: FKTBJ,
    item: u32,
    shown: &'static str,
    received: &'static str,
}

const BASE: Part = Part {
    flag: FKTBJ::GotGardenBase,
    item: GARDEN_BASE,
    shown: "Take a look! It's the 'Flying Garden Base'!$R;$RThis is the important part that becomes the Flying Garden's hull!$R;",
    received: "Received 'Flying Garden Base'!$R;",
};
const WINCH: Part = Part {
    flag: FKTBJ::GotGardenGear,
    item: GARDEN_WINCH,
    shown: "Take a look! It's the 'Flying Garden Winch'!$R;$RThis is an important part$R that connects the rotor sail to the engine!$R;",
    received: "Received 'Flying Garden Winch'!$R;",
};
const WHEEL: Part = Part {
    flag: FKTBJ::GotHelm,
    item: STEERING_WHEEL,
    shown: "Take a look! It's the 'Steering Wheel'!$R;$RThis is the part that adjusts the Flying Garden$R Of course the control panel is also equipped with auto-navigation$R An important part!$R;",
    received: "Received 'Steering Wheel'!$R;",
};
const CATALYST_PART: Part = Part {
    flag: FKTBJ::GotCatalyst,
    item: CATALYST,
    shown: "Take a look! It's the 'Catalyst'!$R;$RThis converts steam exhausted from the engine back$R It's the part that makes the engine semi-permanently usable$R;",
    received: "Received 'Catalyst'!$R;",
};
const ENGINE: Part = Part {
    flag: FKTBJ::GotGardenEngine,
    item: GARDEN_ENGINE,
    shown: "Take a look! This is the 'Flying Garden Engine'!$R;$RIt uses compressed hydrogen as fuel$R An excavated relic from the Mechanical Era!$R;",
    received: "Received 'Flying Garden Engine'!$R;",
};

/// Tonka Flying Garden Craftsman (11000802), Iron City Lower Floor (map 10066000): hands out one flying garden part a
/// day by weekday (Monday to Friday) to PCs above level 29 with more than 9 fame; a GM picks the part.
pub const TONKA_CRAFTSMAN: EventDef =
    event_def(11000802, "Script.M10066000.S11000802", EventKind::Npc, tonka_craftsman);

fn tonka_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (allowed, level, fame) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(AYEFlags::ClaimAllowed), pc.level(), pc.fame()))?;
        if !allowed {
            ctx.say(121, "Hello! I'm a 'Flying Garden Master',$R a Flying Garden artisan from Tonka$R;$PIt seems aviation rules have been improved this time$R Look at how peaceful Acronia is now$R It should be expected$R;$PSo for the spread of the Flying Garden$R I was dispatched here from Tonka$R;")?;
            if level > 29 && fame > 9 {
                ctx.say(121, "Right now$R I'm distributing Flying Garden parts to everyone!$R Free of charge, of course!$R;$PFlying Garden parts are precious$R but heavy and hard to move$R so distribution will be a bit slow$R If you want some, please observe order$R;$PHmm? Why is it free?$R;$RWell! Let me say this first$R All Flying Gardens must use Tonka as their home base$R;$PThis is to prevent people from secretly building Flying Gardens$R without registering in Tonka$R;$ROf course equipping or modifying Flying Gardens involves profit$R so think it over carefully$R;$PWe distribute stocked parts once a day$R so come back every day!$R;$PAlso, not all parts are given out$R because shipping fees are too expensive!$R;$RThings that can be easily made on this continent$P just make them yourself$R;")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::ClaimAllowed, true))?;
            } else {
                return ctx.say(121, "Hmm...$R;$RFor more in-depth news,$R wait until you become stronger$R then I'll tell you$R;");
            }
        }
        ctx.say(121, "Need Flying Garden parts?$R;$RAh! Because the parts are heavy$R you might not be able to move after receiving them$R so reduce your inventory before coming back$R;")?;
        if ctx.select("Receive Flying Garden parts?", "", &["Receive", "Decline"]).await? != 1 {
            return Ok(());
        }
        if gm_level(ctx)? >= 100 {
            let opts = ["Week 1", "Week 2", "Week 3", "Week 4", "Week 5", "Cancel"];
            let part = match ctx.select("Admin Mode (Debugging - Caution!)", "", &opts).await? {
                1 => &BASE,
                2 => &WINCH,
                3 => &WHEEL,
                4 => &CATALYST_PART,
                5 => &ENGINE,
                _ => return Ok(()),
            };
            return claim_part(ctx, part);
        }
        // weekday 0 = Sunday; the weekend hands out nothing
        let part = match today("%w").as_str() {
            "1" => &WINCH,
            "2" => &WHEEL,
            "3" => &CATALYST_PART,
            "4" => &ENGINE,
            "5" => &BASE,
            _ => return Ok(()),
        };
        claim_part(ctx, part)
    })
}

/// Hands out `part` once, while its claim flag is clear and the bag has room.
fn claim_part(ctx: &mut ScriptCtx, part: &Part) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.a_mask.test_flag(part.flag))? {
        return ctx.say(121, "Hmm?$R Today's distribution to you, has it all been delivered?$R;");
    }
    if !ctx.check_inventory(part.item, 1)? {
        return ctx.say(121, "Your inventory looks full!$R Reduce your inventory and come back!$R;");
    }
    // gift: one part per claim flag; the flag set right after the give blocks a second claim
    ctx.give_item(part.item, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.a_mask.set_flag(part.flag, true))?;
    ctx.say(121, part.shown)?;
    ctx.say(135, part.received)
}

// ---- Iron City Lower Floor: Trash Cans (12000096-12000109) --------------------------------------------------------

/// Trash Can (12000096), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_01: EventDef =
    event_def(12000096, "Script.M10066000.S12000096", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000097), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_02: EventDef =
    event_def(12000097, "Script.M10066000.S12000097", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000098), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_03: EventDef =
    event_def(12000098, "Script.M10066000.S12000098", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000099), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_04: EventDef =
    event_def(12000099, "Script.M10066000.S12000099", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000100), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_05: EventDef =
    event_def(12000100, "Script.M10066000.S12000100", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000101), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_06: EventDef =
    event_def(12000101, "Script.M10066000.S12000101", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000102), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_07: EventDef =
    event_def(12000102, "Script.M10066000.S12000102", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000103), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_08: EventDef =
    event_def(12000103, "Script.M10066000.S12000103", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000104), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_09: EventDef =
    event_def(12000104, "Script.M10066000.S12000104", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000105), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_10: EventDef =
    event_def(12000105, "Script.M10066000.S12000105", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000106), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_11: EventDef =
    event_def(12000106, "Script.M10066000.S12000106", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000107), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_12: EventDef =
    event_def(12000107, "Script.M10066000.S12000107", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000108), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_13: EventDef =
    event_def(12000108, "Script.M10066000.S12000108", EventKind::Npc, TRASH_CAN.on_event);
/// Trash Can (12000109), Iron City Lower Floor (map 10066000): takes any item as trash.
pub const TRASH_CAN_14: EventDef =
    event_def(12000109, "Script.M10066000.S12000109", EventKind::Npc, TRASH_CAN.on_event);

// ---- Iron City Lower Floor: Welcome Bunny (11001900) --------------------------------------------------------------

pub const RAINBOW_KEY: u32 = 10022953;
const ECO_CITY_MAP: u32 = 11027000;

/// Welcome Bunny (11001900), Iron City Lower Floor (map 10066000): takes a Rainbow Key from a PC who has been to ECO
/// City and sends it back there; a GM goes for free.
pub const WELCOME_BUNNY: EventDef = event_def(11001900, "Script.M10066000.S11001900", EventKind::Npc, welcome_bunny);

fn welcome_bunny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            if ctx.select("Go to ECO City?", "", &["Go", "Don't go"]).await? == 1 {
                return bunny_warp(ctx);
            }
            return Ok(());
        }
        ctx.say_npc_t(0, 131, "...rainbow...key...$R;Dream...gate...open...key...$R;", "Welcome Bunny")?;
        let ready = ctx.count_item(RAINBOW_KEY)? >= 1
            && ctx.pc_mut(|pc| pc.c_mask.test_flag(Tinyis_Land_01::VisitedEcoTown))?;
        if ready && ctx.select("What to do?", "", &["Nothing", "Give him the 'Rainbow Key'"]).await? == 2 {
            ctx.take_item(RAINBOW_KEY, 1)?;
            ctx.say_npc_t(0, 0, "Gave the 'Rainbow Key' to the bunny!$R;", " ")?;
            return bunny_warp(ctx);
        }
        Ok(())
    })
}

/// The bunnies (11001894-11001902) dance, then the PC is sent to ECO City.
fn bunny_warp(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)?;
    for npc in 11001894..=11001902 {
        ctx.npc_motion_ex(npc, 364, false, 10)?;
    }
    ctx.wait(990)?;
    ctx.show_effect(4011)?;
    ctx.wait(990)?;
    ctx.warp(ECO_CITY_MAP, 252, 7)
}

// ---- Iron City Shop: Guild Merchant (11000065) --------------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";
pub use lumeris_scripts::bases::TOKEN_JEWEL;

/// Guild Merchant (11000065), Iron City Shop (map 30060004): shop 94, bank, warehouse for 100 gold and Token Jewels.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000065, "Script.M30060004.S11000065", EventKind::Npc, guild_merchant_iron_south);

fn guild_merchant_iron_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 94, 100, WarehousePlace::FederalOfIronSouth))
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

// ---- Iron City Weapon Shop: Weapon Shop Clerk (11000276) ----------------------------------------------------------

/// Weapon Shop Clerk (11000276), Iron City Weapon Shop (map 30012002): weapon shop 90; miners also see special shop 91.
pub const WEAPON_SHOP_CLERK: EventDef =
    event_def(11000276, "Script.M30012002.S11000276", EventKind::Npc, weapon_shop_clerk);

fn weapon_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let job = ctx.pc_mut(|pc| pc.job)?;
        if matches!(job, PcJob::TATARABE | PcJob::BLACKSMITH | PcJob::MACHINERY) {
            ctx.say(131, "Oh, so you're a miner.$R;$RMiners often have such pitiable backgrounds$R;Let me show you some special weapons$R;you can't get elsewhere.$R;")?;
            if ctx.select("Welcome!", "", &["Take a look", "Show me regular weapons"]).await? == 1 {
                return ctx.open_shop_buy(91).await;
            }
        }
        match ctx.select("We have lots of fine weapons!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(90).await,
            2 => ctx.open_shop_sell(90).await,
            _ => Ok(()),
        }
    })
}

// ---- Iron City Gambling Den: Weapon Smithy Clerk (11000277) -------------------------------------------------------

pub const FLAME_IRON: u32 = 10015701;
pub const DEMON_IRON: u32 = 10015702;
pub const MIRROR_IRON: u32 = 10015800;
pub const FLAME_BODY_ARMOR: u32 = 60001900;
const FLAME_HELMET: u32 = 50021700;
const FLAME_SHOES: u32 = 50061100;
const FLAME_BOOTS: u32 = 50010600;
pub const DEMON_ARMOR: u32 = 60002000;
pub const MIRROR_ARMOR: u32 = 60002200;

/// Weapon Smithy Clerk (11000277), Iron City Gambling Den (map 30013001): forges armor from 10 rare metals and opens
/// the weapon, armor, metal and arrow crafting.
pub const WEAPON_SMITHY_CLERK: EventDef =
    event_def(11000277, "Script.M30013001.S11000277", EventKind::Npc, weapon_smithy_clerk);

fn weapon_smithy_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(FLAME_IRON)? >= 1 && ctx.count_item(DEMON_IRON)? >= 1 && ctx.count_item(MIRROR_IRON)? >= 1 {
            ctx.say(131, "Hehe,$R;these are very rare metals.$R;With ten of them I can craft something$R;Want me to make it?$R;")?;
            let opts = ["Forge Flame Iron", "Forge Demon Iron", "Forge Mirror Iron", "Forget it"];
            match ctx.select("Want me to make it?", "", &opts).await? {
                1 => {
                    if ctx.count_item(FLAME_IRON)? >= 10 {
                        let parts = ["Body Armor", "Helmet", "Shoes", "Boots", "Forget it"];
                        return match ctx.select("Which armor part?", "", &parts).await? {
                            1 => forge(ctx, FLAME_IRON, FLAME_BODY_ARMOR),
                            2 => forge(ctx, FLAME_IRON, FLAME_HELMET),
                            3 => forge(ctx, FLAME_IRON, FLAME_SHOES),
                            4 => forge(ctx, FLAME_IRON, FLAME_BOOTS),
                            _ => Ok(()),
                        };
                    }
                    return ctx.say(131, "To make armor, I need 10 'Flame Iron'.$R;$R'Flame Iron' can be obtained in the Southern Dungeon,$R;it's very precious metal.$R;");
                }
                2 => {
                    if ctx.count_item(DEMON_IRON)? >= 10 {
                        return forge(ctx, DEMON_IRON, DEMON_ARMOR);
                    }
                    return ctx.say(131, "To make armor, I need 10 'Demon Iron'.$R;$R'Demon Iron' can be obtained in the Southern Dungeon,$R;it's very precious metal.$R;");
                }
                3 => {
                    if ctx.count_item(MIRROR_IRON)? >= 10 {
                        return forge(ctx, MIRROR_IRON, MIRROR_ARMOR);
                    }
                    return ctx.say(131, "To make armor, I need 10 'Mirror Iron'.$R;$R'Mirror Iron' can be obtained in the Southern Dungeon,$R;it's very precious metal.$R;");
                }
                // "Forget it" goes on to the regular smithy talk
                _ => {}
            }
        }
        ctx.say(131, "This is the smithy$R;the shop is small, but very capable.$R;")?;
        if ctx.select("What will you do?", "", &["Order Weapon", "Do Nothing"]).await? == 2 {
            return Ok(());
        }
        let opts = ["Forge Weapon", "Forge Armor", "Refine Metal", "Forge 'Arrows'", "Don't forge"];
        match ctx.select("What will you do?", "", &opts).await? {
            1 => match ctx.select("What do you want to make?", "", &["Make Weapon", "Make Magic Wand", "Make Bow", "Cancel"]).await? {
                1 => ctx.synthese(2010, 10, false).await,
                2 => ctx.synthese(2021, 5, false).await,
                3 => ctx.synthese(2034, 5, false).await,
                _ => Ok(()),
            },
            2 => ctx.synthese(2017, 5, false).await,
            3 => ctx.synthese(2051, 3, false).await,
            4 => ctx.synthese(2035, 5, false).await,
            _ => Ok(()),
        }
    })
}

/// Trades 10 of `metal` for one `armor`, then plays the forging.
fn forge(ctx: &mut ScriptCtx, metal: u32, armor: u32) -> ScriptResult {
    if !ctx.check_inventory(armor, 1)? {
        return ctx.say(131, "Really!$R;$RYour inventory is too full, organize it and come back!$R;");
    }
    // security: the metal is counted again after the menus and taken in the same step as the armor is given; a
    // short stack gets nothing
    if !ctx.exchange(&[(metal, 10)], &[(armor, 1)])? {
        return Ok(());
    }
    ctx.wait(1000)?;
    ctx.play_sound(2216, false, 100, 50)?;
    ctx.play_sound(2216, false, 100, 50)?;
    ctx.play_sound(2216, false, 100, 50)?;
    ctx.wait(1000)?;
    ctx.say(131, "There, all done!$R;")
}

// ---- great factory lobby: Gatling Gun (11001201) ------------------------------------------------------------------

/// Gatling Gun (11001201), great factory lobby (map 30081000): describes the company's modified gatling gun.
pub const GATLING_GUN: EventDef = event_def(11001201, "Script.M30081000.S11001201", EventKind::Npc, gatling_gun);

fn gatling_gun(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the 'Gatling Gun' modified by our company$R;$RIf you own a Gatling gun,$R try modifying it!$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    DISPATCH_UNIT,
    FOOD_SHOP_GRANNY,
    GALA,
    JUAN,
    LARGE_FACTORY_OWNER,
    LUCRETIA,
    OPEN_STALL_MERCHANT,
    PEPE,
    RAUL,
    STORYTELLER,
    TIMID_ADVENTURER,
    TOM,
    TONKA_CRAFTSMAN,
    TRASH_CAN_01,
    TRASH_CAN_02,
    TRASH_CAN_03,
    TRASH_CAN_04,
    TRASH_CAN_05,
    TRASH_CAN_06,
    TRASH_CAN_07,
    TRASH_CAN_08,
    TRASH_CAN_09,
    TRASH_CAN_10,
    TRASH_CAN_11,
    TRASH_CAN_12,
    TRASH_CAN_13,
    TRASH_CAN_14,
    WELCOME_BUNNY,
    GUILD_MERCHANT,
    WEAPON_SHOP_CLERK,
    WEAPON_SMITHY_CLERK,
    GATLING_GUN,
];
