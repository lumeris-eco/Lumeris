//! Iron City upper section: the tailor shop clerk, gate guards, the communications unit, Dream-Seeing Hallelujah's
//! card exchange, the flower-selling girl, the furniture craftsman, the Mercenary Corps guard, the recycle device,
//! the revival warrior, trash cans, the town guide, and the Air Force and Council buildings.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, npc_name};
use lumeris_scripts::flags::{AYEFlags, FGarden, JJJRFlags, Job2X_11, Neko_01, Neko_06, World_01};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Iron City Tailor Shop: Tailor Shop Clerk (11000279) ----------------------------------------------------------

/// Tailor Shop Clerk (11000279), Iron City Tailor Shop (map 30020003): buy and sell shop 96.
pub const TAILOR_SHOP_CLERK: EventDef =
    event_def(11000279, "Script.M30020003.S11000279", EventKind::Npc, tailor_shop_clerk);

fn tailor_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome!", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(96).await?,
            2 => ctx.open_shop_sell(96).await?,
            _ => {}
        }
        ctx.say(131, "Come again!$R;")
    })
}

// ---- Iron City Upper Floor: guards ---------------------------------------------------------------------------------

/// Aion City Guard (11000307), Iron City Upper Floor (map 10063100): points out the Council.
pub const COUNCIL_GUARD_1: EventDef = event_def(11000307, "Script.M10063100.S11000307", EventKind::Npc, council_guard);

/// Aion City Guard (11000308), Iron City Upper Floor (map 10063100): points out the Council.
pub const COUNCIL_GUARD_2: EventDef = event_def(11000308, "Script.M10063100.S11000308", EventKind::Npc, council_guard);

fn council_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is the Council.$R;") })
}

/// Aion City Guard (11000309), Iron City Upper Floor (map 10063100): points out the Contract Building.
pub const CONTRACT_GUARD_1: EventDef =
    event_def(11000309, "Script.M10063100.S11000309", EventKind::Npc, contract_guard);

/// Aion City Guard (11000310), Iron City Upper Floor (map 10063100): points out the Contract Building.
pub const CONTRACT_GUARD_2: EventDef =
    event_def(11000310, "Script.M10063100.S11000310", EventKind::Npc, contract_guard);

fn contract_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is the Contract Building.$R;") })
}

/// Air Force Guard (11000303), Iron City Upper Floor (map 10063100): points out Air Force Headquarters.
pub const AIR_FORCE_GUARD_1: EventDef =
    event_def(11000303, "Script.M10063100.S11000303", EventKind::Npc, air_force_guard_1);

fn air_force_guard_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is Air Force Headquarters.$R;") })
}

/// Air Force Guard (11000304), Iron City Upper Floor (map 10063100): points out the Air Force airfield.
pub const AIR_FORCE_GUARD_2: EventDef =
    event_def(11000304, "Script.M10063100.S11000304", EventKind::Npc, air_force_guard_2);

fn air_force_guard_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "This is the Air Force exclusive Flying Garden airfield.$R;") })
}

// ---- Iron City Upper Floor: idle objects -------------------------------------------------------------------------

/// Cool Bike (12001188), Iron City Upper Floor (map 10063100): nothing to say.
pub const COOL_BIKE: EventDef = event_def(12001188, "Script.M10063100.S12001188", EventKind::Npc, nothing);

// ---- Iron City Upper Floor: Dispatch Unit (11000319, 11000320) ---------------------------------------------------

const COUNCIL_WAY: &str = "The big building in the center$R;is the Council.$R;";

/// Dispatch Unit (11000319), Iron City Upper Floor (map 10063100): gives directions and marks the way.
pub const DISPATCH_UNIT_1: EventDef =
    event_def(11000319, "Script.M10063100.S11000319", EventKind::Npc, dispatch_unit_1);

fn dispatch_unit_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "We are the Communications Unit.$R;We know all the information about this city.$R;")?;
        match ctx
            .select("Need directions?", "", &["Mercenary Corps HQ", "Council", "Air Force HQ", "No thanks"])
            .await?
        {
            1 => ctx.say(131, "Where the mercenary uncle is,$R;that's the Mercenary Corps HQ.$R;"),
            2 => {
                ctx.say(131, COUNCIL_WAY)?;
                ctx.navigate(45, 103)
            }
            3 => {
                ctx.say(131, "From the Council, walk a bit further$R;and you'll find Air Force HQ.$R;")?;
                ctx.navigate(41, 71)
            }
            _ => Ok(()),
        }
    })
}

/// Dispatch Unit (11000320), Iron City Upper Floor (map 10063100): gives directions and marks the way.
pub const DISPATCH_UNIT_2: EventDef =
    event_def(11000320, "Script.M10063100.S11000320", EventKind::Npc, dispatch_unit_2);

fn dispatch_unit_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "We are the Communications Unit.$R;We know all the information about this city.$R;")?;
        match ctx.select("Need directions?", "", &["Air Force HQ", "Council", "Mercenary Corps HQ", "No"]).await? {
            1 => ctx.say(131, "That place$R;is the Air Force HQ.$R;"),
            2 => {
                ctx.say(131, COUNCIL_WAY)?;
                ctx.navigate(45, 103)
            }
            3 => {
                ctx.say(131, "From the Council, walk a bit further$R;to find the Mercenary Corps HQ.$R;")?;
                ctx.navigate(44, 156)
            }
            _ => Ok(()),
        }
    })
}

// ---- Iron City Upper Floor: Dream-Seeing Hallelujah (11002090) ---------------------------------------------------

const HALLELUJAH: u32 = 11001973;
const HALLELUJAH_TITLE: &str = "Dream-Seeing Hallelujah";
const IRIS_CARD: u32 = 10067300;
const IRIS_CARD_5: u32 = 10067310;
const IRIS_CARD_10: u32 = 10067320;
const EX_IRIS_CARD_5: u32 = 16003300;
const EX_IRIS_CARD_10: u32 = 16003310;
const NO_CARD: &str = "Oh, it seems you don't have$R;that Blank Iris Card.$R;";
const IS_THAT_SO: &str = "Is that so.$R;";

/// Dreaming Hallelujah (11002090), Iron City Upper Floor (map 10063100): opens blank Iris cards into random cards.
pub const DREAMING_HALLELUJAH: EventDef =
    event_def(11002090, "Script.M10063100.S11002090", EventKind::Npc, dreaming_hallelujah);

fn dreaming_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_npc_t(
            HALLELUJAH,
            131,
            &format!("Good day,$R;{name}, my lady.$R;Is there something I can do for you?$R;"),
            HALLELUJAH_TITLE,
        )?;
        let opts = ["Nothing in particular", "Exchange cards", "Exchange EX cards", "Who are you?"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.say_npc_t(HALLELUJAH, 131, IS_THAT_SO, HALLELUJAH_TITLE),
            2 => {
                let opts = ["Blank Iris Card", "Blank Iris Card UC", "Blank Iris Card 5", "Blank Iris Card 10", "Cancel"];
                let (card, draws) = match ctx.select("Which would you like to exchange?", "", &opts).await? {
                    1 => (IRIS_CARD, 1),
                    2 => return ctx.say_npc_t(HALLELUJAH, 131, NO_CARD, HALLELUJAH_TITLE),
                    3 => (IRIS_CARD_5, 5),
                    4 => (IRIS_CARD_10, 10),
                    5 => return ctx.say_npc_t(HALLELUJAH, 131, IS_THAT_SO, HALLELUJAH_TITLE),
                    _ => return Ok(()),
                };
                if ctx.count_item(card)? >= 1 {
                    return pour_feelings(ctx, card, draws, "Irisx4").await;
                }
                ctx.say_npc_t(HALLELUJAH, 131, NO_CARD, HALLELUJAH_TITLE)
            }
            3 => {
                let opts = ["EX Blank Iris Card 5", "EX Blank Iris Card 10", "Cancel"];
                let (card, draws) = match ctx.select("Which would you like to exchange?", "", &opts).await? {
                    1 => (EX_IRIS_CARD_5, 5),
                    2 => (EX_IRIS_CARD_10, 10),
                    _ => return Ok(()),
                };
                if ctx.count_item(card)? >= 1 {
                    return pour_feelings(ctx, card, draws, "Iris4").await;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    })
}

/// Asks which hand to use, then turns one `card` into `draws` draws of treasure `group`.
async fn pour_feelings(ctx: &mut ScriptCtx, card: u32, draws: u32, group: &str) -> ScriptResult {
    ctx.say_npc_t(
        HALLELUJAH,
        131,
        "Well then, with my right hand or left hand,$R;which shall I pour my feelings into?$R;Or perhaps it would be better$R;to use both hands?$R;",
        HALLELUJAH_TITLE,
    )?;
    let hands = ["Right hand", "Left hand", "Both hands", "Actually, cancel"];
    if ctx.select("Which hand shall I pour the feelings into?", "", &hands).await? == 4 {
        return Ok(());
    }
    // security: the card is taken after the menu and before the draws, so a card dropped during the menu ends the
    // talk without a reward
    ctx.take_item(card, 1)?;
    for _ in 0..draws {
        ctx.give_random_treasure(group)?;
    }
    Ok(())
}

// ---- Iron City Upper Floor: Feiji (11000553) ----------------------------------------------------------------------

/// Feiji (11000553), Iron City Upper Floor (map 10063100): a tourist looking for the mine.
pub const FEIJI: EventDef = event_def(11000553, "Script.M10063100.S11000553", EventKind::Npc, feiji);

fn feiji(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "I came here because I heard$R;this place has the world's largest mine,$R;$Rbut where exactly is the mine?$R;$PUgh, it's so hot.$R;")
    })
}

// ---- Iron City Upper Floor: Flower-Selling Girl (11000573) -------------------------------------------------------

const FLOWER: u32 = 10005300;
const FLOWER_PITCH: &str = "Flowers! Flowers!$R;1 gold each.$R;";
const BAG_FULL: &str = "Your bag is too full. Sort it out and come back.$R;";
const NO_MONEY: &str = "Not enough money.$R;";

/// Flower-Selling Girl (11000573), Iron City Upper Floor (map 10063100): sells a flower for 1 gold, with a skill
/// point on the first purchase and the Ice Flower hint for Rangers on their job change.
pub const FLOWER_GIRL: EventDef = event_def(11000573, "Script.M10063100.S11000573", EventKind::Npc, flower_girl);

fn flower_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, started, bought, ranger) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::TalkedToFlowerGirl),
                pc.c_mask.test_flag(Job2X_11::JobChangeStarted),
                pc.c_mask.test_flag(Job2X_11::BoughtFlower),
                pc.job == PcJob::RANGER,
            )
        })?;
        if !talked {
            ctx.say(131, FLOWER_PITCH)?;
            if ctx.select("Buy a flower?", "", &["Buy", "Don't buy"]).await? != 1 {
                return Ok(());
            }
            // security: the once-flag is read again after the menu, so a second window cannot buy the bonus twice
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(AYEFlags::TalkedToFlowerGirl))? {
                return Ok(());
            }
            if !buy_flower(ctx)? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToFlowerGirl, true))?;
            ctx.skill_point_bonus(0, 1)?;
            ctx.say(131, "The flower is singing.$R;")?;
            ctx.wait(2000)?;
            ctx.play_sound(3087, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(2000)?;
            ctx.say(131, "Skill points increased by 1.$R;")?;
            return ctx.say(131, "Iansaus flowers$R;occasionally create miracles.$R;$RAmazing, isn't it?$R;");
        }
        if started && bought && ranger {
            return ctx.say(131, "$PThe Ice Elf tribe lives on$R;a small island in the Norton region,$R;$Rbut to get to the island,$R;you need a 'Mysterious Crystal'.$R;$PI'm searching for that flower too,$R;but it's hard to find.$R;$RIf you happen to meet$R;an Ice Elf outside the island,$R;be sure to ask them!$R;");
        }
        if started && !bought && ranger {
            ctx.say(131, FLOWER_PITCH)?;
            if ctx.select("Buy a flower?", "", &["Buy", "I'd rather have an ice flower"]).await? != 1 {
                return Ok(());
            }
            if !buy_flower(ctx)? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_11::BoughtFlower, true))?;
            return ctx.say(131, "Oh, you mean the 'Ice Flower'?$R;Are you looking for that?$R;$POf course I know it.$R;You mean the flower of the Ice Elves.$R;$PLegend says a girl who receives this flower$R;will be happy for life.$R;It's a famous legend among girls.$R;$PThe Ais tribe lives on$R;a small island in Norton Continent,$R;$Rbut to enter the island,$R;you need a 'Mysterious Crystal'.$R;$PI'm searching for that flower too,$R;but it's hard to find.$R;$RIf you happen to meet$R;an Ice Elf outside the island,$R;be sure to ask them!$R;");
        }
        ctx.say(131, "Hello,$R;$Rflowers can even bloom in a place like this.$R;")
    })
}

/// Sells one flower for 1 gold. Returns false after the no-money or full-bag message.
fn buy_flower(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if ctx.pc_mut(|pc| pc.gold())? <= 0 {
        ctx.say(131, NO_MONEY)?;
        return Ok(false);
    }
    if !ctx.check_inventory(FLOWER, 1)? {
        ctx.say(131, BAG_FULL)?;
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 1))?;
    // gift: paid with the 1 gold taken in the step above
    ctx.give_item(FLOWER, 1, 0, 0)?;
    Ok(true)
}

// ---- Iron City Upper Floor: Furniture Craftsman (11000797) -------------------------------------------------------

const COTTAGE: u32 = 30001200;
const GARDEN_KEY: u32 = 10022700;

/// Furniture Craftsman (11000797), Iron City Upper Floor (map 10063100): furniture shop 155 and a free cottage for
/// a Flying Garden owner.
pub const FURNITURE_CRAFTSMAN: EventDef =
    event_def(11000797, "Script.M10063100.S11000797", EventKind::Npc, furniture_craftsman);

fn furniture_craftsman(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, has_key_flag, got_house) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::TalkedToFurnitureCrafter),
                pc.a_mask.test_flag(FGarden::GotGardenKey),
                pc.a_mask.test_flag(JJJRFlags::GotSmallHouse),
            )
        })?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::TalkedToFurnitureCrafter, true))?;
            ctx.say(131, "Customer!$R;This must be your first time, right?$R;$RI'm a top-grade furniture craftsman$R;specializing in Flying Garden items.$R;If you like these things,$R come visit often!$R;")?;
            if ctx.select("What would you like to do?", "", &["Buy furniture", "Do Nothing"]).await? == 1 {
                ctx.open_shop_buy(155).await?;
            }
            return Ok(());
        }
        if has_key_flag && !got_house && ctx.count_item(GARDEN_KEY)? >= 1 {
            ctx.say(131, "Wow, that's the 'Flying Garden Key'.$R;$RThat means you own a Flying Garden.$R;So young and so capable!$R;When I was your age,$R;I was wandering aimlessly.$R;The youth of today are amazing.$R;$PThen as your big brother,$R;I'll give a gift to my capable little brother.$R;$RIt's a gift,$R;but not just any random little thing.$R;$PHaha, the gift I'm giving you$R;is one 'Cottage'!!$R;")?;
            if !ctx.check_inventory(COTTAGE, 1)? {
                return ctx.say(131, "Reduce your bag weight first, then come back.$R;");
            }
            ctx.say(131, "The 'Cottage' is quite heavy. Can you carry it?$R;")?;
            if ctx.select("What would you like to do?", "", &["Sort my inventory first", "Receive the cottage"]).await?
                != 2
            {
                return Ok(());
            }
            // security: the once-flag and the bag room are checked again after the menu, so a second window cannot
            // take a second cottage
            if ctx.pc_mut(|pc| pc.a_mask.test_flag(JJJRFlags::GotSmallHouse))? || !ctx.check_inventory(COTTAGE, 1)? {
                return Ok(());
            }
            // gift: the cottage comes once; GotSmallHouse is set with the give and blocks this branch
            ctx.give_item(COTTAGE, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.a_mask.set_flag(JJJRFlags::GotSmallHouse, true))?;
            ctx.say(131, "Whether to renovate, demolish your house, or buy furniture,$R;you're welcome at our shop!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say(131, "Received 'Cottage'.$R;");
        }
        ctx.say(131, "Furniture, won't you take a look?$R;Prices are still the same as 20 years ago!$R;")?;
        if ctx.select("What would you like to do?", "", &["Buy furniture", "Do Nothing"]).await? == 1 {
            ctx.open_shop_buy(155).await?;
        }
        Ok(())
    })
}

// ---- Iron City Upper Floor: Mercenary Corps Guard (11000288) -----------------------------------------------------

const RUINS_MAP: u32 = 20080014;
const SEIZE_MOMENT: &str = "Right, you have to seize the moment.$R;Let's leave right now.$R;$R...What? Too soon?$R;All right, I'll wait until you're ready.$R;Tell me when you're ready.$R;";

/// Mercenary Corps Guard (11000288), Iron City Upper Floor (map 10063100): tells famous adventurers about the
/// ancient ruins and takes them there.
pub const MERCENARY_GUARD: EventDef =
    event_def(11000288, "Script.M10063100.S11000288", EventKind::Npc, mercenary_guard);

fn mercenary_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (warp_ready, asked, fame) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(AYEFlags::WarpedToRuins),
                pc.c_mask.test_flag(AYEFlags::AskedAboutRuins),
                pc.fame(),
            )
        })?;
        if warp_ready {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::WarpedToRuins, false))?;
            ctx.say(131, "Are you ready?$R;Then let's go!$R;")?;
            let x = ctx.random(22, 28)? as u8;
            let y = ctx.random(28, 41)? as u8;
            return ctx.warp(RUINS_MAP, x, y);
        }
        if asked {
            ctx.say(131, "This is Mercenary Corps HQ.$R;$PWhat can I do for you?$R;")?;
            if ctx.select("What do you want to do?", "", &["Go to the ruins", "Nothing"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::WarpedToRuins, true))?;
                ctx.say(131, SEIZE_MOMENT)?;
            }
            return Ok(());
        }
        if fame < 10 {
            return ctx.say(131, "This is Mercenary Corps HQ.$R;");
        }
        ctx.say(131, "This is Mercenary Corps HQ.$R;...$R;Ah...$R;I heard ruins from ancient times have been discovered recently.$R Did you know?$R;")?;
        if ctx.select("Did you know?", "", &["I knew", "I didn't"]).await? != 2 {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::AskedAboutRuins, true))?;
        ctx.say(131, "It seems to be a rather large ruin,$R;and every nation has dispatched investigation teams.$R;$PSo we need to go there too.$R;Want to come along with us?$R;")?;
        if ctx.select("What will you do?", "", &["Go together", "Don't go"]).await? == 1 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AYEFlags::WarpedToRuins, true))?;
            ctx.say(131, SEIZE_MOMENT)?;
        }
        Ok(())
    })
}

// ---- Iron City Upper Floor: Recycle Device (11003351) ------------------------------------------------------------

const SECRET_PLACE_MAP: u32 = 31301001;
const ECO_MEDAL: u32 = 10128800;
const POINTS_PER_ECO_MEDAL: i64 = 2000;
const GOLD_PER_ECO_MEDAL: i64 = 250000;
const RECYCLE_POINTS: &str = "PC_Recycle_P";

/// Recycle Device (11003351), Iron City Upper Floor (map 10063100): recycle delivery, ECO Medal exchange for points
/// or gold, the world gauge and the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef =
    event_def(11003351, "Script.M10063100.S11003351", EventKind::Npc, recycle_device);

fn recycle_device(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let percent = ctx.sint("Recycle_Percent")?;
        let (pc_count, map) = ctx.pc_mut(|pc| (pc.c_int[RECYCLE_POINTS], pc.map_id))?;
        let in_secret_place = matches!(map, 31301001..=31301003);
        let travel = if in_secret_place { "Leave the Secret Place" } else { "Go to the Secret Place" };
        ctx.say_npc_t(0, 65535, &format!("This is the \"Recycle Device\".$R;It converts unwanted items into \"Energy\"$R;and fills up the World Gauge.$R;$RWhen the gauge becomes full,$R;the \"Tinies\" will deliver rewards$R;to adventurers all around the world.$R;$PCurrent Gauge: {percent}%$R;Your Contribution: {pc_count}$R;"), " ")?;
        let opts = [
            "Recycle Items",
            "Exchange [ECO Medal]",
            "Exchange [Gold]",
            "View Gauge",
            travel,
            "About Recycle Item",
            "None",
        ];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_recycle_delivery(),
            2 => exchange_eco_medal(ctx).await,
            3 => exchange_gold(ctx).await,
            4 => ctx.open_recycle(),
            5 if in_secret_place => lumeris_scripts::bases::recycle_return(ctx),
            5 => {
                ctx.pc_mut(|pc| {
                    pc.c_int["Recycle_RetMap"] = pc.map_id as i32;
                    pc.c_int["Recycle_RetX"] = i32::from(pc.x);
                    pc.c_int["Recycle_RetY"] = i32::from(pc.y);
                })?;
                ctx.warp(SECRET_PLACE_MAP, 33, 60)
            }
            6 => ctx.say_npc_t(0, 65535, "[About the Recycle System]$R;$RBring unwanted items here to convert$R;them into Recycle Points and fill the$R;World Gauge.$R;$RPoints can be exchanged for ECO Medals,$R;and ECO Medals can also be bought with Gold.$R;When the World Gauge is full,$R;everyone receives a world-wide bonus.$R;", " "),
            _ => Ok(()),
        }
    })
}

/// Reads the medal count from the bank number box (input type 2). `None` ends the talk: an empty reply silently,
/// anything else after the invalid amount message.
async fn medal_count(ctx: &mut ScriptCtx) -> Result<Option<u16>, ScriptError> {
    let input = ctx.input_box("How many ECO Medals?", 2).await?;
    if input.is_empty() {
        return Ok(None);
    }
    // security: the count must fit one give, so the price always matches the medals handed out
    match input.trim().parse::<u32>().ok().filter(|&m| m != 0).and_then(|m| u16::try_from(m).ok()) {
        Some(m) => Ok(Some(m)),
        None => {
            ctx.say_npc_t(0, 65535, "Invalid amount.$R;", " ")?;
            Ok(None)
        }
    }
}

/// Buys ECO Medals with recycle points.
async fn exchange_eco_medal(ctx: &mut ScriptCtx) -> ScriptResult {
    let points = ctx.pc_mut(|pc| pc.c_int[RECYCLE_POINTS])?;
    ctx.say_npc_t(0, 65535, &format!("Exchange Recycle Points for ECO Medals.$R;$R{POINTS_PER_ECO_MEDAL} Points = 1 ECO Medal$R;Your Points: {points}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * POINTS_PER_ECO_MEDAL;
    // security: the points are read and taken in one step after the input box, so they cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.c_int[RECYCLE_POINTS];
        if i64::from(have) < cost {
            return Err(have);
        }
        pc.c_int[RECYCLE_POINTS] = have - cost as i32;
        Ok(pc.c_int[RECYCLE_POINTS])
    })?;
    match paid {
        Err(have) => {
            ctx.say_npc_t(0, 65535, &format!("Not enough Recycle Points.$R;$RNeed: {cost}$R;Have: {have}$R;"), " ")
        }
        Ok(left) => {
            // gift: paid with the recycle points taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(0, 65535, &format!("Exchanged {cost} Points$R;for {medals} ECO Medal(s).$R;$RRemaining Points: {left}$R;"), " ")
        }
    }
}

/// Buys ECO Medals with gold.
async fn exchange_gold(ctx: &mut ScriptCtx) -> ScriptResult {
    let gold = ctx.pc_mut(|pc| pc.gold())?;
    ctx.say_npc_t(0, 65535, &format!("Buy ECO Medals with Gold.$R;$R{GOLD_PER_ECO_MEDAL} Gold = 1 ECO Medal$R;Your Gold: {gold}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * GOLD_PER_ECO_MEDAL;
    // security: the gold is read and taken in one step after the input box, so it cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.gold();
        if have < cost {
            return Err(have);
        }
        pc.set_gold(have - cost);
        Ok(pc.gold())
    })?;
    match paid {
        Err(have) => ctx.say_npc_t(0, 65535, &format!("Not enough Gold.$R;$RNeed: {cost}$R;Have: {have}$R;"), " "),
        Ok(left) => {
            // gift: paid with the gold taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(0, 65535, &format!("Spent {cost} Gold$R;for {medals} ECO Medal(s).$R;$RRemaining Gold: {left}$R;"), " ")
        }
    }
}

// ---- Iron City Upper Floor: Resistance Mercenary (11001672) ------------------------------------------------------

/// Resistance Mercenary (11001672), Iron City Upper Floor (map 10063100): nothing to say.
pub const RESISTANCE_MERCENARY: EventDef =
    event_def(11001672, "Script.M10063100.S11001672", EventKind::Npc, nothing);

// ---- Iron City Upper Floor: Revival Warrior (11000554) -----------------------------------------------------------

const WARRIOR_TITLE: &str = "Resurrection Warrior";
const WARRIOR_MAP: u32 = 10063100;
/// Where the save point lands: drawn once per server run in 130..=135 x 155..=157.
static WARRIOR_POS: OnceLock<(u8, u8)> = OnceLock::new();
/// The Warp Key E destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// Revival Warrior (11000554), Iron City Upper Floor (map 10063100): sets the save point and registers the spot as
/// a Warp Key E destination.
pub const REVIVAL_WARRIOR: EventDef =
    event_def(11000554, "Script.M10063100.S11000554", EventKind::Npc, revival_warrior);

fn revival_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (x, y) = match WARRIOR_POS.get() {
            Some(&p) => p,
            None => {
                let p = (ctx.random(130, 135)? as u8, ctx.random(155, 157)? as u8);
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

// ---- Iron City Upper Floor: Trash Cans (12000112-12000114) -------------------------------------------------------

const WHISKERS: u32 = 10035610;

/// Trash Can (12000112), Iron City Upper Floor (map 10063100): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_1: EventDef = event_def(12000112, "Script.M10063100.S12000112", EventKind::Npc, trash_can);

/// Trash Can (12000113), Iron City Upper Floor (map 10063100): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_2: EventDef = event_def(12000113, "Script.M10063100.S12000113", EventKind::Npc, trash_can);

/// Trash Can (12000114), Iron City Upper Floor (map 10063100): discards items through a trade window; part of the
/// Nekomata Momo quest.
pub const TRASH_CAN_3: EventDef = event_def(12000114, "Script.M10063100.S12000114", EventKind::Npc, trash_can);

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

// ---- Iron City Upper Floor: Yaan (11000545) -----------------------------------------------------------------------

/// Yaan (11000545), Iron City Upper Floor (map 10063100): introduces the city areas and marks the Contract Building.
pub const YAAN: EventDef = event_def(11000545, "Script.M10063100.S11000545", EventKind::Npc, yaan);

fn yaan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.navigate_cancel()?;
        ctx.say(131, "Welcome to the mining city$R;'Iansaus'.$R;$RThis city is split into$R;an Upper Section and a Lower Section.$R;")?;
        let opts = ["Lower Section", "Commercial District", "Contract Building", "No thanks"];
        match ctx.select("Which area would you like me to introduce?", "", &opts).await? {
            1 => ctx.say(131, "Walk forward a bit,$R;then go down the stairs to reach the Lower Section.$R;"),
            2 => ctx.say(131, "The Commercial District is right in front of you,$R;where the high-rise buildings are.$R;There are many tailors and gem shops there.$R;There's also a shop in the Lower Section,$R;you should check it out too.$R;"),
            3 => {
                ctx.say(131, "The Contract Building is the$R;big building up ahead.$R;$RJust follow the arrow.$R;")?;
                ctx.navigate(127, 103)
            }
            4 => ctx.say(131, "This city is very large,$R;be careful not to get lost.$R;"),
            _ => Ok(()),
        }
    })
}

// ---- Air Force Lobby: Air Force Soldiers (11000290, 11000291) ----------------------------------------------------

/// Air Force Soldier (11000290), Air Force Lobby (map 30074000): enjoys flying.
pub const AIR_FORCE_SOLDIER_1: EventDef =
    event_def(11000290, "Script.M30074000.S11000290", EventKind::Npc, air_force_soldier_1);

fn air_force_soldier_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Flying really is a great feeling$R;") })
}

/// Air Force Soldier (11000291), Air Force Lobby (map 30074000): introduces the Air Force.
pub const AIR_FORCE_SOLDIER_2: EventDef =
    event_def(11000291, "Script.M30074000.S11000291", EventKind::Npc, air_force_soldier_2);

fn air_force_soldier_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "We are the Air Force!$R;") })
}

// ---- Air Force Commander's Office (11000292, 11000293) -----------------------------------------------------------

const AIR_FORCE_COMMANDER_ID: u32 = 11000292;

/// Air Force Commander (11000292), Air Force Commander's Office (map 30076000): talks about the unstable airflow.
pub const AIR_FORCE_COMMANDER: EventDef =
    event_def(AIR_FORCE_COMMANDER_ID, "Script.M30076000.S11000292", EventKind::Npc, air_force_commander);

fn air_force_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "I hear when the rifts in spacetime widen$R;the airflow becomes unstable.$R;$RIt can't be true, can it?$R;")
    })
}

/// Council Finance Minister (11000293), Air Force Commander's Office (map 30076000): argues with the commander over
/// a tavern request form.
pub const FINANCE_MINISTER: EventDef =
    event_def(11000293, "Script.M30076000.S11000293", EventKind::Npc, finance_minister);

fn finance_minister(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "What on earth is this request form$R;from the tavern?$R;$RThis cannot be allowed$R;")?;
        ctx.say_npc(
            AIR_FORCE_COMMANDER_ID,
            131,
            "We can't fly now, and there's nothing to do$R;$RPlease help, won't even this work?$R;",
        )
    })
}

// ---- Council Lobby: Council Staff (11000579) ---------------------------------------------------------------------

/// Council Staff (11000579), Council Lobby (map 30078000): sends idlers away.
pub const COUNCIL_STAFF: EventDef = event_def(11000579, "Script.M30078000.S11000579", EventKind::Npc, council_staff);

fn council_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Idlers, please leave$R;") })
}

pub static EVENTS: &[EventDef] = &[
    TAILOR_SHOP_CLERK,
    COUNCIL_GUARD_1,
    COUNCIL_GUARD_2,
    CONTRACT_GUARD_1,
    CONTRACT_GUARD_2,
    AIR_FORCE_GUARD_1,
    AIR_FORCE_GUARD_2,
    COOL_BIKE,
    DISPATCH_UNIT_1,
    DISPATCH_UNIT_2,
    DREAMING_HALLELUJAH,
    FEIJI,
    FLOWER_GIRL,
    FURNITURE_CRAFTSMAN,
    MERCENARY_GUARD,
    RECYCLE_DEVICE,
    RESISTANCE_MERCENARY,
    REVIVAL_WARRIOR,
    TRASH_CAN_1,
    TRASH_CAN_2,
    TRASH_CAN_3,
    YAAN,
    AIR_FORCE_SOLDIER_1,
    AIR_FORCE_SOLDIER_2,
    AIR_FORCE_COMMANDER,
    FINANCE_MINISTER,
    COUNCIL_STAFF,
];
