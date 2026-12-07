//! Tonka Island: the Flying Garden Megafactory (Master Selena, Master Tia, Master Yue'er), the townsfolk, the pet
//! doctor, the pharmacy, the recycle device, the revival warrior and Lita's assistant.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcGender;
use lumeris_db::item::{ContainerType, EquipSlot};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{FGarden, Neko_05};

use crate::aion_city_aion_city_upper_1::RECYCLE_DEVICE as RECYCLE;

const TONKA_MAP: u32 = 10062000;

// ---- Tonka Island: Master Selena (11001026) -------------------------------------------------------------------------

const SELENA: u32 = 11001026;
const DECK: u32 = 10029100;
const TURBINE: u32 = 10027750;
const WHISTLE: u32 = 10018600;
const SAIL: u32 = 10028700;
const LARGE_SAIL: u32 = 10028800;
const IRON_PLATE: u32 = 10038616;
const PARTS_LIST: u32 = 10020104;
const MORGAN_COAL: u32 = 10016700;
const THRUSTER: u32 = 10049500;
const THRUSTER_LIGHT: u32 = 10049550;
const THRUSTER_DARK: u32 = 10049551;
const THRUSTER_SAIL: u32 = 30060000;
const ROCKET_SAIL: u32 = 30060100;
const WING_SAIL: u32 = 30060200;
const NO_ITEM: &str = "It seems you don't have the item$R;";
const BAG_FULL: &str = "I'll give you the item,$R;reduce your luggage first and come back.$R;";

/// Master Selena (11001026), Tonka Island (map 10062000): wood processing, and the flying garden remodel that turns
/// delivered parts into a flying sail.
pub const MASTER_SELENA: EventDef = event_def(SELENA, "Script.M10062000.S11001026", EventKind::Npc, master_selena);

fn fg(ctx: &mut ScriptCtx, f: FGarden) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.a_mask.test_flag(f))
}

fn set_fg(ctx: &mut ScriptCtx, f: FGarden, v: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.a_mask.set_flag(f, v))
}

/// True when the order is accepted, the plates and every part are delivered, and the remodel is not finished yet.
fn all_parts(pc: &ActorPc) -> bool {
    let m = &pc.a_mask;
    !m.test_flag(FGarden::RemodelDone)
        && [
            FGarden::AcceptedRemodelOrder,
            FGarden::IronPlatesCollected,
            FGarden::OrderedDeck,
            FGarden::OrderedWhistle,
            FGarden::OrderedTurboEngine,
            FGarden::OrderedFlightSail,
            FGarden::FlightSailOrderDone,
            FGarden::OrderedLargeFlightSail,
            FGarden::LargeFlightSailOrderDone,
        ]
        .into_iter()
        .all(|f| m.test_flag(f))
}

/// Three hammer sounds behind a black screen.
fn assembly(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.fade(1, 0)?;
    for _ in 0..3 {
        ctx.play_sound(2210, false, 100, 50)?;
        ctx.wait(2000)?;
    }
    ctx.fade(0, 0)
}

fn master_selena(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !fg(ctx, FGarden::GardenRegistered)? {
            if ctx.select("Welcome to the Flying Garden Megafactory", "", &["Wood processing", "Do Nothing"]).await? == 1 {
                ctx.synthese(2020, 3, false).await?;
            }
            return Ok(());
        }
        let opts = ["Wood processing", "Modify flying garden", "Do Nothing"];
        match ctx.select("Welcome to the Flying Garden Megafactory", "", &opts).await? {
            1 => ctx.synthese(2020, 3, false).await,
            2 => remodel(ctx).await,
            _ => Ok(()),
        }
    })
}

/// The flying garden remodel, by progress.
async fn remodel(ctx: &mut ScriptCtx) -> ScriptResult {
    if fg(ctx, FGarden::GaveFlyingWings)? {
        return new_sail(ctx).await;
    }
    if fg(ctx, FGarden::RemodelDone)? {
        return complete(ctx).await;
    }
    if fg(ctx, FGarden::CollectingRemodelParts)? {
        return collect_parts(ctx).await;
    }
    if fg(ctx, FGarden::HeardFlightRules)? {
        set_fg(ctx, FGarden::CollectingRemodelParts, true)?;
        return ctx.say(131, "Good work$R;The reinforcement work is finished.$R;Without permission, I took a look first.$R;It's truly beautiful.$R;$PWe sell some furniture here, take a look.$R;$RHallelujah over there is selling them too$R;$PNext, let's prepare some$R;materials for the flying sail.$R;$RThe items to gather are$R;$PFlying Garden Deck x1$R;Turbine Engine x1$R;Steam Whistle x1$R;Flying Sail x2$R;Large Flying Sail x2$R;$PItems are deposited at the Megafactory$R;$ROnce all required items are gathered,$R we'll start assembling the flying sail.$R;");
    }
    if fg(ctx, FGarden::IronPlatesCollected)? {
        ctx.say(131, "The factory is at work,$R;$Rit'll take some time,$R;please sit on a chair and listen to$R;$Rthe lecture on the 'Acronia Aviation Law'.$R;$PThe lecture is given by $COMarionette Master Tia$CD.$R;$RMarionette Master Tia, please.$R;")?;
        return ctx.say(131, "OK! Marionette Master Selena$R;come over here.$R;");
    }
    if fg(ctx, FGarden::AcceptedRemodelOrder)? {
        if ctx.count_item(IRON_PLATE)? >= 30 {
            ctx.take_item(IRON_PLATE, 30)?;
            set_fg(ctx, FGarden::IronPlatesCollected, true)?;
            ctx.say(131, "Tired?$R;30 'Iron Plates' have been collected.$R;$RGood, just in time$R;the marionette masters$R;have just finished their preparations.$R;$RThen let's begin the reinforcement work right away$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, "Gave 30 'Iron Plates'$R;")?;
            ctx.say(131, "The marionette masters are the pride of our megafactory,$R;they will do their utmost$R;to modify your flying garden.$R;$RThe modification will take some time,$R;please sit on a chair and listen to$R;the lecture on the 'Acronia Aviation Law'.$R;$PThe lecture is given by $COMarionette Master Tia$CD.$R;$RTia, please.$R;")?;
            return ctx.say(131, "OK! Selena$R;Hey, you, come over here.$R;");
        }
        return ctx.say(131, "Tired?$R;Let me see how much you've gathered.$R;$PYou are currently collecting$R;30 'Iron Plates' for the$R;$Rreinforcement work on the flying garden body$R;$PMaking iron plates needs lots of 'Iron Lumps'$R;$RMaterials like rocks and iron ore$R can be obtained from monsters,$R;work hard at gathering.$R;");
    }
    accept_order(ctx).await
}

/// After a finished remodel: start over for a new sail for 5000 gold.
async fn new_sail(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("Build a new flying sail?", "", &["Don't make one", "Make it!"]).await? != 2 {
        return Ok(());
    }
    ctx.say(131, "OK!$R;Switching out the flying sail to match your mood$R;is a wonderful thing!$R;$RWell then, let's start$R;the work right away!$R;$PThe price for crafting is 99,990,000 G!$R;")?;
    ctx.select("What to do?", "", &["Stare", "Ignore", "Glare coldly"]).await?;
    ctx.say(131, "Ah!$R;As expected, you can't be tricked the second time.$R;$RThat was the price for everything from$R;material gathering to assembly done on our side.$R;$RIf you, the customer, gather the materials$R;yourself, then it's only 5000G.$R;")?;
    if ctx.select("What to do?", "", &["Think it over", "5000G"]).await? != 2 {
        return Ok(());
    }
    // the gold is read and taken in the same step as the flags are reset
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() <= 4999 {
            return false;
        }
        for f in [
            FGarden::OrderedDeck,
            FGarden::OrderedWhistle,
            FGarden::OrderedTurboEngine,
            FGarden::OrderedFlightSail,
            FGarden::FlightSailOrderDone,
            FGarden::OrderedLargeFlightSail,
            FGarden::LargeFlightSailOrderDone,
            FGarden::RemodelDone,
            FGarden::GaveFlyingWings,
        ] {
            pc.a_mask.set_flag(f, false);
        }
        pc.set_gold(pc.gold() - 5000);
        true
    })?;
    if paid {
        return ctx.say(131, "Then, the order is accepted!$R;The person in charge is me, Selena.$R;$RIf you have any questions$R;come report to me$R;$PThen let's hurry and start gathering$R;the materials needed for the flying sail.$R;$RThe items to gather are......$R;$P  Flying Garden Deck  1$R;  Turbine Engine  1$R;  Steam Whistle  1$R;  Flying Sail  2$R;  Large Flying Sail  2$R;$PItems are deposited at the Megafactory.$R;$ROnce all required items are gathered$R;the flying sail assembly will begin immediately!$R;");
    }
    ctx.say(131, "It seems you don't have enough money......$R;")
}

/// Collecting the parts: the thruster shortcut, the pet thruster, and the delivery menu.
async fn collect_parts(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(THRUSTER)? >= 1 {
        ctx.say(131, "This is......$R;a thruster?$R;......My goodness$R;With this, a little processing can produce$R;a miraculous flying sail$R;that doesn't even need Morgan Coal!$R;How about it! Want to try?")?;
        if ctx.select("What to do?", "", &["No thanks", "How could I refuse!"]).await? != 2 {
            return Ok(());
        }
        // security: the thruster is looked up again after the menu; without it nothing is built
        if ctx.count_item(THRUSTER)? < 1 {
            return Ok(());
        }
        ctx.say(131, "Leave it to me!")?;
        assembly(ctx)?;
        ctx.take_item(THRUSTER, 1)?;
        ctx.give_item(THRUSTER_SAIL, 1, 0, 0)?;
        ctx.say(131, "Alright$R;All done!$R;Hurry and try it out?")?;
        set_fg(ctx, FGarden::RemodelDone, true)?;
        set_fg(ctx, FGarden::GaveFlyingWings, true)?;
    }
    if ctx.pc_mut(|pc| all_parts(pc))? {
        return complete(ctx).await;
    }
    ctx.say(131, "Good work$R;Have you finished gathering the items?$R;")?;
    let pet = ctx.pc_mut(|pc| {
        for f in [FGarden::KatyThruster, FGarden::KatyThrusterLight, FGarden::KatyThrusterDark] {
            pc.a_mask.set_flag(f, false);
        }
        pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id)
    })?;
    let katy = match pet {
        Some(THRUSTER) => Some(FGarden::KatyThruster),
        Some(THRUSTER_LIGHT) => Some(FGarden::KatyThrusterLight),
        Some(THRUSTER_DARK) => Some(FGarden::KatyThrusterDark),
        _ => None,
    };
    if let Some(f) = katy {
        set_fg(ctx, f, true)?;
        ctx.say(131, "My back is itching a bit$R;")?;
        ctx.say(131, "Ah, that's a thruster!$R;$RYou must want to ride a flying garden.$R;")?;
        if ctx.select("What to do?", "", &["No way, I'm not riding", "Ride"]).await? == 2 {
            thruster(ctx).await?;
        }
        return Ok(());
    }
    let opts = [
        "Deliver 'Flying Garden Deck'",
        "Deliver 'Turbine Engine'",
        "Deliver 'Steam Whistle'",
        "Deliver 'Flying Sail'",
        "Deliver 'Large Flying Sail'",
        "Check parts collection status.",
        "Cancel",
    ];
    match ctx.select("What to do?", "", &opts).await? {
        1 => {
            if fg(ctx, FGarden::OrderedDeck)? {
                return ctx.say(131, "That item has already been commissioned, hasn't it?$R;");
            }
            if ctx.count_item(DECK)? < 1 {
                return ctx.say(131, NO_ITEM);
            }
            ctx.say(131, "Is this the 'Flying Garden Deck'?$R;How did you find this, not bad.$R;")?;
            if ctx.select("What to do?", "", &["Deliver", "Don't deliver"]).await? == 1 {
                ctx.take_item(DECK, 1)?;
                set_fg(ctx, FGarden::OrderedDeck, true)?;
                ctx.say(131, "Delivered the 'Flying Garden Deck'$R;")?;
            }
        }
        2 => {
            if fg(ctx, FGarden::OrderedTurboEngine)? {
                return ctx.say(131, "That item has already been commissioned, hasn't it?$R;");
            }
            if ctx.count_item(TURBINE)? < 1 {
                return ctx.say(131, NO_ITEM);
            }
            ctx.say(131, "It's a 'Turbine Engine',$R;how did you find it, not bad.$R;")?;
            if ctx.select("What to do?", "", &["Deliver 'Turbine Engine'", "Don't commission"]).await? == 1 {
                ctx.take_item(TURBINE, 1)?;
                set_fg(ctx, FGarden::OrderedTurboEngine, true)?;
                ctx.say(131, "Delivered the 'Turbine Engine'$R;")?;
            }
        }
        3 => {
            if fg(ctx, FGarden::OrderedWhistle)? {
                return ctx.say(131, "That item has already been delivered$R;");
            }
            if ctx.count_item(WHISTLE)? < 1 {
                return ctx.say(131, NO_ITEM);
            }
            ctx.say(131, "It's a 'Steam Whistle',$R;how did you find it, not bad.$R;")?;
            if ctx.select("What to do?", "", &["Deliver 'Steam Whistle'", "Don't deliver"]).await? == 1 {
                ctx.take_item(WHISTLE, 1)?;
                set_fg(ctx, FGarden::OrderedWhistle, true)?;
                ctx.say(131, "Delivered the 'Steam Whistle'$R;")?;
            }
        }
        4 => {
            if fg(ctx, FGarden::FlightSailOrderDone)? {
                return ctx.say(131, "That item has already been delivered$R;");
            }
            if ctx.count_item(SAIL)? < 1 {
                return ctx.say(131, NO_ITEM);
            }
            ctx.say(131, "It's a 'Flying Sail'$R;how did you find it, not bad.$R;")?;
            if ctx.select("What to do?", "", &["Deliver 'Flying Sail'", "Don't deliver"]).await? == 1 {
                ctx.take_item(SAIL, 1)?;
                if fg(ctx, FGarden::OrderedFlightSail)? {
                    set_fg(ctx, FGarden::FlightSailOrderDone, true)?;
                    return ctx.say(131, "Delivered the 'Flying Sail'$R;");
                }
                set_fg(ctx, FGarden::OrderedFlightSail, true)?;
                ctx.say(131, "Delivered the 'Flying Sail'$R;")?;
            }
        }
        5 => {
            if fg(ctx, FGarden::LargeFlightSailOrderDone)? {
                return ctx.say(131, "That item has already been delivered, hasn't it?$R;");
            }
            if ctx.count_item(LARGE_SAIL)? < 1 {
                return ctx.say(131, NO_ITEM);
            }
            ctx.say(131, "It's a 'Large Flying Sail'$R;how did you find it, not bad.$R;")?;
            if ctx.select("What to do?", "", &["Deliver 'Large Flying Sail'", "Don't deliver"]).await? == 1 {
                ctx.take_item(LARGE_SAIL, 1)?;
                if fg(ctx, FGarden::OrderedLargeFlightSail)? {
                    set_fg(ctx, FGarden::LargeFlightSailOrderDone, true)?;
                    return ctx.say(131, "Fully delivered the 'Large Flying Sail'$R;");
                }
                set_fg(ctx, FGarden::OrderedLargeFlightSail, true)?;
                ctx.say(131, "Delivered the 'Large Flying Sail'$R;")?;
            }
        }
        6 => {
            // gift: the parts checklist is a free paper note, handed out on every request
            ctx.give_item(PARTS_LIST, 1, 0, 0)?;
            return ctx.say(131, "Let's make a checklist$R;this way you can check anytime$R;");
        }
        _ => return Ok(()),
    }
    if ctx.pc_mut(|pc| all_parts(pc))? {
        return complete(ctx).await;
    }
    Ok(())
}

/// The assembly: the rocket or magic wing sail and 10 Morgan Coal.
async fn complete(ctx: &mut ScriptCtx) -> ScriptResult {
    set_fg(ctx, FGarden::RemodelDone, true)?;
    ctx.say(131, "All items have been gathered now.$R;$RGood work,$R;$PCome, now we'll start assembling,$R;please wait a bit until it's done$R;$RWe'll make you a beautiful flying sail.$R;")?;
    if ctx.get_item_count(ContainerType::Body)? > 90 {
        return ctx.say(131, BAG_FULL);
    }
    ctx.say(131, "How would you like the decoration?$R;$RWe have the rocket series and$R the magic wing series prepared.$R;")?;
    if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
        ctx.say(131, "The functions are the same!$R;Girls tend to prefer the magic wing series$R;")?;
    } else {
        ctx.say(131, "The functions are the same!$R;Men tend to prefer the rocket series$R;")?;
    }
    let pick = ctx.select("Which one will you choose?", "", &["Rocket Series", "Magic Wing Series"]).await?;
    let (sail, ok, name) = match pick {
        1 => (ROCKET_SAIL, "OK$R;$RRocket series, then?$R;Then wait here a moment.$R;", "Obtained 'Rocket Flying Sail'$R;"),
        2 => (
            WING_SAIL,
            "OK$R;$RMagic Wing series will suit you?$R;Then please wait here a moment.$R;",
            "Obtained 'Wing Flying Sail'$R;",
        ),
        _ => return Ok(()),
    };
    // security: the sail is given once; the remodel state is read again after the menu
    if ctx.pc_mut(|pc| pc.a_mask.test_flag(FGarden::GaveFlyingWings) || !pc.a_mask.test_flag(FGarden::RemodelDone))? {
        return Ok(());
    }
    // gift: the sail is paid for by the delivered parts; GaveFlyingWings guards it
    ctx.give_item(sail, 1, 0, 0)?;
    // gift: the coal comes with the sail under the same flag
    ctx.give_item(MORGAN_COAL, 10, 0, 0)?;
    set_fg(ctx, FGarden::GaveFlyingWings, true)?;
    ctx.say(131, ok)?;
    assembly(ctx)?;
    ctx.say(131, "All done!$R;The flying sail is complete!$R;")?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say(131, name)?;
    if pick == 1 {
        ctx.say(131, "To install, click on the flying garden.$R;$RJust replace the wings$R;$PWhen the flying sail is installed,$R;the 'Helm' menu$R;will gain 'Flying Garden Departure'$R;$RThen just choose where you want to go.$R;$PHaving heard the lecture, you must know,$R;to fly you need lots of 'Morgan Coal'$R;$RHere's a gift from me.$R;")?;
    } else {
        ctx.say(131, "To install, click on the flying garden.$R;$RJust replace the wings$R;$PWhen the flying sail is installed,$R;the 'Helm' menu$R;$Rwill gain 'Flying Garden Departure'$R;Then just choose where you want to go.$R;$PHaving heard the lecture, you must know,$R;to fly you need lots of 'Morgan Coal'$R;$RHere's a gift from me.$R;")?;
    }
    ctx.say(131, "Obtained 'Morgan Coal'$R;")?;
    ctx.say(131, "Come, hurry and install it.$R;")
}

/// The pet thruster: returns the delivered parts and turns the equipped thruster into the thruster sail.
async fn thruster(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Remember this,$R;once the thruster is installed,$R;the flying garden cannot be restored to its original state.$R;")?;
    if ctx.select("What to do?", "", &["Hard to decide", "Alright, never mind"]).await? != 2 {
        return Ok(());
    }
    ctx.say(131, "One last time$R;Really, really sure it's okay?$R;You may lose the thruster.$R;$RLet me confirm with you again$R;because it really can't be restored.$R;$PIf that's still fine with you...$R;Then please choose 'Install Thruster'.$R;")?;
    if ctx.select("What to do?", "", &["Give up", "Install Thruster"]).await? != 2 {
        return Ok(());
    }
    let katy = ctx.pc_mut(|pc| {
        [
            (FGarden::KatyThruster, THRUSTER),
            (FGarden::KatyThrusterLight, THRUSTER_LIGHT),
            (FGarden::KatyThrusterDark, THRUSTER_DARK),
        ]
        .into_iter()
        .find(|&(f, _)| pc.a_mask.test_flag(f))
        .map(|(_, id)| id)
    })?;
    // security: the thruster is looked up again after the menus; without it nothing is returned or built
    if let Some(id) = katy
        && ctx.count_item(id)? < 1
    {
        return Ok(());
    }
    ctx.say(131, "Got it!$R;$RReturning the flying sails collected so far.$R;")?;
    let returns = [
        (FGarden::OrderedDeck, DECK, "'Flying Garden Deck'$R;"),
        (FGarden::OrderedTurboEngine, TURBINE, "Returned the 'Turbine Engine'$R;"),
        (FGarden::OrderedWhistle, WHISTLE, "Returned the 'Steam Whistle'$R;"),
        (FGarden::OrderedFlightSail, SAIL, "Returned the 'Flying Sail'$R;"),
        (FGarden::FlightSailOrderDone, SAIL, "Returned the 'Flying Sail'$R;"),
        (FGarden::OrderedLargeFlightSail, LARGE_SAIL, "Returned the 'Large Flying Sail'$R;"),
        (FGarden::LargeFlightSailOrderDone, LARGE_SAIL, "Returned the 'Large Flying Sail'$R;"),
    ];
    for (f, id, msg) in returns {
        if !fg(ctx, f)? {
            continue;
        }
        if !ctx.check_inventory(id, 1)? {
            return ctx.say(131, BAG_FULL);
        }
        // gift: hands back a delivered part; clearing its flag right after guards it
        ctx.give_item(id, 1, 0, 0)?;
        set_fg(ctx, f, false)?;
        ctx.say(131, msg)?;
    }
    if ctx.get_item_count(ContainerType::Body)? > 90 {
        return ctx.say(131, BAG_FULL);
    }
    ctx.say(131, "Then please wait here$R;")?;
    assembly(ctx)?;
    ctx.say(131, "All done!$R;The flying sail is complete.$R;")?;
    ctx.play_sound(4006, false, 100, 50)?;
    ctx.say(131, "Obtained 'Flying Sail Thruster'$R;")?;
    ctx.say(131, "Come, hurry and install it.$R;")?;
    if let Some(id) = katy {
        ctx.take_item(id, 1)?;
        ctx.give_item(THRUSTER_SAIL, 1, 0, 0)?;
        ctx.give_item(MORGAN_COAL, 10, 0, 0)?;
        set_fg(ctx, FGarden::RemodelDone, true)?;
        set_fg(ctx, FGarden::GaveFlyingWings, true)?;
    }
    Ok(())
}

/// The first talk: the price joke and the 10,000 gold order.
async fn accept_order(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Modify a flying garden?$R;$RThis is a kind of order I haven't received in ages$R;the marionette masters will be excited, haha$R;$RFirst let me explain$R;$PModifying a flying garden$R;lets you use your own flying garden$R;to visit various ports$R;you can freely go to different places,$R;very convenient for adventurers, right!$R;$PThe modification only costs 99,990,000 gold!$R;")?;
    ctx.select("What to do?", "", &["What to do?", "Scream", "Faint"]).await?;
    ctx.say(131, "Hold on a moment$R;I was joking!$R;$RI know you can't pay that$R;$PThat's the price for me to gather materials and assemble it,$R;$RIf you, the customer, gather the materials yourself for me to craft,$R I'll only charge 10,000 gold$R;")?;
    loop {
        match ctx.select("What to do?", "", &["Think it over", "99,990,000 gold", "10,000 gold"]).await? {
            2 => ctx.say(131, "Hehehe!$R;So funny$R;")?,
            3 => {
                // the gold is read and taken in the same step as the order flag is set
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < 10000 {
                        return false;
                    }
                    pc.a_mask.set_flag(FGarden::AcceptedRemodelOrder, true);
                    pc.set_gold(pc.gold() - 10000);
                    true
                })?;
                if !paid {
                    return ctx.say(131, "Not enough gold......$R;");
                }
                return ctx.say(131, "Then we'll accept the modification order.$R;The person in charge is me, Selena$R;$RIf there's anything unclear$R;contact me$R;$PFirst, let me explain$R;the order of the modification work,$R;$PFirst, the reinforcement work on the flying garden body$R;$RThen, the flying sail will be made$R;and installed on the flying garden$R;and the work is done.$R;$PThen you can$R;soar freely in the sky$R;$PCustomer, please go gather the materials$R;needed for the reinforcement work and$R;the flying sail materials yourself$R;$RDon't worry too much$R;you'll definitely be able to gather them$R;$PFirst, let's start with$R;the materials for the reinforcement work...$R;First, the items to gather are......$R;$P'$COIron Plate$CD' x30!$R;$RIt's a bit heavy, please be careful when gathering$R;$PMaking iron plates needs lots of '$COIron Lumps$CD'$R;$RMaterials like rocks and iron ore$R;can be obtained from monsters,$R;work hard at gathering.$R;");
            }
            _ => return Ok(()),
        }
    }
}

// ---- Tonka Island: Master Tia (11001098) ----------------------------------------------------------------------------

/// Master Tia (11001098), Tonka Island (map 10062000): the lecture on the Acronia Aviation Law during the remodel.
pub const MASTER_TIA: EventDef = event_def(11001098, "Script.M10062000.S11001098", EventKind::Npc, master_tia);

fn master_tia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !fg(ctx, FGarden::IronPlatesCollected)? {
            return ctx.say(131, "Hmm!$R;$RWe are the flying garden experts of the airship,$R;the 'Garden Masters'$R;");
        }
        ctx.say(131, "I am Tia, the marionette master.$R;Now I'll briefly explain$R the 'Acronia Aviation Law'$R;$RShall we begin?$R;")?;
        if ctx.select("Ready......", "", &["Not yet", "OK"]).await? != 2 {
            return Ok(());
        }
        loop {
            ctx.say(131, "First, the topic of fuel.$R;The fuel used by flying gardens is 'Morgan Coal',$R;$Rcoal collected from a place called Morgan.$R;$RYou can buy it at the smelter in Morgan City$R or from the 'Furniture Craftsman'.$R;$PIf your job is miner, you can mine it directly$R;at the gathering site in Morgan City.$R;$RThis is the most economical method, you could say.$R;Next, about boarding etiquette.$R;$RWhen the flying garden is in flight, everyone aboard$R moves together.$R;Before flying, the most basic thing is$R to announce the destination$R;$PBecause sudden movement$R causes panic among passengers$R;$PFinally, about destinations.$R;$RYou can go to anywhere with a port.$R;$PHowever you cannot enter another nation's territory at will,$R that would be illegal.$R;$PWhen you want to visit territory belonging to a country other than your own,$R;first disembark from the flying garden,$R complete the formal procedures, and you can enter.$R;$PThat concludes the lecture.$R;Any questions?$R;")?;
            match ctx.select("All clear?", "", &["Don't quite understand.", "OK"]).await? {
                1 => ctx.say(131, "OK$R;Then I'll explain it again.$R;")?,
                2 => {
                    ctx.say(131, "OK$R;$RThese rules are very important$R;$RI can explain anytime,$R come back when you want to ask.$R;")?;
                    if fg(ctx, FGarden::HeardFlightRules)? {
                        return Ok(());
                    }
                    set_fg(ctx, FGarden::HeardFlightRules, true)?;
                    ctx.say(131, "Has the reinforcement work finished yet?$R;$RMarionette Master Selena,$R;is the work finished?$R;")?;
                    return ctx.say_npc(SELENA, 131, "It's finished.$R;Please talk to me for the next set of instructions.$R;");
                }
                _ => return Ok(()),
            }
        }
    })
}

// ---- Tonka Island: Master Yue'er (11001025) -------------------------------------------------------------------------

const YUEER: u32 = 11001025;
const LUGGAGE: &str = "Hallelujah in the luggage";

/// Master Yue'er (11001025), Tonka Island (map 10062000): points the Akaneko quest to the engine craftsman.
pub const MASTER_YUEER: EventDef = event_def(YUEER, "Script.M10062000.S11001025", EventKind::Npc, master_yueer);

fn master_yueer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, guidance, told, scrap, met_craftsman) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(Neko_05::AkanekoQuestStarted),
                pc.c_mask.test_flag(Neko_05::StartedGuidance),
                pc.c_mask.test_flag(Neko_05::ToldToFindCraftsman),
                pc.c_mask.test_flag(Neko_05::GotScrapPaper),
                pc.a_mask.test_flag(FGarden::FirstTalkWithCraftsman),
            )
        })?;
        if started && guidance && !told {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::ToldToFindCraftsman, true))?;
            ctx.say_npc(0, 131, "Is it him?$R;")?;
            ctx.say_npc(YUEER, 131, "Hmm? What is it?$R;")?;
            ctx.say_npc_t(0, 131, "I'd like to ask about flying garden engines.$R;", LUGGAGE)?;
            ctx.say_npc(YUEER, 131, "Whoa...$R;$ROh... I was wondering what it was,$R turns out it's a marionette stone statue$R;$RIn the luggage huh.$R;$PYou want to know about flying garden engines?$R;$RHmm......$R;$PI know a craftsman who's an expert on flying garden engines,$R;$Rbut he's currently on the Acronia continent$R;It's because... when his own flying garden broke down$R he agreed to help adventurers build flying gardens,$R so he accepted their help.$R;So he says,$R he's now received many flying garden orders,$R and won't be back for a while.$R;")?;
            if met_craftsman {
                ctx.say_npc(0, 131, "Ah$R;")?;
                ctx.say_npc_t(0, 131, "What is it?$R;$RAh, is it someone you know?$R;$PThen send it over.$R;", LUGGAGE)?;
                return ctx.say_npc(0, 131, "Oh dear, what to do.. I've been spotted$R;$RFaiste Street... too far$R;");
            }
            return ctx.say_npc_t(0, 131, "I see, but we've already come this far...$R;", LUGGAGE);
        }
        ctx.say_npc(YUEER, 131, "Beautiful flying garden, isn't it?$R;")?;
        if started && told && !scrap {
            return ctx.say_npc_t(0, 131, "What are you doing, 'customer'$R;$RHurry and check the engine.$R;", LUGGAGE);
        }
        Ok(())
    })
}

// ---- Tonka Island: Morgan-Born Teregia (11001062) -------------------------------------------------------------------

/// Morgan-Born Teregia (11001062), Tonka Island (map 10062000): talks about Morgan.
pub const MORGAN_BORN_TEREGIA: EventDef =
    event_def(11001062, "Script.M10062000.S11001062", EventKind::Npc, morgan_born_teregia);

fn morgan_born_teregia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first line is ever said
        if ctx.random(1, 1)? == 1 {
            return ctx.say(131, "Because of my husband's work, we moved$R;from Morgan to here.$R;$RIt's a country in western Morgan,$R rich in mineral resources,$R;where you can easily find$R 'Morgan Coal' for flying garden fuel!$R;");
        }
        ctx.say(131, "The best thing about coming to Tonka is$R;the weather is good and clothes dry quickly,$R;$RIn Morgan it was always cloudy, clothes had to dry indoors$R;and they would smell.$R;")
    })
}

// ---- Tonka Island: Nim (11001120) -----------------------------------------------------------------------------------

const NIM: u32 = 11001120;
const NIM_PARTNER: u32 = 11001069;

/// Nim (11001120), Tonka Island (map 10062000): talks only to a PC with a marionette.
pub const NIM_EVENT: EventDef = event_def(NIM, "Script.M10062000.S11001120", EventKind::Npc, nim);

fn nim(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            ctx.say(131, "Oh dear~ really...$R;$RI...... our master......$R;will... definitely become the best craftsman in the world...$R;")?;
            ctx.wait(0)?;
            ctx.show_effect_on(NIM, 4539)?;
            ctx.wait(1000)?;
            return ctx.say(131, "Hmm?$R;Seems like there's a human,$R;$RAm I imagining things?$R;");
        }
        ctx.say(131, "......$R;")?;
        ctx.say_npc(NIM_PARTNER, 131, "This child might be afraid of humans, so doesn't talk to them.$R;$RPlease don't be angry$R;")?;
        ctx.say(131, "What? Why are you spouting nonsense?$R;$RThere's no reason for me to fear humans$R;$PI'm sick of seeing things like you!$R;Get lost!!$R;")?;
        ctx.say_npc(NIM_PARTNER, 131, "Understood, yes, ma'am$R;")
    })
}

// ---- Tonka Island: Nursery Rhyme Granny (11001141) ------------------------------------------------------------------

const GRANNY: u32 = 11001141;

/// Nursery Rhyme Granny (11001141), Tonka Island (map 10062000): tells the story of Pino.
pub const NURSERY_RHYME_GRANNY: EventDef =
    event_def(GRANNY, "Script.M10062000.S11001141", EventKind::Npc, nursery_rhyme_granny);

fn nursery_rhyme_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Hehehe......$R;$RThis stone statue is truly remarkable.$R;$RThis is a statue of 'Pino'$R;Would you like to hear the story of Pino?$R;")?;
        if ctx.select("Listen to the story?", "", &["Don't listen", "I want to hear the story"]).await? == 2 {
            ctx.say(131, "Long, long ago, there was a tree here$R;$PThis tree was wondrous, it could even speak,$R;$PThe people of Tonka cherished this tree dearly,$R;and the tree seemed to understand,$R always watching over Tonka.$R;$PThen one day,$R the king of a certain country said 'this is too precious'$R;and chopped the tree away$R;$PThe sorrowful Tonka people used the branches of that tree$R to fashion a humanoid puppet,$R;$POnce the puppet was finished,$R a winged goddess flew down from the sky and said:$R;$P'Promise me to cherish this puppet,$R and I will grant this child life.'$R;$PThe Tonka people happily promised,$R;$PThey named the puppet that received life$R;'Pino'$R;meaning a life of eternal happiness,$R that's the story,$R;$PHow did it end in the end?$R;Is the story finished?$R;$RNo, this is only the beginning of Pino's adventure,$R;it's a long story,$R;$RI'll tell you another time.$R;")?;
        }
        Ok(())
    })
}

// ---- Tonka Island: Pet Doctor (11001071) ----------------------------------------------------------------------------

const PET_DOCTOR_ID: u32 = 11001071;

/// Pet Doctor (11001071), Tonka Island (map 10062000): restores the partner's mood by 3 for a PC with fame 10 or more.
pub const PET_DOCTOR: EventDef = event_def(PET_DOCTOR_ID, "Script.M10062000.S11001071", EventKind::Npc, pet_doctor);

fn pet_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Yes yes, very nice$R;")?;
        ctx.say_npc(11001072, 364, "Woof woof$R;Woof woof!!$R;")?;
        if ctx.pc_mut(|pc| pc.fame())? < 10 {
            return Ok(());
        }
        ctx.say(131, "Ah, do you want to treat your pet too?$R;")?;
        if ctx.select("What would you like to do?", "", &["Treat", "Do Nothing"]).await? == 1 {
            ctx.restore_partner_mood_via_script(PET_DOCTOR_ID, 3)?;
        }
        Ok(())
    })
}

// ---- Tonka Island: Pharmacy (11001038) ------------------------------------------------------------------------------

/// Pharmacy (11001038), Tonka Island (map 10062000): shop 10.
pub const PHARMACY: EventDef = event_def(11001038, "Script.M10062000.S11001038", EventKind::Npc, pharmacy);

fn pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Come on over", "", &["Buy items", "Sell items", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(10).await,
            2 => ctx.open_shop_sell(10).await,
            _ => Ok(()),
        }
    })
}

// ---- Tonka Island: Pino-Loving Child (11001142) ---------------------------------------------------------------------

/// Pino-Loving Child (11001142), Tonka Island (map 10062000): asks whether the PC is a Pino.
pub const PINO_LOVING_CHILD: EventDef =
    event_def(11001142, "Script.M10062000.S11001142", EventKind::Npc, pino_loving_child);

fn pino_loving_child(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the draw is always 1, so only the first talk is ever held
        if ctx.random(1, 1)? == 1 {
            ctx.say(131, "Granny~!!!$R;")?;
            ctx.say_npc(GRANNY, 131, "Hey, what is it?$R;")?;
            ctx.say(131, "Tiara wants to be a Pino too$R;")?;
            return ctx.say_npc(GRANNY, 131, "Hehehe......$R;Looks like Tiara loves Pino$R;");
        }
        if ctx.pc_mut(|pc| pc.gender)? == PcGender::Female {
            ctx.say(131, "Are you a Pino, sister?$R;$RPinos turn into humans, you know!$R;When they grow up they become humans$R;$PThat's why Pinos love adventure!$R;Mischievous, although noisy.$R;$RAnd?!$R;")?;
            ctx.say_npc(0, 131, "(???)$R;")?;
            return ctx.say_npc(GRANNY, 131, "Sorry about that, miss.$R;$RI'm sorry...$R;This kid keeps talking about Pinos...$R;");
        }
        ctx.say(131, "Are you a Pino, brother?$R;$RYou're a Pino right? You'll turn into a human!$R;When you grow up, you'll become a human$R;$PThat's why Pinos love adventure!$R;Mischievous, although noisy.$R;$RAnd?!$R;")?;
        ctx.say_npc(0, 131, "(???)$R;")?;
        ctx.say_npc(GRANNY, 131, "Sorry about that, sir.$R;$RI'm sorry...$R;This kid keeps talking about Pinos...$R;")
    })
}

// ---- Tonka Island: Recycle Device (11003347) ------------------------------------------------------------------------

/// Recycle Device (11003347), Tonka Island (map 10062000): recycle delivery, ECO Medal exchange, the world gauge and
/// the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef =
    event_def(11003347, "Script.M10062000.S11003347", EventKind::Npc, RECYCLE.on_event);

// ---- Tonka Island: Revival Warrior (11001039) -----------------------------------------------------------------------

/// Revival Warrior (11001039), Tonka Island (map 10062000): sets the save point and registers a Warp Key E
/// destination.
pub const REVIVAL_WARRIOR: EventDef =
    event_def(11001039, "Script.M10062000.S11001039", EventKind::Npc, revival_warrior_tonka);

/// The warrior's save spot, drawn once per server run from x 84..=86, y 203..=205.
static WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn revival_warrior_tonka(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_SPOT.get() {
            Some(&spot) => spot,
            None => {
                let spot = (ctx.random(84, 86)? as u8, ctx.random(203, 205)? as u8);
                *WARRIOR_SPOT.get_or_init(|| spot)
            }
        };
        revival_warrior(ctx, TONKA_MAP, x, y).await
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

// ---- Tonka Island: Rita's Assistant (11001022) ----------------------------------------------------------------------

const LYDIA: u32 = 11001056;

/// Rita's Assistant (11001022), Tonka Island (map 10062000): talks about Lita's workshop.
pub const RITAS_ASSISTANT: EventDef =
    event_def(11001022, "Script.M10062000.S11001022", EventKind::Npc, ritas_assistant);

fn ritas_assistant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            ctx.say(131, "Our teacher is too sloppy$R;")?;
            ctx.say_npc(LYDIA, 131, "Is Teacher Lita the same?$R;$RLydia's room is filthy$R;$RI really don't know what to do.$R;")?;
            ctx.say(131, "Marionette research is important, sure$R;$Rbut tossing books aside after reading,$R;not picking up dropped papers,$R;no matter how pretty, she'll never get married$R;")?;
            return ctx.say_npc(LYDIA, 131, "Right, right$R;Really worrying$R;");
        }
        ctx.say(131, "We work in this private workshop,$R;as the teacher's assistants$R;$ROur teacher is named Lita,$R;and although young, her skills are extraordinary$R;Marionette craftsman$R;$PEspecially an outstanding figure$R;in crafting Mineral Spirits.$R;$RYou definitely have to see for yourself!$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    MASTER_SELENA,
    MASTER_TIA,
    MASTER_YUEER,
    MORGAN_BORN_TEREGIA,
    NIM_EVENT,
    NURSERY_RHYME_GRANNY,
    PET_DOCTOR,
    PHARMACY,
    PINO_LOVING_CHILD,
    RECYCLE_DEVICE,
    REVIVAL_WARRIOR,
    RITAS_ASSISTANT,
];
