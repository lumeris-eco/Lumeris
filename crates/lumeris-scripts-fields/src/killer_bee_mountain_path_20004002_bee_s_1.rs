//! Bee's Den (map 20004002), Utena Lake (map 10032000), Malkuth Pier (map 20023000) and Moomoo Grassland (map
//! 10056000).

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{LLHPFlags, MarkPier, NNCYFlags, Puppet_02, TravelFGarden, mogenmogen};

// ---- Bee's Den ---------------------------------------------------------------------------------------------------

/// Signboard (12002052), Bee's Den (map 20004002): advice about hornet attacks.
pub const BEE_DEN_SIGNBOARD: EventDef = event_def(12002052, "Script.M20004002.S12002052", EventKind::Npc, bee_den_signboard);

fn bee_den_signboard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Don't worry about hornet attacks$R;Ask a senior adventurer for the solution$R;Best to raise your hit rate$R;Alright! Let's start training today!$R;",
        )
    })
}

// ---- Utena Lake --------------------------------------------------------------------------------------------------

const MOISTURE_MAT: u32 = 10021302;
const CRAFT_JOBS: [PcJob; 12] = [
    PcJob::TATARABE,
    PcJob::BLACKSMITH,
    PcJob::MACHINERY,
    PcJob::FARMASIST,
    PcJob::ALCHEMIST,
    PcJob::MARIONEST,
    PcJob::RANGER,
    PcJob::EXPLORER,
    PcJob::TREASUREHUNTER,
    PcJob::MERCHANT,
    PcJob::TRADER,
    PcJob::GAMBLER,
];

/// Caravan Merchant (11000342), Utena Lake (map 10032000): talks about gardens and tents, gives a Moisture-proof Mat
/// once to crafting jobs from level 15.
pub const CARAVAN_MERCHANT: EventDef = event_def(11000342, "Script.M10032000.S11000342", EventKind::Npc, caravan_merchant);

fn caravan_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (talked, craft, level, got_mat) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(LLHPFlags::TalkedToCaravanMerchant),
                CRAFT_JOBS.contains(&pc.job),
                pc.level(),
                pc.c_mask.test_flag(LLHPFlags::GotDeluxeSeat),
            )
        })?;
        if talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, false))?;
            return ctx.say(
                131,
                "That floating thing in the back$RCan you see it?$RThat's what's called a Floating Garden$R;$PWe merchants$Rmainly use it for transporting goods$R;$RBut you can also cultivate crops on it$Ror attach a large sail$Rand fly across multiple cities$R;$PYou should hurry up$Rand get one too$R;",
            );
        }
        if !craft {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
            return ctx.say(131, "Phew, the monsters around here$R;are quite rough$R;");
        }
        if level < 15 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
            return ctx.say(131, "Owning your own 'Tent' is$R;proof that you've become a true adventurer$R;$RYou should become like me$R;as well!$R;");
        }
        if got_mat {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::TalkedToCaravanMerchant, true))?;
            return ctx.say(131, "When 'Camping'$R;you need a 'Tent'!$R;$RDo you understand?$R;");
        }
        ctx.say(131, "You've now become a true adventurer$R;$RHere's a small$R;gift from me$R;")?;
        if !ctx.check_inventory(MOISTURE_MAT, 1)? {
            return ctx.say(131, "Too many items$R;$RCan't accept right now$R;I'll give it to you later$R;");
        }
        // gift: one mat per character, guarded by `LLHPFlags::GotDeluxeSeat` set right after
        ctx.give_item(MOISTURE_MAT, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(LLHPFlags::GotDeluxeSeat, true))?;
        ctx.say(
            131,
            "This is a synthesis material$R;for making tents, 'Moisture-proof Mat'$R;$RPlace it at the very bottom, then use 'Waterproof Cloth'$R;'Sturdy Rope' and 'Iron Bar'$R;to make the roof and the tent is complete$R;$PThough it's a bit difficult to operate$R;the feeling of completing your own tent is$R;truly the most thrilling!$R;$RNow work hard on making the tent!$R;",
        )?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say(131, "Got 'Moisture-proof Mat'!$R;")
    })
}

/// Grave Keeper Uncle (11000289), Utena Lake (map 10032000): one line about the cemetery.
pub const GRAVE_KEEPER: EventDef = event_def(11000289, "Script.M10032000.S11000289", EventKind::Npc, grave_keeper);

fn grave_keeper(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "This is the lakeside cemetery!$R;$RGazing at the lake can ease your sorrow!$R;")
    })
}

/// Signpost (12002023), Utena Lake (map 10032000): a warning and a juice recipe on the back.
pub const UTENA_SIGNPOST: EventDef = event_def(12002023, "Script.M10032000.S12002023", EventKind::Npc, utena_signpost);

fn utena_signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Watch out for Utenahu's Bau ahead!!$R;")?;
        if ctx.select("Something written on the back...", "", &["Take a look!", "Don't look!"]).await? == 1 {
            ctx.say(
                131,
                "With 'Mineral Water' and 'Vegetables'$R;you can make 'Wild Vegetable Juice'$R;$RTastier than expected!$R;",
            )?;
        }
        Ok(())
    })
}

const TAILOR_BUTTERFLY_ID: u32 = 11000150;
const NEEDLE: u32 = 10019700;
const MORNING_NEEDLE: u32 = 10019701;

/// Tailor Butterfly (11000150), Utena Lake (map 10032000): turns a Needle into a Morning Needle during the teddy
/// request.
pub const TAILOR_BUTTERFLY: EventDef =
    event_def(TAILOR_BUTTERFLY_ID, "Script.M10032000.S11000150", EventKind::Npc, tailor_butterfly);

fn tailor_butterfly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let asked = ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_02::AskedToMakeTeddy))?;
        if ctx.count_item(NEEDLE)? >= 1 && asked {
            ctx.show_effect_on(TAILOR_BUTTERFLY_ID, 4112)?;
            ctx.play_sound(3140, false, 100, 50)?;
            ctx.wait(3000)?;
            // security: the needle is swapped in one step; a swap that does not fit keeps the Needle
            if !ctx.exchange(&[(NEEDLE, 1)], &[(MORNING_NEEDLE, 1)])? {
                return Ok(());
            }
            return ctx.say(131, "'Needle' has turned into 'Morning Needle'!$R;");
        }
        ctx.say(131, "......$R;")
    })
}

// ---- Malkuth Pier ------------------------------------------------------------------------------------------------

const ORE_LIST: u32 = 10020100;
const ORES: [u32; 18] = [
    10014600, 10014650, 10008400, 10015400, 10014750, 10015701, 10015703, 10015600, 10015700, 10015710, 10015300,
    10019304, 10011201, 10011203, 10011205, 10011207, 10011209, 10011210,
];
const ORE_DOCTOR_HOT: &str = "I'm the Mineral Doctor.$R;I'm here to collect minerals.$R;But it's so hot, I can't bear it$R;$RYou guys all have such great stamina$R;";
const ORGANIZE_BAG: &str = "To give you the reward,$R;go organize your bag, then come back$R;";

/// Ore Doctor (11000388), Malkuth Pier (map 20023000): the mineral collection request with a pair of shoes as reward.
pub const ORE_DOCTOR: EventDef = event_def(11000388, "Script.M20023000.S11000388", EventKind::Npc, ore_doctor);

fn ore_doctor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the job test asks for three jobs at once, so it never holds and only the greeting is reachable
        let open = ctx.pc_mut(|pc| {
            pc.level() > 44 && pc.job == PcJob::TATARABE && pc.job == PcJob::BLACKSMITH && pc.job == PcJob::MACHINERY
        })?;
        if !open {
            return ctx.say(131, ORE_DOCTOR_HOT);
        }
        let (done, given, started) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(MarkPier::QuestDone),
                pc.c_mask.test_flag(MarkPier::OreGiven),
                pc.c_mask.test_flag(MarkPier::CollectQuestStarted),
            )
        })?;
        if done {
            return ctx.say(
                131,
                "Hello, I'm the Mineral Doctor$R;Got quite a few useful minerals.$R;Really happy.$R;$PBefore entering the lab$R;let's play a round of chess first$R;$RHeh heh, really happy.$R;",
            );
        }
        if given {
            return ore_reward(ctx);
        }
        if started {
            let mut all = true;
            for id in ORES {
                all &= ctx.count_item(id)? >= 1;
            }
            if !all {
                return ctx.say(
                    131,
                    "Hello, I'm the Mineral Doctor$R;The mineral list to collect$R;is already prepared$R;Please help me$R;",
                );
            }
            // security: the ores (and the list when held) are taken in one step before the flag and the reward
            let mut take: Vec<(u32, u16)> = ORES.iter().map(|&id| (id, 1)).collect();
            if ctx.count_item(ORE_LIST)? >= 1 {
                take.push((ORE_LIST, 1));
            }
            if !ctx.exchange(&take, &[])? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MarkPier::OreGiven, true))?;
            ctx.say(
                131,
                "Hello, I'm the Mineral Doctor$R;$RAh? You've gathered them all?$R;Thanks so much$R;$PWasn't it tough?$R;Wasn't it hard to find them?$R;$RReally, thank you so much$R;I'll take them now$R;",
            )?;
            ctx.say_npc(0, 131, "Gave him the minerals.$R;")?;
            return ore_reward(ctx);
        }
        ctx.say(
            131,
            "I'm the Mineral Doctor.$R;I'm here to collect minerals.$R;But it's so hot, I can't bear it$R;$RYou guys all have such great stamina$R;$P...$R;$PI'm so sorry$R;I......$R;I hope you can help me$R;I'm researching minerals and need mineral specimens.$R;Could you collect a few mineral pieces for me?$R;$ROf course there'll be a reward.$R;Hmm... let me see what I have...$R;$PHow about a pair of shoes?$R;Our family makes shoes$R;I have... lots of stock$R;$RIt's stock, but the quality is good$R;$RPretty sturdy and convenient$R;",
        )?;
        if ctx.select("What to do?", "", &["Refuse", "Sure"]).await? != 2 {
            return Ok(());
        }
        if !ctx.check_inventory(ORE_LIST, 1)? {
            return ctx.say(131, "Then please,$R;here's the list of minerals to find$R;Please organize your bag, then come back.$R;");
        }
        // gift: the list starts the request, guarded by `MarkPier::CollectQuestStarted` set right after
        ctx.give_item(ORE_LIST, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(MarkPier::CollectQuestStarted, true))?;
        ctx.say(
            131,
            "Then please,$R;here's the list of minerals to find$R;There's no time limit,$R;take your time, no rush.$R;",
        )
    })
}

/// Gives the shoes for the ores: one pair for women, another for men.
fn ore_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let female = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
    let shoes = if female { 50062650 } else { 50012950 };
    if !ctx.check_inventory(shoes, 1)? {
        return ctx.say(131, ORGANIZE_BAG);
    }
    // gift: the reward for the ores taken before, guarded by `MarkPier::QuestDone` set right after
    ctx.give_item(shoes, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(MarkPier::QuestDone, true))?;
    ctx.say(131, "This is your reward$R;Take good care of it$R;")
}

const SOUTHERN_PASS: u32 = 10041500;
const TONKA_PERMIT: u32 = 10042300;

/// South Army Soldier (11001099), Malkuth Pier (map 20023000): boarding procedure for the garden to Tonka, taking
/// the Tonka Island Entry Permit.
pub const SOUTH_ARMY_SOLDIER: EventDef =
    event_def(11001099, "Script.M20023000.S11001099", EventKind::Npc, south_army_soldier);

fn south_army_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to Marquette Pier$R;The Floating Garden Airport going to Tonka is here.$R;")?;
        let (pilot, name, checked_in) = ctx.pc_mut(|pc| {
            (
                pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706),
                pc.name.clone(),
                pc.c_mask.test_flag(TravelFGarden::CheckedInForTonka),
            )
        })?;
        if pilot {
            return ctx.say(
                131,
                &format!(
                    "Heh heh$R;{name}, isn't it!$R;$RNo need to handle boarding procedures$R;Please board the Floating Garden directly$R;"
                ),
            );
        }
        if checked_in {
            return ctx.say(131, "Please board the Floating Garden$R;");
        }
        if ctx.select("Welcome to Marquette Pier", "", &["Do nothing", "Process boarding"]).await? != 2 {
            return Ok(());
        }
        let has_pass = ctx.count_item(SOUTHERN_PASS)? >= 1;
        if has_pass && !ctx.pc_mut(|pc| pc.c_mask.test_flag(TravelFGarden::HasSouthernLegionPass))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::HasSouthernLegionPass, true))?;
            return ctx.say(
                131,
                "Is that the 'Aiensaus Knight Order Pass'?$R;$RYou brought it, but I'm sorry,$R;when entering Tonka, it has no use.$R;$PAlthough Tonka is$R;the territory of our Aiensaus,$R;$Rbut Tonka is a 'Special Economic Zone'$R;so it has autonomy$R;$RWhen entering as a private individual,$R;the procedures are the same as for ordinary people$R;$PThe Aiensaus Air Force commander is selling$R;$R'Tonka Island Entry Permits', go and buy one.$R;",
            );
        }
        ctx.say(131, "Then please present$R;the 'Tonka Island Entry Permit'$R;")?;
        if ctx.select("Show the entry permit?", "", &["Don't show", "Show it."]).await? != 2 {
            return Ok(());
        }
        if ctx.count_item(TONKA_PERMIT)? > 0 {
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.take_item(TONKA_PERMIT, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::CheckedInForTonka, true))?;
            return ctx.say(131, "......$R;No problem$R;$RThe permit is collected here.$R;Please board the Floating Garden$R;");
        }
        ctx.play_sound(2041, false, 100, 50)?;
        ctx.say(
            131,
            "Without showing the entry permit$R;you can't board the Floating Garden.$R;Please show the 'Tonka Island Entry Permit'$R;",
        )
    })
}

// ---- Moomoo Grassland --------------------------------------------------------------------------------------------

/// Commune Manager (11000751), Moomoo Grassland (map 10056000): under construction.
pub const COMMUNE_MANAGER_1: EventDef = event_def(11000751, "Script.M10056000.S11000751", EventKind::Npc, commune_manager_1);

fn commune_manager_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "Under construction$R;") })
}

/// Commune Manager (11000752), Moomoo Grassland (map 10056000): one work line.
pub const COMMUNE_MANAGER_2: EventDef = event_def(11000752, "Script.M10056000.S11000752", EventKind::Npc, commune_manager_2);

fn commune_manager_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "For our children$R;Heave! Ho!$R;") })
}

/// Commune Manager (11000753), Moomoo Grassland (map 10056000): one work line.
pub const COMMUNE_MANAGER_3: EventDef = event_def(11000753, "Script.M10056000.S11000753", EventKind::Npc, commune_manager_3);

fn commune_manager_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(255, "Crackle crackle!$R;Heave! Ho!$R;") })
}

const RIDING_PET_TITLE: &str = "Want to ask about riding animals??";
const RIDING_PET_OPTS: [&str; 4] =
    ["How is it different from regular pets?", "How is it allocated?", "How can I get one?", "Nothing to ask"];

/// Crawler Latin (11000790), Moomoo Grassland (map 10056000): explains riding pets once, from level 31 and 20 fame.
pub const CRAWLER_LATIN: EventDef = event_def(11000790, "Script.M10056000.S11000790", EventKind::Npc, crawler_latin);

fn crawler_latin(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let first = ctx.pc_mut(|pc| {
            !pc.c_mask.test_flag(NNCYFlags::TalkedToCrawlerLatin) && pc.level() > 30 && pc.fame() > 19
        })?;
        if !first {
            return ctx.say(131, "Moo moo$R;");
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(NNCYFlags::TalkedToCrawlerLatin, true))?;
        ctx.say(131, "♪$R;")?;
        ctx.say(131, "Cute, isn't it?$R;$RIt's called 'Riding Crawling Bug'$R;It's a riding pet that can carry its owner around$R;")?;
        ctx.say(
            131,
            "This little guy is the riding pet$R trained from 'Small Crawling Bug'$R;$R'Small Crawling Bug' has great strength,$R so it can carry people and lots of luggage$R;$P'Pierre' in Faist City has been distributing them recently$R I went to get one too$R I'm going to train it into a riding pet!$R;",
        )?;
        let mut a = ctx.select(RIDING_PET_TITLE, "", &RIDING_PET_OPTS).await?;
        while a != 4 {
            match a {
                1 => ctx.say(
                    131,
                    "Anyway, the biggest difference from a regular pet$R is that you can ride it$R;$RRiding is simple,$R just double-click the pet's icon$R;$PWhen riding,$R you only need to control the 'Riding Pet'$R Then movement and combat$R are all handled by the 'Riding Pet'$R;$PWhen attacked,$R the 'Riding Pet' takes the damage$R;$RHowever, the experience$R from monsters defeated by the 'Riding Pet'$R and the items they drop$R you cannot obtain. Remember that!$R;",
                )?,
                2 => ctx.say(
                    131,
                    "When you ride the 'Riding Pet'$R and fight monsters$R the pet itself will also grow$R;$RThis is the same as regular pets$R;$PWhen the 'Riding Pet' can no longer move$R and loses combat ability, intimacy decreases by 1$R;$RUsing 'Four-Leaf Clover Candy'$R restores intimacy$R the same way as for other pets$R;",
                )?,
                3 => ctx.say(
                    131,
                    "Each pet is obtained differently$R but to get a 'Riding Crawling Bug'$R;just bring the 'Small Crawling Bug'$R you've raised carefully here$R;$PI will raise it into$R a 'Riding Crawling Bug'$R;$PThe 'Riding Crawling Bug'$R can carry lots of luggage$R but has shorter legs$R;$PIf during the 'Small Crawling Bug' stage$R you train your pet well$R when it grows into a 'Riding Crawling Bug'$R it can move nimbly too$R;",
                )?,
                _ => {}
            }
            a = ctx.select(RIDING_PET_TITLE, "", &RIDING_PET_OPTS).await?;
        }
        Ok(())
    })
}

/// Do Not Cross This Bridge (12002058), Moomoo Grassland (map 10056000): a council warning sign.
pub const BRIDGE_SIGN: EventDef = event_def(12002058, "Script.M10056000.S12002058", EventKind::Npc, bridge_sign);

fn bridge_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Danger! Do not approach!$R;$R;                     Faist Council$R;") })
}

/// Food Shop Granny (11000641), Moomoo Grassland (map 10056000): food shop 146 and cooking synthesis.
pub const FOOD_SHOP_GRANNY: EventDef = event_def(11000641, "Script.M10056000.S11000641", EventKind::Npc, food_shop_granny);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Got fresh food!", "", &["Buy", "Sell", "Order food", "Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(146).await?;
                ctx.say(131, "Anything else you need?$R;")
            }
            2 => {
                ctx.open_shop_sell(146).await?;
                ctx.say(131, "Here's your change!$R;")
            }
            3 => ctx.synthese(2040, 5, false).await,
            _ => Ok(()),
        }
    })
}

const MOBO: u32 = 11000637;
const INN_OWNER: u32 = 11000638;
const CABBAGE: u32 = 10051600;

/// Greedy Mobo (11000637), Moomoo Grassland (map 10056000): eats a Cabbage and, during Mogomogo's request, smells
/// its parent on the PC.
pub const GREEDY_MOBO: EventDef = event_def(MOBO, "Script.M10056000.S11000637", EventKind::Npc, greedy_mobo);

fn greedy_mobo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(CABBAGE)? < 1 {
            ctx.say_npc(0, 131, "It's hungry$R;It doesn't even want to look this way$R;")?;
            return ctx.say_npc(
                INN_OWNER,
                131,
                "That guy loves 'Cabbage'$R;$RWithout cabbage, no one can move it$R;What a troublesome crawling bug$R;",
            );
        }
        if ctx.select("Give cabbage?", "", &["Give", "Don't give"]).await? != 1 {
            return Ok(());
        }
        ctx.take_item(CABBAGE, 1)?;
        ctx.say_npc(MOBO, 361, "Gulp gulp$R;")?;
        ctx.say_npc(0, 131, "Ate the 'Cabbage'$R;")?;
        let (smells, name) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(mogenmogen::AcceptedRequest) && !pc.c_mask.test_flag(mogenmogen::TalkedToMobo),
                pc.name.clone(),
            )
        })?;
        if smells {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::TalkedToMobo, true))?;
            ctx.say_npc(MOBO, 361, "Gulp gulp?$R;Gulp? Gulp...$R;")?;
            ctx.say_npc(0, 131, &format!("{name} is sniffing the air$R;$RIt seems to smell Mogomogo on you$R;"))?;
            ctx.say_npc(MOBO, 361, "Krunch krunch krunch$R;")?;
            ctx.say_npc(0, 131, "The happily eating little white seems to be expressing thanks$R;")?;
        }
        Ok(())
    })
}

const GREEN_SOLDIER: u32 = 11000635;

/// Green Defense Soldier (11000635), Moomoo Grassland (map 10056000): talks about the blocked bridge and the Pet
/// Sage.
pub const GREEN_DEFENSE_SOLDIER: EventDef =
    event_def(GREEN_SOLDIER, "Script.M10056000.S11000635", EventKind::Npc, green_defense_soldier);

fn green_defense_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Sigh!$R;$RIt happened recently$R;A large number of 'pigs' came through and got stuck here$R;$PTo drive them away, the bridge was blocked off$R;$RIf the Pet Sage hadn't come$R;it might have taken even longer$R;",
        )?;
        ctx.show_effect_on(GREEN_SOLDIER, 4516)?;
        ctx.wait(2000)?;
        ctx.say(
            131,
            "Who is the Pet Sage?$R;$PThe Pet Sage is someone who tames monsters$R;and turns them into pets$R;$RHe lives on that hillside$R;$PThe transport crawling bugs around here$R;were all tamed by that sage$R;",
        )?;
        ctx.say(131, "$RIf he likes you, he might even give you$R;a transport crawling bug$R;")
    })
}

/// Green Defense Wanwan (11000636), Moomoo Grassland (map 10056000): barks; the soldier introduces it.
pub const GREEN_DEFENSE_WANWAN: EventDef =
    event_def(11000636, "Script.M10056000.S11000636", EventKind::Npc, green_defense_wanwan);

fn green_defense_wanwan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(500, "Woof! Woof woof woof$R;")?;
        ctx.say_npc(
            GREEN_SOLDIER,
            131,
            "This guy is part of the dog unit$R;of the Green Shield Army that guards Faist$R;$RCute, isn't he?$R;",
        )
    })
}

/// Green Shield Soldier (11000639), Moomoo Grassland (map 10056000): asks the PC to take a detour.
pub const GREEN_SHIELD_SOLDIER: EventDef =
    event_def(11000639, "Script.M10056000.S11000639", EventKind::Npc, green_shield_soldier);

fn green_shield_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "It's very dangerous from here on$R;Please take a detour$R;") })
}

const INN_FEE: i64 = 180;

/// Inn 'Mocamoca's Joy' Owner (11000638), Moomoo Grassland (map 10056000): a night's rest for 180 gold, or a warp to
/// map 30141003 for level 50+ PCs holding item 10012600.
pub const INN_MOCAMOCA_OWNER: EventDef =
    event_def(INN_OWNER, "Script.M10056000.S11000638", EventKind::Npc, inn_mocamoca_owner);

fn inn_mocamoca_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome! The lodging fee is 180 gold!$R;")?;
        if ctx.select("What would you like to do?", "", &["Stay", "Don't stay"]).await? != 1 {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.gold() >= INN_FEE;
            if ok {
                pc.set_gold(pc.gold() - INN_FEE);
            }
            ok
        })?;
        if !paid {
            return ctx.say(131, "Not enough gold$R;");
        }
        ctx.play_sound(4001, false, 100, 50)?;
        let level = ctx.pc_mut(|pc| pc.level())?;
        if ctx.count_item(10012600)? >= 1 && level > 49 {
            return ctx.warp(30141003, 11, 14);
        }
        ctx.fade(1, 0)?;
        ctx.wait(10000)?;
        ctx.fade(0, 0)?;
        ctx.heal()?;
        ctx.wait(1000)?;
        ctx.say(131, "Feeling a bit less tired now?$R;")
    })
}

/// Kanan (11000664), Moomoo Grassland (map 10056000): one line.
pub const KANAN: EventDef = event_def(11000664, "Script.M10056000.S11000664", EventKind::Npc, kanan);

fn kanan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Gulululu?$R;") })
}

/// Little White (11000640), Moomoo Grassland (map 10056000): barks; the inn owner scolds it.
pub const LITTLE_WHITE: EventDef = event_def(11000640, "Script.M10056000.S11000640", EventKind::Npc, little_white);

fn little_white(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(500, "Wow!$R;")?;
        ctx.say_npc(INN_OWNER, 131, "You little rascal! I told you to stop barking!$R;")
    })
}

/// Miss Pastel (11000642), Moomoo Grassland (map 10056000): gives one random welcome flower per character.
pub const MISS_PASTEL: EventDef = event_def(11000642, "Script.M10056000.S11000642", EventKind::Npc, miss_pastel);

fn miss_pastel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NNCYFlags::GotWelcomeFlower))? {
            return ctx.say(
                131,
                "Welcome!$R;This is the Agricultural Kingdom of Faist!$R;$RFaist is a pastoral country$R surrounded by mountains$R;You'll definitely love it!$R;",
            );
        }
        ctx.say(
            131,
            "Welcome!$R;This is the Agricultural Kingdom of Faist!$R;$RWelcome, please accept this welcome flower!$R;$PTo reach the capital Faist City, head east from here$R;you'll arrive in no time$R;$RYou have to go see it!$R;",
        )?;
        welcome_flower(ctx)
    })
}

/// Draws one of the three welcome flowers and gives it when it fits.
fn welcome_flower(ctx: &mut ScriptCtx) -> ScriptResult {
    let a = ctx.random(1, 3)?;
    let (flower, msg) = match a {
        1 => (50051450, "Welcome, here's your welcome flower!$R;"),
        2 => (50051451, "Got a welcome flower!$R;"),
        _ => (50051452, "Got a welcome flower!$R;"),
    };
    if !ctx.check_inventory(flower, 1)? {
        ctx.play_sound(2041, false, 100, 50)?;
        return ctx.say(131, "Your inventory is too full$R;");
    }
    // gift: one flower per character, guarded by `NNCYFlags::GotWelcomeFlower` set right after
    ctx.give_item(flower, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(NNCYFlags::GotWelcomeFlower, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, msg)
}

const MOGOMOGO: u32 = 11000666;
const PET_KEEPER: u32 = 11000747;

/// Morgan Morgan (11000666), Moomoo Grassland (map 10056000): Mogomogo's request to visit its four children.
pub const MORGAN_MORGAN: EventDef = event_def(MOGOMOGO, "Script.M10056000.S11000666", EventKind::Npc, morgan_morgan);

fn morgan_morgan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (got_pet, visited_all) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                pc.a_mask.test_flag(mogenmogen::GotPet),
                m.test_flag(mogenmogen::TalkedToMengmeng)
                    && m.test_flag(mogenmogen::TalkedToLika)
                    && m.test_flag(mogenmogen::TalkedToMobo)
                    && m.test_flag(mogenmogen::TalkedToHana),
            )
        })?;
        if got_pet {
            return ctx.say_npc(MOGOMOGO, 361, "Mogomogo!!$R;");
        }
        if visited_all {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::RequestDone, true))?;
            ctx.say_npc(MOGOMOGO, 361, "Mogomogo!!$R;")?;
            return ctx.say_npc(
                PET_KEEPER,
                131,
                "Oh! Mogomogo, what's wrong?$R;$RWhat?$R;You smell that the kids are doing well?$R;$PIs that so? That's wonderful!$R;You went to see the children, didn't you?$R;$RThank you, thank you so much$R;",
            );
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(mogenmogen::AcceptedRequest, true))?;
        ctx.say_npc(MOGOMOGO, 131, "Mogomogo$R;")?;
        ctx.say_npc(
            PET_KEEPER,
            131,
            "What should we do?$R;\"Mogomogo has no strength, this is bad\"$R;$RIs it because he's worried about his children$R;that he's like this?$R;",
        )?;
        if ctx.select("What would you like to do?", "", &["Ask about the children's whereabouts", "Nothing"]).await? == 1 {
            ctx.say_npc(
                PET_KEEPER,
                131,
                "Mogomogo has 4 children$R;$RThe eldest son 'Mopo'$R;is being looked after at a nearby inn$R;$P'Lika'$R;was given to a merchant friend's son as a birthday gift$R;$PThe eldest daughter 'Hana' was$R;taken away by a Faist City merchant$R;And 'Memmu'$R;was sent from Faist to Acropolis$R;as a gift for a good friend$R;$RAre they all doing well...$R;",
            )?;
        }
        Ok(())
    })
}

/// Mr. Pastel (11000643), Moomoo Grassland (map 10056000): gives one random welcome flower per character.
pub const MR_PASTEL: EventDef = event_def(11000643, "Script.M10056000.S11000643", EventKind::Npc, mr_pastel);

fn mr_pastel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(NNCYFlags::GotWelcomeFlower))? {
            return ctx.say(
                131,
                "Welcome!$R;Agricultural Kingdom of Faist!$R;$RFaist City is to the east$R;Just follow the road!$R;",
            );
        }
        ctx.say(
            131,
            "Welcome!$R;Agricultural Kingdom of Faist!$R;$RPlease accept this welcome flower!$R;$RFaist City is to the east$R;Just follow the road!$R;",
        )?;
        welcome_flower(ctx)
    })
}

/// Mystery Group Fortress (12002057), Moomoo Grassland (map 10056000): a council warning sign.
pub const FORTRESS_SIGN: EventDef = event_def(12002057, "Script.M10056000.S12002057", EventKind::Npc, fortress_sign);

fn fortress_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Ahead lies the fortress of treaty violators$R;It is a very dangerous area$R;Best not to approach$R;                     Faist Council$R;",
        )
    })
}

/// Neighbor Granny (11000754), Moomoo Grassland (map 10056000): one line about the bridge.
pub const NEIGHBOR_GRANNY: EventDef = event_def(11000754, "Script.M10056000.S11000754", EventKind::Npc, neighbor_granny);

fn neighbor_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "When will this bridge ever be finished?$R;") })
}

pub static EVENTS: &[EventDef] = &[
    BEE_DEN_SIGNBOARD,
    CARAVAN_MERCHANT,
    GRAVE_KEEPER,
    UTENA_SIGNPOST,
    TAILOR_BUTTERFLY,
    ORE_DOCTOR,
    SOUTH_ARMY_SOLDIER,
    COMMUNE_MANAGER_1,
    COMMUNE_MANAGER_2,
    COMMUNE_MANAGER_3,
    CRAWLER_LATIN,
    BRIDGE_SIGN,
    FOOD_SHOP_GRANNY,
    GREEDY_MOBO,
    GREEN_DEFENSE_SOLDIER,
    GREEN_DEFENSE_WANWAN,
    GREEN_SHIELD_SOLDIER,
    INN_MOCAMOCA_OWNER,
    KANAN,
    LITTLE_WHITE,
    MISS_PASTEL,
    MORGAN_MORGAN,
    MR_PASTEL,
    FORTRESS_SIGN,
    NEIGHBOR_GRANNY,
];
