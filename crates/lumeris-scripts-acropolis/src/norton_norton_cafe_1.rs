//! Norton: the Northern Taverns with the soup cook, Kumataro's food request and the crest-paper errand of the
//! merchant job, the Northern Jewelry Store, and the men's and women's Kingdom Army Garrisons with their gear shops,
//! cleanup quests, Halloween gifts and the silver medal item box.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_12, LV35_Clothes_04, NDFlags};

// ---- Northern Tavern (30010002): idle guests ---------------------------------------------------------------------

/// Ais (11000629), Northern Tavern (map 30010002): talks about the ice spirits.
pub const AIS: EventDef = event_def(11000629, "Script.M30010002.S11000629", EventKind::Npc, ais);

fn ais(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Understand?$R;$RWe ice spirits$R;are born from earth crystals$R;filled with life force.$R;$PIf you find a strange crystal,$R;bring it to our chief$R;$PAh! By the way$R;the thick soup here is really good$R;")
    })
}

// ---- Northern Tavern (30010002): Ballerina (11000220) ------------------------------------------------------------

const PEAS: u32 = 10005800;

/// Ballerina (11000220), Northern Tavern (map 30010002): opens the soup shop for one 'Peas'.
pub const BALLERINA: EventDef = event_def(11000220, "Script.M30010002.S11000220", EventKind::Npc, ballerina);

fn ballerina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(PEAS)? >= 1 {
            ctx.say(131, "Oh!$R;$RIs that 'Peas'?$R;With those I can make thick soup$R;")?;
            if ctx.select("Welcome!", "", &["Buy", "Do Nothing"]).await? == 1 {
                // security: the take fails when the peas left the bag during the menu, so the shop stays closed
                ctx.take_item(PEAS, 1)?;
                ctx.open_shop_buy(106).await?;
            }
            return ctx.say(131, "Welcome back$R;");
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::MetBallerinaInUptown))? {
            return ctx.say(131, "Oh?$R;We met in Acropolis, didn't we?$R;$RAnd I asked you for a favor too?$R;Simmered slowly over low heat$R;you can finish off the special Valeria soup$R;$RHere! Come try it!$R;$PI'd love to say that$R;but without 'Peas', I can't make it$R;$RSorry$R;");
        }
        ctx.say(131, "Bring me 'Peas'$R;and I can make delicious thick soup$R;")
    })
}

// ---- Northern Tavern (30010002): Kumataro (11000269) -------------------------------------------------------------

const KUMATARO_ID: u32 = 11000269;
const KUMATARO: &str = "Kumataro";
const KUMATARO_VAR: &str = "LV35_Clothes_04";
const KUMATARO_INTRO: &str = "Pi-pos? Pi-pos?$R;Pi-po pi-po pi-po!$R;My name is 'Kumataro'.$R;$PThis shop$R;has 'Valeria' delicacies.$R;$RIt may not suit human tastes,$R;but for our minority brethren,$R;it's a very famous shop!$R;$PCollecting materials$R;from people who come here is my job!$R;$RPlease take care of me!!$R;";
const KUMATARO_THANKS: &str =
    "Thank you so much!!$R;$RWith this we can taste$R;the 'Valeria' delicacies, right?!$R;";
/// The request text per `LV35_Clothes_04` value 1..=12.
const KUMATARO_ASKS: [&str; 12] = [
    "The 'Valeria' secret note says,$R;'Sweet Plum Jam' is delicious.$R;$RI'd love to eat a fruit pie filled with tasty jam!$R;$PCome!$R;Give me 30 jars of 'Sweet Plum Jam'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Jam' is delicious.$R;$RI'd love to eat a fruit pie filled with tasty jam!$R;$PCome!$R;Give me 30 jars of 'Jam'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Apple Jam' is delicious.$R;$RI'd love to eat a fruit pie filled with tasty jam!$R;$PCome!$R;Give me 30 jars of 'Apple Jam'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Orange Jam' is delicious.$R;$RI'd love to eat a fruit pie filled with tasty jam!$R;$PCome!$R;Give me 30 jars of 'Orange Jam'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Apricot Juice' is delicious!$R;$RA refreshing fresh drink, isn't it?$R;$PCome!$R;Give me 30 bottles of 'Apricot Juice'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Juice' is delicious!$R;$RA refreshing fresh drink, isn't it?$R;$PCome!$R;Give me 30 bottles of 'Juice'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Apple Juice' is delicious!$R;$RA refreshing fresh drink, isn't it?$R;$PCome!$R;Give me 30 bottles of 'Apple Juice'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Orange Juice' is delicious!$R;$RA refreshing fresh drink, isn't it?$R;$PCome!$R;Give me 30 bottles of 'Orange Juice'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Butter' is delicious!$R;$RGood butter has a lovely fragrance.$R;$PCome!$R;Give me 85 blocks of 'Butter'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Boiled Egg' is delicious!$R;$RSoft-boiled or hard-boiled?$R;Piping hot boiled eggs!$R;$PCome!$R;Give me 50 'Boiled Eggs'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Premium Meat' is delicious!$R;$RTender and aromatic.$R;$PCome!$R;Give me 30 pieces of 'Premium Meat'.$R;$RPlease!$R;",
    "The 'Valeria' secret note says,$R;'Caviar' is delicious!$R;$RTender and tasty.$R;$PCome!$R;Give me 3 portions of 'Caviar'.$R;$RPlease!$R;",
];
/// Item, amount and hand-over line per `LV35_Clothes_04` value 1..=12.
const KUMATARO_GOODS: [(u32, u16, &str); 12] = [
    (10033908, 30, "Hand over the 'Sweet Plum Jam'.$R;"),
    (10033900, 30, "Hand over the 'Jam'.$R;"),
    (10033901, 30, "Hand over the 'Apple Jam'.$R;"),
    (10033907, 30, "Hand over the 'Orange Jam'.$R;"),
    (10001806, 30, "Hand over the 'Apricot Juice'.$R;"),
    (10001600, 30, "Hand over the 'Juice'.$R;"),
    (10001807, 30, "Hand over the 'Apple Juice'.$R;"),
    (10001808, 30, "Hand over the 'Orange Juice'.$R;"),
    (10008450, 85, "Hand over the 'Butter'.$R;"),
    (10007750, 50, "Hand over the 'Boiled Egg'.$R;"),
    (10006400, 30, "Hand over the 'Premium Meat'.$R;"),
    (10015250, 3, "Hand over the 'Caviar'.$R;"),
];

/// Kumataro (11000269), Northern Tavern (map 30010002): the food request of the level 35 clothes quest, then the
/// magic equipment shop.
pub const KUMATARO_SHOP: EventDef = event_def(KUMATARO_ID, "Script.M30010002.S11000269", EventKind::Npc, kumataro);

fn kumataro(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(LV35_Clothes_04::KumataroRequestDone))? {
            return kumataro_request(ctx);
        }
        ctx.say_npc_t(KUMATARO_ID, 131, "Hehehe,$R;I get to be with 'Valeria',$R;I'm really happy,$R;so very happy!!$R;", KUMATARO)?;
        match ctx.select("What would you like to buy?", "", &["Magic Equipment", "Nothing"]).await? {
            1 => ctx.open_shop_buy(64).await,
            _ => Ok(()),
        }
    })
}

/// Picks a food request on the first talk, otherwise takes the requested food when the PC has enough.
fn kumataro_request(ctx: &mut ScriptCtx) -> ScriptResult {
    let (req, level) = ctx.pc_mut(|pc| (pc.c_int[KUMATARO_VAR], pc.level()))?;
    if req == 0 {
        ctx.say_npc_t(KUMATARO_ID, 131, KUMATARO_INTRO, KUMATARO)?;
        // intentional: below level 20 the draw is 1..=9 (never the boiled eggs); from level 20 it is always 11
        let pick = if level < 20 { ctx.random(1, 9)? } else { ctx.random(11, 11)? };
        ctx.pc_mut(|pc| pc.c_int[KUMATARO_VAR] = pick)?;
        return ctx.say_npc_t(KUMATARO_ID, 131, KUMATARO_ASKS[pick as usize - 1], KUMATARO);
    }
    let Some(i) = usize::try_from(req - 1).ok().filter(|i| *i < KUMATARO_GOODS.len()) else {
        return Ok(());
    };
    let (item, n, handed) = KUMATARO_GOODS[i];
    if ctx.count_item(item)? < i32::from(n) {
        return ctx.say_npc_t(KUMATARO_ID, 131, KUMATARO_ASKS[i], KUMATARO);
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(item, n)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(LV35_Clothes_04::KumataroRequestDone, true))?;
    ctx.say_npc_t(0, 0, handed, " ")?;
    ctx.say_npc_t(KUMATARO_ID, 131, KUMATARO_THANKS, KUMATARO)
}

// ---- Northern Tavern (30010002): idle guests ---------------------------------------------------------------------

/// Maos (11000630), Northern Tavern (map 30010002): praises the thick soup.
pub const MAOS: EventDef = event_def(11000630, "Script.M30010002.S11000630", EventKind::Npc, maos);

fn maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Mmm..$R;The thick soup here is really good$R;$RThe flavor spreads through my whole body$R;")
    })
}

/// Ore Spirit (11000631), Northern Tavern (map 30010002): has had enough to drink.
pub const ORE_SPIRIT: EventDef = event_def(11000631, "Script.M30010002.S11000631", EventKind::Npc, ore_spirit);

fn ore_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Hmm...$R;I can't drink anymore$R;") })
}

// ---- Northern Tavern (30010005): the crest-paper errand of the merchant job --------------------------------------

const GURUDO_ID: u32 = 11000581;
const BROTHER_ID: u32 = 11000586;
const CREST_PAPER: u32 = 10024900;

/// Ballerina's Brother (11000586), Northern Tavern (map 30010005): takes the 10 'Crest Paper' together with Gurudo.
pub const BALLERINAS_BROTHER: EventDef =
    event_def(BROTHER_ID, "Script.M30010005.S11000586", EventKind::Npc, ballerinas_brother);

fn ballerinas_brother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::CollectingAntidoteFruit))? {
            return ctx.say(131, "I'm always grateful to Mr. Gurudo$R;");
        }
        crest_paper(ctx)
    })
}

/// Busy Gurudo (11000581), Northern Tavern (map 30010005): takes the 10 'Crest Paper' and sends the PC on with the
/// 'Antidote Fruits'.
pub const BUSY_GURUDO: EventDef = event_def(GURUDO_ID, "Script.M30010005.S11000581", EventKind::Npc, busy_gurudo);

fn busy_gurudo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { crest_paper(ctx) })
}

/// Once the job change started: while the crest paper is being collected, 10 'Crest Paper' move the errand on to
/// the antidote fruits; otherwise Gurudo repeats the next errand.
fn crest_paper(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, collecting, gave) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_12::JobChangeStarted),
            pc.c_mask.test_flag(Job2X_12::CollectingCrestPaper),
            pc.c_mask.test_flag(Job2X_12::GaveCrestPaper),
        )
    })?;
    if !started {
        return Ok(());
    }
    if !collecting || gave {
        return ctx.say_npc(GURUDO_ID, 131, "Please deliver 10 'Antidote Fruits'$Rto Iyan at the Ice House$R;$RI'm counting on you$R;");
    }
    ctx.say_npc(GURUDO_ID, 131, "Let me see... $R10 barrels of refined oil... $R;$R5 loaves of bread $R3 jars of maple syrup $Rand... and...$R;")?;
    ctx.say_npc(BROTHER_ID, 131, "Um... Mr. Gurudo?$RIt looks like a customer just came in$R;")?;
    ctx.say_npc(GURUDO_ID, 131, "Oh... welcome...$RWhat would you like to order?$RSorry, can you wait a moment?$RI'm in the middle of sorting things and can't step away$R;")?;
    if ctx.count_item(CREST_PAPER)? < 10 {
        return Ok(());
    }
    ctx.take_item(CREST_PAPER, 10)?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Job2X_12::GaveCrestPaper, true);
        pc.c_mask.set_flag(Job2X_12::CollectingAntidoteFruit, true);
        pc.c_mask.set_flag(Job2X_12::CollectingCrestPaper, false);
    })?;
    ctx.say_npc(BROTHER_ID, 131, "So Mr. Gurudo,$Ryou don't have to do everything yourself$Rfrom measuring to checking...$RI can do those things on my own$R;")?;
    ctx.say_npc(GURUDO_ID, 131, "Hah! Leaving it to you would just be a waste of time...$R;$R...What? Not a customer?$RIt's a member of our guild, isn't it$R;$PWhat? A merchant's trial?$R;$RThat guild master is dragging me into this again$R;")?;
    ctx.say_npc(GURUDO_ID, 131, "Got it! I got it!$RI've received the 10 'Crest Paper' for sure$R;$RIt's something the Norton Knight Order has been wanting$RI'll deliver it for you$R;$RSince I have to work anyway,$Rwhy don't you help me out?$R;$PDeliver 10 'Antidote Fruits'$Rto Iyan at the Ice House$R;$PLately the imps have been causing trouble, it's quite a headache$R;$PNo... enough nagging!$RI'll head over too$R;$RPlease take care of it!$R;")
}

// ---- Northern Jewelry Store (30021001): Gem Merchant (11000219) --------------------------------------------------

/// Gem Merchant (11000219), Northern Jewelry Store (map 30021001): gem shop.
pub const GEM_MERCHANT: EventDef = event_def(11000219, "Script.M30021001.S11000219", EventKind::Npc, gem_merchant);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Is there anything you need?", "", &["Buy", "Sell", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(78).await?,
            2 => ctx.open_shop_sell(78).await?,
            _ => {}
        }
        ctx.say(131, "Welcome back$R;")
    })
}

// ---- Northern Kingdom Army Garrison (30162000): the men's garrison -----------------------------------------------

const SILVER_MEDAL: u32 = 10009600;

/// Item Box (12001086), Northern Kingdom Army Garrison (map 30162000): one 'Silver Medal' for one draw.
pub const ITEM_BOX_MEN: EventDef = event_def(12001086, "Script.M30162000.S12001086", EventKind::Npc, item_box_men);

fn item_box_men(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc(0, 131, "What amazing item could it be?$R;An item box that gets your hopes up!$R;")?;
        if ctx.select("Which medal to use?", "", &["1 Silver Medal", "Not interested"]).await? != 1 {
            return Ok(());
        }
        if ctx.count_item(SILVER_MEDAL)? < 1 {
            return ctx.say_npc(0, 131, "No silver medal$R;");
        }
        ctx.play_sound(2060, false, 100, 50)?;
        let group = match ctx.select("What kind of handle?", "", &["'Cute'", "'Cool'", "'Practical'"]).await? {
            1 => "SILVER_A1",
            2 => "SILVER_A2",
            3 => "SILVER_A3",
            _ => return Ok(()),
        };
        ctx.play_sound(2429, false, 100, 50)?;
        ctx.wait(1000)?;
        // security: the medal is taken before the draw, and the take fails when it left the bag during the menu
        ctx.take_item(SILVER_MEDAL, 1)?;
        ctx.give_random_treasure(group)?;
        ctx.say_npc(0, 131, "Got the item!$R;")
    })
}

const NORTON_PROMENADE: u32 = 10065000;
const BARRIER_STONE: u32 = 10013200;
const MALE_MONK: &str = "Male Monk";
const FEMALE_MONK: &str = "Female Monk";
const ARMY_HQ: &str = "This is the headquarters of the Norton Kingdom Army$R;";

/// Monk (11000223), Northern Kingdom Army Garrison (map 30162000): men's Kingdom Army gear shop and cleanup quest;
/// trades the 'Barrier-Breaking Stone' for a Halloween gift.
pub const MONK_QUARTERMASTER: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 2,
        got_normal_quest: "Throw the trash into the trash can$R;The system will count automatically$R;$RIf the items are too heavy,$R;and you can't throw them all at once, do it in batches$R;I'm counting on you$R;",
        quest_completed: "Good work$R;$RGo collect your reward$R;",
        quest_canceled: "Don't leave things half-finished$R;",
        quest_failed: "Quest failed$R;",
        not_enough_quest_point: "This quest$R;consumes 2 quest points$R;$RCome back next time$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000223, "Script.M30162000.S11000223", EventKind::Npc, monk_quartermaster)
};

fn monk_quartermaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10043303)? > 0 {
            return halloween_men(ctx);
        }
        if ctx.pc_mut(|pc| pc.gender == PcGender::Female)? {
            ctx.say(131, "Why is a woman here!$R;Get out!$R;")?;
            return ctx.warp(NORTON_PROMENADE, 32, 6);
        }
        ctx.say(131, "We protect the Norton Kingdom!$R;We can't lose to women!$R;")?;
        match ctx.select("What to do?", "", &["Buy Kingdom Army gear", "Cleanup plan", "Do Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(88).await?;
                ctx.say(131, "Don't sell to women$R;")
            }
            2 => {
                ctx.say(131, "This quest$R;consumes 2 quest points$R;")?;
                ctx.handle_quest(50).await
            }
            _ => Ok(()),
        }
    })
}

/// The gift for the 'Barrier-Breaking Stone', then the PC is sent out to the promenade.
fn halloween_men(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the gift and the stone change hands in one step; a full bag keeps the gift
    if !ctx.exchange(&[(10043303, 1)], &[(BARRIER_STONE, 1)])? {
        return Ok(());
    }
    ctx.say_t(131, "Wha- why is a woman here?$R;Please leave!$R;$PHuh, this is for me?$R;$RReally?$R;A gift, that's making me blush.$R;$PSo, what's the matter?$R;$RIf you have something on your mind, big brother$R;will listen to anything.$R;$P...$R;$PBarrier-Breaking Stone?$R;Hmm, technically I shouldn't give it$R;to civilians, but for you it's fine!$R;$RHere!$R;", MALE_MONK)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Obtained 'Barrier-Breaking Stone'!$R;", " ")?;
    ctx.say_t(131, "Well, this place is officially$R;off-limits to women, so$R;please head back.$R;", MALE_MONK)?;
    ctx.warp(NORTON_PROMENADE, 32, 6)
}

/// Monk (11000224), Northern Kingdom Army Garrison (map 30162000): sends women out to the promenade.
pub const MONK_GUARD: EventDef = event_def(11000224, "Script.M30162000.S11000224", EventKind::Npc, monk_guard);

fn monk_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender == PcGender::Female)? {
            ctx.say(131, "Ladies, please leave$R;")?;
            return ctx.warp(NORTON_PROMENADE, 32, 6);
        }
        ctx.say(131, ARMY_HQ)
    })
}

/// Monk (11000225), Northern Kingdom Army Garrison (map 30162000): sends women out to the promenade.
pub const MONK_SENTRY: EventDef = event_def(11000225, "Script.M30162000.S11000225", EventKind::Npc, monk_sentry);

fn monk_sentry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender == PcGender::Female)? {
            ctx.say(131, "Ladies, please leave$R;")?;
            return ctx.warp(NORTON_PROMENADE, 32, 6);
        }
        // intentional: the draw is always 1, so only the first line shows
        match ctx.random(1, 1)? {
            1 => ctx.say(131, ARMY_HQ),
            2 => ctx.say(131, "The men and women of the Norton Kingdom Army$R;don't seem to get along...$R;$RI wonder why$R;"),
            _ => Ok(()),
        }
    })
}

/// Monk (11000252), Northern Kingdom Army Garrison (map 30162000): worries about the Young Monk.
pub const MONK_ELDER_BROTHER: EventDef =
    event_def(11000252, "Script.M30162000.S11000252", EventKind::Npc, monk_elder_brother);

fn monk_elder_brother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "You don't seem too well lately$R;$RAlways spacing out$R;Take care of your health$R;")?;
        ctx.say_npc(11000251, 131, "Yes$R;I understand$R;")
    })
}

/// Monk (11000253), Northern Kingdom Army Garrison (map 30162000): is hungry.
pub const MONK_HUNGRY: EventDef = event_def(11000253, "Script.M30162000.S11000253", EventKind::Npc, monk_hungry);

fn monk_hungry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Ahh, I'm starving$R;$RAs they say, food is the people's heaven$R;Got anything to eat?$R;")
    })
}

/// Young Monk (11000251), Northern Kingdom Army Garrison (map 30162000): asks his brother out shopping.
pub const YOUNG_MONK: EventDef = event_def(11000251, "Script.M30162000.S11000251", EventKind::Npc, young_monk);

fn young_monk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Brother, on this next holiday$R;how about we go shopping together?$R;")?;
        ctx.say_npc(11000252, 131, "Hm?$R;I... well... $RI have things to do$R;")?;
        ctx.say(131, "When are you free, brother?$R;I can fit any time, doesn't matter$R;$RAs long as I'm with you$R;")
    })
}

// ---- Northern Kingdom Army Garrison (30162001): the women's garrison ---------------------------------------------

/// Female Monk (11000226), Northern Kingdom Army Garrison (map 30162001): women's Kingdom Army gear shop and cleanup
/// quest; trades the 'Barrier-Breaking Stone' for a bouquet.
pub const FEMALE_MONK_QUARTERMASTER: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 2,
        got_normal_quest: "Throw the trash into the trash can$R;The system will count automatically$R;$RIf the items are too heavy,$R;and you can't throw them all at once, do it in batches$R;I'm counting on you$R;",
        quest_completed: "Good work$R;$RGo collect your reward$R;",
        quest_canceled: "Don't leave things half-finished$R;",
        quest_failed: "Quest failed$R;",
        not_enough_quest_point: "This quest$R;consumes 2 quest points$R;$RCome back next time$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000226, "Script.M30162001.S11000226", EventKind::Npc, female_monk_quartermaster)
};

fn female_monk_quartermaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10005581)? > 0 {
            return halloween_women(ctx);
        }
        if ctx.pc_mut(|pc| pc.gender == PcGender::Male)? {
            ctx.say(131, "Why is a man here?$R;Pervert! Aaaaaah!$R;")?;
            return ctx.warp(NORTON_PROMENADE, 70, 6);
        }
        ctx.say(131, "We protect Her Majesty the Queen!$R;We can't lose to men!$R;")?;
        match ctx.select("What to do?", "", &["Buy Kingdom Army gear", "Cleanup plan", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(89).await,
            2 => {
                ctx.say(131, "This quest$R;consumes 2 quest points$R;")?;
                ctx.handle_quest(50).await
            }
            _ => Ok(()),
        }
    })
}

/// The bouquet for the 'Barrier-Breaking Stone', then the PC is sent out to the promenade.
fn halloween_women(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the bouquet and the stone change hands in one step; a full bag keeps the bouquet
    if !ctx.exchange(&[(10005581, 1)], &[(BARRIER_STONE, 1)])? {
        return Ok(());
    }
    ctx.say_t(131, "Why is a man here.$R;Get out!$R;$PHuh, this is for me?$R;$RIt's the first time$R;I've ever been given a bouquet......$R;$PHm, what's wrong?$R;$RIf there's something on your mind$R;tell big sister.$R;$P...$R;$PBarrier-Breaking Stone?$R;Hmm, technically I shouldn't give it$R;to civilians, but for you it's fine!$R;$RHere!$R;", FEMALE_MONK)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc_t(0, 131, "Obtained 'Barrier-Breaking Stone'!$R;", " ")?;
    ctx.say_t(131, "Well, this place is officially$R;off-limits to men, so$R;please head back.$R;", FEMALE_MONK)?;
    ctx.warp(NORTON_PROMENADE, 70, 6)
}

/// Female Monk (11000227), Northern Kingdom Army Garrison (map 30162001): sends men out to the promenade.
pub const FEMALE_MONK_SENTRY: EventDef =
    event_def(11000227, "Script.M30162001.S11000227", EventKind::Npc, female_monk_sentry);

fn female_monk_sentry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender == PcGender::Male)? {
            ctx.say(131, "Gentlemen, please leave$R;")?;
            return ctx.warp(NORTON_PROMENADE, 70, 6);
        }
        // intentional: the draw is always 1, so only the first line shows
        match ctx.random(1, 1)? {
            1 => ctx.say(131, ARMY_HQ),
            2 => ctx.say(131, "The men and women of the Norton Kingdom Army$R;don't get along, do they...$R;$RIt'd be great if they could$R;"),
            _ => Ok(()),
        }
    })
}

/// Female Monk (11000228), Northern Kingdom Army Garrison (map 30162001): sends men out to the promenade.
pub const FEMALE_MONK_GUARD: EventDef =
    event_def(11000228, "Script.M30162001.S11000228", EventKind::Npc, female_monk_guard);

fn female_monk_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.gender == PcGender::Male)? {
            ctx.say(131, "Gentlemen, please leave$R;")?;
            return ctx.warp(NORTON_PROMENADE, 70, 6);
        }
        ctx.say(131, ARMY_HQ)
    })
}

pub static EVENTS: &[EventDef] = &[
    AIS,
    BALLERINA,
    KUMATARO_SHOP,
    MAOS,
    ORE_SPIRIT,
    BALLERINAS_BROTHER,
    BUSY_GURUDO,
    GEM_MERCHANT,
    ITEM_BOX_MEN,
    MONK_QUARTERMASTER,
    MONK_GUARD,
    MONK_SENTRY,
    MONK_ELDER_BROTHER,
    MONK_HUNGRY,
    YOUNG_MONK,
    FEMALE_MONK_QUARTERMASTER,
    FEMALE_MONK_SENTRY,
    FEMALE_MONK_GUARD,
];
