//! Breeder (Tamer) job quest: the guild receptionists, the interview room, the second exam venue and the guild
//! portals.

use std::time::{SystemTime, UNIX_EPOCH};

use futures::future::BoxFuture;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::Jjxs;

/// The exam mount pet, Dark Dragon (Event).
pub const MOUNT_PET: u32 = 10052310;
/// Breeder Brooch.
pub const BREEDER_BROOCH: u32 = 50057300;
/// Char string var holding the exam start time (unix seconds).
pub const EXAM_TIME: &str = "TIME";
/// Char string var set while the exam mount pet is out and not yet handed back.
pub const PET_OUT: &str = "BREEDER_PET";
/// The exam time limit in seconds.
const EXAM_LIMIT_S: u64 = 240;

const MASTER: &str = "Breeder Guild Master";
const RECEPTION: &str = "Breeder Guild Receptionist";
const MEMBER: &str = "Breeder Guild Member";
const MASTER_ID: u32 = 11001371;
const ION_GUILD: u32 = 11001369;
const ARC_GUILD: u32 = 11001370;
const ION_ROOM: u32 = 11001372;
const ARC_ROOM: u32 = 11001373;
const NO_ENTRY: &str = "From here on, no unauthorized$R;personnel are allowed.....$R;";
const EXPLAIN_BEGIN: &str = "Then let me begin the explanation.$R;";
const EXPLAIN_JOB: &str = "First, regarding the Breeder profession,$R;this job specializes in pet$R;raising.$R;$PIts basic abilities are like an upgraded$R;version of the Backpacker class.$R;There are also mount pets exclusive$R;to Breeders.$R;$RThose will be explained in detail$R;after you change your job to$R;Breeder.$R;";
const EXPLAIN_JOINT: &str = "Next, let me explain about$R;the Job Joint system.$R;$RThis is a revolutionary class change system$R;that allows even those who've already changed$R;to other classes to become a Breeder,$R;as long as the requirements are met.$R;$PThe reason this is possible is because$R;the Breeder Guild is a private guild.$R;$PBy the way, skills are automatically$R;learned upon reaching the corresponding$R;level.$R;";
const GO_INTERVIEW: &str = "Lastly, we'll interview you to see$R;if you're worthy of becoming a Breeder.$R;Please wait a moment in the back-right room.$R;";
const HMM: &str = "......I see.$R;$P......$R;............hmm.$R;";

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// True when the PC wears the exam mount pet.
fn wears_mount(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == MOUNT_PET))
}

// ---- Second Exam Venue (20070104) -------------------------------------------------------------------------------

/// Breeder Guild Master (11001380), Second Exam Venue (map 20070104): takes the mount pet back and hands out the
/// Breeder Brooch when the second exam ends in time.
pub const EXAM_MASTER: EventDef = event_def(11001380, "Script.M20070104.S11001380", EventKind::Npc, exam_master);

fn exam_master(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let had = ctx.count_item(MOUNT_PET)? > 0;
        if !had && ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id != MOUNT_PET))? {
            return ctx.warp(30130001, 3, 2);
        }
        if wears_mount(ctx)? {
            ctx.take_equipment(EquipSlot::Pet)?;
            // security: the exam mount pet is back, so a new one may be issued
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
        }
        if ctx.count_item(MOUNT_PET)? > 0 {
            ctx.take_item(MOUNT_PET, 1)?;
            // security: the exam mount pet is back, so a new one may be issued
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
        }
        let (started, time) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(Jjxs::SecondTestStarted), pc.c_str[EXAM_TIME].clone()))?;
        if started {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Jjxs::SecondTestStarted, false))?;
            let in_time = time.parse::<u64>().is_ok_and(|t| t + EXAM_LIMIT_S > unix_now());
            // security: the brooch needs the mount pet handed back, not only the started flag and the clock
            if in_time && had {
                ctx.say_t(131, "Well done, the exam is now over.$R;You've passed. Good work.$R;", MASTER)?;
                ctx.play_sound(2040, false, 100, 50)?;
                if ctx.count_item(MOUNT_PET)? > 0 {
                    ctx.take_item(MOUNT_PET, 1)?;
                }
                ctx.say_npc_t(0, 131, "Handed over the package.$R;", " ")?;
                ctx.say_t(131, "Now, here is the brooch that$R;proves you are a Breeder.$R;", MASTER)?;
                // gift: exam reward, guarded by the second-exam flag cleared above and the brooch flag set below
                ctx.give_item(BREEDER_BROOCH, 1, 0, 0)?;
                ctx.say_npc_t(0, 131, "Obtained the 'Breeder Brooch'!$R;", " ")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Jjxs::GotBreederBrooch, true))?;
                ctx.say_t(131, "By wearing this brooch,$R;you'll be able to demonstrate your$R;abilities as a Breeder anytime.$R;$RFrom now on, enjoy your$R;wonderful days with your pets!$R;", MASTER)?;
                ctx.say_t(131, "Hm? The uniform? Well, you can$R;buy it at the front desk if you want.$R;$PEh? Why don't we just give it to you?$R;The Breeder Guild operates$R;thanks to the funds you all spend$R;buying our uniforms.$R;$PFor the future development of$R;the Breeder Guild, please buy one!$R;", MASTER)?;
            } else {
                ctx.say_t(131, "Too bad...$R;", "Flam")?;
            }
        }
        ctx.warp(30130001, 3, 2)
    })
}

/// Dark Drago (11001383), Second Exam Venue (map 20070104): growls.
pub const DARK_DRAGO_GROWL: EventDef = event_def(11001383, "Script.M20070104.S11001383", EventKind::Npc, dark_drago_growl);

fn dark_drago_growl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Graah!$R;", "Dark Drago") })
}

/// Dark Drago (11001384), Second Exam Venue (map 20070104): a stern look.
pub const DARK_DRAGO_STERN: EventDef = event_def(11001384, "Script.M20070104.S11001384", EventKind::Npc, dark_drago_stern);

fn dark_drago_stern(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;", "Dark Drago")?;
        ctx.say_npc_t(0, 131, "Drago has a stern look on its face$R;", " ")
    })
}

/// Ion (11001381), Second Exam Venue (map 20070104): relieved after passing.
pub const ION_EXAM: EventDef = event_def(11001381, "Script.M20070104.S11001381", EventKind::Npc, ion_exam);

fn ion_exam(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hey, that was a bit tough this time$R;but I'm glad we passed.$R;$RAlmost ran out of time...$R;what a close call.$R;", "Ion")
    })
}

/// Wall (12002085), Second Exam Venue (map 20070104): an invisible wall.
pub const WALL: EventDef = event_def(12002085, "Script.M20070104.S12002085", EventKind::Npc, wall);

fn wall(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.show_effect(9571)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 0, "......??$R;There seems to be an invisible wall...$R;$R...looks like I can't pass through.$R;", "")
    })
}

// ---- Breeder Guild (30130001) -----------------------------------------------------------------------------------

/// Breeder Guild Member (11001392), Breeder Guild (map 30130001): guards the back rooms.
pub const GUILD_MEMBER_FRONT: EventDef = event_def(11001392, "Script.M30130001.S11001392", EventKind::Npc, guild_member_front);

fn guild_member_front(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11001391, 131, NO_ENTRY, MEMBER) })
}

/// Breeder Guild Reception (11001374), Breeder Guild (map 30130001): starts the two exams, hands out the mount pet,
/// sells the uniform and runs the quest counter.
pub const EXAM_RECEPTION: EventDef = EventDef {
    texts: QuestTexts {
        already_has_quest: "You can also cancel from$Rthe selection window that appears next!$R;",
        got_normal_quest: "Then please take care of it!$R;$ROnce the quest is successfully completed,$R;please come and report at the$R;quest counter!$R;",
        got_transport_quest: "Umm, if the items are too heavy and$R;you can't deliver them all at once,$R;please deliver them in multiple trips!$R;",
        quest_completed: "Thank you for your hard work.$R;The quest was successful!$R;",
        transport: "",
        quest_canceled: "What a shame......$R;",
        quest_failed: "It failed?$R;$R......What a shame.$R;Please try harder next time!$R;",
        least_quest_point: 0,
        ..QuestTexts::DEFAULT
    },
    ..event_def(11001374, "Script.M30130001.S11001374", EventKind::Npc, exam_reception)
};

fn exam_reception(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Jjxs::*;
        let held = ctx.count_item(MOUNT_PET)?;
        let (first, first_done, second, brooch, interview_passed, name) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(FirstTestStarted),
                m.test_flag(FirstTestPassed),
                m.test_flag(SecondTestStarted),
                m.test_flag(GotBreederBrooch),
                m.test_flag(InterviewPassed),
                pc.name.clone(),
            )
        })?;
        if held == 0 && ((first && !first_done) || (second && !brooch)) {
            // security: one exam mount pet is out at a time until it is handed back
            if !ctx.pc_mut(|pc| pc.c_str[PET_OUT].is_empty())? {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = "1".to_string())?;
            // gift: the exam mount pet, only while an exam runs and none is held or worn
            return ctx.give_item(MOUNT_PET, 1, 0, 0);
        }
        if brooch {
            ctx.say_t(131, &format!("Welcome to the Breeder Guild.$R;$RHow can we help you today?$R;{name} sir/madam$R;"), RECEPTION)?;
            match ctx.select("How may I help you?", "", &["Nothing in particular", "Buy uniform", "About the brooch"]).await? {
                2 => return ctx.open_shop_buy(287).await,
                3 => {
                    return ctx.say_t(131, "If you happen to lose or damage it,$R;you'll have to pay an appropriate$R;fee to replace it.$R;", RECEPTION);
                }
                _ => {}
            }
        } else if first_done {
            ctx.say_t(131, "Now I'll explain the final$R;second exam.$R;$PThe contents are the same as before:$R;ride the mount pet and head to the$R;destination where the examiner is,$R;all within the time limit.$R;We'll provide the mount pet,$R;so don't worry.$R;", RECEPTION)?;
            let now = unix_now().to_string();
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(SecondTestStarted, true);
                pc.c_str[EXAM_TIME] = now;
            })?;
            ctx.say_t(131, "Make sure to reach the examiner$R;while mounted.......$R;$PAnd absolutely no running off$R;with the mount pet.$R;$RIf you do something bad,$R;we'll find out right away, you know?$R;$POkay then, I'll hand over the$R;mount pet now. After that,$R;please proceed to the back-left room.$R;", RECEPTION)?;
        } else if interview_passed {
            ctx.say_t(131, "Congratulations on passing the interview.$R;", RECEPTION)?;
            ctx.say_t(131, "Now I'll explain the$R;second exam.$R;$PThe contents: ride the mount pet and$R;head to the destination where the examiner$R;is, all within the time limit.$R;We'll provide the mount pet,$R;so don't worry.$R;", RECEPTION)?;
            ctx.say_t(131, "By the way, you don't have to take$R;this second exam right now.$R;What would you like to do?$R;", RECEPTION)?;
            if ctx.select("What would you like to do?", "", &["Continue now", "Maybe another time"]).await? == 1 {
                ctx.say_t(131, "Due to the nature of the exam,$R;we'll need to make this your save point.$R;Is that okay?$R;", RECEPTION)?;
                if ctx.select("Set the save point here?", "", &["No", "Understood"]).await? == 2 {
                    ctx.say_npc_t(0, 131, "Set the save point to$R;'Breeder Guild'.$R;", " ")?;
                    ctx.set_home_point(30130001, 7, 6)?;
                    ctx.say_t(131, "Then please apply for the$R;exam.$R;", RECEPTION)?;
                    let now = unix_now().to_string();
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(FirstTestStarted, true);
                        pc.c_str[EXAM_TIME] = now;
                    })?;
                    ctx.say_t(131, "Make sure to reach the examiner$R;while mounted....$R;$PAnd absolutely no running off$R;with the mount pet.$R;$RIf you do something bad,$R;we'll find out right away, you know?$R;$POkay then, I'll hand over the$R;mount pet now. After that,$R;please proceed to the back-left room.$R;", RECEPTION)?;
                }
            }
        }
        Ok(())
    })
}

// ---- Breeder Guild (30130002) -----------------------------------------------------------------------------------

/// Arc (11001370), Breeder Guild (map 30130002): wants the uniform.
pub const ARC_GUILD_EVENT: EventDef = event_def(ARC_GUILD, "Script.M30130002.S11001370", EventKind::Npc, arc_guild);

fn arc_guild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Argh, I can't wait to wear that uniform too!$R;", "Arc")?;
        ctx.say_npc_t(ION_GUILD, 131, "If you pass the exam, they'll$R;give you one, won't they?$R;$RAssuming you pass, that is.$R;", "Ion")?;
        ctx.say_t(131, "How rude of you!$R;", "Arc")
    })
}

/// Breeder Guild Member (11001391), Breeder Guild (map 30130002): leads a waiting applicant to the interview room.
pub const GUILD_MEMBER_BACK: EventDef = event_def(11001391, "Script.M30130002.S11001391", EventKind::Npc, guild_member_back);

fn guild_member_back(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (pending, passed) = ctx.pc_mut(|pc| {
            (pc.c_mask.test_flag(Jjxs::InterviewPending), pc.c_mask.test_flag(Jjxs::InterviewPassed))
        })?;
        if ctx.possessioned_count()? == 0 && pending && !passed {
            ctx.say_t(131, "Please come this way, this is$R;the interview room......$R;", MEMBER)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Jjxs::InterviewPending, false))?;
            return ctx.warp(50057000, 5, 4);
        }
        ctx.say_t(131, NO_ENTRY, MEMBER)
    })
}

/// Breeder Guild Reception (11001367), Breeder Guild (map 30130002): explains the Breeder job and sends applicants
/// to the interview.
pub const GUILD_RECEPTION: EventDef = event_def(11001367, "Script.M30130002.S11001367", EventKind::Npc, guild_reception);

fn guild_reception(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (pending, failed, eligible) = ctx.pc_mut(|pc| {
            let j = pc.job;
            (
                pc.c_mask.test_flag(Jjxs::InterviewPending),
                pc.c_mask.test_flag(Jjxs::InterviewFailed),
                (j == pc.job_basic() && pc.job_level1() > 29)
                    || (j == pc.job_2x() && pc.job_level2x() > 29)
                    || (j == pc.job_2t() && pc.job_level2t() > 29),
            )
        })?;
        if pending {
            return ctx.say_t(131, GO_INTERVIEW, RECEPTION);
        } else if failed {
            ctx.say_t(131, "Welcome to the Breeder Guild.$R;How can we help you?$R;", RECEPTION)?;
            match ctx
                .select("Do you have any questions?", "", &["No, nothing in particular", "Explain about Breeders", "Let me retake the interview!"])
                .await?
            {
                2 => {
                    ctx.say_t(131, EXPLAIN_BEGIN, RECEPTION)?;
                    ctx.say_t(131, EXPLAIN_JOB, RECEPTION)?;
                    ctx.say_t(131, EXPLAIN_JOINT, RECEPTION)?;
                }
                3 => {
                    ctx.say_t(131, "So you failed the interview......$R;$RThen please proceed to$R;the back-right room.$R;", RECEPTION)?;
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Jjxs::InterviewFailed, false);
                        pc.c_mask.set_flag(Jjxs::AnsweredCorrectly, false);
                        pc.c_mask.set_flag(Jjxs::InterviewPending, true);
                    })?;
                }
                _ => {}
            }
            return Ok(());
        } else if eligible {
            ctx.say_t(131, "Welcome to the Breeder Guild.$R;Are you here to change your job?$R;", RECEPTION)?;
            if ctx.select("Are you here to change jobs?", "", &["Yes, that's right!", "No, I'm not"]).await? == 1 {
                return explain(ctx).await;
            }
        }
        ctx.say_t(131, "Can I help you?$R;", RECEPTION)
    })
}

/// The job explanation, repeated until the applicant has no more questions; then the interview is booked.
async fn explain(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        ctx.say_t(131, EXPLAIN_BEGIN, RECEPTION)?;
        ctx.say_t(131, EXPLAIN_JOB, RECEPTION)?;
        ctx.say_t(131, EXPLAIN_JOINT, RECEPTION)?;
        ctx.say_t(131, "That concludes the explanation.$R;Do you have any questions?$R;", RECEPTION)?;
        if ctx.select("Do you have any questions?", "", &["No, nothing in particular", "Please explain again"]).await? == 1 {
            ctx.say_t(131, GO_INTERVIEW, RECEPTION)?;
            return ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(Jjxs::Started, true);
                pc.c_mask.set_flag(Jjxs::InterviewPending, true);
            });
        }
    }
}

/// Flam (11001368), Breeder Guild (map 30130002): the examiner greets the applicants.
pub const FLAM_GUILD: EventDef = event_def(11001368, "Script.M30130002.S11001368", EventKind::Npc, flam_guild);

fn flam_guild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "So you two are finally ready$R;to take the exam?$R;", "Flam")?;
        ctx.say_npc_t(ION_GUILD, 131, "Well, yeah. I figured it was about$R;time we got our act together.$R;", "Ion")?;
        ctx.say_npc_t(ARC_GUILD, 133, "With my beloved Sis Flam as the examiner,$R;my motivation is sky-high!$R;", "Arc")
    })
}

/// Ion (11001369), Breeder Guild (map 30130002): asks Arc why he wants to be a Breeder.
pub const ION_GUILD_EVENT: EventDef = event_def(ION_GUILD, "Script.M30130002.S11001369", EventKind::Npc, ion_guild);

fn ion_guild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Arc, why did you decide$R;to become a Breeder?$R;", "Ion")?;
        ctx.say_npc_t(ARC_GUILD, 131, "Walking around with a pet,$R;girls coming over because of the pet,$R;heartwarming.$R;$RWhat else could there be?$R;$PYou're probably$R;in it for similar reasons, aren't you?$R;", "Arc")?;
        ctx.say_t(131, "You can do all that without$R;becoming a Breeder, you know.$R;", "Ion")?;
        ctx.say_npc_t(ARC_GUILD, 131, "Idiot.$R;The point is being a Breeder.$R;That's where the meaning is.$R;Plus the uniform is cool.$R;", "Arc")?;
        ctx.say_npc_t(11001368, 131, "What an impure guy.$R;", "Flam")?;
        ctx.say_t(131, "I think about it sometimes,$R;but you're really something.$R;", "Ion")?;
        ctx.say_npc_t(ARC_GUILD, 131, "Thank you very much!$R;", "Arc")
    })
}

// ---- Interview Room (50057000) ----------------------------------------------------------------------------------

/// Arc (11001373), Interview Room (map 50057000): starts the Breeder interview.
pub const ARC_INTERVIEW: EventDef = event_def(ARC_ROOM, "Script.M50057000.S11001373", EventKind::Npc, interview);

/// Breeder Guild Master (11001371), Interview Room (map 50057000): the Breeder interview.
pub const MASTER_INTERVIEW: EventDef = event_def(MASTER_ID, "Script.M50057000.S11001371", EventKind::Npc, interview);

/// Ion (11001372), Interview Room (map 50057000): starts the Breeder interview.
pub const ION_INTERVIEW: EventDef = event_def(ION_ROOM, "Script.M50057000.S11001372", EventKind::Npc, interview);

fn set(ctx: &mut ScriptCtx, f: Jjxs, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, on))
}

/// Seven questions: passing needs "Love!" first and "To fight together" fourth; the last answer alone sets the fail
/// flag.
fn interview(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "I am the master of the Breeder Guild.$R;We will now begin your interview.$R;Feel free to answer with whatever$R;comes to your mind.$R;$PI'll ask you a few questions.$R;Based on your answers, I'll select$R;those who can move on to the next stage.$R;", MASTER)?;
        ctx.say_npc_t(ION_GUILD, 131, "Understood.$R;", "Ion")?;
        ctx.say_npc_t(ARC_GUILD, 131, "Got it~!$R;", "Arc")?;
        ctx.say_t(131, "Hmm, then let's begin......$R;$RWhat is the most important thing$R;in the relationship between a pet and its owner?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "Yes! I think it's an absolute master-servant relationship!$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "I'd say a relationship of trust.$R;", "Ion")?;
        if ctx.select("What is the most important thing?", "", &["Hierarchy?", "Love!", "As long as they listen, nothing else matters"]).await? == 2 {
            set(ctx, Jjxs::AnsweredCorrectly, true)?;
        }

        ctx.say_t(131, "Are you currently raising a pet?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "I'm not! But someday I will!$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "I used to in the past.$R;", "Ion")?;
        ctx.select("Are you raising one?", "", &["I am", "I am not"]).await?;

        ctx.say_t(131, "Has having a pet brought$R;any changes that you can think of?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "I don't have one, so I don't know!$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "Raising one was fun.$R;", "Ion")?;
        if ctx.select("What changes have you noticed?", "", &["Battles became easier", "It costs money!", "Every day is fun"]).await? == 2 {
            set(ctx, Jjxs::InterviewFailed, true)?;
        }

        ctx.say_t(131, "Why did you decide to raise a pet?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "I told you I don't have one!$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "I wanted to adventure together.$R;", "Ion")?;
        if ctx.select("Why did you want to raise one?", "", &["Loneliness", "To fight together", "Just on a whim"]).await? != 2 {
            set(ctx, Jjxs::AnsweredCorrectly, false)?;
        }

        ctx.say_t(131, "Do you take diligent care of your pet?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "If I had one, I would.$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "I used to, more or less.$R;", "Ion")?;
        ctx.select("Do you take care of it?", "", &["It's a hassle", "Every day", "More or less"]).await?;

        ctx.say_t(131, "What do you seek from a pet?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "Give me love!$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "H-healing, I guess.$R;", "Ion")?;
        ctx.select("What do you seek from a pet?", "", &["Functionality...?", "Whether it's useful or not", "Just being by my side is enough"]).await?;

        ctx.say_t(131, "Why do you want to become a Breeder?$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "I heard you can become one easily.$R;Also, the uniform looks cool.$R;", "Arc")?;
        ctx.say_npc_t(ION_ROOM, 131, "Because I want to raise pets again.$R;", "Ion")?;
        match ctx
            .select("What is your reason?", "", &["To grow closer to my pet!", "Because I heard anyone can become one......", "To raise the strongest pet!"])
            .await?
        {
            1 | 3 => set(ctx, Jjxs::InterviewFailed, false)?,
            2 => set(ctx, Jjxs::InterviewFailed, true)?,
            _ => return Ok(()),
        }
        interview_result(ctx).await
    })
}

async fn interview_result(ctx: &mut ScriptCtx) -> ScriptResult {
    let (failed, correct) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(Jjxs::InterviewFailed), pc.c_mask.test_flag(Jjxs::AnsweredCorrectly)))?;
    if failed {
        ctx.say_t(131, HMM, MASTER)?;
        ctx.say_t(131, "I don't think this profession$R;really suits you.$R;", MASTER)?;
        ctx.say_t(131, "Especially you in the middle.$R;That's harsh.$R;", MASTER)?;
        ctx.say_npc_t(ARC_ROOM, 131, "What did you say!?$R;", "Arc")?;
        set(ctx, Jjxs::InterviewFailed, true)?;
        return ctx.warp(30130002, 10, 3);
    }
    if correct {
        ctx.say_npc_t(MASTER_ID, 131, "You seem to have the talent.$R;Let's move on to the next test.$R;$PFor the details of the next test,$R;please ask the receptionist outside.$R;$RI'll be waiting at the final exam.$R;", MASTER)?;
        set(ctx, Jjxs::InterviewPassed, true)?;
        return ctx.warp(30130001, 11, 3);
    }
    ctx.say_npc_t(MASTER_ID, 131, HMM, MASTER)?;
    ctx.say_npc_t(MASTER_ID, 131, "You're just a step short.$R;Come back and try again.$R;", MASTER)?;
    set(ctx, Jjxs::InterviewFailed, true)?;
    ctx.warp(30130002, 11, 3)
}

// ---- Guild portals --------------------------------------------------------------------------------------------

/// Breeder Guild door (10001511): into the guild; applicants who passed the interview enter the exam floor.
pub const GUILD_DOOR: EventDef = event_def(10001511, "Script.P10001511", EventKind::Npc, guild_door);

fn guild_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.possessioned_count()? != 0 {
            ctx.say(131, "Please dismiss your possession before entering!$R")?;
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Jjxs::InterviewPassed))? {
            return ctx.warp(30130001, 7, 10);
        }
        ctx.warp(30130002, 7, 10)
    })
}

/// Breeder Guild exit (10001512): takes the exam mount pet back and leaves to map 10057000.
pub const GUILD_EXIT: EventDef = event_def(10001512, "Script.P10001512", EventKind::Npc, guild_exit);

fn guild_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if wears_mount(ctx)? {
            ctx.take_equipment(EquipSlot::Pet)?;
            // security: the exam mount pet is back, so a new one may be issued
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
        }
        if ctx.count_item(MOUNT_PET)? > 0 {
            ctx.take_item(MOUNT_PET, 1)?;
            // security: the exam mount pet is back, so a new one may be issued
            ctx.pc_mut(|pc| pc.c_str[PET_OUT] = String::new())?;
        }
        ctx.warp(10057000, 41, 153)
    })
}

/// Exam venue exit (10001514): back to the Breeder Guild (map 30130001).
pub const EXAM_EXIT_A: EventDef = event_def(10001514, "Script.P10001514", EventKind::Npc, back_to_guild);

/// Exam venue exit (10001515): back to the Breeder Guild (map 30130001).
pub const EXAM_EXIT_B: EventDef = event_def(10001515, "Script.P10001515", EventKind::Npc, back_to_guild);

fn back_to_guild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(30130001, 3, 2) })
}

/// Exam room door (10001517): into the running exam's venue (map 20070103 or 20070104).
pub const EXAM_DOOR: EventDef = event_def(10001517, "Script.P10001517", EventKind::Npc, exam_door);

fn exam_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.possessioned_count()? != 0 {
            return Ok(());
        }
        let (first, first_done, second, brooch) = ctx.pc_mut(|pc| {
            let m = &pc.c_mask;
            (
                m.test_flag(Jjxs::FirstTestStarted),
                m.test_flag(Jjxs::FirstTestPassed),
                m.test_flag(Jjxs::SecondTestStarted),
                m.test_flag(Jjxs::GotBreederBrooch),
            )
        })?;
        if second && !brooch {
            return ctx.warp(20070104, 22, 86);
        } else if first && !first_done {
            ctx.warp(20070103, 23, 86)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    EXAM_MASTER,
    DARK_DRAGO_GROWL,
    DARK_DRAGO_STERN,
    ION_EXAM,
    WALL,
    GUILD_MEMBER_FRONT,
    EXAM_RECEPTION,
    ARC_GUILD_EVENT,
    GUILD_MEMBER_BACK,
    GUILD_RECEPTION,
    FLAM_GUILD,
    ION_GUILD_EVENT,
    ARC_INTERVIEW,
    MASTER_INTERVIEW,
    ION_INTERVIEW,
    GUILD_DOOR,
    GUILD_EXIT,
    EXAM_EXIT_A,
    EXAM_EXIT_B,
    EXAM_DOOR,
];
