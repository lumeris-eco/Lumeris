//! Morgo City (map 10060000), first part: the airport staff and shops, the appraiser, the guild merchant, the item
//! refiner, the local miners' directions, the lift apprentices, the bulletin boards and the townsfolk.

use futures::future::BoxFuture;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Knights, MorgFlags, TravelFGarden, World_01};

// ---- Airport: Airport Pharmacy (11000827) ------------------------------------------------------------------------

/// Airport Pharmacy (11000827), Morgo City (map 10060000): shop 170.
pub const AIRPORT_PHARMACY: EventDef =
    event_def(11000827, "Script.M10060000.S11000827", EventKind::Npc, airport_pharmacy);

fn airport_pharmacy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Need anything?", "", &["Buy", "Sell", "Nothing"]).await? {
            1 => ctx.open_shop_buy(170).await,
            2 => ctx.open_shop_sell(170).await,
            _ => Ok(()),
        }
    })
}

// ---- Airport: Airport Staff (11000824, 11000825) -----------------------------------------------------------------

/// Airport Staff (11000824), Morgo City (map 10060000): checks in for the Flying Garden to Warship Island for 300
/// gold, free for the West Army.
pub const AIRPORT_STAFF_MORGO: EventDef =
    event_def(11000824, "Script.M10060000.S11000824", EventKind::Npc, airport_staff_morgo);

fn airport_staff_morgo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "Welcome to Morgo Airport$R;From here, you can take the Flying Garden to Warship Island$R;")?;
        let opts = ["Take Flying Garden to Warship Island", "Take Flying Garden to Aiensaus", "Do Nothing"];
        match ctx.select("Welcome to Morgo Airport", "", &opts).await? {
            1 => {
                let (checked_in, west) = ctx.pc_mut(|pc| {
                    (pc.c_mask.test_flag(TravelFGarden::CheckedIn), pc.c_mask.test_flag(Knights::JoinedWestArmy))
                })?;
                if checked_in {
                    return ctx.say(131, "Your processing is complete$R;Please board immediately$R;");
                }
                if west {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::CheckedIn, true))?;
                    return ctx.say(131, "Are you part of the West Army?$R;$RWest Army members are free$R;You can board directly$R;");
                }
                ctx.say(131, "It costs 300 gold to Warship Island$R;")?;
                if ctx.select("Pay 300 gold?", "", &["Pay", "Don't Pay"]).await? != 1 {
                    return Ok(());
                }
                // security: the gold is read after the menu and taken in the same step as the check-in flag
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() <= 299 {
                        return false;
                    }
                    pc.c_mask.set_flag(TravelFGarden::CheckedIn, true);
                    pc.set_gold(pc.gold() - 300);
                    true
                })?;
                if paid {
                    ctx.play_sound(2040, false, 100, 50)?;
                    return ctx.say(131, "Departing immediately$R;Please board immediately$R;");
                }
                ctx.play_sound(2041, false, 100, 50)?;
                ctx.say(131, "Not enough money$R;")
            }
            2 => {
                ctx.show_effect_on(11000824, 4508)?;
                ctx.wait(2000)?;
                ctx.say(131, "Direct flights to Aiensaus$R are not running now,$R;direct flights...$R;When they'll resume is unclear.$R;$PIf you want to go to Aiensaus,$R first go to the Acronia Continent,$R;then enter by land.$R;")
            }
            _ => Ok(()),
        }
    })
}

/// Airport Staff (11000825), Morgo City (map 10060000): the Merchant Airport desk; without a ticket it points to the
/// Merchant Guild Headquarters.
pub const AIRPORT_STAFF_MERCHANT: EventDef =
    event_def(11000825, "Script.M10060000.S11000825", EventKind::Npc, airport_staff_merchant);

fn airport_staff_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "This is the Merchant Airport$R;$PFrom here you can take the Flying Garden to the Tower of Light$R;Want to take the Flying Garden?$R;")?;
        if ctx.select("Take the Flying Garden?", "", &["Board", "No"]).await? != 1 {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(TravelFGarden::BoughtTicket))? {
            return ctx.say(131, "Then board directly$R;We'll depart at the scheduled time$R;");
        }
        ctx.say(131, "Then,$R buy a ticket at the Merchant Guild Headquarters$R;$RHeadquarters is right next door, the building with the purple roof$R;")?;
        ctx.navigate(80, 152)
    })
}

// ---- Appraiser (11000831) ----------------------------------------------------------------------------------------

/// Appraiser (11000831), Morgo City (map 10060000): first-talk introduction, then item appraisal.
pub const APPRAISER: EventDef = event_def(11000831, "Script.M10060000.S11000831", EventKind::Npc, appraiser);

fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

// ---- Bena (11000817) ---------------------------------------------------------------------------------------------

/// Bena (11000817), Morgo City (map 10060000): thanks the PC once a Morgo job is granted, otherwise shies away.
pub const BENA: EventDef = event_def(11000817, "Script.M10060000.S11000817", EventKind::Npc, bena);

fn bena(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let helped = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(MorgFlags::GotBasicJob)
                || pc.c_mask.test_flag(MorgFlags::GotTechJob)
                || pc.c_mask.test_flag(MorgFlags::GotExpertJob)
        })?;
        if helped {
            return ctx.say(131, "Thank you so much$R;");
        }
        ctx.say_t(255, "Staring at me like that$R;", "")?;
        ctx.say(131, "Whoa... a stranger$R;Mommy~~~~~!$R;")
    })
}

// ---- Food Shop (11000835) ----------------------------------------------------------------------------------------

/// Food Shop (11000835), Morgo City (map 10060000): shop 171.
pub const FOOD_SHOP: EventDef = event_def(11000835, "Script.M10060000.S11000835", EventKind::Npc, food_shop);

fn food_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome", "", &["Buy", "Sell", "Nothing"]).await? {
            1 => ctx.open_shop_buy(171).await,
            2 => ctx.open_shop_sell(171).await,
            _ => Ok(()),
        }
    })
}

// ---- Franz (11001780), Grand Merchant Cathedral (11001779) -------------------------------------------------------

/// Franz (11001780), Morgo City (map 10060000): no dialog; the event only ends.
pub const FRANZ: EventDef = event_def(11001780, "Script.M10060000.S11001780", EventKind::Npc, nothing);

/// Grand Merchant Cathedral (11001779), Morgo City (map 10060000): no dialog; the event only ends.
pub const GRAND_MERCHANT_CATHEDRAL: EventDef =
    event_def(11001779, "Script.M10060000.S11001779", EventKind::Npc, nothing);

fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- Guild Merchant (11000064) -----------------------------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11000064), Morgo City (map 10060000): shop 175, bank, the Morgo warehouse for 100 gold and Token
/// Jewels.
pub const GUILD_MERCHANT: EventDef =
    event_def(11000064, "Script.M10060000.S11000064", EventKind::Npc, guild_merchant_morg);

fn guild_merchant_morg(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant(ctx, 175, 100, WarehousePlace::Morg))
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

// ---- Item Refiner (11000830) ------------------------------------------------------------------------------------

const REFINER: &str = "Item Refiner";

/// Item Refiner (11000830), Morgo City (map 10060000): hair tonic tutorial, treasure boxes, synthesis and the repair
/// toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(11000830, "Script.M10060000.S11000830", EventKind::Npc, item_refiner);

fn item_refiner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (tonic_done, talked, level) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(World_01::HairTonicQuestDone),
                pc.c_mask.test_flag(World_01::TalkedToItemRefiner),
                pc.level(),
            )
        })?;
        if !tonic_done {
            return hair_tonic_quest(ctx).await;
        }
        if !talked {
            return refiner_first_talk(ctx).await;
        }
        let (free, money) = if level < 16 { ("free", 0) } else { ("100 gold", 100) };
        let box_opt = format!("Open Treasure Box ({free})");
        let opts =
            [box_opt.as_str(), "Refine Item", "Medicine Synthesis", "Wood Processing", "Buy Repair Toolbox", "Cancel"];
        match ctx.select("What to do?", "", &opts).await? {
            1 => {
                let paid = ctx.pc_mut(|pc| {
                    if pc.gold() < money {
                        return false;
                    }
                    pc.set_gold(pc.gold() - money);
                    true
                })?;
                if paid { ctx.open_treasure_box().await } else { ctx.say(131, "Not enough funds!$R;") }
            }
            2 => ctx.synthese(2009, 4, false).await,
            3 => ctx.synthese(2022, 5, false).await,
            4 => ctx.synthese(2020, 3, false).await,
            5 => ctx.open_shop_buy(6).await,
            _ => Ok(()),
        }
    })
}

/// The Item Refiner introduces himself and answers questions until "Nothing to ask".
async fn refiner_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToItemRefiner, true))?;
    ctx.say_t(131, "I am the 'Item Refiner'$R;dispatched by the 'Guild Council'$R;of 'Acropolis'.$R;$PI'm responsible for handling the 'Refinement' and 'Synthesis' of items,$R;and besides that,$R;also opening 'Treasure Boxes'.$R;$RIf there's a 'Treasure Box' that won't open,$R;bring it to me!$R;", REFINER)?;
    let opts = [
        "What is 'Refinement'?",
        "What is 'Synthesis'?",
        "How to request 'Refinement' and 'Synthesis'",
        "What is a 'Treasure Box'?",
        "Nothing to ask",
    ];
    let mut selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_t(131, "'Refinement'$R;is the process of removing impurities from items,$R;turning them into more useful materials.$R;$PIf you are a 'Production-class job',$R;one day,$R;you'll be able to do this yourself.$R;$PIn addition,$R;it also has the effect of reducing 'weight' and 'volume',$R;so when you want to transport items,$R;learning 'Refinement' will be quite handy!$R;", REFINER)?,
            2 => ctx.say_t(131, "'Synthesis'$R;means using 2 or more items$R;to create a new item.$R;$RWhat I'm in charge of is$R;'Medicine Synthesis' and 'Wood Processing'.$R;$P'Medicine Synthesis' is mixing medicinal$R;powders and liquids together$R;to create medicines with better effects.$R;$R'Wood Processing' is the method of$R;processing wood materials into other shaped parts.$R;$PIf you are a 'Production-class job',$R;by using different skills,$R;you can perform different syntheses,$R;and complete it yourself.$R;", REFINER)?,
            3 => ctx.say_t(131, "The way to request is simple!$R;$RWith the materials in hand,$R;just talk to me.$R;$PWith the materials you carry,$R;I'll tell you the recipes you can$R;'Refine' or 'Synthesize'.$R;$RThen decide what and how many to make,$R;and press 'OK'.$R;$PWhen items are insufficient,$R;I'll tell you what's missing.$R;$RUse that as a reference!$R;$P'Refinement' and 'Synthesis'$R;may both fail.$R;$RTo prevent failure,$R;preparing extra materials$R;will give you peace of mind.$R;", REFINER)?,
            4 => ctx.say_t(131, "A 'Treasure Box'$R;is a box found in fields or dungeons,$R;containing items.$R;$PVarious items are inside,$R;but unless opened,$R;no one knows what's inside.$R;$RAh! You can also sell them unopened!$R;$PThere are three types of 'Treasure Boxes':$R;'Wooden Box', 'Treasure Chest', 'Container'.$R;$REspecially the 'Container',$R;which is a product of the Mechanical Era.$R;$RInside are valuable items called 'Excavated Goods'!$R;$POpening 1 'Treasure Box' costs 100 gold,$R;but there's a special bonus for beginners!$R;$RAll free up to LV16,$R;so feel free to bring them in!$R;", REFINER)?,
            _ => {}
        }
        selection = ctx.select("Anything you'd like to ask?", "", &opts).await?;
    }
    Ok(())
}

/// The beginner hair tonic tutorial: hands out the three ingredients once and offers the medicine synthesis.
async fn hair_tonic_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true))?;
        return ctx.say_t(131, "All done, want to take a look?$R;$RBy synthesizing this way,$R;you can make interesting things.$R;$RGo experience various syntheses yourself!$R;", REFINER);
    }
    ctx.say_t(131, "Hello, I am the Item Refiner.$R;$RWe currently have a giveaway event$R;for beginners that hands out items.$R;$PWould you like to try a synthesis?$R;", REFINER)?;
    match ctx.select("What will you do?", "", &["Try it", "Don't"]).await? {
        1 => {
            if !(ctx.check_inventory(10000604, 1)?
                && ctx.check_inventory(10001905, 1)?
                && ctx.check_inventory(10035400, 1)?)
            {
                return ctx.say_t(131, "Hmm?$R;$RI cannot give you the items!$R;Reduce what you're carrying and come back!$R;", REFINER);
            }
            // security: the started flag is read again after the menu, so a second run that waited in the same menu
            // gives nothing
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestStarted, true))?;
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted` set above in this step
            ctx.give_item(10000604, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10001905, 1, 0, 0)?;
            // gift: the tutorial ingredients, once, guarded by `HairTonicQuestStarted`
            ctx.give_item(10035400, 1, 0, 0)?;
            ctx.say_npc_t(0, 65535, "Obtained 'Honey',$R;'Bark Essence',$R;'Resurrection Potion'!$R;", " ")?;
            ctx.say_t(131, "What we'll make this time is$R;a mysterious potion that makes hair grow rapidly,$R;'Hair Tonic'.$R;$PThe well-moisturizing 'Honey'$R;dropped by Killer Bees!$R;$RGrowing on small trees,$R;the 'Bark Essence' that makes hair$R;soft and shiny!$R;$PAnd the 'Resurrection Potion'$R;that revives dead hair follicles!$R;$PUse the 'Medicine Synthesis' skill$R;with these items, give it a try?$R;", REFINER)?;
            match ctx.select("What will you do?", "", &["Try it", "Just take the items"]).await? {
                1 => ctx.synthese(2022, 5, false).await,
                2 => {
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(World_01::HairTonicQuestDone, true);
                        // intentional: fame 0 wraps and `set_fame` turns it back into 0
                        pc.set_fame(pc.fame().wrapping_sub(1));
                    })?;
                    ctx.say_t(131, "How cruel...QAQ!$R;", REFINER)
                }
                _ => Ok(()),
            }
        }
        2 => ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::HairTonicQuestDone, true)),
        _ => Ok(()),
    }
}

// ---- Laubach (11000833) ------------------------------------------------------------------------------------------

/// Laubach (11000833), Morgo City (map 10060000): the guild merchant talks about Loupe the cow.
pub const LAUBACH: EventDef = event_def(11000833, "Script.M10060000.S11000833", EventKind::Npc, laubach);

fn laubach(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(11000064, 361, "This was given by Faist's Pet Spirit,$R;the growth condition is very good.$R;$PMorgo's climate isn't great,$R;food isn't abundant either$R;$RIf only it could grow up$R;in a better environment...$R;$RSorry, Loupe$R;")?;
        ctx.say_npc(11000833, 361, "Moo moo~ moo moo~$R;")
    })
}

// ---- Local Miner (11000813, 11000814, 11000847) ------------------------------------------------------------------

/// Local Miner (11000813), Morgo City (map 10060000): directions to the city's landmarks.
pub const LOCAL_MINER_1: EventDef = event_def(11000813, "Script.M10060000.S11000813", EventKind::Npc, local_miner);

/// Local Miner (11000814), Morgo City (map 10060000): directions to the city's landmarks.
pub const LOCAL_MINER_2: EventDef = event_def(11000814, "Script.M10060000.S11000814", EventKind::Npc, local_miner);

/// Local Miner (11000847), Morgo City (map 10060000): directions to the city's landmarks.
pub const LOCAL_MINER_3: EventDef = event_def(11000847, "Script.M10060000.S11000847", EventKind::Npc, local_miner);

fn local_miner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        let opts = [
            "Morgo International Airport",
            "Merchant Airport",
            "Morgo Government Building Plaza",
            "Merchant Guild Headquarters",
            "Street Stalls",
            "Tavern Plaza",
            "Nowhere",
        ];
        let (text, x, y) = match ctx.select("Where are you headed?", "", &opts).await? {
            1 => ("You know Morgo International Airport, right?$R;Follow the arrows and you'll find it$R;$PThe Flying Garden to Warship Island is running now$R;$RThere used to be a Flying Garden to Aiensaus$R;but it's not running now$R;$PIt's because of the bad relations between countries$R;It's really inconvenient...$R;", 218, 172),
            2 => ("You know the Merchant International Airport, right?$R;Follow the arrows and you'll find it$R;$PIt's the Merchant Guild's airport,$R;but ordinary people can use it too$R;$RThough the fees are quite high...$R;$PTo what's called the 'Tower of Light',$R;built in the age of mechanical civilization,$R;the Flying Garden runs regularly.$R;$RI hear ancient relics and machinery are everywhere$R;", 42, 129),
            3 => ("Of course you know the Morgo Government Building Plaza$R;Follow the arrows and you'll find it$R;$PThe Morgo Government Building and the Morgo Mercenary Corps Headquarters...$R;$ROr the Warrior Guild Branch, etc.$R;It's where all the important facilities are concentrated$R;$PThey introduce many jobs to adventurers,$R;you should give it a try.$R;", 140, 65),
            4 => ("Of course you know the Merchant Guild Headquarters$R;Follow the arrows and you'll find it$R;$RThey sell 'tickets' to the Tower of Light$R;$PLet me tell you first...$R;Better not to go$R;$PIt used to be a famous business district$R;where many good merchants and big merchants gathered$R;$RBut now it's different,$R;now it's controlled by powerful local tycoons$R and big merchant houses$R;Even ordinary backpacks and leather shoes$R;have prices that are shockingly expensive$R;Only money-loving people would go there$R;$PFinish your business and get out quickly,$R;be careful not to be cheated.$R;Best not to go there$R;$RIf you want to deal with merchants,$R;the street stall merchants are enough$R;$POh dear~$R;$RWhen Mr. Gurudu was around$R;it wasn't like this$R;", 80, 152),
            5 => ("Of course you know the street stalls$R;Follow the arrows and you'll find them$R;$RThere are various stalls,$R;food, medicine and other adventure necessities$R;can usually be found there$R;", 137, 189),
            6 => ("Of course you know the Tavern Plaza$R;Follow the arrows and you'll find it$R;$RThere's a tavern and weapon shop nearby,$R;miners often use it$R;$PThis city also has a cafe where pets gather.$R;$RGo find it when you have time.$R;", 151, 163),
            _ => return Ok(()),
        };
        ctx.say(131, text)?;
        ctx.navigate(x, y)
    })
}

// ---- Mercenary Corps Guard (11000839), Miner (11000811) ----------------------------------------------------------

/// Mercenary Corps Guard (11000839), Morgo City (map 10060000): one line about the headquarters.
pub const MERCENARY_GUARD: EventDef =
    event_def(11000839, "Script.M10060000.S11000839", EventKind::Npc, mercenary_guard);

fn mercenary_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is the Mercenary Corps Headquarters$R;") })
}

/// Miner (11000811), Morgo City (map 10060000): one line about the charcoal mine.
pub const MINER: EventDef = event_def(11000811, "Script.M10060000.S11000811", EventKind::Npc, miner);

fn miner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is where Morgo Charcoal is mined$R;") })
}

// ---- Miner Apprentice (11000848, 11000849) -----------------------------------------------------------------------

/// Miner Apprentice (11000848), Morgo City (map 10060000): the lift to (89, 145) for 100 gold.
pub const MINER_APPRENTICE_1: EventDef =
    event_def(11000848, "Script.M10060000.S11000848", EventKind::Npc, miner_apprentice_1);

fn miner_apprentice_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(lift(ctx, 89, 145))
}

/// Miner Apprentice (11000849), Morgo City (map 10060000): the lift to (145, 144) for 100 gold.
pub const MINER_APPRENTICE_2: EventDef =
    event_def(11000849, "Script.M10060000.S11000849", EventKind::Npc, miner_apprentice_2);

fn miner_apprentice_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(lift(ctx, 145, 144))
}

/// Takes 100 gold and warps the PC to (`x`, `y`) on map 10060000.
async fn lift(ctx: &mut ScriptCtx, x: u8, y: u8) -> ScriptResult {
    ctx.say(255, "Hmm...$R;$RGive me 100 gold$R;and I'll let you ride the lift.$R;")?;
    if ctx.select("Pay 100 gold?", "", &["Pay", "Don't Pay"]).await? != 1 {
        return Ok(());
    }
    if ctx.pc_mut(|pc| pc.gold() <= 99)? {
        ctx.play_sound(2041, false, 100, 50)?;
        return ctx.say(255, "Not enough money?$R;");
    }
    ctx.play_sound(2060, false, 100, 50)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 100))?;
    ctx.say(255, "Thanks...$R;")?;
    ctx.say(255, "Come! Next customer!$R;")?;
    ctx.warp(10060000, x, y)
}

// ---- Morgan Bulletin Board (12001057, 12001058, 12001059, 12001060) ----------------------------------------------

/// Morgan Bulletin Board (12001057), Morgo City (map 10060000): opens board 8.
pub const BULLETIN_BOARD_1: EventDef =
    event_def(12001057, "Script.M10060000.S12001057", EventKind::Npc, bulletin_board);

/// Morgan Bulletin Board (12001058), Morgo City (map 10060000): opens board 8.
pub const BULLETIN_BOARD_2: EventDef =
    event_def(12001058, "Script.M10060000.S12001058", EventKind::Npc, bulletin_board);

/// Morgan Bulletin Board (12001059), Morgo City (map 10060000): opens board 8.
pub const BULLETIN_BOARD_3: EventDef =
    event_def(12001059, "Script.M10060000.S12001059", EventKind::Npc, bulletin_board);

/// Morgan Bulletin Board (12001060), Morgo City (map 10060000): opens board 8.
pub const BULLETIN_BOARD_4: EventDef =
    event_def(12001060, "Script.M10060000.S12001060", EventKind::Npc, bulletin_board);

fn bulletin_board(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_bbs(8, 0).await })
}

// ---- Morgan City Guard (11000819, 11000820) ----------------------------------------------------------------------

/// Morgan City Guard (11000819), Morgo City (map 10060000): stays silent.
pub const CITY_GUARD_1: EventDef = event_def(11000819, "Script.M10060000.S11000819", EventKind::Npc, city_guard_1);

fn city_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "......$R;") })
}

/// Morgan City Guard (11000820), Morgo City (map 10060000): names the city.
pub const CITY_GUARD_2: EventDef = event_def(11000820, "Script.M10060000.S11000820", EventKind::Npc, city_guard_2);

fn city_guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is Morgo City$R;") })
}

// ---- Otto Craftsman (11000822) -----------------------------------------------------------------------------------

/// Otto Craftsman (11000822), Morgo City (map 10060000): talks business with the miner.
pub const OTTO_CRAFTSMAN: EventDef =
    event_def(11000822, "Script.M10060000.S11000822", EventKind::Npc, otto_craftsman);

fn otto_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "The quantity is too small$R;$RWould the goods sold in the west be better?$R;")?;
        ctx.say_npc(11000811, 131, "But you know there's the$R;'Merchant Guild Headquarters' in the west, right?$R;$PThe headquarters representative won't yield to us?$R;$RBuilding that structure cost tens of millions in gold$R;")?;
        ctx.say(131, "We still need to negotiate$R;$REven though they won't yield...$R;Then let's investigate if there's a good spot in the east$R;")?;
        ctx.say_npc(11000811, 131, "Understood$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    AIRPORT_PHARMACY,
    AIRPORT_STAFF_MORGO,
    AIRPORT_STAFF_MERCHANT,
    APPRAISER,
    BENA,
    FOOD_SHOP,
    FRANZ,
    GRAND_MERCHANT_CATHEDRAL,
    GUILD_MERCHANT,
    ITEM_REFINER,
    LAUBACH,
    LOCAL_MINER_1,
    LOCAL_MINER_2,
    LOCAL_MINER_3,
    MERCENARY_GUARD,
    MINER,
    MINER_APPRENTICE_1,
    MINER_APPRENTICE_2,
    BULLETIN_BOARD_1,
    BULLETIN_BOARD_2,
    BULLETIN_BOARD_3,
    BULLETIN_BOARD_4,
    CITY_GUARD_1,
    CITY_GUARD_2,
    OTTO_CRAFTSMAN,
];
