//! Guild Palace 3F, Magic Guild: the headmaster with the Wizard and Shaman job changes and the Elementer and Warlock
//! advancements.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Job2X_05, Job2X_06, JobBasic_06, JobBasic05};

const HEAD: &str = "Magic Headmaster";
pub const OPAL_PENDANT: u32 = 50050800;
pub const SPIRIT_MAGATAMA: u32 = 50052400;

const INTRO_OPTIONS: [&str; 6] = [
    "I want to become a 'Wizard'!",
    "What kind of job is a 'Wizard'?",
    "I want to become a 'Shaman'!",
    "What kind of job is a 'Shaman'?!",
    "Quest desk",
    "Nothing",
];
const ELEMENTS: [&str; 4] = ["Fire", "Water", "Earth", "Wind"];
const WANT_MORE: &str = "Want to hear more?";
const MORE_OPTIONS: [&str; 2] = ["Yes please", "No thanks"];
const BRAND_ELEMENTER: &str =
    "Then I'll brand you with the$R;'Elementer Crest' that symbolizes the Elementer$R;";
const DEFENSE_TOO_HIGH: &str = "Defense too high makes etching impossible$R;Please change into lighter clothes and come back.$R;";
const ELEMENTER_ETCHED: &str = "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Elementer.'$R;";
const ELEMENTER_CHANGED: &str = "You've changed jobs to 'Elementer.'$R;";
const CHANGE_MIND: &str = "Is that so?$R;If you change your mind, come find me again.$R;";
const SHAMAN_PITCH: &str = "Ha ha, you want to become a 'Shaman'?$R;$RTo become a Shaman,$R;you must first understand 'Elemental Magic.'$R;$PIt would be best if I could call her,$R;but I'm too busy as the Master.$R;$PIn the 'Downtown' of 'Acropolis'$R;there's someone well versed in 'Elemental Magic.'$R;$RShe's far more skilled than I am!$R;$PHer name is 'Sherry.'$R;$RShe's a beautiful and mysterious girl,$R;if I were ten years younger I'd court her.$R;$PGo to her to learn 'Elemental Magic.'$R;$P...Be sure to send her my regards.$R;";
const WRONG_ANSWER: &str =
    "...$R;$PLooks like you don't quite understand yet?$R;Go listen one more time!$R;";
const GIVING_UP: &str = "What? Giving up?$R;";
const CREST_ON_SKIN: &str =
    "The crest is etched onto skin,$R;so please remove your equipment first.$R;";
const GIFT_LATER: &str = "Put your gear back on, then come talk to me.$R;I have a small gift for you!$R;$RSort out your inventory first, then come find me.$R;";
const GEAR_ON_FIRST: &str = "Put your gear on first, then come talk to me.$R;";

/// Whether the PC wears no equipment at all.
fn naked(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))
}

/// Magic Headmaster (11000019), Magic Guild (map 30044000): the Wizard and Shaman job changes, the quest desk, the
/// Norsen permit shop and the Elementer and Warlock advancements.
pub const MAGIC_HEADMASTER: EventDef = event_def(
    11000019,
    "Script.M30044000.S11000019",
    EventKind::Npc,
    magic_headmaster,
);

fn magic_headmaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_06::DefenseTooHigh))? {
            ctx.say(131, BRAND_ELEMENTER)?;
            if naked(ctx)? {
                return elementer_change(ctx, ELEMENTER_ETCHED, ELEMENTER_CHANGED).await;
            }
            return ctx.say(131, DEFENSE_TOO_HIGH);
        }
        ctx.say_t(131, "Welcome!!$R;$RThis is the Magic Guild.$R;", HEAD)?;
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_06::AllAnswersCorrect))? {
            match ctx
                .select(
                    "Change job to 'Elementer'?",
                    "",
                    &["Become an Elementer", "Forget it"],
                )
                .await?
            {
                1 => {
                    ctx.say(131, BRAND_ELEMENTER)?;
                    if naked(ctx)? {
                        return elementer_change(ctx, ELEMENTER_ETCHED, ELEMENTER_CHANGED).await;
                    }
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::DefenseTooHigh, true))?;
                    ctx.say(131, DEFENSE_TOO_HIGH)?;
                }
                2 => ctx.say(131, CHANGE_MIND)?,
                _ => {}
            }
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_06::JobChangeStarted))? {
            return elementer_quiz(ctx).await;
        }
        let (wiz_succeeded, became_wizard, chose_wizard, sha_succeeded, is_shaman, chose_shaman) =
            ctx.pc_mut(|pc| {
                let c = &pc.c_mask;
                (
                    c.test_flag(JobBasic05::WizardChangeSucceeded),
                    c.test_flag(JobBasic05::BecameWizard),
                    c.test_flag(JobBasic05::ChoseWizard),
                    c.test_flag(JobBasic_06::JobChangeSucceeded),
                    c.test_flag(JobBasic_06::IsElementalist),
                    c.test_flag(JobBasic_06::ChoseElementalist),
                )
            })?;
        if wiz_succeeded && !became_wizard {
            return wizard_finish(ctx);
        }
        if sha_succeeded && !is_shaman {
            return shaman_finish(ctx).await;
        }
        let (job, basic, name) = ctx.pc_mut(|pc| (pc.job, pc.job_basic(), pc.name.clone()))?;
        if job == PcJob::NOVICE {
            if chose_wizard && !became_wizard {
                return wizard_quest(ctx).await;
            }
            if chose_shaman && !is_shaman {
                return shaman_quest(ctx).await;
            }
            return intro(ctx).await;
        }
        if basic == PcJob::SHAMAN || basic == PcJob::WIZARD {
            if naked(ctx)? {
                return ctx.say(131, "Wearing clothes like that, you'll catch a cold.$R;");
            }
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_05::JobChangeStarted))? {
                return ctx.say(131, "Off you go! Work hard!$R;");
            }
            ctx.say_t(131, &format!("{name}...$R;$RWhat's up??$R;"), HEAD)?;
            let options = [
                "Quest desk",
                "Buy Norsen entry permit",
                "I want to advance",
                "Nothing",
            ];
            match ctx
                .select("What would you like to do?", "", &options)
                .await?
            {
                1 => ctx.handle_quest(43).await?,
                2 => {
                    ctx.say(131, "Heading to Norsen?$R;")?;
                    ctx.open_shop_buy(82).await?;
                }
                3 => advance(ctx).await?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Wizard and Shaman introduction for novices; choosing a class marks the choice.
async fn intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I'm the head of the Magic Guild.$R;$PHa ha, you're a beginner?$R;$RHeh heh...$R;$PIf you're interested in 'Wizard' or 'Shaman,'$R;then listen to my explanation.$R;", HEAD)?;
    let mut selection = ctx
        .select("What would you like to do?", "", &INTRO_OPTIONS)
        .await?;
    while selection != 6 {
        match selection {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic05::ChoseWizard, true))?;
                return ctx.say_t(131, "Ha ha, you want to become a 'Wizard'?$R;$RTo become a Wizard,$R;you must first understand 'New Magic'!$R;$PIt would be best if I could teach you,$R;but I'm too busy as the Master.$R;$PIn the 'Downtown' of 'Acropolis'$R;there's a fellow well versed in 'New Magic.'$R;$ROf course he doesn't know as much as me.$R;His name is 'Magic.'$R;$RThat lad is a bit reckless,$R;but there's no other choice.$R;$RCan't be helped~~!$R;Go to him to learn 'New Magic.'$R;", HEAD);
            }
            2 => {
                ctx.say_t(131, "The Wizard class suits$R;the constitutions of Tedanians and Dominions best!$R;$RIf an Emil chooses this class,$R;it'll be tough.$R;$PEven so, do you want to keep listening?$R;", HEAD)?;
                if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                    ctx.say_t(131, "The 'Wizard' class spends a lifetime$R;researching and experimenting with 'New Magic.'$R;$P'New Magic' isn't the power of fire or water$R;elemental attributes,$R;but a new magic that uses dimensional power.$R;$PIt has no side effects, so don't worry.$R;Ha ha...$R;$PSince it's new magic, the power is unknown!$R;If we research it,$R;there might even be magic to break$R;the dimensional barrier!$R;$PAt the start,$R;simple attack and defense magic,$R;and support magic to raise defense are usable!$R;", HEAD)?;
                }
            }
            3 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_06::ChoseElementalist, true))?;
                return ctx.say_t(131, SHAMAN_PITCH, HEAD);
            }
            4 => {
                ctx.say_t(131, "The Shaman class suits$R;the constitutions of Tedanians and Dominions best!$R;$RIf an Emil chooses this class$R;it'll be tough.$R;$PEven so, do you want to keep listening?$R;", HEAD)?;
                if ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? == 1 {
                    ctx.say_t(131, "The 'Shaman' class spends a lifetime$R;studying 'Elemental Magic.'$R;$P'Elemental Magic' uses the power of$R;fire, water, wind, and earth spirits.$R;$RIt's magic passed down from ancient times.$R;$PBesides those, there are also light and dark elemental magics,$R;but they're a bit different.$R;$PTo use 'Light Element' magic,$R;you must first purify your body with light.$R;$RTo use 'Dark Element' magic,$R;you must steep your soul in darkness.$R;$PIf you want to know more,$R;you can go to 'White Sanctuary' and 'Black Sanctuary'$R;to gather information.$R;$PSpeaking of Shamans,$R;they can manipulate various elemental abilities,$R;and use various attack magics.$R;$PWith a Shaman to guard the party,$R;they will display tremendous power.$R;$PBut without a clear understanding of elemental power,$R;it won't mean much.$R;$RIt can be called an excellent class!$R;", HEAD)?;
                }
            }
            _ => {}
        }
        selection = ctx
            .select("What would you like to do?", "", &INTRO_OPTIONS)
            .await?;
    }
    Ok(())
}

/// One quiz question: the question, the window title, the options and the 1-based right answer.
type Question = (&'static str, &'static str, &'static [&'static str], u8);

/// Asks the questions in order with a chime before each one after the first and after the last right answer.
/// Returns `Some(true)` when all are right, `Some(false)` on a wrong answer and `None` when the window is closed.
async fn quiz(ctx: &mut ScriptCtx, questions: &[Question]) -> Result<Option<bool>, ScriptError> {
    for (i, &(question, title, options, right)) in questions.iter().enumerate() {
        if i > 0 {
            ctx.play_sound(2040, false, 100, 50)?;
        }
        ctx.say_t(131, question, HEAD)?;
        let answer = ctx.select(title, "", options).await?;
        if answer != right {
            return Ok((1..=options.len())
                .contains(&usize::from(answer))
                .then_some(false));
        }
    }
    ctx.play_sound(2040, false, 100, 50)?;
    Ok(Some(true))
}

/// Says a wrong-answer reply after clearing the lesson flag.
fn wrong_answer(ctx: &mut ScriptCtx, clear: fn(&mut ActorPc)) -> ScriptResult {
    ctx.pc_mut(clear)?;
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say_t(131, WRONG_ANSWER, HEAD)
}

const WIZARD_QUIZ: [Question; 3] = [
    (
        "Looks like you've returned from your studies?$R;$PHmm......$R;Then I'll test you a bit, alright?$R;$PWhat's the name of the spell that raises defense?$R;",
        "The spell that raises defense is?",
        &["Defiance Shield", "Force Shield", "Pine Shield"],
        2,
    ),
    (
        "Ha ha, not bad.$R;$RNow the next question.$R;$PWhich of these three is an attack spell?$R;",
        "Which one of these is an attack spell?",
        &["Suppress Destruction", "Magic Arrow", "Wizard's Afterimage"],
        2,
    ),
    (
        "Alright,$R;now I'll ask you the last question.$R;$PWhat is the effect of 'Wizard's Afterimage'?$R;",
        "The effect of 'Wizard's Afterimage' is...?",
        &[
            "Raises axe attack power",
            "Creates a clone",
            "Lowers opponent's accuracy",
        ],
        2,
    ),
];

const SHAMAN_QUIZ: [Question; 3] = [
    (
        "You're back.$R;$PHmm...$R;Then I'll test your skills!$R;$RWhich element is stronger than 'Fire'?$R;",
        "What's stronger than 'Fire'?",
        &ELEMENTS,
        4,
    ),
    (
        "Heh heh, not bad.$R;$RSo here's the next question.$R;$PWhich element is weaker than 'Water'?$R;",
        "What's weaker than 'Water'?",
        &ELEMENTS,
        3,
    ),
    (
        "Good!$R;$RSo here's the last question.$R;$PWhich element has no relation to 'Wind'?$R;",
        "Which element has no relation to 'Wind'?",
        &ELEMENTS,
        2,
    ),
];

/// The Wizard task: the New Magic quiz, then the job change once it is passed.
async fn wizard_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic05::WizardQuestDone))? {
        wizard_quiz(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic05::WizardQuestDone),
            pc.c_mask.test_flag(JobBasic05::WizardChangeSucceeded),
        )
    })?;
    if done && !succeeded {
        return basic_change(ctx, &WIZARD_CHANGE).await;
    }
    Ok(())
}

async fn wizard_quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic05::HeardNoviceMagicLore))? {
        return ctx.say_t(131, "Let me tell you again.$R;$RGo to the 'Downtown' of 'Acropolis'$R;and find a person called 'Magic,'$R;and learn about 'New Magic'!$R;", HEAD);
    }
    match quiz(ctx, &WIZARD_QUIZ).await? {
        Some(true) => {}
        Some(false) => {
            return wrong_answer(ctx, |pc| {
                pc.c_mask.set_flag(JobBasic05::HeardNoviceMagicLore, false)
            });
        }
        None => return Ok(()),
    }
    ctx.say_t(131, "Hmm, very good.$R;Someone as smart as you$R;should be able to become a Wizard.$R;$RDo you really want to become a 'Wizard'?$R;", HEAD)?;
    let options = [
        "Become a 'Wizard'",
        "No, I want to be a 'Shaman'",
        "Forget it",
    ];
    match ctx.select("Change job to 'Wizard'?", "", &options).await? {
        1 => ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic05::WizardQuestDone, true)),
        2 => {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(JobBasic05::ChoseWizard, false);
                pc.c_mask.set_flag(JobBasic05::HeardNoviceMagicLore, false);
                pc.c_mask.set_flag(JobBasic_06::ChoseElementalist, true);
            })?;
            ctx.say_t(131, "$RSo you want to become a 'Shaman'?$R;", HEAD)?;
            ctx.say_t(131, SHAMAN_PITCH, HEAD)
        }
        3 => ctx.say_t(131, GIVING_UP, HEAD),
        _ => Ok(()),
    }
}

/// The Shaman task: the Elemental Magic quiz, then the job change once it is passed.
async fn shaman_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_06::QuestDone))? {
        shaman_quiz(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic_06::QuestDone),
            pc.c_mask.test_flag(JobBasic_06::JobChangeSucceeded),
        )
    })?;
    if done && !succeeded {
        return basic_change(ctx, &SHAMAN_CHANGE).await;
    }
    Ok(())
}

async fn shaman_quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_06::HeardElementMagicLesson))? {
        return ctx.say_t(131, "Let me tell you again.$R;$RGo to the 'Downtown' of 'Acropolis'$R;find a girl named 'Sherry,'$R;and learn the knowledge of 'Elemental Magic'!$R;", HEAD);
    }
    match quiz(ctx, &SHAMAN_QUIZ).await? {
        Some(true) => {}
        Some(false) => {
            return wrong_answer(ctx, |pc| {
                pc.c_mask
                    .set_flag(JobBasic_06::HeardElementMagicLesson, false)
            });
        }
        None => return Ok(()),
    }
    ctx.say_t(131, "That's right!$R;$RUnderstanding elements is very important$R;for a 'Shaman.'$R;Don't ever forget!$R;$PSo, are you sure you want to be a 'Shaman'?$R;", HEAD)?;
    let options = [
        "Become a 'Shaman'",
        "No, I want to be a 'Wizard'",
        "Forget it",
    ];
    match ctx.select("Change job to 'Shaman'?", "", &options).await? {
        1 => ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_06::QuestDone, true)),
        2 => {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(JobBasic05::ChoseWizard, true);
                pc.c_mask.set_flag(JobBasic_06::ChoseElementalist, false);
                pc.c_mask
                    .set_flag(JobBasic_06::HeardElementMagicLesson, false);
            })?;
            ctx.say_t(131, "$RSo you want to be a 'Wizard'?$R;", HEAD)?;
            ctx.say_t(131, "Ha ha, you want to become a 'Wizard'?$R;$RTo become a Wizard,$R;you must first understand 'New Magic'!$R;$PIt would be best if I could teach you,$R;but I'm too busy as the Master.$R;$PIn the 'Downtown' of 'Acropolis'$R;there's a fellow well versed in 'New Magic.'$R;$ROf course he doesn't know as much as me.$R;His name is 'Magic.'$R;$RThat lad is a bit reckless,$R;but there's no other choice.$R;$RCan't be helped~~!$R;$PGo to him to learn 'New Magic.'$R;", HEAD)
        }
        3 => ctx.say_t(131, GIVING_UP, HEAD),
        _ => Ok(()),
    }
}

/// A basic job change: the crest line, the passed task, the flag it sets and the lines after the change.
struct BasicChange {
    crest: &'static str,
    ready: fn(&ActorPc) -> bool,
    succeed: fn(&mut ActorPc),
    job: PcJob,
    etched: &'static str,
    changed: &'static str,
}

const WIZARD_CHANGE: BasicChange = BasicChange {
    crest: "Then I'll mark you with the$R;'Wizard Crest' that symbolizes the Wizard!$R;",
    ready: |pc| {
        pc.c_mask.test_flag(JobBasic05::WizardQuestDone)
            && !pc.c_mask.test_flag(JobBasic05::WizardChangeSucceeded)
    },
    succeed: |pc| pc.c_mask.set_flag(JobBasic05::WizardChangeSucceeded, true),
    job: PcJob::WIZARD,
    etched: "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our 'Wizard.'$R;",
    changed: "You have changed jobs to 'Wizard'!$R;",
};

const SHAMAN_CHANGE: BasicChange = BasicChange {
    crest: "Then I'll mark you with the$R;'Shaman Crest' that symbolizes the Shaman!$R;",
    ready: |pc| {
        pc.c_mask.test_flag(JobBasic_06::QuestDone)
            && !pc.c_mask.test_flag(JobBasic_06::JobChangeSucceeded)
    },
    succeed: |pc| pc.c_mask.set_flag(JobBasic_06::JobChangeSucceeded, true),
    job: PcJob::SHAMAN,
    etched: "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our 'Shaman.'$R;",
    changed: "You have changed jobs to 'Shaman'!$R;",
};

/// The Wizard or Shaman job change; the crest needs a PC without equipment.
async fn basic_change(ctx: &mut ScriptCtx, c: &BasicChange) -> ScriptResult {
    ctx.say_t(131, c.crest, HEAD)?;
    if !naked(ctx)? {
        return ctx.say_t(131, CREST_ON_SKIN, HEAD);
    }
    // security: the PC must still be a novice with the task passed after the quiz menus
    if !ctx.pc_mut(|pc| pc.job == PcJob::NOVICE && (c.ready)(pc))? {
        return Ok(());
    }
    ctx.pc_mut(c.succeed)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, c.etched, HEAD)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(c.job).await?;
    ctx.say_npc_t(0, 0, c.changed, " ")?;
    ctx.say_t(131, GIFT_LATER, HEAD)
}

/// After the Wizard job change: the Opal Pendant and Magic Arrow, once, to a PC wearing gear.
fn wizard_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, GEAR_ON_FIRST, HEAD);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic05::BecameWizard, true))?;
    ctx.say_t(
        131,
        "Here's an 'Opal Pendant' for you,$R;$Rkeep working hard.$R;",
        HEAD,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by BecameWizard set above
    ctx.give_item(OPAL_PENDANT, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Opal Pendant'!$R;", " ")?;
    ctx.learn_skill(3001, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Magic Arrow'!$R;", " ")
}

/// After the Shaman job change: the Spirit Magatama and one chosen attack spell, once, to a PC wearing gear.
async fn shaman_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if naked(ctx)? {
        return ctx.say_t(131, GEAR_ON_FIRST, HEAD);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_06::IsElementalist, true))?;
    ctx.say_t(
        131,
        "Here's a 'Spirit Magatama' for you,$R;$Rkeep practicing earnestly.$R;",
        HEAD,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsElementalist set above
    ctx.give_item(SPIRIT_MAGATAMA, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Spirit Magatama'!$R;", " ")?;
    let options = ["Fireball", "Ice Arrow", "Earthquake", "Thunderbolt"];
    let (skill, learned) = match ctx
        .select("What kind of magic do you want to learn?", "", &options)
        .await?
    {
        1 => (3006, "Learned 'Fireball'!$R;"),
        2 => (3029, "Learned 'Ice Arrow'!$R;"),
        3 => (3041, "Learned 'Earthquake'!$R;"),
        4 => (3017, "Learned 'Thunderbolt'!$R;"),
        _ => return Ok(()),
    };
    ctx.learn_skill(skill, false)?;
    ctx.say_npc_t(0, 0, learned, " ")
}

/// The advancement desk for Shamans and Wizards of job level 30 or more: starts the Elementer or Warlock trial.
async fn advance(ctx: &mut ScriptCtx) -> ScriptResult {
    let (done, job, job_lv) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_06::JobChangeDone),
            pc.job,
            pc.job_level1(),
        )
    })?;
    if done {
        return ctx.say(131, "You can't change jobs anymore$R;");
    }
    if job == PcJob::SHAMAN && job_lv >= 30 {
        ctx.say(131, "Heh heh... want to challenge a higher level?$R;$RHmm...$R;$PIf you're interested in being an Elementer$R;then listen to my explanation$R;")?;
        let options = [
            "I want to be an 'Elementer'!",
            "What kind of job is an 'Elementer'?",
            "Quest desk",
            "Nothing",
        ];
        loop {
            match ctx.select("What now??", "", &options).await? {
                1 => {
                    if ctx.pc_mut(|pc| pc.mag > 29)? {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::JobChangeStarted, true))?;
                        return ctx.say(131, "Heh heh...$R;You want to become an Elementer?$R;$RIn that case$R;make a trip to the homes of the four spirits$R;Fire, Water, Wind, and Earth$R;$PGain their protection then come back$R;$PIt's a long journey$R;be careful out there!$R;$P...Be sure not to slip up$R;");
                    }
                    return ctx.say(131, "To become an Elementer, magic power is very important.$R;$RGo raise your 'Magic' first, then come back.$R;We'll talk about the rest later.$R;");
                }
                2 => {
                    ctx.say(131, "Like the Shaman, the Elementer class$R;best suits the constitutions of Tedanians and Dominions$R;$RIf an Emil chooses this class,$R it'll be tough.$R;$PEven so, do you want to keep listening?$R;")?;
                    match ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? {
                        1 => ctx.say(131, "The Elementer is the advanced class of the Shaman$R;$PThey can obtain Fire, Water, Wind, and Earth,$R;the four spirits, possessing the four$R;powers that compose the world, hence the name Elementer$R;$PLike the Shaman,$R;the Elementer can wield attack magic of various elements,$R;and control their own elemental abilities.$R;$PWith an Elementer in the party,$R;they will surely display tremendous power.$R;$PBut without a thorough understanding of$R;elemental power,$R;$Rthey can't fully bring out its might$R;")?,
                        2 => return Ok(()),
                        _ => {}
                    }
                }
                3 | 4 => return Ok(()),
                _ => {}
            }
        }
    }
    if job == PcJob::WIZARD && job_lv >= 30 {
        ctx.say(131, "Ha ha, want to challenge a higher level?$R;Heh heh,$R if you're interested in the Warlock$R;$Plisten to what I have to say$R;before you go, it's not too late.$R;")?;
        let options = [
            "I want to be a 'Warlock'!",
            "What kind of job is a 'Warlock'?",
            "Quest desk",
            "Nothing",
        ];
        loop {
            match ctx.select("What will you do?", "", &options).await? {
                1 => {
                    if ctx.pc_mut(|pc| pc.mag > 29)? {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_05::JobChangeStarted, true))?;
                        return ctx.say(131, "Heh heh...$R;Want to become a Warlock?$R;If so$R;you must gain the Grand Master's approval$R;$PIn the center of 'Norsen' is the Magic Guild headquarters$R;go there and meet the Grand Master$R;$PHe will tell you the details$R;$PThis is all I can teach you...$R;Good luck$R;");
                    }
                    return ctx.say(131, "To become a Warlock, magic power is very important.$R;$RGo raise your 'Magic' first, then come back.$R;We'll talk about the rest later.$R;");
                }
                2 => {
                    ctx.say(131, "The Warlock class$R;best suits the constitutions of Tedanians and Dominions$R;$RIf an Emil chooses this class,$R it'll be tough.$R;$PEven so, do you want to keep listening?$R;")?;
                    match ctx.select(WANT_MORE, "", &MORE_OPTIONS).await? {
                        1 => ctx.say(131, "The Warlock is the advanced class of the Wizard$R;$PTheir magical power far exceeds that of a Wizard$R;$PIf one could keep that magical power forever$R;...how nice would that be...$R;Heh heh heh...$R;$PIf the research into New Magic continues to develop$R;$Rmagic that breaks through the dimensional barrier$R won't be just wishful thinking...$R;$PThe Warlock can use support magic passed down through the ages$R;you could call them experts in the magical arts!$R;")?,
                        2 => return Ok(()),
                        _ => {}
                    }
                }
                3 | 4 => return Ok(()),
                _ => {}
            }
        }
    }
    ctx.say(
        131,
        "You haven't met the conditions for advanced job change yet.$R;",
    )
}

/// The Elementer trial's end: with all four spirits visited, three element questions; any miss clears the visits.
async fn elementer_quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    let visited = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        c.test_flag(Job2X_06::PrayedEarthSpirit)
            && c.test_flag(Job2X_06::PrayedWindSpirit)
            && c.test_flag(Job2X_06::PrayedWaterSpirit)
            && c.test_flag(Job2X_06::PrayedFireSpirit)
    })?;
    if !visited {
        return ctx.say(
            131,
            "What? Back already?$R;$RYou can't take this lightly...$R;",
        );
    }
    ctx.say(131, "Looks like you really did go$R;$PHmm...$R;Then I'll ask you a few of the most essential questions$R;$RDon't take it lightly...$R;Which element is strongest in the Eastern Lands?$R;")?;
    if ctx
        .select(
            "Which element is strongest in the Eastern Lands??",
            "",
            &ELEMENTS,
        )
        .await?
        == 2
    {
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say(131, "Heh heh... not bad,$R then the next question is... in the Snowprus Snowfield$R which element is strongest?$R;")?;
        if ctx
            .select(
                "Which element is strongest in the Snowprus Snowfield?",
                "",
                &ELEMENTS,
            )
            .await?
            == 1
        {
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say(
                131,
                "Good, the last question$R which element is strongest in the Southern Lands?$R;",
            )?;
            if ctx
                .select(
                    "Which element is strongest in the Southern Lands?",
                    "",
                    &ELEMENTS,
                )
                .await?
                == 4
            {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::AllAnswersCorrect, true))?;
                ctx.play_sound(2040, false, 100, 50)?;
                ctx.say(131, "Hmm... for an Elementer$R;understanding the elements is the most important thing$R;Don't forget that!$R;So, do you really want to become an 'Elementer'?$R;")?;
                match ctx
                    .select(
                        "Change job to 'Elementer'?",
                        "",
                        &["Become an Elementer", "Forget it"],
                    )
                    .await?
                {
                    1 => {
                        ctx.say(131, "Then I'll mark you with the$R;'Elementer Crest' that represents the class$R;")?;
                        if naked(ctx)? {
                            return elementer_change(
                                ctx,
                                "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R you represent us as an 'Elementer'.$R;",
                                "You have changed jobs to 'Elementer'.$R;",
                            )
                            .await;
                        }
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_06::DefenseTooHigh, true))?;
                        return ctx.say(131, DEFENSE_TOO_HIGH);
                    }
                    2 => return ctx.say(131, CHANGE_MIND),
                    _ => {}
                }
            }
        }
    }
    ctx.pc_mut(|pc| {
        for f in [
            Job2X_06::PrayedEarthSpirit,
            Job2X_06::PrayedWindSpirit,
            Job2X_06::PrayedWaterSpirit,
            Job2X_06::PrayedFireSpirit,
        ] {
            pc.c_mask.set_flag(f, false);
        }
    })?;
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say(
        131,
        "...$R;$PYou still don't seem to understand,$R;how about going one more time?$R;",
    )
}

/// The Elementer job change: clears the trial record, marks it done and resets the job exp.
async fn elementer_change(ctx: &mut ScriptCtx, etched: &str, changed: &str) -> ScriptResult {
    // security: the PC must still be a Shaman who passed the trial questions
    let ok = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        pc.job == PcJob::SHAMAN
            && !c.test_flag(Job2X_06::JobChangeDone)
            && (c.test_flag(Job2X_06::AllAnswersCorrect) || c.test_flag(Job2X_06::DefenseTooHigh))
    })?;
    if !ok {
        return Ok(());
    }
    ctx.pc_mut(|pc| {
        let c = &mut pc.c_mask;
        c.set_flag(Job2X_06::JobChangeDone, true);
        for f in [
            Job2X_06::JobChangeStarted,
            Job2X_06::PrayedEarthSpirit,
            Job2X_06::PrayedWindSpirit,
            Job2X_06::PrayedWaterSpirit,
            Job2X_06::PrayedFireSpirit,
            Job2X_06::DefenseTooHigh,
            Job2X_06::AllAnswersCorrect,
        ] {
            c.set_flag(f, false);
        }
    })?;
    ctx.change_player_job(PcJob::ELEMENTER).await?;
    ctx.set_jexp(0)?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.say(131, etched)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.say(131, changed)?;
    ctx.say(131, "From now on, treat people sincerely every day$R;")
}

pub static EVENTS: &[EventDef] = &[MAGIC_HEADMASTER];
