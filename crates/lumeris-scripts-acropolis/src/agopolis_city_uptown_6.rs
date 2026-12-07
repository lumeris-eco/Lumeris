//! Guild Palace 4F and 5F: the Trader bouquet delivery in the 4F lobby, the Merchant and Puppeteer guilds, the
//! representatives' rooms, and the Sewing Lady's House.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Job2X_12, JobBasic_12, Neko_01, Neko_04, OMASI, Puppet_Fish, Puppetry};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Whether the PC wears no equipment at all.
fn naked(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))
}

// ---- Guild Palace 4F lobby: Guild Palace Guide (11000590) and Soft-Hearted Gurudo (11000585) ----------------------

const LOBBY_GUIDE: u32 = 11000590;
const GURUDO: u32 = 11000585;
const BOUQUET: u32 = 10005400;
const GET_CREST: &str = "Please get the 'Trader's Crest'$Rfrom the Merchant Guild Headmaster$Rin the Acropolis Upper City$R;";

/// Guild Palace Guide (11000590), Guild Palace 4F lobby (map 30113001): takes the ten bouquets of the Trader trial
/// together with Gurudo.
pub const LOBBY_GUIDE_4F: EventDef =
    event_def(LOBBY_GUIDE, "Script.M30113001.S11000590", EventKind::Npc, lobby_guide_4f);

fn lobby_guide_4f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::AskedForMammonCrest))? {
            return ctx.say(131, "Received the 'Trader's Crest'!$R;$RCongratulations!!$R;");
        }
        bouquet_delivery(ctx)
    })
}

/// Soft-Hearted Gurudo (11000585), Guild Palace 4F lobby (map 30113001): takes the ten bouquets of the Trader trial.
pub const SOFT_HEARTED_GURUDO: EventDef =
    event_def(GURUDO, "Script.M30113001.S11000585", EventKind::Npc, soft_hearted_gurudo);

fn soft_hearted_gurudo(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { bouquet_delivery(ctx) })
}

/// The bouquet hand-over of the Trader trial: ten bouquets end the collection.
fn bouquet_delivery(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, collecting, given) = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        (
            c.test_flag(Job2X_12::JobChangeStarted),
            c.test_flag(Job2X_12::CollectingBouquet),
            c.test_flag(Job2X_12::GaveBouquet),
        )
    })?;
    if !started {
        return Ok(());
    }
    if !collecting || given {
        return ctx.say_npc(GURUDO, 131, GET_CREST);
    }
    ctx.say_npc(LOBBY_GUIDE, 131, "Mr. Gurudo... this is awkward!$RRight now is when we should be working...$RSuddenly inviting me to dinner...$R;")?;
    ctx.say_npc(LOBBY_GUIDE, 131, "Ah! A customer!$R;$RWel... welcome!$RWelcome to the Guild Palace~~!!$R;")?;
    ctx.say_npc(GURUDO, 131, "...?$R...This... really! Four guys at once!$RYou... came so fast... what's going on?!$R;No choice$R;")?;
    if ctx.count_item(BOUQUET)? < 10 {
        return ctx.say_npc(GURUDO, 131, "!!!$RIt's 10 'Bouquets'!!$RStart over again!$R;");
    }
    ctx.take_item(BOUQUET, 10)?;
    ctx.pc_mut(|pc| {
        let c = &mut pc.c_mask;
        c.set_flag(Job2X_12::CollectingDone, true);
        c.set_flag(Job2X_12::GaveBouquet, true);
        c.set_flag(Job2X_12::AskedForMammonCrest, true);
        c.set_flag(Job2X_12::CollectingBouquet, false);
    })?;
    ctx.say_npc(GURUDO, 131, "Hmm... 10 'Bouquets'$Rwere indeed delivered$R;$RFollowing the customer's order,$Rdelivering the goods accurately$Ris the most important thing for us merchants$R;$P...What? No no...$R'Bouquets' aren't a gift$RAh, really... I said they aren't$R;$RRight? Miss?$R;")?;
    ctx.say_npc(LOBBY_GUIDE, 131, "Yes... really not$RIt's because I wanted 'Bouquets'$Rthat I made the request$R;$PThe truth is...$RMy mother is bedridden with illness...$R;$RTo relieve stress, flower essence is the best$RMr. Gurudo taught me$R;$PI've always felt grateful to Mr. Gurudo$R;$RBut... treating you to dinner... is a bit difficult...$R;")?;
    ctx.say_npc(GURUDO, 131, "Understand?$RMerchants deliver more than just things to customers$R;$RWhatever else is needed, find it yourself$R;$RGood thing you endured the Trader's training... well done$R;$RThough still much to improve$RI'll still recognize you as a 'Trader'$R;$PGo to the Acropolis Upper City$Rand get the 'Trader's Crest'$Rfrom the Merchant Guild Headmaster$R;")
}

// ---- Merchant Guild: Merchant Steward (11000026) -------------------------------------------------------------------

const MERCHANT: &str = "Merchant Headmaster";
const UNKNOWN_PART: u32 = 10054000;
const MERCHANT_DELIVERY: u32 = 50071151;
const FORGETFUL_LETTER: u32 = 10043080;
const SEAL: u32 = 80008500;
const LARGE_HANDBAG: u32 = 50071300;
const MERCHANT_INTRO_OPTIONS: [&str; 4] =
    ["I want to be a 'Merchant'!", "What kind of job is 'Merchant'?", "Quest counter", "Nothing"];
const FAIST_BRANCH: &str =
    "There's a branch in Faist, headquarters in Morgen$R;$RWhen passing by, definitely go take a look!$R;";
const TRADER_CREST: &str = "Then I'll brand you with this symbol of the Trader$R;the 'Trader's Crest'$R;";
const TRADER_DEFENSE: &str =
    "If your defense is too high, the crest can't be branded$R;Please change to lighter clothing and come back.$R;";
const REALLY_TRADER: &str = "Really change job?";

/// Merchant Steward (11000026), Merchant Guild (map 30051000): the Merchant job change, the Merchant quest counter
/// and Faist permit shop, the Trader job change and the robot-arm steps of the Neko_04 quest.
pub const MERCHANT_STEWARD: EventDef =
    event_def(11000026, "Script.M30051000.S11000026", EventKind::Npc, merchant_steward);

fn merchant_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (neko_started, neko_done, part_back, part_returned, delivery, attack) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_04::QuestStarted),
                a.test_flag(Neko_04::QuestDone),
                c.test_flag(Neko_04::RetrievedUnknownPart),
                c.test_flag(Neko_04::ReturnedUnknownPart),
                c.test_flag(Neko_04::GotMerchantDelivery),
                c.test_flag(Neko_04::ToldOfAttack),
            )
        })?;
        if neko_started && !neko_done && part_back && !part_returned {
            // security: the part is taken before the hand-in is recorded
            ctx.take_item(UNKNOWN_PART, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::ReturnedUnknownPart, true))?;
            return ctx.say(131, "Oh$RIs this what the merchant entrusted?$R;$RWhat is this?$R;$PIt looks like a robot's arm.$R;$RHuh, there's a merchant's letter inside.$R;$PHeh, so that's how it is$R;$PCould you tell the merchant for me$RI'll definitely deliver it to that person.$R;$RGood work$R;");
        }
        if neko_started && !neko_done && delivery && !attack {
            ctx.take_item(MERCHANT_DELIVERY, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::HandedMerchantDelivery, true))?;
            ctx.say(131, "Ah!$RIs this what Gurudo entrusted?$R;$RLet me see.$R;")?;
            ctx.wait(666)?;
            ctx.show_effect_on(11000026, 5049)?;
            ctx.wait(666)?;
            ctx.show_effect_on(0, 8013)?;
            ctx.play_sound(2430, false, 100, 50)?;
            ctx.wait(1000)?;
            ctx.show_effect_on(11000026, 8013)?;
            ctx.play_sound(2430, false, 100, 50)?;
            ctx.say_npc(0, 131, "A flash of lightning$R;$RFainted$R;")?;
            ctx.wait(3333)?;
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko04_01_Map", 50002000, 30113000, 13, 1)?;
            return ctx.warp(map as u32, 3, 5);
        }

        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_12::DefenseTooHigh))? {
            ctx.say(131, TRADER_CREST)?;
            if naked(ctx)? {
                return trader_change(ctx).await;
            }
            ctx.say(131, TRADER_DEFENSE)?;
        }

        ctx.say_t(131, "Hello, welcome to the Merchant Guild.$R;", MERCHANT)?;

        let (chose, succeeded, became, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_12::ChoseMerchant),
                c.test_flag(JobBasic_12::JobChangeSucceeded),
                c.test_flag(JobBasic_12::IsMerchant),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !became {
            return merchant_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !became {
                return merchant_quest(ctx).await;
            }
            return merchant_intro(ctx).await;
        }

        if basic != PcJob::MERCHANT {
            return Ok(());
        }
        let (done, started, changed) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Job2X_12::CollectingDone),
                c.test_flag(Job2X_12::JobChangeStarted),
                c.test_flag(Job2X_12::JobChangeSucceeded),
            )
        })?;
        if job == PcJob::MERCHANT && done {
            ctx.say(131, &format!("Is that you, {name}?$R;$RHeh, $RYou passed the test$R;$RThe Merchant Guild recognizes your strength$R;$PWant to change job to 'Trader'?$R;"))?;
            return trader_choice(ctx).await;
        }
        if naked(ctx)? {
            return ctx.say(131, "Put on some clothes first$R;");
        }
        ctx.say(131, &format!("Is that you, {name}?$R;$RWhat brings you today?$R;"))?;
        if changed {
            return advanced_talk(ctx).await;
        }

        match ctx
            .select("What would you like to do?", "", &["Quest counter", "I want to change job", "Buy Faist entry permit", "Nothing"])
            .await?
        {
            1 => ctx.handle_quest(42).await?,
            2 => {
                if started {
                    ctx.say(131, "$RYou are currently undergoing the job change trial$R;")?;
                    return advanced_talk(ctx).await;
                }
                ctx.say(131, "Haha, $RWant to change to 'Trader'?$R;")?;
                if ctx.select(REALLY_TRADER, "", &["I want to be a Trader", "Forget it"]).await? == 1 {
                    trader_check(ctx).await?;
                }
            }
            3 => {
                ctx.open_shop_buy(186).await?;
                ctx.say(131, FAIST_BRANCH)?;
            }
            _ => {}
        }
        Ok(())
    })
}

/// The Merchant introduction for novices; accepting the test hands over the letter.
async fn merchant_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 0, "Please note$R;Most BP system skills are currently not implemented$R;Cannot guarantee skill usage is problem-free$R;Likewise, related quests cannot be guaranteed$R;Please choose merchant job change carefully?$R;", "Mysterious Voice")?;
    ctx.say_t(131, "I am the Merchant Headmaster who manages the Merchant Guild.$R;$PAh, you haven't joined the guild yet.$R;$PHow about it?$R;Want to become a 'Merchant'?$R;", MERCHANT)?;
    let mut selection = ctx.select("What do you want to do?", "", &MERCHANT_INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "Want to become a 'Merchant'?$R;$PThere are no other conditions, $R;but there has to be a test, right?$R;$RDeliver the letter to the$R;'Forgetful Old Man' in 'Lower Town'.$R;$RThat's the condition for the job change.$R;", MERCHANT)?;
                match ctx.select("Accept?", "", &["No problem", "No way"]).await? {
                    1 => {
                        // security: the letter goes out once, to a novice who has not chosen the test yet
                        let fresh = ctx.pc_mut(|pc| {
                            pc.job == PcJob::NOVICE && !pc.c_mask.test_flag(JobBasic_12::ChoseMerchant)
                        })?;
                        if !fresh {
                            return Ok(());
                        }
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_12::ChoseMerchant, true))?;
                        ctx.say_t(131, "Please$R;", MERCHANT)?;
                        ctx.play_sound(2030, false, 100, 50)?;
                        // gift: once per character, guarded by ChoseMerchant set above
                        ctx.give_item(FORGETFUL_LETTER, 1, 0, 0)?;
                        ctx.say_npc_t(0, 0, "Got 'Letter (Quest)'$R;", " ")?;
                    }
                    2 => ctx.say_t(131, "Think it over and come back.$R;", MERCHANT)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "Merchant is a job suited for Emils.$R;$RIf you're another race, it'll be a bit harder!$R;$PI'll explain in detail.$R;", MERCHANT)?;
                if ctx.select("Want to keep listening?", "", &["Yes", "No"]).await? == 1 {
                    ctx.say_t(131, "Simply put, 'Merchant' is a job good at buying and selling.$R;$PBuy items at low prices, sell at high prices.$R;$RSo compared to other jobs, never short on money.$R;$PCarrying capacity is also excellent.$R;$PYou can also get various services$R;from merchants belonging to the Merchant Guild$R;dispatched to various countries.$R;$PMake sure to use it well.$R;", MERCHANT)?;
                }
            }
            3 => ctx.say_t(131, "To work here, you need to become a 'Merchant'.$R;$PHow about it?$R;$RDo you want to be a 'Merchant'?$R;", MERCHANT)?,
            _ => {}
        }
        selection = ctx.select("What do you want to do?", "", &MERCHANT_INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// The seal hand-in after the letter test, then the job change once the PC accepts.
async fn merchant_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_12::QuestDone))? {
        merchant_seal(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_12::QuestDone), pc.c_mask.test_flag(JobBasic_12::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return merchant_change(ctx).await;
    }
    Ok(())
}

/// Takes the headmaster's seal back from the old man's errand.
async fn merchant_seal(ctx: &mut ScriptCtx) -> ScriptResult {
    let dentures = ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_12::GaveOldManDentures))?;
    if !(dentures && ctx.count_item(SEAL)? > 0) {
        return ctx.say_t(131, "Deliver the letter to the$R;'Forgetful Old Man' in 'Lower Town'.$R;$RThat's the condition for getting the job!$R;", MERCHANT);
    }
    ctx.say_t(131, "Ah, my seal!$R;", MERCHANT)?;
    ctx.say_t(131, "I actually forgot something so important.$R;$RHeh, how embarrassing.$R;$PThen I'll recognize you as a 'Merchant'!$R;$RReally want to become a 'Merchant'?$R;", MERCHANT)?;
    if ctx.select("Change job to 'Merchant'?", "", &["Change to 'Merchant'", "Forget it"]).await? == 1 {
        ctx.play_sound(2040, false, 100, 50)?;
        // security: the seal is taken after the menu, before the quest is marked done
        ctx.take_item(SEAL, 1)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_12::QuestDone, true))?;
        ctx.say_npc_t(0, 0, "Seal has been delivered.$R;", " ")?;
    }
    Ok(())
}

/// The Merchant job change; the crest needs a PC without equipment.
async fn merchant_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then I'll brand you with this symbol of 'Merchant', $R;the 'Merchant Crest'$R;", MERCHANT)?;
    if !naked(ctx)? {
        return ctx.say_t(131, "The crest is branded on the skin, $R;take off your equipment first.$R;", MERCHANT);
    }
    // security: the PC must still be a novice after the menu
    if ctx.pc_mut(|pc| pc.job)? != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_12::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PCongratulations, branding complete$R;A beautiful crest has been branded on you.$R;$RFrom now on, $R;you represent us as a 'Merchant'.$R;", MERCHANT)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::MERCHANT).await?;
    ctx.say_npc_t(0, 0, "You have changed job to 'Merchant'!$R;", " ")?;
    ctx.say_t(131, "Put on your clothes then talk to me.$R;$RI want to give you a gift, $R;first organize your luggage?$R;", MERCHANT)
}

/// After the Merchant job change: the Large Handbag and Bag Organization, once, to a PC wearing equipment.
fn merchant_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, "Put on your clothes then talk to me.$R;", MERCHANT);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_12::IsMerchant, true))?;
    ctx.say_t(131, "Here's the gift, take it.$R;", MERCHANT)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsMerchant set above
    ctx.give_item(LARGE_HANDBAG, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Got 'Large Handbag'!$R;", " ")?;
    ctx.learn_skill(702, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Bag Organization'!$R;", " ")
}

/// The menu for a PC past the Merchant: a word to new Gamblers, else the quest counter and the permit shop.
async fn advanced_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let (job, first) = ctx.pc_mut(|pc| (pc.job, pc.c_mask.test_flag(Job2X_12::FirstTalk)))?;
    if job == PcJob::GAMBLER && !first {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_12::FirstTalk, true))?;
        return ctx.say(131, "Ah, you've actually become a 'Gambler'.$R;$PSince you've already become a gambler, nothing to do.$R;$RMake sure to live an honest life$R;");
    }
    match ctx.select("What would you like to do?", "", &["Quest counter", "Buy Faist entry permit", "Nothing."]).await? {
        1 => ctx.say_npc_t(0, 0, "Currently not implemented$R;", " "),
        2 => {
            ctx.open_shop_buy(186).await?;
            ctx.say(131, FAIST_BRANCH)
        }
        _ => Ok(()),
    }
}

/// The Trader trial offer: needs job level 30, explains the job and starts the crest paper collection.
async fn trader_check(ctx: &mut ScriptCtx) -> ScriptResult {
    let (level, job, heard) =
        ctx.pc_mut(|pc| (pc.job_level1(), pc.job, pc.c_mask.test_flag(Job2X_12::HeardTraderExplanation)))?;
    if level < 30 {
        return ctx.say(131, "...$R;$PWith your current strength, not yet.$R;");
    }
    if job == PcJob::TRADER {
        return ctx.say(131, "You're already a Trader.?$R;");
    }
    ctx.say(131, "...$R;$PHeh, $RYou seem to have considerable strength$R;")?;
    if !heard {
        ctx.say(131, "How much do you know about 'Trader'?$R;Want me to explain 'Trader' to you?$R;")?;
        if ctx.select("Want to hear the explanation?", "", &["Listen", "Don't listen"]).await? == 1 {
            ctx.say(131, "'Trader' is the advanced job of Merchant$R;$PSince ancient times it has been called 'Trader'$R;$PIt also means 'Conveyor' or$R'Exchanger'.$R;")?;
            ctx.say(131, "'Trader' abilities$Rare especially useful during adventures$R;$PHire powerful mercenaries to give them orders$R;$RIf used together with other skills, $RYou'll be indispensable in a party.$R;$PThis is true$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_12::HeardTraderExplanation, true))?;
        }
    }
    ctx.say(131, "'Trader' is$Ra merchant selected from among merchants.$R;$PTo become a Trader$Rrequires going through a painful process$R;$RWant to challenge it?$R;")?;
    match ctx.select("Take the challenge?", "", &["Challenge", "Don't challenge"]).await? {
        1 => {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Job2X_12::JobChangeStarted, true);
                pc.c_mask.set_flag(Job2X_12::CollectingCrestPaper, true);
            })?;
            ctx.say(131, "...Good$R;$RThe ability needed for 'Trader'$Ris to collect goods customers need, $Rand deliver them accurately.$R;$PYour quest is to collect ten sheets of crest paper, $Rand deliver them to Trader Gurudo, who's location is unknown.$R;$PTrader Gurudo is the Trader with the highest$Rtransaction volume in the guild$R;$Rand is a special merchant who likes$Rto deliver to customers personally.$R;$PHe's a very busy person, $Rso no one knows where he is now.$R;$RGo find him yourself.$R;$RBut...$R;$PCollect 10 sheets, then deliver them all together.$R;$RAccurate goods quantity is an important factor$Rfor gaining customer trust.$R;$PNow give it your all.$R;")
        }
        2 => ctx.say(131, "Is that so$R;$RThen think it over carefully.$R;"),
        _ => Ok(()),
    }
}

/// The Trader job change offer after the trial; turning it down twice clears the trial record.
async fn trader_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx.select(REALLY_TRADER, "", &["I want to be a Trader", "Forget it"]).await? {
            1 => {
                ctx.say(131, TRADER_CREST)?;
                if naked(ctx)? {
                    return trader_change(ctx).await;
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_12::DefenseTooHigh, true))?;
                return ctx.say(131, TRADER_DEFENSE);
            }
            2 => {
                ctx.say(131, "What? Not changing job?$R;$RAll the effort you put in will be wasted, $Ris that okay?$R;")?;
                match ctx.select(REALLY_TRADER, "", &["Don't change job", "Change job"]).await? {
                    1 => {
                        ctx.pc_mut(|pc| {
                            for f in [
                                Job2X_12::HeardTraderExplanation,
                                Job2X_12::JobChangeStarted,
                                Job2X_12::CollectingDone,
                                Job2X_12::JobChangeSucceeded,
                                Job2X_12::DefenseTooHigh,
                                Job2X_12::CollectingCrestPaper,
                                Job2X_12::CollectingAntidoteFruit,
                                Job2X_12::CollectingYellowFlour,
                                Job2X_12::CollectingOil,
                                Job2X_12::CollectingBouquet,
                                Job2X_12::GaveCrestPaper,
                                Job2X_12::GaveAntidoteFruit,
                                Job2X_12::GaveYellowFlour,
                                Job2X_12::GaveOil,
                                Job2X_12::GaveBouquet,
                            ] {
                                pc.c_mask.set_flag(f, false);
                            }
                        })?;
                        return ctx.say(131, "Understood, $RI won't force you$R;");
                    }
                    2 => continue,
                    _ => return Ok(()),
                }
            }
            _ => return Ok(()),
        }
    }
}

/// The Trader job change: clears the trial record, resets the job exp and brands the crest.
async fn trader_change(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: only a Merchant who finished the trial changes, checked after every menu
    let ok = ctx.pc_mut(|pc| pc.job == PcJob::MERCHANT && pc.c_mask.test_flag(Job2X_12::CollectingDone))?;
    if !ok {
        return Ok(());
    }
    ctx.pc_mut(|pc| {
        let c = &mut pc.c_mask;
        c.set_flag(Job2X_12::JobChangeSucceeded, true);
        for f in [
            Job2X_12::CollectingDone,
            Job2X_12::HeardTraderExplanation,
            Job2X_12::JobChangeStarted,
            Job2X_12::DefenseTooHigh,
            Job2X_12::CollectingBouquet,
            Job2X_12::GaveBouquet,
        ] {
            c.set_flag(f, false);
        }
    })?;
    ctx.change_player_job(PcJob::TRADER).await?;
    ctx.set_jexp(0)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, "...$R;$PCongratulations on becoming a Trader$R;$RFrom now on you are a 'Trader'.$R;")?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.say(131, "You have changed job to 'Trader'$R;")
}

// ---- Puppeteer Guild: Puppeteer Steward (11000024) -----------------------------------------------------------------

const STONE_STATUE_CATALOG: u32 = 10029600;
const STONE_STATUE_CUP: u32 = 10002100;
const DO_YOU_KNOW: &str = "Do you know?";
const BEKIA: &str = "Then go make a beautiful Bekia.$R;";

/// Puppeteer Steward (11000024), Puppeteer Guild (map 30049000): the stone statue introduction with its one-time
/// Stone Statue Cup, the puppet shop, statue and figurine crafting and the catalog.
pub const PUPPETEER_STEWARD: EventDef =
    event_def(11000024, "Script.M30049000.S11000024", EventKind::Npc, puppeteer_steward);

fn puppeteer_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Welcome to the Doll Master Guild.$R;")?;
        let (talked, got_puppet, marionette) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Puppetry::FirstTalkWithSteward),
                pc.a_mask.test_flag(Puppetry::GotPuppet),
                pc.marionette.is_some(),
            )
        })?;
        if talked {
            loop {
                let sel = ctx
                    .select("What would you like to do?", "", &["Buy items", "Make a stone statue", "Ask how to use stone statues", "Ask about stone statue sales", "Make a monster figurine", "About monster figurines", "Nothing"])
                    .await?;
                match sel {
                    1 => ctx.open_shop_buy(66).await?,
                    2 => ctx.synthese(2038, 1, false).await?,
                    3 => statue_intro(ctx).await?,
                    4 => statue_catalog(ctx).await?,
                    5 => ctx.synthese(2024, 1, false).await?,
                    6 => figurine_talk(ctx).await?,
                    _ => {}
                }
                if sel != 3 && sel != 4 {
                    return Ok(());
                }
            }
        }
        if got_puppet || marionette {
            ctx.say(131, "It seems you've seen the mysterious 'Living Puppet.'$R;$PIf you have, then I should introduce you to the 'Stone Statue'!$R;")?;
            if statue_talk(ctx)? {
                statue_intro(ctx).await?;
            }
            return Ok(());
        }
        ctx.say(131, "I'm the Doll Master Headmaster.$R;$PThere are many mysterious things in this world,$R;$Rand Living Puppets are among the most mysterious!$R;")
    })
}

/// The stone statue mail-order talk and its catalog menu.
async fn statue_catalog(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Do you know what mail-order selling is?$R;$RIt's where you check the catalog$R and place an order on the spot,$R;$Rand the goods arrive in 2-3 days,$R;very convenient.$R;$PStone statue mail-order is even more convenient.$R;$RIf you check the catalog and pick something,$R you get the item right away.$R;Pretty handy, huh?$R;")?;
    loop {
        match ctx
            .select("What now?", "", &["Use the stone statue catalog.", "Look at the catalog", "List in the catalog.", "Go back"])
            .await?
        {
            1 => {
                // gift: the catalog is a free tool handed out on every request
                ctx.give_item(STONE_STATUE_CATALOG, 1, 0, 0)?;
                ctx.say(131, "Listing in the catalog costs 500 gold.$R;$RIf you have the money, give it a try.$R;Obtained the Stone Statue Catalog.$R;")?;
            }
            2 => ctx.say(131, "Looking at the catalog is even simpler.$R;$RJust double-click 'Stone Statue Catalog'!$R;$PBut one thing to note.$R;What's shown in this catalog$R is only the contents of this catalog.$R;$RIt won't display the contents of other catalogs.$R;")?,
            3 => ctx.say(131, "If you want to list items in the catalog,$R when setting up your shop$R;just check the listing option,$R;$Rand your shop will automatically be added to the catalog.$R;$PBut each listing costs '500 gold.'$R;$RIf you want to boost sales,$R it's worth a try.$R;")?,
            4 => return Ok(()),
            _ => {}
        }
    }
}

/// How monster figurines and canvases are made.
async fn figurine_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Monster figurines are monster dolls$R;you can decorate your sky garden with.$R;$PIf you have a painting of a monster's likeness$R;and a canvas (with the painting completed), you can get$R;a doll just like it.$R;$PDo you know how to paint monsters?$R;")?;
    match ctx.select(DO_YOU_KNOW, "", &["Yes", "No"]).await? {
        1 => ctx.say(131, BEKIA),
        2 => {
            ctx.say(131, "To paint, you'll need two things:$R;a 'Canvas' and a 'Monster Painting.'$R;$RTo make a 'Canvas,'$R;you'll need to ask a Sage for help.$R;$PDo you know how to make a canvas?$R;")?;
            match ctx.select(DO_YOU_KNOW, "", &["Yes", "No"]).await? {
                1 => ctx.say(131, BEKIA),
                2 => ctx.say(131, "Here's how to make one.$R;$RYou need a 'Brush' as a tool,$R 'Refined Item' skill level 3,$R;$Rand materials: one 'Pulp Roll,'$R;$Rfour 'Jericos,' and one 'Wood.'$R;$PThe painting won't always succeed.$R;$PSo it's best to prepare an extra$R;canvas just in case.$R;"),
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// What stone statues are; the first time it also hands out the Stone Statue Cup. False when the cup does not fit
/// in the bag, which ends the talk.
fn statue_talk(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.say(131, "Stone statues are a mutated form of Living Puppets,$R radiating mystery from head to toe.$R;$RThey're Living Puppets with their own independent thoughts.$R;$PIf you give a Living Puppet an item that lets it think,$R it becomes a stone statue.$R;$PStone statues are usually active while we rest.$R;$PThey help us watch shops and fend off monsters.$R;$RWorking through wind and rain to support us,$P that's stone statues for you.$R;")?;
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppetry::FirstTalkWithSteward))? {
        return Ok(true);
    }
    ctx.say(131, "Here, take this nice item.$R;It's called a 'Stone Statue Cup.'$R;$PIt gives Living Puppets$R the ability to think.$R;$RCombine it with a Living Puppet$R and it'll become a stone statue.$R;$PA stone statue with thinking ability$R can't be reverted to a Living Puppet.$R;$RSo think carefully before combining!$R;")?;
    if !ctx.check_inventory(STONE_STATUE_CUP, 1)? {
        ctx.say(131, "...$R;$RHuh? Can't give it to you.$R;Sort out your inventory and come back.$R;")?;
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppetry::FirstTalkWithSteward, true))?;
    // gift: once per character, guarded by FirstTalkWithSteward set above
    ctx.give_item(STONE_STATUE_CUP, 1, 0, 0)?;
    ctx.say(131, "Obtained Stone Statue Kimpoli.$R;")?;
    Ok(true)
}

/// The stone statue questions; it repeats until the PC goes back.
async fn statue_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx
            .select("What would you like to ask?", "", &["What's a stone statue?", "How to have it watch the shop", "How to gather items", "Go back"])
            .await?
        {
            1 => {
                if !statue_talk(ctx)? {
                    return Ok(());
                }
            }
            2 => ctx.say(131, "Having a stone statue watch your shop is called a 'Statue Shop.'$R;$PJust think of the Statue Shop as your own store.$R;$RWhat items it sells, and at what prices,$R is all up to you!$R;$PSetting up a Statue Shop is simple.$R;$PUse the item to control the statue,$R;and you can have it do whatever you command.$R;$PSelect 'Watch Shop'$R to set up the Statue Shop.$R;$PSet the items to sell, prices, and quantities,$R;$Rthen click OK.$R;$PSetup is complete.$R;$PWhen you want to rest after adventuring,$R just select 'Leave to Statue and Exit.'$R;Then$R the statue will sell items for you automatically.$R;$PSee? Easy, right?$R;")?,
            3 => ctx.say(131, "While you rest,$R you can have the statue gather items.$R;$RThere are eight kinds of things it can gather.$R;'Food, minerals, plants, magical items,$R;treasure chests, excavations, miscellaneous items,$R and curiosities.'$R;$PIt might gather common things like 'Jericos,'$R;but occasionally it'll find rare items too.$R;$RIt's mostly determined, but in practice$R;what items you can gather$R depends on your 'luck.'$R;$PEach statue has its own preferred item types.$R;$RA fish-loving statue, for example,$R;would surely be great at gathering food, right?$R;$PJust like with shop-watching,$R using items lets you set various properties.$R;$POnce setup is done, click$R 'Leave to Statue and Exit.'$R;$RHehe... sounds nice, doesn't it?$R;$PItems the statue holds$R are stored in the 'Statue Storage.'$R;$RItems in Statue Storage can't be used$R unless you move them to your inventory.$R;$PYou can view the Statue Storage by selecting it$R in the statue settings menu.$R;$RItems won't disappear or get lost,$R so don't worry.$R;")?,
            _ => return Ok(()),
        }
    }
}

// ---- Guild Palace 5F rooms --------------------------------------------------------------------------------------

/// Little Cupid (11000032), ---'s Room (map 30055000): no dialog.
pub const LITTLE_CUPID: EventDef = event_def(11000032, "Script.M30055000.S11000032", EventKind::Npc, silent);

/// Domini Representative (11000028), Dominion Profit Representative's Room (map 30053000): no dialog.
pub const DOMINI_REPRESENTATIVE: EventDef =
    event_def(11000028, "Script.M30053000.S11000028", EventKind::Npc, silent);

/// Guild Palace Guide (11000014), Guild Palace 5F lobby (map 30114000): no dialog.
pub const LOBBY_GUIDE_5F: EventDef = event_def(11000014, "Script.M30114000.S11000014", EventKind::Npc, silent);

/// Kama (11000031), Minority Representative's Room (map 30054000): no dialog.
pub const KAMA: EventDef = event_def(11000031, "Script.M30054000.S11000031", EventKind::Npc, silent);

const PITOU_ID: u32 = 11000030;
const KAMA_ID: u32 = 11000031;

/// Maos (11000029), Minority Representative's Room (map 30054000): the Fishman quest counter for marionette users,
/// the cat whiskers step of Neko_01 and the Dried Seafood errand.
pub const MAOS: EventDef = event_def(11000029, "Script.M30054000.S11000029", EventKind::Npc, maos);

fn maos(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (momoko_done, talked_maos, talked_remia, whiskers, got_omas, helping, marionette) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                c.test_flag(Neko_01::TalkedToMaos),
                c.test_flag(Neko_01::TalkedToRemia),
                c.test_flag(Neko_01::UsedUnknownWhiskers),
                c.test_flag(Puppet_Fish::GotOmas),
                c.test_flag(Puppet_Fish::AgreedToHelpMaos),
                pc.marionette.is_some(),
            )
        })?;

        if !momoko_done && talked_maos && !talked_remia {
            ctx.say(131, "Get away!!$R;$RThere's something covering you,$Rsomething terrible!$R;")?;
            ctx.say_npc(PITOU_ID, 131, "Fishman, what's wrong, it's nothing$R;")?;
            ctx.say_npc(KAMA_ID, 131, "It's not next to you$R;")?;
            return ctx.say(131, "Seems like something is covering you$R;$RGo see the Fortune Teller.$R;");
        }

        if !momoko_done && !talked_maos && whiskers {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Neko_01::TalkedToMaos, true);
                pc.c_mask.set_flag(Neko_01::UsedUnknownWhiskers, false);
            })?;
            ctx.say(131, "...?$RHuh??$R;$P...!!!$R;")?;
            ctx.say_npc(PITOU_ID, 131, "Fishman, what's wrong?$R;")?;
            ctx.say_npc(KAMA_ID, 131, "What's wrong?$R;")?;
            ctx.say_npc_t(0, 131, "Meow~~$R;", "???")?;
            ctx.say(131, "Ahh!!$R;$RWhat is that, get away!!$R;")?;
            ctx.say_npc(PITOU_ID, 131, "What on earth is wrong?$R;")?;
            ctx.say_npc(KAMA_ID, 131, "What's wrong?$R;")?;
            return ctx.say(131, "$RGet away, don't come over!!$R;");
        }

        if got_omas {
            if marionette {
                return maos_friend(ctx).await;
            }
            ctx.say(131, "Thank you so much for last time$R;$RBut this is a sacred place for our race,$Rplease leave.$R;")?;
            ctx.say_npc(PITOU_ID, 131, "Please leave$R;")?;
            return ctx.say_npc(KAMA_ID, 131, "Go back$R;");
        }

        if ctx.count_item(10007400)? >= 1 || ctx.count_item(10007450)? >= 1 {
            if helping {
                return ctx.say(131, "Turn the 'Dried Seafood' back$R;into the original 'Fishman'.$R;");
            }
            ctx.say(361, "Is this 'Dried Seafood'?$R;")?;
            ctx.say(131, "$RAh, how did this happen?$R;")?;
            ctx.say_npc(PITOU_ID, 131, "What happened?$R;")?;
            ctx.say_npc(KAMA_ID, 131, "If you have trouble, just say it$R;")?;
            ctx.say(131, "This dried seafood is a 'Dried Fishman'$R;$RI want to turn him back to his original form$R;but he can't be restored except in a special place$R;$PBut I have things to do and can't get away.$R;$RWhat should I do?$R;")?;
            return maos_help(ctx).await;
        }

        if marionette {
            return maos_friend(ctx).await;
        }
        ctx.say(131, "$RThis is our sacred place,$Routsiders please leave.$R;")?;
        ctx.say_npc(PITOU_ID, 131, "Outsiders please leave$R;")?;
        ctx.say_npc(KAMA_ID, 131, "Don't come here.$R;")
    })
}

/// The greeting for a PC with a marionette, then the quest counter.
async fn maos_friend(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "Oh, good of you to come, friend$R;...??$R;$PHmm, something seems different.$RBut it should be fine.$R;")?;
    ctx.say_npc(PITOU_ID, 131, "Should be no problem$R;")?;
    ctx.say_npc(KAMA_ID, 131, "Should be no problem$R;")?;
    maos_quest(ctx).await
}

/// The Fishman quest counter; the first visit is a talk before the menu comes again.
async fn maos_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx.select("What would you like to do?", "", &["Quest desk", "Nothing"]).await? {
            1 => {
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(OMASI::FirstTalkDone))? {
                    return ctx.handle_quest(47).await;
                }
                ctx.say(131, "Become our strength.$R;")?;
                ctx.say_npc(PITOU_ID, 131, "We need your strength$R;")?;
                ctx.say_npc(KAMA_ID, 131, "We need your help$R;")?;
                ctx.say(131, "$RAmong our requests there are some special ones.$R;")?;
                ctx.say_npc(PITOU_ID, 131, "Including some difficult things.$R;")?;
                ctx.say_npc(KAMA_ID, 131, "There are easy ones too$R;")?;
                ctx.say(131, "We trust you$R;")?;
                ctx.say_npc(PITOU_ID, 131, "Because we trust you, that's why we ask$R;")?;
                ctx.say_npc(KAMA_ID, 131, "Because we believe in you, that's why we ask$R;")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(OMASI::FirstTalkDone, true))?;
            }
            2 => {
                ctx.say(131, "Come by anytime,$RI'll be waiting.$R;")?;
                ctx.say_npc(PITOU_ID, 131, "Come again$R;")?;
                return ctx.say_npc(KAMA_ID, 131, "Come play again.$R;");
            }
            _ => return Ok(()),
        }
    }
}

/// The plea to take the Dried Seafood to the hidden Fishman village; it asks again until the PC agrees.
async fn maos_help(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        ctx.say_npc(PITOU_ID, 131, "Really, can't we do anything?$R;")?;
        ctx.say_npc(KAMA_ID, 131, "Can't we do anything?$R;")?;
        ctx.say_npc_t(0, 131, "Looking at me with sorrowful eyes...$R;$RWill you help?$R;", " ")?;
        match ctx.select("Will you help?", "", &["Help", "Don't help"]).await? {
            1 => {
                ctx.say(131, "I've been waiting to hear those words.$R;$PDeep in the caves of Daliu, our companions$Rthe 'Fishmen' have a hidden village.$R;$RThe elder there can turn the$R'Dried Seafood' back to normal.$R;$PThe entrance is hidden and may be hard to find,$Rbut please do your best.$R;")?;
                ctx.say_npc(PITOU_ID, 131, "Be sure to do your best to find it$R;")?;
                ctx.say_npc(KAMA_ID, 131, "Be sure to help find it!$R;")?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_Fish::AgreedToHelpMaos, true));
            }
            2 => {}
            _ => return Ok(()),
        }
    }
}

/// Pitou (11000030), Minority Representative's Room (map 30054000): no dialog.
pub const PITOU: EventDef = event_def(PITOU_ID, "Script.M30054000.S11000030", EventKind::Npc, silent);

/// Tania Representative (11000027), Titania Trade Representative's Room (map 30052000): no dialog.
pub const TANIA_REPRESENTATIVE: EventDef =
    event_def(11000027, "Script.M30052000.S11000027", EventKind::Npc, silent);

// ---- Sewing Lady's House: Bear Bear (11000357) --------------------------------------------------------------------

/// Bear Bear (11000357), Sewing Lady's House (map 30020000): no dialog.
pub const BEAR_BEAR: EventDef = event_def(11000357, "Script.M30020000.S11000357", EventKind::Npc, silent);

pub static EVENTS: &[EventDef] = &[
    LOBBY_GUIDE_4F,
    SOFT_HEARTED_GURUDO,
    MERCHANT_STEWARD,
    PUPPETEER_STEWARD,
    LITTLE_CUPID,
    DOMINI_REPRESENTATIVE,
    LOBBY_GUIDE_5F,
    KAMA,
    MAOS,
    PITOU,
    TANIA_REPRESENTATIVE,
    BEAR_BEAR,
];
