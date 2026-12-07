//! Far East City (Pastel) and its Far East Tavern: shops, the dye shop, the chick search, the Farmer Guild delivery
//! request, the EX card exchange and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{PSTFlags, Sinker};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Far East Tavern (map 30010006) --------------------------------------------------------------------------------

/// Mandrake Carrot (11001697), Far East Tavern (map 30010006): ends the dialog.
pub const MANDRAKE_CARROT: EventDef = event_def(
    11001697,
    "Script.M30010006.S11001697",
    EventKind::Npc,
    nothing,
);

/// Suspicious Merchant (11001693), Far East Tavern (map 30010006): ends the dialog.
pub const SUSPICIOUS_MERCHANT_A: EventDef = event_def(
    11001693,
    "Script.M30010006.S11001693",
    EventKind::Npc,
    nothing,
);

/// Suspicious Merchant (11001694), Far East Tavern (map 30010006): ends the dialog.
pub const SUSPICIOUS_MERCHANT_B: EventDef = event_def(
    11001694,
    "Script.M30010006.S11001694",
    EventKind::Npc,
    nothing,
);

// ---- Far East City (map 10057000) ----------------------------------------------------------------------------------

/// Antique Shop (11000677), Far East City (map 10057000): shop 138.
pub const ANTIQUE_SHOP: EventDef = event_def(
    11000677,
    "Script.M10057000.S11000677",
    EventKind::Npc,
    antique_shop,
);

fn antique_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select("Welcome!", "", &["Buy", "Sell", "Do Nothing"])
            .await?
        {
            1 => ctx.open_shop_buy(138).await,
            2 => ctx.open_shop_sell(138).await,
            _ => Ok(()),
        }
    })
}

/// Bella (11000682), Far East City (map 10057000): chirps.
pub const BELLA: EventDef = event_def(
    11000682,
    "Script.M10057000.S11000682",
    EventKind::Npc,
    bella,
);

fn bella(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Tweet tweet! Tweet tweet!$R;") })
}

/// Bianca (11000760), Far East City (map 10057000): wants to rest.
pub const BIANCA: EventDef = event_def(
    11000760,
    "Script.M10057000.S11000760",
    EventKind::Npc,
    bianca,
);

fn bianca(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "...$R;$P...want to rest a while...$R;") })
}

/// One of the six chicks: once the search has started and this chick is not found yet, the PC can catch it.
async fn chick(ctx: &mut ScriptCtx, found: PSTFlags) -> ScriptResult {
    let (started, done) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(PSTFlags::ChickSearchStarted),
            pc.c_mask.test_flag(found),
        )
    })?;
    ctx.say(131, "Cheep! Cheep! Cheep cheep!$R;")?;
    if !started || done {
        return Ok(());
    }
    if ctx
        .select("What to do?", "", &["Catch the chick!", "Do Nothing"])
        .await?
        == 1
    {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(found, true))?;
        ctx.say(131, "Cheep! Cheep! Cheep cheep!$R;")?;
        ctx.say(131, "It's throwing a fit and won't let you touch it$R;")?;
    }
    Ok(())
}

/// Chick No.1 (12001097), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_1: EventDef = event_def(
    12001097,
    "Script.M10057000.S12001097",
    EventKind::Npc,
    chick_1,
);

fn chick_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick1))
}

/// Chick No.2 (12001098), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_2: EventDef = event_def(
    12001098,
    "Script.M10057000.S12001098",
    EventKind::Npc,
    chick_2,
);

fn chick_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick2))
}

/// Chick No.3 (12001099), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_3: EventDef = event_def(
    12001099,
    "Script.M10057000.S12001099",
    EventKind::Npc,
    chick_3,
);

fn chick_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick3))
}

/// Chick No.4 (12001100), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_4: EventDef = event_def(
    12001100,
    "Script.M10057000.S12001100",
    EventKind::Npc,
    chick_4,
);

fn chick_4(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick4))
}

/// Chick No.5 (12001101), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_5: EventDef = event_def(
    12001101,
    "Script.M10057000.S12001101",
    EventKind::Npc,
    chick_5,
);

fn chick_5(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick5))
}

/// Chick No.6 (12001102), Far East City (map 10057000): one of the chicks of the chick search.
pub const CHICK_6: EventDef = event_def(
    12001102,
    "Script.M10057000.S12001102",
    EventKind::Npc,
    chick_6,
);

fn chick_6(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(chick(ctx, PSTFlags::FoundChick6))
}

/// Confused Adventurer (11000432), Far East City (map 10057000): talks about a friend lost in the forest.
pub const CONFUSED_ADVENTURER: EventDef = event_def(
    11000432,
    "Script.M10057000.S11000432",
    EventKind::Npc,
    confused_adventurer,
);

fn confused_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            190,
            "When the three of us were adventuring together$R;$ROne of us went into this forest$R;And got stuck and couldn't get out$R;Now we're in a tough spot$R;",
        )?;
        ctx.say_npc(
            11000431,
            190,
            "If you can, go to the tavern and take the quest, will you?$R;$RThe trader will give you a generous reward$R;",
        )?;
        ctx.say(190, "What! I have to give it?$R;")
    })
}

/// Cool Bike (12001186), Far East City (map 10057000): ends the dialog.
pub const COOL_BIKE: EventDef = event_def(
    12001186,
    "Script.M10057000.S12001186",
    EventKind::Npc,
    nothing,
);

/// Country Bumpkin (11001701), Far East City (map 10057000): ends the dialog.
pub const COUNTRY_BUMPKIN: EventDef = event_def(
    11001701,
    "Script.M10057000.S11001701",
    EventKind::Npc,
    nothing,
);

/// Danger Ahead! (12002060), Far East City (map 10057000): a warning sign for the East District.
pub const DANGER_AHEAD: EventDef = event_def(
    12002060,
    "Script.M10057000.S12002060",
    EventKind::Npc,
    danger_ahead,
);

fn danger_ahead(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Ahead is the East District$R;It is an extremely dangerous area$R;Please do not approach!$R;$R;Pasut Council$R;",
        )
    })
}

const HALLELUJAH: u32 = 11001973;
const HALLELUJAH_TITLE: &str = "Hallelujah of Dreams";
/// (card item, draws of the "Iris2" treasure group) per exchange option.
const EX_CARDS: [(u32, u32); 2] = [(16003300, 5), (16003310, 10)];

/// Dreaming Hallelujah (11002266), Far East City (map 10057000): exchanges an EX Blank Iris Card for 5 or 10 cards.
pub const DREAMING_HALLELUJAH: EventDef = event_def(
    11002266,
    "Script.M10057000.S11002266",
    EventKind::Npc,
    dreaming_hallelujah,
);

fn dreaming_hallelujah(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.say_npc_t(
            HALLELUJAH,
            131,
            &format!("Good day,$R;{name} m'lady.$R;Is there something you require of me?$R;"),
            HALLELUJAH_TITLE,
        )?;
        match ctx
            .select(
                "What will you do?",
                "",
                &["Nothing in particular", "Exchange EX Cards", "Who are you?"],
            )
            .await?
        {
            1 => ctx.say_npc_t(HALLELUJAH, 131, "Very well then.$R;", HALLELUJAH_TITLE),
            2 => {
                let opts = ["EX Blank Iris Card x5", "EX Blank Iris Card x10", "Cancel"];
                let n = ctx
                    .select("Which would you like to exchange?", "", &opts)
                    .await?;
                match EX_CARDS.get(usize::from(n).wrapping_sub(1)) {
                    Some(&(card, draws)) => ex_card_exchange(ctx, card, draws).await,
                    None => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

/// Takes one `card` and gives `draws` draws of the "Iris2" treasure group.
async fn ex_card_exchange(ctx: &mut ScriptCtx, card: u32, draws: u32) -> ScriptResult {
    if ctx.count_item(card)? < 1 {
        return Ok(());
    }
    ctx.say_npc_t(
        HALLELUJAH,
        131,
        "Then, with my right hand or my left,$R;in which shall I pour my feelings?$R;Or perhaps it would be better$R;to use both hands?$R;",
        HALLELUJAH_TITLE,
    )?;
    let opts = ["Right hand", "Left hand", "Both hands", "Cancel after all"];
    if ctx.select("Which hand will you use?", "", &opts).await? == 4 {
        return Ok(());
    }
    // security: the card is checked again after the menu and taken before the draws, so a card dropped during the
    // menu gives nothing.
    if ctx.count_item(card)? < 1 {
        return Ok(());
    }
    ctx.take_item(card, 1)?;
    for _ in 0..draws {
        ctx.give_random_treasure("Iris2")?;
    }
    Ok(())
}

const MINI_SKIRT: u32 = 50012300;
/// The dyed Mini Skirts, in menu order; the random dye draws only the first ten.
const DYED_SKIRTS: [u32; 11] = [
    50012350, 50012351, 50012352, 50012353, 50012354, 50012355, 50012356, 50012357, 50012358,
    50012359, 50012361,
];
const RANDOM_DYE_COST: i64 = 500;
const CHOSEN_DYE_COST: i64 = 1000;

/// Dye Shop Auntie (11000685), Far East City (map 10057000): dyes a Mini Skirt for gold, randomly or in a chosen
/// color.
pub const DYE_SHOP_AUNTIE: EventDef = event_def(
    11000685,
    "Script.M10057000.S11000685",
    EventKind::Npc,
    dye_shop_auntie,
);

fn dye_shop_auntie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MINI_SKIRT)? < 1 {
            return ctx.say(
                131,
                "La la la$R;I'm the dye shop auntie!$R;The cool auntie who can dye anything!$R;$RGot a 'Mini Skirt'?$R;",
            );
        }
        ctx.say(
            131,
            "La la la$R;I'm the dye shop auntie!$R;The cool auntie who can dye anything!$R;$RDye a 'Mini Skirt' for 500 gold, how about it?$R;",
        )?;
        match ctx
            .select(
                "Dye for 500 gold?",
                "",
                &["Dye it!", "I want to pick a color!", "Don't dye!"],
            )
            .await?
        {
            1 => random_dye(ctx).await,
            2 => chosen_dye(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Takes 500 gold, then swaps the skirt for one of the first ten dyed skirts.
async fn random_dye(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gold())? < RANDOM_DYE_COST {
        return ctx.say(131, "Not enough gold~$R;");
    }
    // security: the skirt is checked again after the menu, so a PC who dropped it meanwhile pays nothing.
    if ctx.count_item(MINI_SKIRT)? < 1 {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - RANDOM_DYE_COST))?;
    ctx.say(131, "Looking forward to seeing what color it'll be!$R;")?;
    let a = ctx.random(1, 10)?;
    if !ctx.exchange(&[(MINI_SKIRT, 1)], &[(DYED_SKIRTS[a as usize - 1], 1)])? {
        // security: a swap that does not fit gives the gold back.
        return ctx.pc_mut(|pc| pc.set_gold(pc.gold() + RANDOM_DYE_COST));
    }
    dyed(ctx)
}

/// Offers the eleven colors for 1000 gold when the PC holds more than 999 gold.
async fn chosen_dye(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gold())? <= 999 {
        return ctx.say(131, "Picking a color, huh$R;Bring 1000 gold over$R;");
    }
    ctx.say(131, "Picking a color, huh$R;Bring 1000 gold, ok?$R;")?;
    let opts = [
        "Add gold-yellow stripes!",
        "Dye light brown!",
        "Dye gray checkered!",
        "Dye green checkered!",
        "Dye blue checkered!",
        "Dye light green!",
        "Dye dark green!",
        "Dye white!",
        "Dye mint green!",
        "Add white stripes!",
        "Dye dark red!",
        "Don't dye",
    ];
    let n = ctx.select("Dye for 1000 gold?", "", &opts).await?;
    let Some(&item) = DYED_SKIRTS.get(usize::from(n).wrapping_sub(1)) else {
        return Ok(());
    };
    // security: gold and skirt are checked again after the menu, so a PC who spent the gold or dropped the skirt
    // meanwhile gets no dyed skirt.
    if ctx.pc_mut(|pc| pc.gold())? < CHOSEN_DYE_COST || ctx.count_item(MINI_SKIRT)? < 1 {
        return Ok(());
    }
    if !ctx.exchange(&[(MINI_SKIRT, 1)], &[(item, 1)])? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - CHOSEN_DYE_COST))?;
    dyed(ctx)
}

/// The dyeing sound, a pause and the closing line.
fn dyed(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2215, false, 100, 50)?;
    ctx.wait(2000)?;
    ctx.say(131, "Easy and convenient dyeing!$RReally fun$R;")
}

/// East Guard (11000680), Far East City (map 10057000): warns about the Eastern Dungeon below level 45.
pub const EAST_GUARD: EventDef = event_def(
    11000680,
    "Script.M10057000.S11000680",
    EventKind::Npc,
    east_guard,
);

fn east_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.level())? < 45 {
            return ctx.say(
                131,
                "From here on is the Eastern Dungeon$R;A forest tainted by toxic fungus$R;Dangerous monsters roam everywhere$R;$RYour level is still in danger here$R;Better take a different route$R;",
            );
        }
        ctx.say(
            131,
            "From here on is the Eastern Dungeon$R;A forest tainted by toxic fungus$R;Dangerous monsters roam everywhere$R;$RYour level should be fine$R;But be careful!$R;",
        )
    })
}

const JADE: u32 = 10013002;

/// East Guard Dog (11000679), Far East City (map 10057000): gives a Jade once from level 45.
pub const EAST_GUARD_DOG: EventDef = event_def(
    11000679,
    "Script.M10057000.S11000679",
    EventKind::Npc,
    east_guard_dog,
);

fn east_guard_dog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, got) = ctx.pc_mut(|pc| (pc.level(), pc.c_mask.test_flag(PSTFlags::GotJade)))?;
        if level > 44 && !got && ctx.check_inventory(JADE, 1)? {
            // gift: the Jade is given once, guarded by `PSTFlags::GotJade`.
            ctx.give_item(JADE, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(PSTFlags::GotJade, true))?;
            ctx.say(131, "Cough cough cough...$R;")?;
            ctx.say_npc(0, 131, "Something seems to be in its mouth...$R;Turns out it's a beautiful stone glowing green$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(0, 131, "Got 'Jade'!$R;")?;
            return ctx.say(131, "Woof woof!$R;");
        }
        ctx.say(131, "Woof! Woof woof!$R;")
    })
}

const PIN: u32 = 10038101;
const SYNTHESIS_REPORT: u32 = 10020762;
const SYNTHESIS_MEDICINE: u32 = 10000510;
const PASUT: u32 = 10057000;
const BAG_FULL: &str = "Too much in your bag, can't give it to you$R;";
const HELLO: &str = "Hello!$R;The weather today is wonderful!$R;";
const MAGIC_JOBS: [PcJob; 12] = [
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
];

/// Farmer Guild Envoy (11001186), Far East City (map 10057000): the Synthesis Medicine delivery request, the Pin
/// reward and the pendant shop.
pub const FARMER_GUILD_ENVOY: EventDef = event_def(
    11001186,
    "Script.M10057000.S11001186",
    EventKind::Npc,
    farmer_guild_envoy,
);

fn farmer_guild_envoy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (mask, job, level) = ctx.pc_mut(|pc| (pc.a_mask.clone(), pc.job, pc.level()))?;
        if mask.test_flag(Sinker::JewelerGavePendant) {
            ctx.say(
                159,
                "Hello!$R;Using the alloy I saw yesterday, I made a pendant!$R;If you don't mind, share with everyone!$R;",
            )?;
            return ctx.open_shop_buy(198).await;
        }
        if mask.test_flag(Sinker::GotPin) && mask.test_flag(Sinker::ReadNoticeBoard) {
            return ctx.say(159, HELLO);
        }
        if mask.test_flag(Sinker::AwaitingPin) {
            return give_pin(ctx);
        }
        if ctx.count_item(SYNTHESIS_REPORT)? >= 1 {
            ctx.say(131, "Delivered!$R;Thank you!$R;")?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say(131, "Gave him the 'Synthesis Test Report'$R;")?;
            ctx.take_item(SYNTHESIS_REPORT, 1)?;
            ctx.say(
                131,
                "What you're holding?$R;That's the alloy used in this synthesis test!$R;$RIt's truly a beautiful alloy$R;The report calls it 'Initial Alloy'$R;$PIt's a bit small for crafting use$R;But it should work as an accessory$R;$RAh! There's a 'Pin' right here$R;Take this$R;",
            )?;
            return give_pin(ctx);
        }
        if mask.test_flag(Sinker::GotCompoundDrug) && mask.test_flag(Sinker::ReadNoticeBoard) {
            return ctx.say(
                131,
                "Before delivering the 'Synthesis Medicine' to the iron foundry owner$R;Be sure to handle it with care$R;",
            );
        }
        if mask.test_flag(Sinker::AwaitingCompoundDrug) {
            return give_medicine(ctx, "on your way back home$R;");
        }
        if MAGIC_JOBS.contains(&job) && level > 34 && !mask.test_flag(Sinker::ReadNoticeBoard) {
            return ctx.say(
                159,
                "Hello! Did you come from seeing$R;the request board in Acropolis?$R;",
            );
        }
        if !mask.test_flag(Sinker::ReadNoticeBoard) {
            return ctx.say(159, HELLO);
        }
        ctx.say(
            159,
            "You came from seeing the request board!$R;Quite a journey! Thanks for coming$R;$RThis time it's a request to a production-class adventurer$R;",
        )?;
        ctx.say(
            131,
            "The work itself is what it is$R;If a warrior or magic-class adventurer$R;could help... that would be ideal$R;$RTo cut to the chase, it's basically a delivery$R;$PTake the synthesis medicine just finished yesterday$R;and deliver it to the iron foundry owner in Iansaus$R;$RIt's an extract of herbal essence from food$R;blended into the medicine$R;So please handle it carefully$R;$PAs a production-class adventurer$R;I trust you'll deliver it safely$R;$RCan I count on you?$R;",
        )?;
        if ctx
            .select("What to do?", "", &["Got it", "That's tough"])
            .await?
            != 1
        {
            return Ok(());
        }
        // security: the request state is read again after the menu, so a medicine already handed out is not given
        // twice.
        if ctx.pc_mut(|pc| pc.a_mask.test_flag(Sinker::GotCompoundDrug))? {
            return Ok(());
        }
        ctx.say(131, "Thank you!$R;I'm counting on you$R;")?;
        give_medicine(ctx, "on your way back$R;")
    })
}

/// Gives the Pin and closes the request, or marks it as owed when the bag is full.
fn give_pin(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.check_inventory(PIN, 1)? {
        ctx.say(131, BAG_FULL)?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingPin, true));
    }
    // gift: the Pin is the reward for the report (taken before) or owed by `Sinker::AwaitingPin`, cleared here.
    ctx.give_item(PIN, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.a_mask.set_flag(Sinker::AwaitingPin, false);
        pc.a_mask.set_flag(Sinker::GotPin, true);
    })?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, "Received 'Pin'!$R;")?;
    ctx.say(
        131,
        "Take it to the gem merchant$R;Maybe they can make something out of it$R;$PAnyway, thank you so much this time$R;If there's another chance, I'll ask you again$R;",
    )?;
    ctx.pc_mut(|pc| {
        pc.a_mask.set_flag(Sinker::GotCompoundDrug, false);
        pc.a_mask.set_flag(Sinker::RefusedHelp, false);
        pc.a_mask.set_flag(Sinker::GotUnknownAlloy, false);
    })
}

/// Gives the Synthesis Medicine and moves the save point to Pasut, or marks it as owed when the bag is full.
/// `way_back` is the line that differs between the first offer and the owed delivery.
fn give_medicine(ctx: &mut ScriptCtx, way_back: &str) -> ScriptResult {
    if !ctx.check_inventory(SYNTHESIS_MEDICINE, 1)? {
        ctx.say(131, BAG_FULL)?;
        return ctx.pc_mut(|pc| pc.a_mask.set_flag(Sinker::AwaitingCompoundDrug, true));
    }
    // gift: the medicine is the delivery item, guarded by `Sinker::GotCompoundDrug`, set here.
    ctx.give_item(SYNTHESIS_MEDICINE, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.a_mask.set_flag(Sinker::AwaitingCompoundDrug, false);
        pc.a_mask.set_flag(Sinker::GotCompoundDrug, true);
    })?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, "Received 'Synthesis Medicine'!$R;")?;
    ctx.say(
        131,
        &format!(
            "As I just said, please be very careful$R;It's sensitive to shock, so try not to$R;use construction keys, please!$R;$PConsidering unexpected things may happen$R;{way_back}Let's change the return point to Pasut City$R;$RAlright then... please!$R;"
        ),
    )?;
    let x = ctx.random(7, 16)? as u8;
    let y = ctx.random(120, 125)? as u8;
    ctx.set_home_point(PASUT, x, y)?;
    ctx.say(131, "Save point changed to 'Pasut'!$R;")
}

/// Fencer Farmer (11000756), Far East City (map 10057000): dreams of becoming a Holy Knight.
pub const FENCER_FARMER: EventDef = event_def(
    11000756,
    "Script.M10057000.S11000756",
    EventKind::Npc,
    fencer_farmer,
);

fn fencer_farmer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(255, "I want to become a Holy Knight!$R;$RI can't let myself be buried in this farm village!$R;")
    })
}

/// Food Shop (11000675), Far East City (map 10057000): shop 146 and cooking (synthesis skill 2040, level 5).
pub const FOOD_SHOP: EventDef = event_def(
    11000675,
    "Script.M10057000.S11000675",
    EventKind::Npc,
    food_shop,
);

fn food_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "We have fresh food!",
                "",
                &["Buy", "Sell", "Order Meal", "Do Nothing"],
            )
            .await?
        {
            1 => ctx.open_shop_buy(146).await,
            2 => {
                ctx.say(131, "Thank you!$R;")?;
                ctx.open_shop_sell(146).await
            }
            3 => ctx.synthese(2040, 5, false).await,
            _ => Ok(()),
        }
    })
}

/// Green Shield Dog Soldier (11000650), Far East City (map 10057000): a war dog handler.
pub const GREEN_SHIELD_DOG_SOLDIER: EventDef = event_def(
    11000650,
    "Script.M10057000.S11000650",
    EventKind::Npc,
    green_shield_dog_soldier,
);

fn green_shield_dog_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "I'm a war dog handler!$R;$REvery day I train those dogs$R;So they can become an active combat unit$R;",
        )
    })
}

const DOG_HANDLER: u32 = 11000650;

/// Green Shield Recruit A (11000651), Far East City (map 10057000): the dog handler drills the war dogs.
pub const GREEN_SHIELD_RECRUIT_A: EventDef = event_def(
    11000651,
    "Script.M10057000.S11000651",
    EventKind::Npc,
    green_shield_recruit_a,
);

fn green_shield_recruit_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(DOG_HANDLER, 131, "Don't bite people!$R;")?;
        ctx.say(111, "Woof!$R;")?;
        ctx.say_npc(DOG_HANDLER, 131, "Don't follow strangers!$R;")?;
        ctx.say_npc(11000652, 111, "Woof!!$R;")?;
        ctx.say_npc(DOG_HANDLER, 131, "Don't eat random things!$R;")?;
        ctx.say_npc(11000653, 111, "Woof! Woof...$R;Cough cough$R;")?;
        ctx.say_npc(DOG_HANDLER, 131, "It might be poisonous!$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    MANDRAKE_CARROT,
    SUSPICIOUS_MERCHANT_A,
    SUSPICIOUS_MERCHANT_B,
    ANTIQUE_SHOP,
    BELLA,
    BIANCA,
    CHICK_1,
    CHICK_2,
    CHICK_3,
    CHICK_4,
    CHICK_5,
    CHICK_6,
    CONFUSED_ADVENTURER,
    COOL_BIKE,
    COUNTRY_BUMPKIN,
    DANGER_AHEAD,
    DREAMING_HALLELUJAH,
    DYE_SHOP_AUNTIE,
    EAST_GUARD,
    EAST_GUARD_DOG,
    FARMER_GUILD_ENVOY,
    FENCER_FARMER,
    FOOD_SHOP,
    GREEN_SHIELD_DOG_SOLDIER,
    GREEN_SHIELD_RECRUIT_A,
];
