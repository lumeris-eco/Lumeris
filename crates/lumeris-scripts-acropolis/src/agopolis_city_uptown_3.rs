//! Guild Palace 2F and 3F guild rooms: the Thief, Miner and Farmer job changes, the 3F lobby guide and the
//! Machinist room.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_03, Job2X_09, JobBasic_09, JobBasic_10, JobBasic03};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

/// Whether the PC wears no equipment at all.
fn naked(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))
}

const MYSTERIOUS_VOICE: &str = "Mysterious Voice";
const CREST_ON_SKIN: &str = "The crest is etched onto skin,$R;so please remove your equipment first.$R;";
const GEAR_ON_FIRST: &str = "Put your gear on first, then come talk to me.$R;";
const WANT_MORE: &str = "Want to hear more?";
const MORE_OPTIONS: [&str; 2] = ["Yes please", "No thanks"];

// ---- Thief Guild: Thief Steward (11000017) ------------------------------------------------------------------------

const THIEF: &str = "Thief Headmaster";
const PHANTOM_THIEF_MASK: u32 = 50040200;
const MEDICINES: [u32; 4] = [10000309, 10000350, 10000351, 10000352];
const THIEF_INTRO_OPTIONS: [&str; 4] =
    ["I want to become a Thief!", "What kind of job is a Thief?", "Quest desk", "Nothing"];
const REALLY_ASSASSIN: &str = "Really change jobs?";
const ASSASSIN_OPTIONS: [&str; 2] = ["I want to become an Assassin", "Maybe not yet."];

/// Thief Steward (11000017), Thief Guild (map 30042000): the Thief job change, the Thief quest desk and shops, and
/// the Assassin job change.
pub const THIEF_STEWARD: EventDef = event_def(11000017, "Script.M30042000.S11000017", EventKind::Npc, thief_steward);

fn thief_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome!$R;This is the Thief Guild.$R;", THIEF)?;
        let (succeeded, became, chose, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic03::ThiefChangeSucceeded),
                c.test_flag(JobBasic03::BecameThief),
                c.test_flag(JobBasic03::ChoseThief),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !became {
            return thief_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !became {
                return thief_quest(ctx).await;
            }
            return thief_intro(ctx).await;
        }

        if basic != PcJob::SCOUT {
            return Ok(());
        }
        let (wrong, started, done) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Job2X_03::Question1Wrong),
                c.test_flag(Job2X_03::JobChangeStarted),
                c.test_flag(Job2X_03::JobChangeDone),
            )
        })?;
        if wrong {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question1Wrong, false))?;
            return ctx.say(131, "Wrong password?$R;Then there's nothing I can do.$R;$RI'll tell you again, listen carefully this time.$R;$PThe hint is 'Sky'!!$R;Don't forget it again!$R;");
        }
        if started {
            return assassin_finish(ctx).await;
        }
        if naked(ctx)? {
            return ctx.say(131, "I told you to hurry up and put your clothes on.$R;");
        }

        ctx.say_t(131, &format!("{name}? Right?$R;$RWhat day is today?$R;"), THIEF)?;
        match ctx
            .select("What would you like to do?", "", &["Quest desk", "Buy entry permit", "Buy potions", "I want to advance", "Nothing"])
            .await?
        {
            1 => ctx.handle_quest(13).await?,
            2 => {
                ctx.say(131, "Want to head to Einsaus?$R;")?;
                ctx.open_shop_buy(105).await?;
            }
            3 => {
                ctx.say(131, "Be careful out there!$R;")?;
                ctx.open_shop_buy(153).await?;
            }
            4 => {
                if !done {
                    return assassin_intro(ctx).await;
                }
                ctx.say(131, "You can't change jobs anymore.$R;")?;
            }
            _ => {}
        }
        // intentional: a second menu without effects follows the first
        ctx.select("What would you like to do?", "", &["Quest desk", "Sell entry permit", "I want to advance", "Nothing"])
            .await?;
        Ok(())
    })
}

/// The Thief introduction for novices; accepting the trial sends the PC to the trial field.
async fn thief_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I'm the Thief Headmaster, in charge of all thieves.$R;$PYou don't seem to belong to our guild yet.$R;$R...In that case...$R;Would you like to become a 'Thief'?$R;", THIEF)?;
    let mut selection = ctx.select("What would you like to do?", "", &THIEF_INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                if ctx.pc_mut(|pc| pc.str > 9)? {
                    ctx.say_t(131, "Heh, you want to become a 'Thief'?$R;$RTo become a Thief,$R;you must first pass a 'trial.'$R;$P...Are you determined enough to take it on?$R;", THIEF)?;
                    match ctx.select("Take the 'trial'?", "", &["No problem", "I'd rather not"]).await? {
                        1 => {
                            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic03::ChoseThief, true))?;
                            ctx.say_t(131, "Find a way to evade the monsters$R;and return here unscathed.$R;", THIEF)?;
                            ctx.set_home_point(10035000, 64, 175)?;
                            ctx.warp(10035000, 64, 175)?;
                        }
                        2 => ctx.say_t(131, "Don't waste my time...$R;Come back once you've thought it through.$R;", THIEF)?,
                        _ => {}
                    }
                } else {
                    ctx.say_t(131, "Once your strength reaches 10,$R;come find me again!$R;", THIEF)?;
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "The Thief class suits$R;the constitutions of Emils and Dominions best!$R;$RI'll explain it to you in detail.$R;", THIEF)?;
                if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                    ctx.say_t(131, "A 'Thief' is a cold-blooded warrior$R;who'll do whatever it takes to complete the job.$R;$REven when the odds are against you,$R;you can use the night as cover$R;and catch the enemy off guard.$R;$PWith more skill,$R;you can take down enemies one by one$R;before they even notice.$R;$PIt's a class well suited to those with sharp observation.$R;", THIEF)?;
                }
            }
            3 => ctx.say_t(131, "If you want to become a 'Thief,' I'll introduce you to the quest!$R;", THIEF)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &THIEF_INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// The return from the trial field, then the job change once the PC accepts.
async fn thief_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic03::ThiefQuestDone))? {
        ctx.say_t(131, "Welcome back.$R;$PHmm...$R;Looks like the road was tough.$R;$RA Thief's true skill is avoiding combat. You've experienced that firsthand now.$R;Don't ever forget it!$R;$PSo, are you ready to advance to 'Thief'?$R;", THIEF)?;
        match ctx.select("Become a 'Thief'?", "", &["Become a Thief", "Maybe not yet"]).await? {
            1 => ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic03::ThiefQuestDone, true))?,
            2 => ctx.say_t(131, "Think it over a bit more!$R;", THIEF)?,
            _ => {}
        }
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic03::ThiefQuestDone), pc.c_mask.test_flag(JobBasic03::ThiefChangeSucceeded))
    })?;
    if done && !succeeded {
        return thief_change(ctx).await;
    }
    Ok(())
}

/// The Thief job change; the crest needs a PC without equipment.
async fn thief_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then I'll mark you with the$R;'Thief Crest' that represents the class!$R;", THIEF)?;
    if !naked(ctx)? {
        return ctx.say_t(131, CREST_ON_SKIN, THIEF);
    }
    // security: the PC must still be a novice after the menu
    if ctx.pc_mut(|pc| pc.job)? != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic03::ThiefChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our Thief.$R;", THIEF)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::SCOUT).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to Thief!$R;", " ")?;
    ctx.say_t(131, "Put your gear back on, then come talk to me.$R;I have a small gift for you!$R;$RSort out your inventory, then come find me.$R;", THIEF)
}

/// After the Thief job change: the Phantom Thief Mask and Stealth, once, to a PC wearing equipment.
fn thief_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, GEAR_ON_FIRST, THIEF);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic03::BecameThief, true))?;
    ctx.say_t(131, "Here's the 'Phantom Thief Mask' for you,$R;$Rkeep training hard.$R;", THIEF)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by BecameThief set above
    ctx.give_item(PHANTOM_THIEF_MASK, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Phantom Thief Mask'!$R;", " ")?;
    ctx.learn_skill(2042, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Stealth'!$R;", " ")
}

/// The Assassin introduction; accepting the trial starts the medicine hunt.
async fn assassin_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "If it's you, you might just pull it off.$R;$RHow about it, want to become an Assassin?$R;")?;
    match ctx
        .select("What would you like to do?", "", &["I want to become an Assassin!", "What kind of job is an Assassin?", "Nothing"])
        .await?
    {
        1 => {
            if ctx.pc_mut(|pc| pc.job_level1() > 29)? {
                ctx.say(131, "So you want to become an Assassin?$R;$RFirst, let me test your strength!$R;")?;
                if ctx.select("Will you take the strength trial?", "", &["Of course", "Maybe not."]).await? == 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::JobChangeStarted, true))?;
                    ctx.say(131, "Hahahaha!!$R;Why so serious all the time?$R;$RDon't worry, get moving now!$R;$PGo find four kinds of medicine.$R;$PThe ones holding the medicine are scattered across the continent.$R;$POne might be near the coast.$R;$POf the other three, one is in a cold place,$R;another is somewhere hot,$R;$Rand the last is on an island to the west.$R;$PMost importantly, even if you find them,$R;without the password$R you won't get the medicine.$R;$PHere's a hint.$R;$RThe hint is 'Sky.'$R;$PHeh, who set that hint, I wonder...$R;$PNow get going!$R;")?;
                }
                return Ok(());
            }
            ctx.say(131, "To become an Assassin, strength is essential.$R;$RGo raise your 'strength' first, then come back.$R;We can talk about the rest later.$R;")
        }
        2 => {
            ctx.say(131, "Like Thief, this class suits$R;the constitutions of Emils and Dominions.$R;$RI'll explain it to you slowly...$R;")?;
            if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                ctx.say(131, "An Assassin is a tragic warrior who never stops$R;until the mission is done.$R;$RAn Assassin can hide in the dark$R;and kill the enemy in an instant.$R;$PThey also excel at using$R;special tools and poisons.$R;It's a class that suits those with sharp insight.$R;")?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The Assassin trial's end: the four medicines are handed over once, then the job change.
async fn assassin_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    let ready = ctx.pc_mut(|pc| {
        pc.c_mask.test_flag(Job2X_03::DefenseTooHigh) || pc.c_mask.test_flag(Job2X_03::ReturnedMedicine)
    })?;
    if !ready {
        for id in MEDICINES {
            if ctx.count_item(id)? < 1 {
                return ctx.say(131, "Hmm?$R;Haven't gathered them all yet?$R;$RDon't bother coming back until you have!$R;");
            }
        }
        ctx.say(131, "Come on,$R;$Rlooks like you're safe and sound.$R;$P...$R;$PEverything went smoothly. Excellent!$R;$RYou seem to have brought back the 'Assassin's Secret Medicine,'$R;haven't you?$R;")?;
        for id in MEDICINES {
            ctx.take_item(id, 1)?;
        }
        // security: the hand-over flag is set only after all four medicines are taken
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::ReturnedMedicine, true))?;
        ctx.say(131, "Handed over 'Assassin's Secret Medicine 1.'$R;Handed over 'Assassin's Secret Medicine 2.'$R;Handed over 'Assassin's Secret Medicine 3.'$R;Handed over 'Assassin's Secret Medicine 4.'$R;")?;
        ctx.say(131, "Was that too easy?$R;$PYou can survive in any condition.$R;$RLooks like you're qualified to be an Assassin.$R;$PReally want to become an Assassin?$R;")?;
    }
    match ctx.select(REALLY_ASSASSIN, "", &ASSASSIN_OPTIONS).await? {
        1 => {
            ctx.say(131, "Then I'll mark you with the$R;'Assassin Crest' that represents the class.$R;")?;
            if naked(ctx)? {
                return assassin_change(ctx).await;
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::DefenseTooHigh, true))?;
            ctx.say(131, "Defense too high makes etching impossible.$R;Please change into lighter clothes and come back.$R;")
        }
        2 => ctx.say(131, "Feeling unsure about the future?$R;$RGet your bearings, then come find me when you're calm.$R;"),
        _ => Ok(()),
    }
}

/// The Assassin job change: clears the trial record, marks it done and resets the job exp.
async fn assassin_change(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the PC must still be a Thief in the middle of the trial with the medicines handed over after the menu
    let ok = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        pc.job == PcJob::SCOUT
            && c.test_flag(Job2X_03::JobChangeStarted)
            && !c.test_flag(Job2X_03::JobChangeDone)
            && (c.test_flag(Job2X_03::DefenseTooHigh) || c.test_flag(Job2X_03::ReturnedMedicine))
    })?;
    if !ok {
        return Ok(());
    }
    ctx.pc_mut(|pc| {
        let c = &mut pc.c_mask;
        c.set_flag(Job2X_03::JobChangeDone, true);
        for f in [
            Job2X_03::JobChangeStarted,
            Job2X_03::Question1Correct,
            Job2X_03::Question2Correct,
            Job2X_03::Question3Correct,
            Job2X_03::Question4Correct,
            Job2X_03::DefenseTooHigh,
            Job2X_03::ReturnedMedicine,
        ] {
            c.set_flag(f, false);
        }
    })?;
    ctx.change_player_job(PcJob::ASSASSIN).await?;
    ctx.set_jexp(0)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Assassin.'$R;")?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.say(131, "You've changed jobs to Assassin.$R;")?;
    ctx.say(131, "Now put your gear back on.$R;$PI'm looking forward to your future achievements.$R;")
}

// ---- Miner Guild: Miner Steward (11000020) ------------------------------------------------------------------------

const MINER: &str = "Miner Headmaster";
const IRON_BLOCK: u32 = 10015600;
const MINER_BANDANA: u32 = 50021001;
const MINER_FURNACE: u32 = 10033100;
const MINER_INTRO_OPTIONS: [&str; 4] =
    ["I want to become a Miner!", "What kind of job is a Miner?", "Quest desk", "Nothing"];

/// Miner Steward (11000020), Miner Guild (map 30045000): the Miner job change, the Miner quest desk and permit shop,
/// and the Blacksmith job change.
pub const MINER_STEWARD: EventDef = event_def(11000020, "Script.M30045000.S11000020", EventKind::Npc, miner_steward);

fn miner_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hey, this is the Miner Guild.$R;", MINER)?;
        let (succeeded, is_miner, chose, job, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_09::JobChangeSucceeded),
                c.test_flag(JobBasic_09::IsMiner),
                c.test_flag(JobBasic_09::ChoseMiner),
                pc.job,
                pc.name.clone(),
            )
        })?;
        if succeeded && !is_miner {
            return miner_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !is_miner {
                return miner_quest(ctx).await;
            }
            return miner_intro(ctx).await;
        }

        if job == PcJob::TATARABE {
            ctx.say_t(131, &format!("{name}...$R;$RWhat is it?$R;"), MINER)?;
            match ctx
                .select("What would you like to do?", "", &["Quest desk", "I want to advance", "Buy Faiste entry permit", "Nothing"])
                .await?
            {
                1 => ctx.handle_quest(46).await?,
                2 => blacksmith_advance(ctx).await?,
                3 => {
                    ctx.open_shop_buy(150).await?;
                    ctx.say(131, "There's a guild liaison in Faiste.$R;$RIf you see them, say hi for me.$R;")?;
                }
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Miner introduction for novices; accepting marks the choice.
async fn miner_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 0, "Please note$R;Most BP-line skills are not yet implemented.$R;Aside from Fireheart, no skill usability is guaranteed.$R;Related quests are likewise not guaranteed.$R;Choose carefully before becoming a Miner.$R;", MYSTERIOUS_VOICE)?;
    ctx.say_t(131, "I'm the Miner Headmaster, in charge of all miners.$R;$ROh? You're a beginner.$R;$PInterested in being a Miner?$R;Want to hear my introduction?$R;", MINER)?;
    let mut selection = ctx.select("What would you like to do?", "", &MINER_INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "You want to become a 'Miner'?$R;Good idea!$R;From now on, you're a Miner!$R;$P...No, wait, no!$R;If it were that easy it wouldn't be any fun...$R;$RRight...$R;I should set you a trial, shouldn't I?$R;$POkay, if you want to become a Miner!$R;$RYou'll need to gather three important items.$R;$PLet me give you a hint!$R;It's 'Iron X.'$R;$PIf you bring back those three 'Iron X,'$R;I'll let you become a Miner!$R;$RHow about it?$R;", MINER)?;
                if ctx.select("Will you accept?", "", &["No problem", "I'd rather not"]).await? == 1 {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_09::ChoseMiner, true))?;
                    ctx.say_t(131, "Good, I'll be looking forward to good news.$R;", MINER)?;
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "Miner is a class that suits Emils.$R;$RWant to hear more?$R;", MINER)?;
                if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                    ctx.say_t(131, "A 'Miner's' specialty is mineral gathering.$R;$RYou're far better at mining than other classes.$R;Don't pass up any rocks you see!$R;$PIn the future you can become a Blacksmith,$R;repairing and forging weapons.$R;$PBut Miners aren't great with weapons$R;and can't equip heavy armor,$R;so combat power is on the weaker side.$R;$PIn a party,$R;you'll usually take the role of carrier.$R;", MINER)?;
                }
            }
            3 => ctx.say_t(131, "Looking for work?$R;$RSorry,$R;if you're not a 'Miner'$R;I can't introduce you to any work yet!$R;$PWant to become a 'Miner'?$R;", MINER)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &MINER_INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// The three Iron Blocks, then the job change once they are handed over.
async fn miner_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_09::QuestDone))? {
        if ctx.count_item(IRON_BLOCK)? > 2 {
            ctx.say_t(131, "Well done!!$R;The answer is 'Iron Block'!$R;$RAlright, I recognize you as a 'Miner.'$R;$PReally want to become a 'Miner'?$R;", MINER)?;
            match ctx.select("Become a 'Miner'?", "", &["Become a Miner", "Maybe not yet"]).await? {
                1 => {
                    // security: the blocks are counted again after the menu and taken before the quest is marked done
                    if ctx.count_item(IRON_BLOCK)? < 3 {
                        return Ok(());
                    }
                    ctx.take_item(IRON_BLOCK, 3)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_09::QuestDone, true))?;
                }
                2 => ctx.say_t(131, "Come back when you've thought it over.$R;", MINER)?,
                _ => {}
            }
        } else {
            ctx.say_t(131, "Let me give you a hint! It's 'Iron X.'$R;$PBring back three of those 'Iron X'$R;and I'll let you become a Miner!$R;", MINER)?;
        }
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_09::QuestDone), pc.c_mask.test_flag(JobBasic_09::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return miner_change(ctx).await;
    }
    Ok(())
}

/// The Miner job change; the crest needs a PC without equipment.
async fn miner_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then please accept this$R;'Miner Crest' that represents the class.$R;", MINER)?;
    if !naked(ctx)? {
        return ctx.say_t(131, CREST_ON_SKIN, MINER);
    }
    // security: the PC must still be a novice after the menu
    if ctx.pc_mut(|pc| pc.job)? != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_09::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PWonderful!$R;A beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our 'Miner.'$R;", MINER)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::TATARABE).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to 'Miner'!$R;", " ")?;
    ctx.say_t(131, "Put your gear on first, then come talk to me.$R;I have a small gift for you!$R;$RGo sort out your inventory, then come find me.$R;", MINER)
}

/// After the Miner job change: the bandana, the furnace and Mineral Knowledge, once, to a PC wearing equipment.
fn miner_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, GEAR_ON_FIRST, MINER);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_09::IsMiner, true))?;
    ctx.say_t(131, "Here's the 'Miner Stamped Bandana' and 'Miner Furnace' for you.$R;$RUse the 'Miner Furnace' to smelt iron.$R;You'll be able to make good things.$R;", MINER)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsMiner set above
    ctx.give_item(MINER_BANDANA, 1, 0, 0)?;
    // gift: once per character, guarded by IsMiner set above
    ctx.give_item(MINER_FURNACE, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Miner Stamped Bandana' and 'Miner Furnace'!$R;", " ")?;
    ctx.learn_skill(800, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Mineral Knowledge'!$R;", " ")
}

/// The Blacksmith advancement for Miners of job level 30 or more: starts the trial, or offers the change once the
/// Salamander's heart is used.
async fn blacksmith_advance(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the heart can be traded, so its use only counts for a Miner who started and got it from the
    // Salamander
    let (eligible, used_heart) = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        (
            pc.job == PcJob::TATARABE && pc.job_level1() >= 30,
            c.test_flag(Job2X_09::UsedSalamanderHeart)
                && c.test_flag(Job2X_09::JobChangeStarted)
                && c.test_flag(Job2X_09::GotSalamanderHeart),
        )
    })?;
    if !eligible {
        return ctx.say(131, "You haven't met the conditions to apply for advancement yet.$R;");
    }
    if used_heart {
        ctx.say(131, "Heh heh! You want to become a Blacksmith?$R;Not bad, not bad.$R;$RThe Salamander in your heart$R;will help you all along.$R;$PFrom now on, you're a Blacksmith.$R;")?;
        return blacksmith_change(ctx).await;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_09::JobChangeStarted, true))?;
    ctx.say(131, "What? You want to become a Blacksmith?$R;Good!$R;$RTo become a Blacksmith, a strong body is essential.$R;$PGo see the Fire God of Flames, train your body, and come back.$R;$RThe Fire God of Flames is on the mountain to the south.$R;")
}

/// The Blacksmith job change menu; hearing the notes shows the menu again.
async fn blacksmith_change(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx
            .select("Really change jobs?", "", &["I want to become a Blacksmith", "Hear about Blacksmith precautions", "Maybe not yet"])
            .await?
        {
            1 => {
                ctx.say(131, "Then I'll mark you with the$R;'Blacksmith Crest' that represents the class.$R;")?;
                if !naked(ctx)? {
                    return ctx.say(131, "Defense too high makes etching impossible.$R;Please remove your equipment and come back.$R;");
                }
                // security: job, level, quest state and the used heart are read again after the menu
                let ok = ctx.pc_mut(|pc| {
                    pc.job == PcJob::TATARABE
                        && pc.job_level1() >= 30
                        && pc.c_mask.test_flag(Job2X_09::JobChangeStarted)
                        && pc.c_mask.test_flag(Job2X_09::GotSalamanderHeart)
                        && pc.c_mask.test_flag(Job2X_09::UsedSalamanderHeart)
                })?;
                if !ok {
                    return Ok(());
                }
                ctx.change_player_job(PcJob::BLACKSMITH).await?;
                ctx.set_jexp(0)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(4000)?;
                ctx.say(131, "...$R;$PWonderful!$R;A beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Blacksmith.'$R;")?;
                ctx.play_sound(4012, false, 100, 50)?;
                return ctx.say(131, "You've changed jobs to 'Blacksmith.'$R;");
            }
            2 => ctx.say(131, "I have to be clear with you first.$R;If you change to Blacksmith,$R;your job level will reset to 1.$R;$PBut Miner skills$R;can still be learned after advancing.$R;$RThere's another point to note, please pay attention!$R;$P'Skill points' are completely separate by job.$R;$RMiner skill points$R;are only earned while you are a Miner.$R;$PMiner skill points$R;will remain after advancing.$R;But once you advance,$R;the remaining skills can no longer be learned.$R;$POf course, Miner skill levels$R;will no longer increase either.$R;$RIf there are skills you really want,$R;best to learn them before advancing.$R;")?,
            _ => return Ok(()),
        }
    }
}

// ---- Farmer Guild: Farmer Steward (11000022) ----------------------------------------------------------------------

const FARMER: &str = "Farmer Headmaster";
const GIANT_WHEAT_EAR: u32 = 10007900;
const COTTON_RIBBON: u32 = 10043700;
const FARMER_INTRO_OPTIONS: [&str; 4] =
    ["I want to become a 'Farmer'!", "What kind of job is a 'Farmer'?", "Quest desk", "Nothing"];

/// Farmer Steward (11000022), Farmer Guild (map 30047000): the Farmer job change, the Farmer quest desk and the
/// permit shop.
pub const FARMER_STEWARD: EventDef =
    event_def(11000022, "Script.M30047000.S11000022", EventKind::Npc, farmer_steward);

fn farmer_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to the Farmer Guild.$R;", FARMER)?;
        let (succeeded, is_farmer, chose, job, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_10::JobChangeSucceeded),
                c.test_flag(JobBasic_10::IsFarmer),
                c.test_flag(JobBasic_10::ChoseFarmer),
                pc.job,
                pc.name.clone(),
            )
        })?;
        if succeeded && !is_farmer {
            return farmer_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !is_farmer {
                return farmer_quest(ctx).await;
            }
            return farmer_intro(ctx).await;
        }

        if job == PcJob::FARMASIST {
            ctx.say_t(131, &format!("{name}?$R;$RWhat would you like to do?$R;"), FARMER)?;
            match ctx
                .select(
                    "What would you like to do?",
                    "",
                    &["Quest desk", "I'd like to hear some basic info", "I want to advance", "Buy Faiste entry permit", "Nothing"],
                )
                .await?
            {
                1 => ctx.handle_quest(44).await?,
                2 => ctx.say(131, "I hear there's a place that's a Farmer-only field$R;$RA place reserved for those who love cultivating$R;")?,
                3 => ctx.say(131, "Can't do it here$R;go talk to the Alchemist Headmaster$R;")?,
                4 => {
                    ctx.open_shop_buy(150).await?;
                    ctx.say(131, "The Farmer Guild's headquarters is in Faiste$R;")?;
                }
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Farmer introduction for novices; accepting marks the choice.
async fn farmer_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 0, "Please note$R;Most BP-line skills are not yet implemented.$R;We can't guarantee skill usability.$R;Likewise, related quests are not guaranteed.$R;Please choose carefully before becoming a Farmer?$R;", MYSTERIOUS_VOICE)?;
    ctx.say_t(131, "I'm the Farmer Headmaster, in charge of all farmers.$R;$POh, you're still a beginner?$R;$RWould you like to become a Farmer?$R;", FARMER)?;
    let mut selection = ctx.select("What would you like to do?", "", &FARMER_INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "Want to become a 'Farmer'?$R;There are no special requirements to become a Farmer,$R;but if it were that easy$R;wouldn't it be too boring?$R;$R...So,$R;if you want to become a Farmer,$R;bring me two things that$R;are very important to a Farmer.$R;$RThe hint is 'Giant Wheat X'.$R;$PIf you bring them,$R;I'll let you become a Farmer!$R;$R...Sounds good, right!$R;How about it?$R;", FARMER)?;
                match ctx.select("Will you accept?", "", &["No problem", "I'd rather not"]).await? {
                    1 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_10::ChoseFarmer, true))?;
                        ctx.say_t(131, "Then I'll be counting on you.$R;", FARMER)?;
                    }
                    2 => ctx.say_t(131, "What, giving up?$R;", FARMER)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "Emils make the best Farmers.$R;$RWant to hear a more detailed explanation?$R;", FARMER)?;
                if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                    ctx.say_t(131, "Since 'Farmers' are agricultural workers,$R;they specialize in gathering plants.$R;$RWhen it's time to gather plants,$R;that's when a Farmer's strength shines.$R;$PFurthermore, Farmers can use their skills$R;to craft various items.$R;$RYou could say they're self-sufficient.$R;$PIf you become a Farmer, you'll later have a chance$R;to take on the special class that handles living puppets.$R;$PHowever, Farmers aren't good with weapons,$R;and can't wear heavy equipment,$R;so they're not suited for combat.$R;$RIn a party,$R;you'll usually take the role of carrier.$R;", FARMER)?;
                }
            }
            3 => ctx.say_t(131, "Without becoming a 'Farmer,'$R;you can't work here.$R;$RDon't you want to become a 'Farmer'?$R;", FARMER)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &FARMER_INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// Showing two Giant Wheat Ears, then the job change once the PC accepts.
async fn farmer_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_10::QuestDone))? {
        if ctx.count_item(GIANT_WHEAT_EAR)? >= 2 {
            ctx.say_t(131, "Yes,$R;those are 'Giant Wheat Ears.'$R;$RGood, now you're a 'Farmer.'$R;$PReally want to change job to 'Farmer'?$R;", FARMER)?;
            // intentional: the ears are only shown, never taken; the Cotton Ribbon gift is meant to be combined with them
            if ctx.select("Change job to 'Farmer'?", "", &["Become a 'Farmer'", "Maybe not yet"]).await? == 1 {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_10::QuestDone, true))?;
            }
        } else {
            ctx.say_t(131, "The hint is two of 'Giant Wheat X'!$R;$PIf you bring them,$R;I'll let you change job to 'Farmer'!$R;", FARMER)?;
        }
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_10::QuestDone), pc.c_mask.test_flag(JobBasic_10::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return farmer_change(ctx).await;
    }
    Ok(())
}

/// The Farmer job change; the crest needs a PC without equipment.
async fn farmer_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then! I'll mark you with the$R;'Farmer Crest' that represents the 'Farmer'!$R;", FARMER)?;
    if !naked(ctx)? {
        return ctx.say_t(131, CREST_ON_SKIN, FARMER);
    }
    // security: the PC must still be a novice after the menu
    if ctx.pc_mut(|pc| pc.job)? != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_10::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$POh,$R;the crest suits you well.$R;$RFrom this day on,$R;you are a 'Farmer.'$R;", FARMER)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::FARMASIST).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to 'Farmer'!$R;", " ")?;
    ctx.say_t(131, "I have a small gift for you!$R;Put your gear back on, then come talk to me.$R;$RAnd don't forget to sort out your inventory!$R;", FARMER)
}

/// After the Farmer job change: the Cotton Ribbon and Cultivation, once, to a PC wearing equipment.
fn farmer_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, GEAR_ON_FIRST, FARMER);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_10::IsFarmer, true))?;
    ctx.say_t(131, "Here's a 'Cotton Ribbon' for you.$R;$RIf you combine the 'Cotton Ribbon'$R;with the 'Giant Wheat Ears' you just gathered,$R;you should get something nice.$R;", FARMER)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsFarmer set above
    ctx.give_item(COTTON_RIBBON, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Cotton Ribbon'!$R;", " ")?;
    ctx.learn_skill(3128, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Cultivation'!$R;", " ")
}

// ---- Guild Palace Lobby 3F: Guild Palace Guide (11000012) ---------------------------------------------------------

/// Guild Palace Guide (11000012), Guild Palace Lobby 3F (map 30112000): names the guild rooms of the floor.
pub const GUILD_PALACE_GUIDE_3F: EventDef =
    event_def(11000012, "Script.M30112000.S11000012", EventKind::Npc, guild_palace_guide_3f);

fn guild_palace_guide_3f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to the 3rd floor of the Guild Palace!$R;$PTo the north is the Farmer Headmaster's room.$R;To the east is the Magic Headmaster's room.$R;To the south is the Mechanic Headmaster's room.$R;To the west is the Miner Headmaster's room.$R;", "Guild Palace Guide")
    })
}

// ---- Machinery Guild: Machinist Steward (11000021) ----------------------------------------------------------------

/// Machinist Steward (11000021), Machinery Guild (map 30046000): no dialog.
pub const MACHINIST_STEWARD: EventDef =
    event_def(11000021, "Script.M30046000.S11000021", EventKind::Npc, silent);

pub static EVENTS: &[EventDef] =
    &[THIEF_STEWARD, MINER_STEWARD, FARMER_STEWARD, GUILD_PALACE_GUIDE_3F, MACHINIST_STEWARD];
