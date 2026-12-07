//! Norton Magic Guild headquarters (the Grand Master, his subordinates, the council chamber and the hidden room),
//! the Northern Appraisal Shops and the Northern Tavern counter.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob, PcRace};
use lumeris_map_core::script::registry::{EventKind, QuestTexts, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::bases;
use lumeris_scripts::flags::{FallenTitantia, Job2X_05, NDFlags, Reset, Wsj};

/// The character mask key the Grand Master and the tavern counter keep their Norton flags under.
const ND: &str = "ND";

fn nd(ctx: &mut ScriptCtx, f: NDFlags) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test(ND, f as i32))
}

fn set_nd(ctx: &mut ScriptCtx, f: NDFlags) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_value(ND, f as i32, true))
}

/// Whether the PC wears no equipment at all.
fn naked(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))
}

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| h.sid.and_then(|s| w.session(s).ok()).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level))
}

// ---- Grand Master's Chamber: Grand Master (11000231) --------------------------------------------------------------

const SUBORDINATE_1: u32 = 11000232;
const SUBORDINATE_2: u32 = 11000233;
const GRAND_MASTER_ID: u32 = 11000231;
const SUBORDINATE: &str = "Grand Master's Subordinate";
const GRAND_MASTER_NAME: &str = "Grand Master";
const CLASS_CHANGE: &str = "Class change?";
const CLASS_CHANGE_OPTIONS: [&str; 2] = ["Class change", "Don't change"];
const MAGUS_MARK: &str = "Then I'll give you the Magus's mark$R;'Magus's Crest'$R;";
const DEFENSE_TOO_STRONG: &str = "Your defense is too strong$RThe crest can't be branded$R;Take off your equipment first$R;";
const THINK_IT_OVER: &str = "Think it over and come back when you've decided$R;";
/// The five trial items: Lapis Lazuli Fragment, Unicorn Rabbit Ball, Crest Paper, Snowflake Candy, Crystal.
const TRIAL_ITEMS: [u32; 5] = [10013350, 10025300, 10024900, 10009150, 10014300];

/// Grand Master (11000231), Grand Master's Chamber (map 30164000): the broom quest send-off, the Magus (Sorcerer)
/// class change trial, the first-talk skill point and the Fallen Tania quest.
pub const GRAND_MASTER: EventDef =
    event_def(11000231, "Script.M30164000.S11000231", EventKind::Npc, grand_master);

fn grand_master(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::BroomQuest))? {
            ctx.say_npc_t(SUBORDINATE_1, 131, "Now, now.$R;$RThe Grand Master is a venerable being,$R;you must not address him directly.$R;", SUBORDINATE)?;
            ctx.say_npc_t(SUBORDINATE_2, 131, "When you have business with the Grand Master$R;speak to us first.$R;", SUBORDINATE)?;
            ctx.say_t(131, "...$R;", GRAND_MASTER_NAME)?;
            ctx.say_npc_t(SUBORDINATE_1, 131, "...Eh?$R;You'll speak directly?$R;$RUnderstood.$R;$PHmmmm......$R;$RThe Grand Master will speak.$R;Listen carefully......$R;", SUBORDINATE)?;
            ctx.say_t(131, "...$R;$PYou came here about Henpico,$R;didn't you?$R;$RYou got dragged into it, it seems.$R;$PSigh......$R;Sorry for the trouble.$R;$PHenpico is actually$R;a child with great hidden power$R;but with that personality of his...$R;$RAlways skipping training.$R;I worry whether he'll grow up properly.$R;$PWell, this time we'll let it slide.$R;$RIf he's made a friend like you$R;that child will surely$R;change for the better.$R;$PNow, go back to that child.$R;$RI've removed the barrier,$R;so even with his power, he should$R;be able to get out of there......$R;", GRAND_MASTER_NAME)?;
            return ctx.warp(50000000, 3, 3);
        }
        let (defense, refused) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(Job2X_05::DefenseTooHigh), pc.c_mask.test_flag(Job2X_05::RefusedJobChange)))?;
        if defense {
            return magus_change(ctx, true, false).await;
        }
        if refused {
            return match ctx.select(CLASS_CHANGE, "", &CLASS_CHANGE_OPTIONS).await? {
                1 => magus_change(ctx, false, true).await,
                2 => ctx.say(131, THINK_IT_OVER),
                _ => Ok(()),
            };
        }

        ctx.say_npc(SUBORDINATE_1, 131, "Look!$R;$RThe Grand Master is a noble person$R;You can't speak to him directly$R;")?;
        ctx.say_npc(SUBORDINATE_2, 131, "If you have anything to ask the Grand Master$R;please tell us$R;")?;
        if naked(ctx)? {
            ctx.say_npc(SUBORDINATE_1, 131, "Look!$R;$RHow can you stand like that before the Grand Master!$R;Put your clothes on quickly$R;")?;
            return ctx.say_npc(SUBORDINATE_2, 131, "If you have anything to ask the Grand Master$R;please tell us$R;");
        }
        let (started, asked) = ctx
            .pc_mut(|pc| (pc.c_mask.test_flag(Job2X_05::JobChangeStarted), pc.c_mask.test_flag(Job2X_05::AskedForFiveItems)))?;
        if started {
            if asked {
                let mut all = true;
                for id in TRIAL_ITEMS {
                    all &= ctx.count_item(id)? >= 1;
                }
                if !all {
                    return ctx.say(131, "Hmm...$R;Doesn't look like you've gathered everything$R;$RCome back when you have$R;");
                }
                ctx.say(131, "Hmm...$R;Looks like you've gathered everything$R;$PLet me see$R;")?;
                for id in TRIAL_ITEMS {
                    ctx.take_item(id, 1)?;
                }
                ctx.say(131, "Gave him a 'Lapis Lazuli Fragment'$R;Gave him a 'Unicorn Rabbit Ball'$R;Gave him a 'Crest Paper'$R;Gave him a 'Snowflake Candy'$R;Gave him a 'Crystal'$R;")?;
                ctx.say(131, "That's right...$R;$RNow one last question$R;Do you really want to be a Magus?$R;")?;
                return match ctx.select(CLASS_CHANGE, "", &CLASS_CHANGE_OPTIONS).await? {
                    1 => magus_change(ctx, false, true).await,
                    2 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_05::RefusedJobChange, true))?;
                        ctx.say(131, THINK_IT_OVER)
                    }
                    _ => Ok(()),
                };
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_05::AskedForFiveItems, true))?;
            ctx.say(131, "...$R;")?;
            ctx.say(131, "Oh?$R;You want to speak with him directly?$R;$RUnderstood$R;$PHmm...$R;$RThe Grand Master will speak personally$R;Pay attention...$R;")?;
            return ctx.say(131, "Want to become a Magus?$R;Hmm...$R;$RUnderstood$R;$PFrom now on, to become someone great$R;you must accept the trial$R;'Lapis Lazuli Fragment'$R;'Unicorn Rabbit Ball'$R;'Crest Paper'$R;'Snowflake Candy'$R;'Crystal'$R;Bring me these five items$R;$PYou can get them from$R;the monsters around Norton$R;$PShow me your strength$R;");
        }

        if !nd(ctx, NDFlags::TalkedToGrandMentor)? {
            set_nd(ctx, NDFlags::TalkedToGrandMentor)?;
            ctx.skill_point_bonus(0, 1)?;
            ctx.say_npc(GRAND_MASTER_ID, 131, "...$R;")?;
            ctx.say_npc(SUBORDINATE_1, 131, "What?$R;Want to talk with him directly?$R;$RUnderstood$R;$PHmm...$R;$RThe Grand Master will speak personally$R;Listen carefully$R;")?;
            ctx.wait(2000)?;
            ctx.play_sound(3087, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(2000)?;
            ctx.say(131, "Skill points up by 1$R;")?;
            return ctx.say_npc(GRAND_MASTER_ID, 131, "...$R;Don't panic$R;I just awakened the power that was sleeping within you...$R;$POrdinary training$R;can't grant all power$R;$RTo gain all power$R;you need a 'catalyst'$R;$PThrough training at the headquarters$R;you can be granted that catalyst$R;$RYou can now$R;grow with your own power$R;$PFor now, keep working hard$R;");
        }

        let (job, quest, told_return, flower) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                pc.job.0,
                c.test_flag(FallenTitantia::QuestStarted),
                c.test_flag(FallenTitantia::GrandMentorSaidReturn),
                c.test_flag(FallenTitantia::GaveFlower),
            )
        })?;
        if (41..80).contains(&job) && quest && !told_return {
            if flower {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(FallenTitantia::GrandMentorSaidReturn, true))?;
                ctx.say_npc(GRAND_MASTER_ID, 131, "...$R;")?;
                ctx.say_npc(SUBORDINATE_1, 131, "Oh?$R;Want to speak with him directly?$R;$RUnderstood$R;$PHmm...$R;$RThe Grand Master will speak personally$R;Listen carefully$R;")?;
                return ctx.say_npc(GRAND_MASTER_ID, 131, "Looking at this Mirror of Water$R;$RI should say thanks$R;$PI'm planning to let him rest at the headquarters for a while$R;$RIf you have a chance, please go visit him$R;");
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(FallenTitantia::ToldNeedFlower, true))?;
            ctx.say_npc(GRAND_MASTER_ID, 131, "...$R;")?;
            ctx.say_npc(SUBORDINATE_1, 131, "Oh?$R;Want to speak with him directly?$R;$RUnderstood$R;$PHmm...$R;$RThe Grand Master will speak personally$R;Pay attention...$R;")?;
            return ctx.say_npc(GRAND_MASTER_ID, 131, "You entered the secret room$R;It's all right, no worries$R;I'm not blaming you$R;$RHe was exiled from$R;the Tedania world$R;$PWhat could be sadder than$R;being driven out of your homeland$R;$RI want to give him something$R;to comfort him...$R;$PWhere he used to live,$R;beautiful flowers bloomed everywhere,$R;as lovely as paradise$R;$RSeeing flowers might cheer him up$R;but flowers are rare in Norton$R;so he hardly sees any...$R;$PIf you ever get a chance to go to the Acronia continent$R;please bring him some flowers$R;");
        }
        Ok(())
    })
}

/// Brands the Magus crest on a PC without equipment; with equipment on it refuses and, when `mark_defense`, records
/// that the defense is too high. `reset_jexp` sets the job exp to 0 after the change.
async fn magus_change(ctx: &mut ScriptCtx, reset_jexp: bool, mark_defense: bool) -> ScriptResult {
    ctx.say(131, MAGUS_MARK)?;
    if !naked(ctx)? {
        if mark_defense {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_05::DefenseTooHigh, true))?;
        }
        return ctx.say(131, DEFENSE_TOO_STRONG);
    }
    // security: only a Wizard in the middle of the trial changes class, so a second run that waited in the same
    // menu or a PC that changed job since cannot take the class change again
    let ok = ctx.pc_mut(|pc| {
        pc.job == PcJob::WIZARD
            && pc.c_mask.test_flag(Job2X_05::JobChangeStarted)
            && !pc.c_mask.test_flag(Job2X_05::JobChangeDone)
    })?;
    if !ok {
        return Ok(());
    }
    ctx.pc_mut(|pc| {
        let c = &mut pc.c_mask;
        c.set_flag(Job2X_05::JobChangeDone, true);
        for f in [
            Job2X_05::JobChangeStarted,
            Job2X_05::DefenseTooHigh,
            Job2X_05::RefusedJobChange,
            Job2X_05::AskedForFiveItems,
        ] {
            c.set_flag(f, false);
        }
    })?;
    ctx.change_player_job(PcJob::SORCERER).await?;
    if reset_jexp {
        ctx.set_jexp(0)?;
    }
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, "...$R;$PHaha$R;The crest is branded beautifully$R;Now you are a Magus$R;")?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.say(131, "Class change to 'Magus'$R;")?;
    ctx.say(131, "The power within you now$R;is only a small portion released$R;$RFrom now on you can grow with your own power$R;")
}

// ---- Grand Master's Chamber: Grand Master's Subordinates (11000232, 11000233) ------------------------------------

const BUSINESS: &str = "What business do you have with the Grand Master?";
const NEVER_LEARNED: &str = "You haven't even learned any skills, have you?$R;$RHow can you forget what you never learned$R;Off with you$R;";
const LEND_POWER: &str = "Very well$R;Grand Master, please lend me your power$R;";

/// Grand Master's Subordinate (11000232), Grand Master's Chamber (map 30164000): the one-time skill and stat point
/// resets, plus the paid basic skill reset for GMs.
pub const SUBORDINATE_A: EventDef =
    event_def(11000232, "Script.M30164000.S11000232", EventKind::Npc, subordinate_a);

/// Grand Master's Subordinate (11000233), Grand Master's Chamber (map 30164000): the same resets as 11000232.
pub const SUBORDINATE_B: EventDef =
    event_def(11000233, "Script.M30164000.S11000233", EventKind::Npc, subordinate_b);

fn subordinate_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(subordinate(ctx, None))
}

fn subordinate_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(subordinate(ctx, Some(SUBORDINATE_2)))
}

/// `mirage_speaker` is the NPC face of the "never learned" line in the paid reset (none: the clicked NPC).
async fn subordinate(ctx: &mut ScriptCtx, mirage_speaker: Option<u32>) -> ScriptResult {
    if gm_level(ctx)? >= 100 {
        let opts = ["Skill mirage", "Skill point reset", "Stat point reset", "Nothing in particular"];
        return match ctx.select(BUSINESS, "", &opts).await? {
            1 => skill_mirage(ctx, mirage_speaker).await,
            2 => reset_skills(ctx, false).await,
            3 => reset_stats(ctx, false).await,
            _ => Ok(()),
        };
    }
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(NDFlags::TalkedToGrandMentor))? {
        return ctx.say(131, "This is the Magic Guild Headquarters$R;Where mages are managed$R;$RWelcome...$R;");
    }
    // the three menus check the flags again in turn, so a reset in one menu can open the next
    if resets(ctx)? == (false, false) {
        match ctx.select(BUSINESS, "", &["Skill point reset", "Stat point reset", "Nothing in particular"]).await? {
            1 => reset_skills(ctx, true).await?,
            2 => reset_stats(ctx, true).await?,
            _ => {}
        }
    }
    if resets(ctx)? == (false, true) && ctx.select(BUSINESS, "", &["Skill point reset", "Nothing in particular"]).await? == 1 {
        reset_skills(ctx, true).await?;
    }
    if resets(ctx)? == (true, false) && ctx.select(BUSINESS, "", &["Stat point reset", "Nothing in particular"]).await? == 1 {
        reset_stats(ctx, true).await?;
    }
    Ok(())
}

/// (skill points reset, stat points reset).
fn resets(ctx: &mut ScriptCtx) -> Result<(bool, bool), ScriptError> {
    ctx.pc_mut(|pc| (pc.c_mask.test_flag(Reset::ResetSkillPoints), pc.c_mask.test_flag(Reset::ResetStatPoints)))
}

fn is_dem(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.race == PcRace::Dem)
}

fn no_skills(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.skills.is_empty() && pc.skills2.is_empty())
}

/// The one-time reset of every basic and expert skill (`once`: false for GMs, who reset without limit).
async fn reset_skills(ctx: &mut ScriptCtx, once: bool) -> ScriptResult {
    if is_dem(ctx)? {
        return Ok(());
    }
    if no_skills(ctx)? {
        return ctx.say(131, NEVER_LEARNED);
    }
    ctx.say(131, "What?$R;$RYou want to delete all your skills and learn them again?$R;")?;
    if ctx.select("Reset skills?", "", &["Reset", "Don't reset"]).await? != 1 {
        return Ok(());
    }
    ctx.say(131, "Resetting skills will cause a lot of trouble$R;Can't be done multiple times.$R;$RAre you sure?$R;")?;
    if ctx.select("Reset skills?", "", &["Reset", "Don't reset"]).await? != 1 {
        return Ok(());
    }
    // security: a parallel run of this dialog may have used the one-time reset during the menus
    let first = ctx.pc_mut(|pc| {
        let used = pc.c_mask.test_flag(Reset::ResetSkillPoints);
        pc.c_mask.set_flag(Reset::ResetSkillPoints, true);
        !used
    })?;
    if once && !first {
        return Ok(());
    }
    ctx.reset_skill(1)?;
    ctx.reset_skill(2)?;
    ctx.say(131, LEND_POWER)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, "Forgot all skills$R;")
}

/// The one-time reset of the stat points (`once`: false for GMs, who reset without limit).
async fn reset_stats(ctx: &mut ScriptCtx, once: bool) -> ScriptResult {
    if is_dem(ctx)? {
        return Ok(());
    }
    ctx.say(131, "What?$R;$RYou want to return to your starting state$R;and reallocate your bonus points?$R;")?;
    if ctx.select("Reset stats?", "", &["Reset", "Don't reset"]).await? != 1 {
        return Ok(());
    }
    ctx.say(131, "Resetting stats will cause a lot of trouble$R;Can't be done multiple times.$R;$RAre you sure?$R;")?;
    if ctx.select("Reset stats?", "", &["Reset", "Don't reset"]).await? != 1 {
        return Ok(());
    }
    // security: a parallel run of this dialog may have used the one-time reset during the menus
    let first = ctx.pc_mut(|pc| {
        let used = pc.c_mask.test_flag(Reset::ResetStatPoints);
        pc.c_mask.set_flag(Reset::ResetStatPoints, true);
        !used
    })?;
    if once && !first {
        return Ok(());
    }
    ctx.reset_status_point()?;
    ctx.say(131, LEND_POWER)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, "Stats restored to initial values$R;")
}

/// The paid basic skill reset: level x 1000 gold.
async fn skill_mirage(ctx: &mut ScriptCtx, speaker: Option<u32>) -> ScriptResult {
    if is_dem(ctx)? {
        return Ok(());
    }
    let level = ctx.pc_mut(|pc| pc.level())?;
    let a = i64::from(level) * 1000;
    if no_skills(ctx)? {
        return match speaker {
            Some(npc) => ctx.say_npc(npc, 131, NEVER_LEARNED),
            None => ctx.say(131, NEVER_LEARNED),
        };
    }
    ctx.say(131, &format!("Then as a usage fee$R;{a} gold$R;is required, all right?$R;"))?;
    if ctx.select("What to do?", "", &["Pay", "Don't pay"]).await? != 1 {
        return Ok(());
    }
    // security: the fee is taken before the reset, in the same step as the gold check
    let paid = ctx.pc_mut(|pc| {
        if pc.gold() < a {
            return false;
        }
        pc.set_gold(pc.gold() - a);
        true
    })?;
    if !paid {
        return ctx.say(131, "You don't have enough money$R;");
    }
    ctx.say(131, LEND_POWER)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.reset_skill(1)?;
    if level == 0 {
        return Ok(());
    }
    ctx.say(131, &format!("Paid {a} gold$R;"))
}

// ---- Headquarters Chamber: Maria (11000385), Pastel Politician (11000386), Morgan Politician (11000387) ----------

const MARIA_ID: u32 = 11000385;
const PASTEL_POLITICIAN_ID: u32 = 11000386;
const MORGAN_POLITICIAN_ID: u32 = 11000387;

/// Maria (11000385), Headquarters Chamber (map 30165000): one line of greeting.
pub const MARIA: EventDef = event_def(11000385, "Script.M30165000.S11000385", EventKind::Npc, maria);

fn maria(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Oh my, lots of guests today!$R;") })
}

/// Morgan Politician (11000387), Headquarters Chamber (map 30165000): an argument over Mr. Mirialia.
pub const MORGAN_POLITICIAN: EventDef =
    event_def(11000387, "Script.M30165000.S11000387", EventKind::Npc, morgan_politician);

fn morgan_politician(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "If Mr. Mirialia could come visit our country$R;we could chat there at our leisure$R;")?;
        ctx.say_npc(PASTEL_POLITICIAN_ID, 131, "What?$R;Mr. Mirialia$R;should come to our country first$R;")?;
        ctx.say_npc(MORGAN_POLITICIAN_ID, 131, "What?$R;")?;
        ctx.say_npc(MARIA_ID, 131, "Please be quiet, you two!$R;")
    })
}

/// Pastel Politician (11000386), Headquarters Chamber (map 30165000): an argument over Mr. Mirialia.
pub const PASTEL_POLITICIAN: EventDef =
    event_def(11000386, "Script.M30165000.S11000386", EventKind::Npc, pastel_politician);

fn pastel_politician(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Mr. Mirialia$R;Will you listen to me$R;")?;
        ctx.say_npc(MORGAN_POLITICIAN_ID, 131, "Look, I came first$R;$RYou should listen to me first$R;")?;
        ctx.say_npc(PASTEL_POLITICIAN_ID, 131, "What?$R;")?;
        ctx.say_npc(MARIA_ID, 131, "Stop fighting!$R;")
    })
}

// ---- Headquarters Hidden Room: Fallen Tania (11000399) ------------------------------------------------------------

const FALLEN_TANIA_ID: u32 = 11000399;
const FLOWER: u32 = 10005300;
const FEEL_BETTER: &str = "...$R;$PSorry$R;I cried for a while, I feel much better now$R;$RIf you can, please come visit again$R;Seeing you cheers me up$R;";

/// Fallen Tania (11000399), Headquarters Hidden Room (map 30165001): takes the flower for the Fallen Tania quest,
/// then sells Tedania clothing by job.
pub const FALLEN_TANIA: EventDef = event_def(11000399, "Script.M30165001.S11000399", EventKind::Npc, fallen_tania);

fn fallen_tania(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (returned, done, flower, told) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(FallenTitantia::GrandMentorSaidReturn),
                c.test_flag(FallenTitantia::QuestDone),
                c.test_flag(FallenTitantia::GaveFlower),
                c.test_flag(FallenTitantia::ToldNeedFlower),
            )
        })?;
        if returned {
            if !done {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(FallenTitantia::QuestDone, true))?;
                ctx.say_npc(FALLEN_TANIA_ID, 131, "Thanks for last time$R;$RAfter talking with the Grand Master,$R;I decided to stay at the headquarters for now.$R;$PRight now I'm doing some work$R;with the group studying light-element magic$R;$RThough some things aren't going so smoothly$R;$PBy the way$R;$RThis is Tedania clothing,$R;would you like to buy some?$R;$PI don't have any use for it anymore,$R;and selling it would give me some money to live on$R;")?;
            }
            ctx.say_npc(FALLEN_TANIA_ID, 131, "Anything you like?$R;")?;
            let shop = match ctx.pc_mut(|pc| pc.job.0)? {
                41..=50 => 120,
                51..=60 => 121,
                61..=70 => 122,
                71..=80 => 123,
                _ => return ctx.say_npc(FALLEN_TANIA_ID, 131, "I have nothing to sell you$R;"),
            };
            return ctx.open_shop_buy(shop).await;
        }
        if flower {
            return ctx.say_npc(FALLEN_TANIA_ID, 131, FEEL_BETTER);
        }
        if ctx.count_item(FLOWER)? >= 1 && told {
            ctx.take_item(FLOWER, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(FallenTitantia::GaveFlower, true))?;
            ctx.say_npc(FALLEN_TANIA_ID, 131, "How beautiful$R;$RLike the flowers that bloom in Tedania$R;$P...$R;$PThank you$R;You're trying to comfort me, aren't you$R;$PI loved someone I shouldn't have$R;and was driven out of Tedania$R;$REven so, I want to love bravely$R;I can't go against my feelings$R;$POn the day I was exiled$R;I made up my mind, I'd never regret it!$R;$PI'm too weak$R;The longer I'm gone,$R;the more I miss home...$R;$P...$R;$PI want to return to Tedania$R;Sob... sob......$R;")?;
            ctx.wait(1000)?;
            ctx.fade(1, 0)?;
            ctx.wait(4000)?;
            ctx.fade(0, 0)?;
            ctx.wait(1000)?;
            return ctx.say_npc(FALLEN_TANIA_ID, 131, FEEL_BETTER);
        }
        ctx.say_npc(FALLEN_TANIA_ID, 131, "...$R;$PI was exiled here from Tedania$R;I committed an unspeakable taboo$R;$PI'm fallen$R;Please don't come near me$R;")?;
        ctx.warp(30163000, 12, 4)
    })
}

// ---- Northern Appraisal Shops: Appraisers (11000247, 11000215), Item Refiners (11000246, 11000214) ---------------

/// Appraiser (11000247), Northern Appraisal Shop (map 30011001): first-talk introduction, then item appraisal.
pub const APPRAISER_1: EventDef = event_def(
    11000247,
    "Script.M30011001.S11000247",
    EventKind::Npc,
    crate::eastern_cape_house_1::APPRAISER.on_event,
);

/// Item Refiner (11000246), Northern Appraisal Shop (map 30011001): hair tonic tutorial, treasure boxes, synthesis
/// and the repair toolbox shop.
pub const ITEM_REFINER_1: EventDef = event_def(
    11000246,
    "Script.M30011001.S11000246",
    EventKind::Npc,
    crate::eastern_cape_house_1::ITEM_REFINER.on_event,
);

/// Appraiser (11000215), Northern Appraisal Shop (map 30011002): first-talk introduction, then item appraisal.
pub const APPRAISER_2: EventDef = event_def(
    11000215,
    "Script.M30011002.S11000215",
    EventKind::Npc,
    crate::eastern_cape_house_1::APPRAISER.on_event,
);

/// Item Refiner (11000214), Northern Appraisal Shop (map 30011002): hair tonic tutorial, treasure boxes, synthesis
/// and the repair toolbox shop.
pub const ITEM_REFINER_2: EventDef = event_def(
    11000214,
    "Script.M30011002.S11000214",
    EventKind::Npc,
    crate::eastern_cape_house_1::ITEM_REFINER.on_event,
);

// ---- Northern Tavern: Ballerina's Brother (11000248), Rokuhime (11000381) -----------------------------------------

const VALERIA_BROTHER: &str = "Valeria's Brother";

/// Ballerina's Brother (11000248), Northern Tavern (map 30010001): the Halloween gift, shop and quest counter.
pub const BALLERINA_BROTHER: EventDef = EventDef {
    texts: QuestTexts {
        transport_dest: "Something for me?$R;Oh! This is...$R;$PThank you$R;I'll treasure it$R;",
        transport_source: "You're going to deliver this for me?$R;Then I'll leave it to you$R;",
        not_enough_quest_point: "Oh dear, you have 0 quest points left$R;Come back next time$R;",
        least_quest_point: 1,
        quest_failed: "Failed?$R;$RWhat a shame$R;Be sure to succeed next time$R;",
        already_has_quest: "How's the quest going?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RCome back when the quest is done;",
        got_transport_quest: "Yeah, the items are pretty heavy$R;so if you can't deliver them in one go$R;feel free to deliver them in batches!;",
        quest_completed: "Good work$R;$RThe quest succeeded $RHere, take your reward!;",
        transport: "Oh ho... You collected them all?;",
        quest_canceled: "Hmm... I believe you can do it$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... But for you$R;this might be too easy$R;$RThat's okay, right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000248, "Script.M30010001.S11000248", EventKind::Npc, ballerina_brother)
};

fn ballerina_brother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::TalkedToBaby))? {
            halloween(ctx)?;
        }
        match ctx.select("Welcome to Tavern Branch 1!", "", &["Buy", "Sell", "Quest Counter", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(4).await,
            2 => ctx.open_shop_sell(4).await,
            3 => {
                if !nd(ctx, NDFlags::TalkedToBallerinaBrother)? {
                    ctx.say(111, "Want to take on a quest?$R;$RThe tavern offers all kinds of quests$R;regardless of your job or experience$R;$PSome are difficult, so choose carefully$R;")?;
                    return set_nd(ctx, NDFlags::TalkedToBallerinaBrother);
                }
                ctx.handle_quest(6).await
            }
            4 => ctx.say(111, "Come again$R;"),
            _ => Ok(()),
        }
    })
}

/// The Halloween errand: one Handmade Sandwich (female PC) or Bouquet of Roses (male PC), guarded by the
/// `Wsj::TalkedToBaby` flag it clears.
fn halloween(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.gender)? != PcGender::Male {
        ctx.say_t(111, "Yes!?$R;$RYou want me to make something$R;to trick a man!?$R;$PWomen are scary......$R;$RNo no, I won't say anything.$R;I'll just make whatever you want.$R;", VALERIA_BROTHER)?;
        ctx.say_t(111, "Here you go.$R;", VALERIA_BROTHER)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "Got 'Handmade Sandwich'!$R;", " ")?;
        // gift: the Halloween errand item, once, guarded by `Wsj::TalkedToBaby` cleared in the same step
        ctx.give_item(10043303, 1, 0, 0)?;
    } else {
        ctx.say_t(111, "A 'Bouquet of Roses'!?$R;$PHow do you know about$R;my top secret?$R;$PWell, whatever.$R;$RYou've got someone you want to woo, right?$R;I'm the best charmer in town!$R;With my technique it'll work out!$R;", VALERIA_BROTHER)?;
        ctx.say_t(111, "Women are weak to sweet words and flowers!$R;", VALERIA_BROTHER)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "Got 'Bouquet of Roses'!$R;", " ")?;
        // gift: the Halloween errand item, once, guarded by `Wsj::TalkedToBaby` cleared in the same step
        ctx.give_item(10005581, 1, 0, 0)?;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Wsj::TalkedToBaby, false))
}

/// Rokuhime (11000381), Northern Tavern (map 30010001): the party hunting quest counter.
pub const ROKUHIME: EventDef = bases::rokuhime(11000381, "Script.M30010001.S11000381");

pub static EVENTS: &[EventDef] = &[
    GRAND_MASTER,
    SUBORDINATE_A,
    SUBORDINATE_B,
    MARIA,
    MORGAN_POLITICIAN,
    PASTEL_POLITICIAN,
    FALLEN_TANIA,
    APPRAISER_1,
    ITEM_REFINER_1,
    APPRAISER_2,
    ITEM_REFINER_2,
    BALLERINA_BROTHER,
    ROKUHIME,
];
