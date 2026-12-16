//! Tonka Island town square (map 10062000), part one: the gossip women, the guide robot, the guild merchant, the
//! research lab guard, the helper shop, the item refiner, the kind Humura, Lydia's assistant, the Maimai Island
//! flying garden guide and the mandrake.

use futures::future::BoxFuture;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::pc::today;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Tangka, World_01};

// ---- Tonka Island: Gossip Woman (11001033, 11001034) ------------------------------------------------------------

const GOSSIP_A: u32 = 11001033;
const GOSSIP_B: u32 = 11001034;

/// Gossip Woman (11001033), Tonka Island (map 10062000): trades gossip with her neighbour.
pub const GOSSIP_WOMAN_1: EventDef = event_def(GOSSIP_A, "Script.M10062000.S11001033", EventKind::Npc, gossip_woman_1);

fn gossip_woman_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say(131, "Are you there, ma'am, did you hear?$R;")?;
        ctx.say_npc(GOSSIP_B, 131, "Oh my,$R;really?$R;$RTell me again.$R;")
    })
}

/// Gossip Woman (11001034), Tonka Island (map 10062000): trades gossip with her neighbour.
pub const GOSSIP_WOMAN_2: EventDef = event_def(GOSSIP_B, "Script.M10062000.S11001034", EventKind::Npc, gossip_woman_2);

fn gossip_woman_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(GOSSIP_A, 131, "Are you there, ma'am, did you hear?$R;")?;
        ctx.say_npc(GOSSIP_B, 131, "Oh my,$R;really?$R;$RTell me again.$R;")
    })
}

// ---- Tonka Island: Guide Robot (11001065) ------------------------------------------------------------------------

/// Guide Robot (11001065), Tonka Island (map 10062000): a town tour on the first talk, then navigation arrows to the
/// main buildings.
pub const GUIDE_ROBOT: EventDef = event_def(11001065, "Script.M10062000.S11001065", EventKind::Npc, guide_robot);

fn guide_robot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(Tangka::TalkedToGuideRobot))?;
        ctx.navigate_cancel()?;
        if !talked {
            ctx.say(131, "Welcome to the workshop city of Tonka$R;I am the guide system$R;$PTonka City is a city$R;famous for its marionettes and flying gardens$R;$RThere are many precious marionette workshops or$R;research workshops modifying flying gardens.$R;$PIf you'd like, I can give a brief explanation.$R;What will you do?$R;")?;
            if ctx.select("What to do?", "", &["Please explain", "No need"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Tangka::TalkedToGuideRobot, true))?;
                ctx.say(131, "Then, let me begin the explanation!$R;$PThe brick building you can see to the east$R;is the marionette research facility.$R;$RThe Marionette Headquarters and$R;the Tonka army called 'Dolus'$R;are jointly researching marionettes.$R;$PWhat they research here concerns$R;the existence and state of marionettes,$R;$Rwhich is fairly dull content for most people.$R;")?;
                ctx.say(131, "If you want a marionette,$R;$Rplease check out the 'Private Workshops'.$R;$PSee the cylindrical building to the west?$R;That's the 'Private Workshops'.$R;$RIt's a special economic zone where anyone can come and go freely$R;so many craftsmen gather there.$R;$PThe most skilled craftsmen$R have their own private workshops.$R;$RYou might be able to get a marionette there.$R;")?;
                ctx.say(131, "If you head west along the craftsman street,$R;you'll find a huge flying garden factory.$R;$PIt provides various services$R related to flying gardens, from$R assembly to modification, all in one place$R;$RIf you're not satisfied with your flying garden$R go take a look.$R;$POne thing to note, you'll need a lot of that...$R;that... money...$R;$ROf course I don't have that much money,$R I get by on a meager salary,$R;$Rbut I'm content with that... hahaha$R;")?;
                ctx.say(131, "Looking north from the craftsman street intersection,$R you can see the Mechanical Master Headquarters.$R;$RThere are bipedal robots stopped on the street,$R;you'll know it right away.$R;$PMost of the machinery in this world is made at this headquarters.$R;$RActually, I'm from there too...$R;It's a bit embarrassing to praise myself,$R;$Rbut the technology here is truly world-class.$R;It really can't be compared with anywhere else.$R;$POnly there are no investors who recognize the technology,$R so...$R;$RThe Mechanical Master Guild has always been poor,$R;so could you maybe donate...$R;")?;
                ctx.say(131, "Going south to the hill from the craftsman street intersection,$R there's a residential and shopping street.$R;$PIt's called a shopping street,$R but only the local residents come,$R;so I'm not sure if there's anything that travelers from afar$R would like.$R;")?;
                ctx.say(131, "There's also a park with a giant Pino statue on the hill.$R;$ROh right, you can see it from here too.$R;$PIt's also a landmark of this town.$R;It's quite a lively street$R for stalls, merchants, and revival warriors.$R;$RGo take a look,$R;$PI'll recommend something good.$R;I hear that Pino statue has a secret button.$R;$PWell, the rest$R you can go see for yourself.$R;It's no fun if I tell you everything.$R;$POh dear, I've talked too long.$R;Thank you for listening.$R;$RHave a wonderful journey.$R;$RGoodbye$R;")?;
            }
            return Ok(());
        }
        let opts = [
            "Airport",
            "Marionette Headquarters",
            "Dolus Army HQ",
            "Marionette Research Lab",
            "Mechanical Master HQ",
            "Flying Garden Factory",
            "Tonka Building",
            "Shopping Street",
            "Cancel",
        ];
        match ctx.select("Where would you like me to introduce, please choose.", "", &opts).await? {
            1 => ctx.say(131, "The airport is right behind, you don't need a guide right?$R;$RAt the airport you can board the$R flying garden to Iansaus.$R;$POne ride costs 100 gold, but the$R Hallelujah kid there is afraid of dogs...$R;If you bring a dog along...$R;Well, just pretend you didn't hear that.$R;"),
            2 => {
                ctx.navigate(180, 146)?;
                ctx.say(131, "The Marionette Headquarters is the brick building$R to the east.$R;$RI'll mark it with an arrow and lead you to the entrance.$R;$PThey sell stone statue product catalogs$R;and provide stone statue making,$R;publishing stone statue catalogs,$R;monster appearance design and other services$R;$PThe headquarters representative used to be a very gentle and kind person,$R;but recently doesn't look so good...$R;$RI'm worried something might be wrong$R;")
            }
            3 => {
                ctx.navigate(173, 121)?;
                ctx.say(131, "The Dolus Army HQ is$R the brick building you see to the east.$R;$PThe Dolus Army is a Tonka defense force$R;made up of marionette masters.$R;$RThere are few personnel, mostly marionettes.$R;$PSpecial marionettes called Yeld marionettes,$R;I hear they can control dozens...$R no, sometimes hundreds of marionettes,$R;in battle.$R;$PIt's a very special unit, so it doesn't accept mercenaries.$R;$RI'll just guide you there now,$R but you'd be turned away anyway.$R;")
            }
            4 => {
                ctx.navigate(210, 100)?;
                ctx.say(131, "The brick building you see to the east from here is$R;the marionette research facility.$R;$RThe research facility is divided into$R the 1st and 2nd Research Labs.$R;$PThe 1st Research Lab studies how to obtain marionettes$R;and their characteristics.$R;$RIf you use a marionette, why not listen?$R;$RYou might hear useful information.$R;$PThe 2nd Research Lab is right next to the 1st.$R;But everything is military secret,$R;$Rthe Hallelujah at the entrance won't let strangers in.$R;$PThis is just my opinion,$R;but that Hallelujah is strange.$R;$RWhether it's scared or just cold I'm not sure.$R;Hard to believe it's a marionette like me$R;$RBest to avoid it.$R;$PWell then, let me take you to the 1st Research Lab first.$R;")
            }
            5 => {
                ctx.navigate(132, 27)?;
                ctx.say(131, "The blue concrete building you see to the northwest from here is$R;the Mechanical Master Headquarters.$R;$RI'll mark it with an arrow and lead you to the entrance.$R;$PThe security robots in this town and$R the guide systems in Acropolis$R;are all made at the headquarters.$R;$PI'm a higher-grade model among guide systems,$R;compared to ordinary guide systems$R;my language function is more human-like.$R;$PNo rejection feeling, but because I'm too noisy,$R I often get scolded.$R;$ROh, let me stop chatting and lead the way.$R;$RI'm sorry$R;")
            }
            6 => {
                ctx.navigate(73, 70)?;
                ctx.say(131, "The flying garden factory is in the northwest.$R;$RIt's a really huge factory,$R;I'll mark it with an arrow and show you around$R;$PFlying garden assembly$R;Furniture sales$R;Wood processing and so on.$R;$PMm... as long as you have that (money),$R this is a place you'll find$R extremely enjoyable.$R;")
            }
            7 => {
                ctx.navigate(93, 151)?;
                ctx.say(131, "The Tonka Hall is in the southwest$R;$RI'll mark it with an arrow and lead you to the entrance.$R;$PAlthough the mayor is here, the$R;guild's power is too strong here,$R there's not much for him to do.$R;$PYou often see him changing street lamp bulbs,$R;spending time with the elderly,$R;or watching the children play in the park.$R;$POh right.$R;$RA cleanup project is being conducted$R;you should definitely go see.$R;")
            }
            8 => {
                ctx.navigate(72, 161)?;
                ctx.say(131, "The shopping street is in the south.$R;$RI'll mark it with an arrow,$R and lead you to the shopping street entrance.$R;$PThere's a tailor shop$R;weapon shop$R;antique shop$R;tavern, all shops the residents use$R;$PIt's a bit far$R;$RNearby there's also a shop and gem dealer$R;")
            }
            _ => Ok(()),
        }
    })
}

// ---- Tonka Island: Guild Merchant (11001040) ---------------------------------------------------------------------

const GUILD_MERCHANT_TITLE: &str = "Guild Merchant";

/// Guild Merchant (11001040), Tonka Island (map 10062000): shop 218, the bank, the Tonka warehouse for 100 gold and
/// Token Jewels.
pub const GUILD_MERCHANT: EventDef = event_def(11001040, "Script.M10062000.S11001040", EventKind::Npc, guild_merchant);

fn guild_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_merchant_menu(ctx, 218, 100, WarehousePlace::Tonka))
}

/// The guild merchant menu: buy and sell in `shop`, the bank, the warehouse at `place` for `ware_fee` gold, and the
/// Token Jewel service.
async fn guild_merchant_menu(ctx: &mut ScriptCtx, shop: u32, ware_fee: i64, place: WarehousePlace) -> ScriptResult {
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

// ---- Tonka Island: Hallelujah (11001032) -------------------------------------------------------------------------

/// Hallelujah (11001032), Tonka Island (map 10062000): guards the research lab entrance.
pub const HALLELUJAH: EventDef = event_def(11001032, "Script.M10062000.S11001032", EventKind::Npc, hallelujah);

fn hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Ah,$R;$RThis is where important research is conducted.$R You can't enter.$R;")
    })
}

// ---- Tonka Island: Hello (11001043) ------------------------------------------------------------------------------

/// Hello (11001043), Tonka Island (map 10062000): says hello.
pub const HELLO: EventDef = event_def(11001043, "Script.M10062000.S11001043", EventKind::Npc, hello);

fn hello(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "Hello~$R;") })
}

// ---- Tonka Island: Helper Hallelujah (11001140) ------------------------------------------------------------------

/// Shop of Sunday; Monday to Saturday follow as 212..=217.
const SUNDAY_SHOP: u32 = 211;

/// Helper Hallelujah (11001140), Tonka Island (map 10062000): opens the shop of the weekday (211 to 217); a GM picks
/// the day.
pub const HELPER_HALLELUJAH: EventDef =
    event_def(11001140, "Script.M10062000.S11001140", EventKind::Npc, helper_hallelujah);

fn helper_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            let opts = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
            let day = ctx.select("Administrator menu", "", &opts).await?;
            if (1..=7).contains(&day) {
                ctx.open_shop_buy(SUNDAY_SHOP + u32::from(day) - 1).await?;
            }
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "Hehe$R;We love working$R;");
        }
        ctx.say(131, "If there's anything you want to buy, just say so.$R;I'll give you a discount!$R;")?;
        // weekday 0 = Sunday
        if let Ok(wday) = today("%w").parse::<u32>() {
            ctx.open_shop_buy(SUNDAY_SHOP + wday).await?;
        }
        ctx.say(131, "The merchandise changes daily!!$R;")
    })
}

fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

// ---- Tonka Island: Item Refiner (11001035) -----------------------------------------------------------------------

const REFINER: &str = "Item Refiner";

/// Item Refiner (11001035), Tonka Island (map 10062000): hair tonic tutorial, treasure boxes, synthesis and the
/// repair toolbox shop.
pub const ITEM_REFINER: EventDef = event_def(11001035, "Script.M10062000.S11001035", EventKind::Npc, item_refiner);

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
        let opts = [box_opt.as_str(), "Refine Item", "Medicine Synthesis", "Wood Processing", "Buy Repair Toolbox", "Cancel"];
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
    let started = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::HairTonicQuestStarted))?;
    if started {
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

// ---- Tonka Island: Kellmel (11001072) ----------------------------------------------------------------------------

/// Kellmel (11001072), Tonka Island (map 10062000): has nothing to say.
pub const KELLMEL: EventDef = event_def(11001072, "Script.M10062000.S11001072", EventKind::Npc, kellmel);

fn kellmel(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

// ---- Tonka Island: Kind Humura (11001021) ------------------------------------------------------------------------

const HEALTH_DRINK: u32 = 10000305;
const WINGS_OF_FLAME: u32 = 10018301;

/// Kind Humura (11001021), Tonka Island (map 10062000): trades Wings of Flame for a Health Nutrition Drink.
pub const KIND_HUMURA: EventDef = event_def(11001021, "Script.M10062000.S11001021", EventKind::Npc, kind_humura);

fn kind_humura(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(HEALTH_DRINK)? >= 1 {
            ctx.say(131, "Ah, isn't that$R;a 'Health Nutrition Drink'?$R;$RSorry to ask, but could you give me one?$R;")?;
            if ctx.select("What to do?", "", &["Don't give", "Sure"]).await? != 2 {
                return Ok(());
            }
            if !ctx.check_inventory(WINGS_OF_FLAME, 1)? {
                return ctx.say(131, "Thank you$R;I'd like to thank you,$R;but it looks like your bags are too full.$R;Sorry, could you reduce your luggage a bit$R;and come find me again?$R;");
            }
            // security: the drink is taken in the same step as the wings, so a drink dropped during the menu buys
            // nothing
            if !ctx.exchange(&[(HEALTH_DRINK, 1)], &[(WINGS_OF_FLAME, 1)])? {
                return Ok(());
            }
            ctx.say(131, "Thank you$R;Here's a gift to express my gratitude,$R;please accept it$R;")?;
            ctx.say_npc(0, 131, "Whoa!$R;")?;
            ctx.say(131, "Didn't you know?$R;My wings can turn into gold.$R;$RIf you don't know how to use it, ask someone.$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say_npc(0, 131, "Obtained 'Wings of Flame'$R;");
        }
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "This body once carried me around the world,$R;but how time flies,$R;$Rcould you spare me a 'Health Nutrition Drink'?$R;");
        }
        ctx.say(131, "There's still a bit left,$R;keep going$R;")
    })
}

// ---- Tonka Island: Lydia's Assistant (11001056) ------------------------------------------------------------------

/// Lydia's Assistant (11001056), Tonka Island (map 10062000): talks about the private workshop.
pub const LYDIAS_ASSISTANT: EventDef =
    event_def(11001056, "Script.M10062000.S11001056", EventKind::Npc, lydias_assistant);

fn lydias_assistant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            ctx.say_npc(11001022, 131, "So, can I stay here for a while?$R;")?;
            ctx.say(131, "Well......$R;Lydia failed in an experiment...$R and got really irritable...$R;$RI want to stay away from here for a while$R beep beep...$R;")?;
            return ctx.say_npc(11001022, 131, "Ah, I see.$R;Better steer clear for a bit!$R;");
        }
        ctx.say(131, "We're craftsman assistants$R;running this private workshop!$R;$RAll the craftsmen around here use$R;marionettes they made themselves as assistants.$R;")
    })
}

// ---- Tonka Island: Maimai Island Guide (11001058) ----------------------------------------------------------------

const MAIMAI_MAP: u32 = 10059000;

/// Maimai Island Guide (11001058), Tonka Island (map 10062000): flies the PC to Maimai Island for 200 gold, or for
/// free to a holder of skill 706 who shakes hands.
pub const MAIMAI_ISLAND_GUIDE: EventDef =
    event_def(11001058, "Script.M10062000.S11001058", EventKind::Npc, maimai_island_guide);

fn maimai_island_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say(131, "Departing for Maimai Island shortly.$R;")?;
        let (fan, name) =
            ctx.pc_mut(|pc| (pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706), pc.name.clone()))?;
        if fan {
            ctx.say(131, &format!("Wh-what?$R;You're {name}, aren't you?$R;$RWow, I'm a fan!$R;Oh, please shake my hand!$R;"))?;
            match ctx.select("What will you do?", "", &["Refuse!", "Shake hands"]).await? {
                1 => {
                    ctx.say(131, "W-what...$R;Bit of a different image than I thought...$R;")?;
                    paid_ride(ctx).await?;
                }
                2 => {
                    ctx.say(131, "Wow, thank you.$R;I'll never wash this hand for the rest of my life!$R;$ROh that's right, as a token of my appreciation,$R;would you like a free ride to Maimai Island?$R;Of course, on the house!$R;")?;
                    if ctx.select("What will you do?", "", &["Decline", "Take the ride"]).await? == 2 {
                        depart(ctx)?;
                    }
                }
                _ => {}
            }
            return Ok(());
        }
        paid_ride(ctx).await
    })
}

/// The 200 gold boarding menu.
async fn paid_ride(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.select("What will you do?", "", &["Don't board", "Board (200 Gold)"]).await? != 2 {
        return Ok(());
    }
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() <= 199 {
            return false;
        }
        pc.set_gold(pc.gold() - 200);
        true
    })?;
    if !paid {
        ctx.play_sound(2041, false, 100, 50)?;
        return ctx.say(131, "You don't have enough money.$R;");
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, "Paid 200 Gold.$R;")?;
    ctx.say(131, "Welcome aboard the flying garden, please.$R;")?;
    depart(ctx)
}

/// The departure: sounds, the take-off effect, then the warp to Maimai Island.
fn depart(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2426, false, 100, 50)?;
    ctx.say(131, "Departing for Maimai Island!$R;")?;
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.show_effect_at(94, 215, 8066)?;
    ctx.wait(2000)?;
    ctx.warp(MAIMAI_MAP, 70, 148)
}

// ---- Tonka Island: Mandrake (11001063) ---------------------------------------------------------------------------

/// Mandrake (11001063), Tonka Island (map 10062000): complains about Emils.
pub const MANDRAKE: EventDef = event_def(11001063, "Script.M10062000.S11001063", EventKind::Npc, mandrake);

fn mandrake(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.marionette.is_some())? {
            return ctx.say(131, "Dealing with Emils$R is really tough work$R;");
        }
        ctx.say(131, "Hello..$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    GOSSIP_WOMAN_1,
    GOSSIP_WOMAN_2,
    GUIDE_ROBOT,
    GUILD_MERCHANT,
    HALLELUJAH,
    HELLO,
    HELPER_HALLELUJAH,
    ITEM_REFINER,
    KELLMEL,
    KIND_HUMURA,
    LYDIAS_ASSISTANT,
    MAIMAI_ISLAND_GUIDE,
    MANDRAKE,
];
