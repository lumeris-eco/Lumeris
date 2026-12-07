//! Acropolis Downtown: Answer Uncle in the Solution Hut and the Antique Shop Clerk.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{
    Acropolisut_01, Acropolisut_Pass_03, Halloween_00, Knights, Neko_03, Neko_04, Puppet_01,
};

// ---- Solution Hut: Answer Uncle (11000010) ----------------------------------------------------------------------

const UNCLE: &str = "Answer Uncle";
const CURRY: u32 = 10008900;
const DELICIOUS_CURRY: u32 = 10008950;
const FORGED_PASS: u32 = 10042801;
const DONT_COME_BACK: &str = "Don't come back to a place like this again.$R;";
const CAREFUL: &str = "Be careful on your way back!$R;";
const NO_JOB_PROOF: &str = "These items symbolize your profession…$R;so I can't sell them based on my judgment alone.$R;$RYou'll have to keep helping people,$R;and earn their trust.$R;";

/// Answer Uncle (11000010), Solution Hut (map 30002000): black market shops, the forged pass and curry quest, the
/// Sumireko secret passage and the scout quest counter.
pub const ANSWER_UNCLE: EventDef = EventDef {
    texts: QuestTexts {
        least_quest_point: 1,
        already_has_quest: "Is the quest going smoothly?$R;",
        got_normal_quest: "Don't let me down!$R;",
        quest_completed: "Good work…$R;$RCongratulations, the quest is complete.$R;$PHere! Take your reward!$R;",
        quest_canceled: "……$R;$PNext time, think carefully$R;before deciding whether to take on a quest.$R;",
        quest_failed: "…Looks like you failed$R;It's written all over your face…$R;$ROnce trust is lost,$R;it's very hard to win it back.$R;",
        not_enough_quest_point: "There's nothing to ask of you right now.$R;",
        quest_too_easy: "This quest is too easy for you.$R;$RIf you don't mind your reputation,$R;how about taking this commission?$R;",
        quest_too_hard: "This is a very troublesome quest…$R;$RKid, are you sure you can handle it?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000010, "Script.M30002000.S11000010", EventKind::Npc, answer_uncle)
};

fn answer_uncle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (sumireko, found_riro, knight) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_03::SumirekoQuestStarted)
                    && !a.test_flag(Neko_03::SumirekoQuestDone)
                    && c.test_flag(Neko_03::TalkedToPotaka)
                    && !c.test_flag(Neko_03::LeftWithRiro),
                c.test_flag(Neko_03::FoundRiro),
                c.test_flag(Knights::JoinedOrder),
            )
        })?;
        if sumireko {
            return secret_passage(ctx, found_riro).await;
        }
        if knight {
            ctx.say_t(131, "Look, kid!$R;I've decided to become a soldier.$R;$RNo more business here, get out quick!!$R;", UNCLE)?;
            return ctx.warp(10024000, 58, 87);
        }
        let (has_pass, gave_curry, approved, level, job) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Acropolisut_Pass_03::GotForgedUptownPass),
                c.test_flag(Acropolisut_Pass_03::GaveCurry),
                c.test_flag(Acropolisut_Pass_03::AnswerManApproved),
                pc.level(),
                pc.job,
            )
        })?;
        if !has_pass {
            return forged_pass_menu(ctx).await;
        }
        if !gave_curry {
            return first_stage_shop(ctx).await;
        }
        if level < 30 {
            return second_stage_shop(ctx).await;
        }
        if approved {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_Pass_03::AnswerManApproved, true))?;
            ctx.say_t(131, "You've grown quite strong……$R;$RIf it's you,$R;there shouldn't be any problem.$R;", UNCLE)?;
        }
        if job == PcJob::SCOUT { scout_stage_shop(ctx).await } else { general_stage_shop(ctx).await }
    })
}

/// The Sumireko quest: a single-person passage into an instance of the Southern Army's underground warehouse.
async fn secret_passage(ctx: &mut ScriptCtx, found_riro: bool) -> ScriptResult {
    if found_riro {
        ctx.say(131, "Going to the Southern Army's underground warehouse?$R;")?;
    } else {
        ctx.say(131, "??$R;$RYou don't look so good$RIs something the matter?$R;")?;
        ctx.say_npc(0, 131, "You explain everything that has happened so far$R;")?;
        ctx.say(131, "…Heh! I see$R;$RSo that's what's going on$RI've known Kado for a long time$R;$PIf there's a place to be suspicious of…$Rthe Southern Army's underground warehouse is a bit odd…$RI'll tell you about a secret passage to that place$R;$RAre you going right away?$R;")?;
    }
    match ctx.select("Going right now?", "", &["Let's go!", "Not now!"]).await? {
        1 => {
            if ctx.possessioned_count()? != 0 {
                return ctx.say(131, "Hey!$RIt looks like someone is possessing you?$R;$RThis passage only allows one person through!$R;");
            }
            ctx.say(131, "Alright!$R;$RBe careful out there!$R;")?;
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_03_Map2", 50007000, 30002000, 4, 2)?;
            ctx.warp(map as u32, 8, 28)
        }
        2 => ctx.say(131, "Is that so?$R;$RLet me know when you're ready$R;"),
        _ => Ok(()),
    }
}

/// Before the forged pass: turns beginners away, otherwise the shop and the pass commission.
async fn forged_pass_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let (level, talked) = ctx.pc_mut(|pc| (pc.level(), pc.c_mask.test_flag(Acropolisut_01::TalkedToAnswerMan)))?;
    if level < 2 {
        return ctx.say_t(131, "……$R;$PDid you hear about this place$R;from that 'Peyton' kid?$R;$PThat kid is really unreliable!$R;Always saying things he shouldn't.$R;$PThis isn't a place for beginners like you,$R;go back quickly!$R;$RCome back$R;after your level gets a bit higher!!", UNCLE);
    }
    if !talked {
        first_talk(ctx)?;
    }
    ctx.say_t(131, "What does the kid want?$R;", UNCLE)?;
    let opts = ["Buy items", "Sell items", "Commission an 'Acropolis Forged Pass'", "Nothing"];
    match ctx.select("What would you like to do?", "", &opts).await? {
        1 => {
            ctx.open_shop_buy(11).await?;
            ctx.say_t(131, DONT_COME_BACK, UNCLE)
        }
        2 => {
            ctx.open_shop_sell(11).await?;
            ctx.say_t(131, DONT_COME_BACK, UNCLE)
        }
        3 => commission_forged_pass(ctx),
        _ => Ok(()),
    }
}

/// The first talk: a scout hears about the black market, anyone else gets the beginner greeting.
fn first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let job = ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Acropolisut_01::TalkedToAnswerMan, true);
        pc.job
    })?;
    if job == PcJob::SCOUT {
        ctx.say_t(131, "You're a 'Scout'?$R;$RHeh… so that guy actually approved you?$R;Looks like he likes you a lot…$R;$PI've been helped by 'scouts' a lot!$R;Now it's my turn to help you!$R;$PThis is the 'Black Market'.$R;#RWe'll do anything as long as it's dangerous…$R;Heh heh…$R;$PI don't want to drag innocent people into this,$R;so don't tell anyone else.$R;", UNCLE)
    } else {
        ctx.say_t(131, "……$R;$PDid you hear about this place$R;from that 'Peyton' kid,$R;and that's how you found out about it?$R;$PLately we've been getting a lot of beginners!$R;$RThe 'Downtown' has gotten quiet too.$R;$PDo you know what kind of place this is?$R;$RHeh~ Either way,$R;you should at least stop and listen, right?$R;", UNCLE)
    }
}

/// Trades the plate of curry for the forged pass once the Doctor told about the uncle's weakness.
fn commission_forged_pass(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_Pass_03::AskedDoctorAboutWeakness))? {
        return ctx.say_t(131, "What? What's that?$R;I have no idea what you mean.$R;", UNCLE);
    }
    ctx.say_t(131, "That guy…$R;spilling the beans about what I like…$R;really naggy…$R;$PFine!$R;$RAlright! Alright!$R;I'll make it for you, happy?$R;$PBut you have to hand over$R;that plate of 'Curry'.$R;", UNCLE)?;
    // security: the pass is given only for the curry, in one step; without curry (or room) nothing changes
    if !ctx.exchange(&[(CURRY, 1)], &[(FORGED_PASS, 1)])? {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_Pass_03::GotForgedUptownPass, true))?;
    ctx.say_npc_t(0, 0, "Received 'Acropolis Forged Pass'!$R;", " ")
}

/// After the pass, before the Delicious Curry: shop 11 and, from level 10, the curry talk.
async fn first_stage_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let (wants_curry, level) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(Acropolisut_Pass_03::AnswerManWantsCurry), pc.level()))?;
    if wants_curry {
        return wants_delicious_curry(ctx);
    }
    let sel = if level >= 10 {
        ctx.select("What would you like to do?", "", &["Buy items", "Sell items", "Talk about 'Curry'", "Nothing"]).await?
    } else {
        ctx.select("What would you like to do?", "", &["Buy items", "Sell items", "Nothing"]).await?
    };
    match sel {
        1 => {
            ctx.open_shop_buy(11).await?;
            ctx.say_t(131, DONT_COME_BACK, UNCLE)
        }
        2 => {
            ctx.open_shop_sell(11).await?;
            ctx.say_t(131, DONT_COME_BACK, UNCLE)
        }
        3 if level >= 10 => {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_Pass_03::AnswerManWantsCurry, true))?;
            ctx.say_t(131, "You like curry too?$R;$RLooks like we speak the same language,$R;I love curry too!!$R;$PI could eat it every day and never get tired,$R;once curry comes up I just can't stop.$R;$RHave you heard of 'Delicious Curry'?$R;$PI hear it's a curry that melts in your mouth.$R;$RA mouthwatering, irresistible curry!$R;$PI really want to try it just once…$R;$RDon't you want to try it too?$R;$PAh ah…$R;$RAh… suddenly I really want curry,$R;I want it so bad I'm going crazy…$R;$PYou should head back for today!$R;", UNCLE)
        }
        _ => Ok(()),
    }
}

/// The uncle longs for Delicious Curry; once the recipe is known and the PC holds one, he eats it.
fn wants_delicious_curry(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_Pass_03::AskedDoctorCurryRecipe))? {
        return ctx.say_t(131, "…$R;", UNCLE);
    }
    if ctx.count_item(DELICIOUS_CURRY)? > 0 {
        return give_delicious_curry(ctx);
    }
    ctx.say_t(131, "Ah… it's you again…$R;I'm in a hopeless state…$R;$R'Delicious Curry'$R;just won't leave my mind…$R;$PI can't think about anything else…$R;Can't get any work done!!$R;$RSo I just put everything aside…$R;", UNCLE)
}

fn give_delicious_curry(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Could it be…?!$R;$PNo way…$R;$PWhat you brought me, could it be…$R;$PHow can it be… this can't be real?$R;$RIs there something wrong with my eyes?$R;$PBut this taste…$R;$RIt really is the 'Delicious Curry'!!$R;$PMunch munch…$R;", UNCLE)?;
    ctx.take_item(DELICIOUS_CURRY, 1)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_Pass_03::GaveCurry, true))?;
    ctx.say_npc(0, 0, "Answer Uncle voraciously$R;devours the 'Delicious Curry'…$R;")?;
    ctx.say_t(131, "Whoa! Soooo good!$R;$RBringing me this… I'm so grateful!$R;By the way, what's your name?$R;", UNCLE)?;
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(131, &format!("Got it!!$R;$RHeh……$R;$P{name},$R;I'll engrave your name in my memory.$R;$RBe sure to come back next time!!$R;"), UNCLE)
}

/// Opens shop `shop` (buy or sell) and says goodbye by name.
async fn named_shop(ctx: &mut ScriptCtx, shop: u32, buy: bool) -> ScriptResult {
    if buy {
        ctx.open_shop_buy(shop).await?;
    } else {
        ctx.open_shop_sell(shop).await?;
    }
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(131, &format!("{name}, come back and visit again!!$R;"), UNCLE)
}

/// The forged pass shop (83).
async fn pass_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.open_shop_buy(83).await?;
    ctx.say_t(131, CAREFUL, UNCLE)
}

/// The job proof shop (15), open from 100 fame.
async fn job_proof_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.fame())? >= 100 {
        named_shop(ctx, 15, true).await
    } else {
        ctx.say_t(131, NO_JOB_PROOF, UNCLE)
    }
}

/// Below level 30 after the curry: shop 13 and the forged pass shop.
async fn second_stage_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Buy items", "Sell items", "Sell 'Forged Pass'", "Nothing"];
    match ctx.select("", "What would you like to do?", &opts).await? {
        1 => named_shop(ctx, 13, true).await,
        2 => named_shop(ctx, 13, false).await,
        3 => pass_shop(ctx).await,
        _ => Ok(()),
    }
}

/// Level 30 and up, not a scout: shop 13, the forged pass shop and the job proof shop.
async fn general_stage_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Buy items", "Sell items", "Sell 'Forged Pass'", "Sell 'Job Proof Items'", "Nothing"];
    match ctx.select("", "What would you like to do?", &opts).await? {
        1 => named_shop(ctx, 13, true).await,
        2 => named_shop(ctx, 13, false).await,
        3 => pass_shop(ctx).await,
        4 => job_proof_shop(ctx).await,
        _ => Ok(()),
    }
}

/// Level 30 and up as a scout: shop 14, the pass and job proof shops and the underworld quest counter (group 56).
async fn scout_stage_shop(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Buy items", "Sell items", "Sell 'Forged Pass'", "Sell 'Job Proof Items'", "Quest counter", "Nothing"];
    let mut sel = ctx.select("", "What would you like to do?", &opts).await?;
    while sel != 6 {
        match sel {
            1 => return named_shop(ctx, 14, true).await,
            2 => return named_shop(ctx, 14, false).await,
            3 => return pass_shop(ctx).await,
            4 => return job_proof_shop(ctx).await,
            5 => {
                let (asked, name) = ctx.pc_mut(|pc| {
                    (pc.c_mask.test_flag(Acropolisut_01::AskedAnswerManAboutQuestCounter), pc.name.clone())
                })?;
                if asked {
                    return ctx.handle_quest(56).await;
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AskedAnswerManAboutQuestCounter, true))?;
                ctx.say_t(131, &format!("{name}……$R;$RIn the past few months,$R;you've gotten really strong, huh?$R;$PEver since you were a beginner,$R;I've been keeping an eye on you.$R;$RI never thought you'd grow this strong…$R;Truly impressive!$R;$PHave you ever thought about working in the 'Underworld'?$R;$P'Smuggling contraband', 'assassinating key figures',$R;'hunting man-eating monsters', and so on…$R;$RThey're all dangerous jobs,$R;but the rewards are accordingly large.$R;$PWhether or not to take them on is up to you…$R;"), UNCLE)?;
            }
            _ => {}
        }
        sel = ctx.select("", "What would you like to do?", &opts).await?;
    }
    Ok(())
}

// ---- Antique Shop: Antique Shop Clerk (11000003) ----------------------------------------------------------------

const CLERK: &str = "Antique Shop Clerk";
const CRYSTAL: u32 = 10014300;
const CRYSTAL_FRAGMENT: u32 = 10014500;
const CRYSTAL_RESONATOR: u32 = 10014350;
const SYNTHESIS_FAILURE: u32 = 10001250;
const TIN_GEAR: u32 = 10023400;
const TIN_BODY: u32 = 10030003;
const HEART_RUBY: u32 = 10012100;
const EMPTY_HEART: u32 = 10047201;
/// Items that make the clerk ask about robots.
const ROBOT_PARTS: [u32; 8] = [10015500, 10018000, 10029900, 10016900, 10039000, 10023100, 10023200, 10030201];
/// Head gear that scares the clerk during Halloween.
const SCARY_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357, 50024358, 50022500,
    50022600, 50022700, 50022800,
];
const SEE_YOU: &str = "See you next time!$R;";
const BAG_FULL: &str = "Bag is too full? Reduce your luggage and come back!$R;";
const NEVER_MIND: &str = "Is that so?$R;$RI understand!$R;Don't worry about it.$R;";
const NEED_RUBY: &str = "$PMaking a 'Tin Heart' requires a 'Heart-shaped Ruby'.$R;$RWhen you get one, bring it to me!$R;";
const TO_CATHEDRAL: &str = "Take it to the Cathedral and try.$R;";

/// Antique Shop Clerk (11000003), Antique Shop (map 30014000): junk shop, machinery synthesis, containers,
/// synthesis failure exchange, the crystal resonator and the puppet circuit machine quest.
pub const ANTIQUE_SHOP_CLERK: EventDef =
    event_def(11000003, "Script.M30014000.S11000003", EventKind::Npc, antique_shop_clerk);

fn antique_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let barrier = ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Halloween_00::EventActive, false);
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            a.test_flag(Neko_04::QuestStarted)
                && !a.test_flag(Neko_04::QuestDone)
                && c.test_flag(Neko_04::ToldAboutCheckpoint)
                && !c.test_flag(Neko_04::TalkedToChild)
                && !c.test_flag(Neko_04::MakingResonator)
        })?;
        if barrier {
            if ctx.count_item(CRYSTAL_FRAGMENT)? >= 5 {
                ctx.say(131, "Use 5 'Crystal Fragments'$Rto make a 'Crystal Resonator'?$R;")?;
                if ctx.select("What will you do?", "", &["Make it", "Give up"]).await? == 1 {
                    barrier_resonator(ctx, CRYSTAL_FRAGMENT, 5)?;
                    return Ok(());
                }
            }
            if ctx.count_item(CRYSTAL)? >= 1 {
                ctx.say(131, "Use 1 'Crystal'$Rto make a 'Crystal Resonator'?$R;")?;
                if ctx.select("What will you do?", "", &["Make it", "Give up"]).await? == 1
                    && barrier_resonator(ctx, CRYSTAL, 1)?
                {
                    return Ok(());
                }
            }
        }
        let (wall, yamabuki) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_04::QuestStarted)
                    && !a.test_flag(Neko_04::QuestDone)
                    && c.test_flag(Neko_04::HitInvisibleWall)
                    && !c.test_flag(Neko_04::ToldAboutCheckpoint),
                c.test_flag(Neko_04::YamabukiQuestStarted) && !c.test_flag(Neko_04::CrystalResonatorMade),
            )
        })?;
        if wall {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::ToldAboutCheckpoint, true))?;
            return ctx.say(131, "What? An invisible wall?!$RSo you can't move forward?$R;$RAh! That must be a [Barrier].$R;$RAre you currently exploring$Rthe Tower of Light in the Maimai Ruins?$R;$PYes! You can make an item that neutralizes barriers yourself.$R;$RThe principle is to specially adjust a [Crystal]$Rso that it sends a wavelength$Rmatching the barrier's gravity wave frequency$Rto the barrier's generator.$R;$PDoing this can create$Ra space gap you can pass through.$R;$RMr. Gurudo often commissions this too.$R;$PI need 1 'Crystal' or 5 'Crystal Fragments'.$RIf you bring them, I'll make one for you.$R;");
        }
        if yamabuki {
            yamabuki_quest(ctx).await?;
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Halloween_00::EventActive))? {
            halloween(ctx)?;
        }
        puppet_circuit_machine(ctx).await?;
        let opts = [
            "Buy items",
            "Sell items",
            "Commission [Assemble Machinery]",
            "Commission opening 'Container'",
            "Exchange 'Synthesis Failure Item'",
            "Do nothing",
        ];
        match ctx.select("Welcome!!", "", &opts).await? {
            1 => {
                ctx.open_shop_buy(6).await?;
                ctx.say_t(131, SEE_YOU, CLERK)
            }
            2 => {
                ctx.open_shop_sell(6).await?;
                ctx.say_t(131, SEE_YOU, CLERK)
            }
            3 => ctx.synthese(2039, 3, false).await,
            4 => ctx.open_treasure_box().await,
            5 => exchange_synthesis_failure(ctx).await,
            6 => ctx.say_t(131, SEE_YOU, CLERK),
            _ => Ok(()),
        }
    })
}

/// Makes the resonator from `n` of `item` for the Katy quest barrier. True when the talk ends here (made, or the
/// material is gone); false when the bag is full.
fn barrier_resonator(ctx: &mut ScriptCtx, item: u32, n: u16) -> Result<bool, ScriptError> {
    // security: the material is counted again after the menu, so material dropped meanwhile makes nothing
    if ctx.count_item(item)? < i32::from(n) {
        return Ok(true);
    }
    if !ctx.check_inventory(CRYSTAL_RESONATOR, 1)? {
        ctx.say(131, BAG_FULL)?;
        return Ok(false);
    }
    ctx.take_item(item, n)?;
    ctx.give_item(CRYSTAL_RESONATOR, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::MakingResonator, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, "Got 'Crystal Resonator'!$R;")?;
    ctx.say(131, "Holding that$Ryou should be able to pass through [Barriers]$R;$PIf someone is possessed$Rit will fail because the wavelength will resonate$Rso be careful!$R;")?;
    Ok(true)
}

/// Scares the clerk when the PC wears a Halloween hat.
fn halloween(ctx: &mut ScriptCtx) -> ScriptResult {
    let scary =
        ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).is_some_and(|i| SCARY_HATS.contains(&i.id)))?;
    if scary {
        ctx.say_t(131, "Ah! You scared me!!$R;", CLERK)?;
    }
    Ok(())
}

/// Trades Synthesis Failure Items for Jellico (1 each), Breadfruit (10 each) or Blue Jellico (100 each).
async fn exchange_synthesis_failure(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = [
        "Jellico (needs 1 'Synthesis Failure Item')",
        "Breadfruit (needs 10 'Synthesis Failure Items')",
        "Blue Jellico (needs 100 'Synthesis Failure Items')",
        "Don't want to exchange",
    ];
    let (rate, item, name): (u16, u32, &str) = match ctx.select("What would you like to exchange?", "", &opts).await? {
        1 => (1, 10032800, "Jellico"),
        2 => (10, 10006000, "Breadfruit"),
        3 => (100, 10032803, "Blue Jellico"),
        _ => return Ok(()),
    };
    let quantity = ctx.input_box("How many do you want to exchange?", 2).await?;
    if quantity.is_empty() {
        return Ok(());
    }
    let n = quantity.trim().parse::<u16>().map_err(|e| ScriptError::Msg(e.to_string()))?;
    // security: a count of 0 trades nothing
    if n == 0 {
        return Ok(());
    }
    // security: the cost is computed without wrapping, so a large count never costs a few items
    let cost = n.checked_mul(rate);
    match cost {
        Some(cost) if ctx.count_item(SYNTHESIS_FAILURE)? >= i32::from(cost) => {
            if !ctx.check_inventory(item, i32::from(n))? {
                return ctx.say_t(131, "Bag is too full?$R;", CLERK);
            }
            ctx.take_item(SYNTHESIS_FAILURE, cost)?;
            ctx.say_npc_t(0, 65535, &format!("Exchanged {quantity} 'Synthesis Failure Item(s)'.$R;"), " ")?;
            ctx.give_item(item, n, 0, 0)?;
            ctx.say_npc_t(0, 65535, &format!("Got {quantity} '{name}'.$R;"), " ")
        }
        _ => ctx.say_t(131, "Not enough 'Synthesis Failure Items'!$R;", CLERK),
    }
}

/// The puppet circuit machine quest: tin gear, tin body, empty heart and the finished materials.
async fn puppet_circuit_machine(ctx: &mut ScriptCtx) -> ScriptResult {
    let (gear, requested, empty, tin) = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        (
            c.test_flag(Puppet_01::GotTinSawGear),
            c.test_flag(Puppet_01::RequestedTinHeart),
            c.test_flag(Puppet_01::GotEmptyHeart),
            c.test_flag(Puppet_01::GotTinHeart),
        )
    })?;
    if !gear {
        let mut has_part = false;
        for id in ROBOT_PARTS {
            if ctx.count_item(id)? > 0 {
                has_part = true;
                break;
            }
        }
        if has_part {
            return ask_about_robots(ctx).await;
        }
    }
    if gear && !requested {
        return circuit_machine(ctx).await;
    }
    if requested && !empty {
        return tin_heart(ctx);
    }
    if empty && !tin {
        ctx.say_t(131, TO_CATHEDRAL, CLERK)?;
    }
    if tin {
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Puppet_01::GotTinSawGear, false);
            pc.c_mask.set_flag(Puppet_01::RequestedTinHeart, false);
            pc.c_mask.set_flag(Puppet_01::GotEmptyHeart, false);
            pc.c_mask.set_flag(Puppet_01::GotTinHeart, false);
        })?;
        ctx.say_t(131, "Got the 'Tin Heart'?$R;$RCombine the 'Tin Heart' and$R;'Tin Body',$R;and you can complete the 'Active Doll Circuit Machine'!$R;", CLERK)?;
    }
    Ok(())
}

async fn ask_about_robots(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Do you like robots?$R;", CLERK)?;
    match ctx.select("Do you like robots?", "", &["Yes", "No"]).await? {
        1 => give_tin_gear(ctx).await,
        2 => ctx.say_t(131, NEVER_MIND, CLERK),
        _ => Ok(()),
    }
}

/// Offers to teach the circuit machine and gives the first material, the Tin Gear.
async fn give_tin_gear(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You like them?!$R;$RIn that case,$R;would you like to try making$R;an 'Active Doll Circuit Machine' yourself?$R;", CLERK)?;
    match ctx.select("Would you like to try making one?", "", &["Make it", "Don't make it"]).await? {
        1 => {
            ctx.say_t(131, "Then I'll teach you how to make it!$R;$PFirst, take this,$R;this is one of the materials needed for making it.$R;", CLERK)?;
            // security: the gear flag is read again after the menu, so the gear is handed out once
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_01::GotTinSawGear))? {
                return Ok(());
            }
            if !ctx.check_inventory(TIN_GEAR, 1)? {
                return ctx.say_t(131, "...$R;$PYour bag is too full, I can't give it to you!$R;", CLERK);
            }
            ctx.play_sound(2040, false, 100, 50)?;
            // gift: quest material, given once under the Tin Gear flag set right after
            ctx.give_item(TIN_GEAR, 1, 0, 0)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_01::GotTinSawGear, true))?;
            ctx.say_npc_t(0, 65535, "Got 'Tin Gear'$R;", " ")?;
            how_to_make(ctx).await
        }
        2 => ctx.say_t(131, NEVER_MIND, CLERK),
        _ => Ok(()),
    }
}

/// With the Tin Gear: takes the finished Tin Body, otherwise the clerk's menu with the how-to talk.
async fn circuit_machine(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(131, &format!("{name}!$R;$RThanks for coming to find me.$R;"), CLERK)?;
    if ctx.count_item(TIN_BODY)? > 0 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_01::RequestedTinHeart, true))?;
        return ctx.say_t(131, "Completed the 'Tin Body'?$R;$RHmm... made very well.$R;$RBut this is just an outer shell,$R;it still needs a heart.$R;$PWithout a heart,$R;it would fall into suffering,$R;and eventually turn into a monster.$R;$RI hear that in the south of the city,$R;this kind of monster often appears, haven't you seen one?$R;$PMaking a 'Tin Heart' requires a 'Heart-shaped Ruby'.$R;$RWhen you get one, bring it to me!$R;", CLERK);
    }
    let opts = [
        "Buy items",
        "Sell items",
        "Commission [Assemble Machinery]",
        "Ask about how to make 'Active Doll Circuit Machine'",
        "Commission opening 'Container'",
        "Exchange 'Synthesis Failure Item'",
        "Do nothing",
    ];
    match ctx.select("Welcome!!", "", &opts).await? {
        1 => {
            ctx.open_shop_buy(6).await?;
            ctx.say_t(131, SEE_YOU, CLERK)
        }
        2 => {
            ctx.open_shop_sell(6).await?;
            ctx.say_t(131, SEE_YOU, CLERK)
        }
        3 => ctx.synthese(2039, 3, false).await,
        4 => how_to_make(ctx).await,
        5 => ctx.open_treasure_box().await,
        6 => exchange_synthesis_failure(ctx).await,
        _ => Ok(()),
    }
}

/// The how-to talk about the circuit machine parts, until the PC asks nothing.
async fn how_to_make(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = [
        "How to make 'Engine'",
        "How to make 'Circuit Machine Model'",
        "What is 'Handheld Computer'",
        "How to make 'Tin Body'",
        "Don't ask anything",
    ];
    let mut sel = ctx.select("What would you like to ask?", "", &opts).await?;
    while sel != 5 {
        match sel {
            1 => ctx.say_t(131, "The 'Engine' can be considered the source of power for a robot.$R;$RYou can make it with 'Battery', 'Magnet',$R;and 'Coil'.$R;", CLERK)?,
            2 => ctx.say_t(131, "Just assemble the 'Tin Gear' I gave you,$R;with 'Tin Parts' and 'Iron Plate', three things together,$R;and you can make a 'Circuit Machine Model'.$R;", CLERK)?,
            3 => ctx.say_t(131, "The 'Handheld Computer' is a power of dreams.$R;$RIts form is similar to a 'Calculator',$R;but its functions are completely incomparable.$R;", CLERK)?,
            4 => ctx.say_t(131, "By synthesizing 'Engine' and 'Handheld Computer',$R;you can make a 'Tin Body'.$R;$PIf you complete the 'Tin Body',$R;could you come find me?$R;$RBecause I have something very important to tell you!$R;", CLERK)?,
            _ => {}
        }
        sel = ctx.select("What would you like to ask?", "", &opts).await?;
    }
    Ok(())
}

/// Turns a Heart-shaped Ruby into the Empty Heart.
fn tin_heart(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(HEART_RUBY)? <= 0 {
        return ctx.say_t(131, NEED_RUBY, CLERK);
    }
    ctx.say_t(131, "What a beautiful 'Heart-shaped Ruby'!$R;$RIt will surely produce a very beautiful heart.$R;", CLERK)?;
    for _ in 0..3 {
        ctx.play_sound(2210, false, 100, 50)?;
        ctx.wait(2000)?;
    }
    ctx.take_item(HEART_RUBY, 1)?;
    ctx.give_item(EMPTY_HEART, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_01::GotEmptyHeart, true))?;
    ctx.say_npc_t(0, 65535, "'Heart-shaped Ruby' became 'Empty Heart'.$R;", " ")?;
    ctx.say_t(131, "Here! It's done!$R;$RI can only help up to here.$R;$RYou ask if it's done with this?$R;No... there's still some left,$R;you need to inject love here for it to be complete.$R;$PTake it to the Cathedral and try.$R;", CLERK)
}

/// The Yamabuki quest: first the barrier talk, then the resonator commission.
async fn yamabuki_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Neko_04::AskedAntiqueClerkAboutBarrier))? {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::AskedAntiqueClerkAboutBarrier, true))?;
        return ctx.say_t(131, "What? An invisible wall!!$R;So you can't move forward?$R;$RAh! That must be a [Barrier].$R;$PYou can make an item that neutralizes [Barriers] yourself.$R;$RThe principle is to specially adjust a 'Crystal',$R;so that the 'Crystal' resonates with the [Barrier]'s wavelength.$R;$PThis can break the barrier,$R;and create a temporary space gap to pass through.$R;$PIt requires 1 'Crystal' or 5 'Crystal Fragments',$R;if you bring them, I can make one for you!$R;", CLERK);
    }
    let (item, n, ask) = if ctx.count_item(CRYSTAL_FRAGMENT)? >= 5 {
        (CRYSTAL_FRAGMENT, 5, "Want to use 5 'Crystal Fragments'$R;to make a 'Crystal Resonator'?$R;")
    } else if ctx.count_item(CRYSTAL)? >= 1 {
        (CRYSTAL, 1, "Want to use 1 'Crystal',$R;to make a 'Crystal Resonator'?$R;")
    } else {
        return Ok(());
    };
    ctx.say_t(131, ask, CLERK)?;
    if ctx.select("Want to make a 'Crystal Resonator'?", "", &["Make it", "Give up"]).await? != 1 {
        return Ok(());
    }
    // security: the material is counted again after the menu, so material dropped meanwhile makes nothing
    if ctx.count_item(item)? < i32::from(n) {
        return Ok(());
    }
    if !ctx.check_inventory(CRYSTAL_RESONATOR, 1)? {
        return ctx.say_t(131, BAG_FULL, CLERK);
    }
    ctx.take_item(item, n)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.give_item(CRYSTAL_RESONATOR, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::CrystalResonatorMade, true))?;
    ctx.say_npc_t(0, 65535, "Got 'Crystal Resonator'!$R;", " ")?;
    ctx.say_t(131, "Holding this,$R;you should be able to pass through the [Barrier].$R;$PBut be especially careful,$R;if someone is possessing you,$R;due to the different wavelengths,$R;it will fail,$R;so be especially careful!!$R;", CLERK)
}

pub static EVENTS: &[EventDef] = &[ANSWER_UNCLE, ANTIQUE_SHOP_CLERK];
