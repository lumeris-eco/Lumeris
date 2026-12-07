//! Guild Palace 4F: the Adventurer and Alchemist guild masters, the floor guide and the idle skill shops.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_10, Job2X_11, JobBasic_11};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Adventurer Guild: Adventurer Headmaster (11000025) -----------------------------------------------------------

const HEADMASTER: &str = "Adventurer Headmaster";
const BONE: u32 = 10006600;
const GOGGLE_CAP: u32 = 50051600;
const ICE_FLOWER: u32 = 50035651;
const INTRO_OPTIONS: [&str; 4] = [
    "I want to become an 'Adventurer'!",
    "What kind of job is an 'Adventurer'?",
    "Quest desk",
    "Nothing",
];

/// Adventurer Steward (11000025), Adventurer Guild (map 30050000): the Adventurer job change, the Adventurer quest
/// desk and Faiste permit shop, and the Explorer job change.
pub const ADVENTURER_STEWARD: EventDef = event_def(
    11000025,
    "Script.M30050000.S11000025",
    EventKind::Npc,
    adventurer_steward,
);

fn adventurer_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (succeeded, is_adventurer, chose, job, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_11::JobChangeSucceeded),
                c.test_flag(JobBasic_11::IsAdventurer),
                c.test_flag(JobBasic_11::ChoseAdventurer),
                pc.job,
                pc.name.clone(),
            )
        })?;
        ctx.say_t(131, "Welcome to the Adventurer Guild.$R;", HEADMASTER)?;

        if succeeded && !is_adventurer {
            return adventurer_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !is_adventurer {
                return adventurer_quest(ctx).await;
            }
            return adventurer_intro(ctx).await;
        }

        if job == PcJob::RANGER {
            ctx.say(
                131,
                &format!("Isn't that {name}?!$R;$RWhat can I do for you?$R;"),
            )?;
            match ctx
                .select(
                    "What would you like?",
                    "",
                    &[
                        "Quest desk",
                        "I want to advance",
                        "Buy Faiste entry permit",
                        "Nothing",
                    ],
                )
                .await?
            {
                1 => ctx.handle_quest(45).await?,
                2 => explorer_advance(ctx).await?,
                3 => {
                    ctx.open_shop_buy(150).await?;
                    ctx.say(
                        131,
                        "There's a guild representative in Faiste.$R;$RGo say hello.$R;",
                    )?;
                }
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Adventurer introduction for novices; accepting the test marks the choice.
async fn adventurer_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 0, "Please note$R;Most BP-line skills are not yet implemented.$R;We can't guarantee skill usability.$R;Likewise, related quests are not guaranteed.$R;Please choose carefully before becoming an Adventurer?$R;", "Mysterious Voice")?;
    ctx.say_t(131, "I'm the Adventurer Headmaster, in charge of all adventurers.$R;$PWould $P like to become an 'Adventurer'?$R;$RWant to hear my explanation?$R;", HEADMASTER)?;
    let mut selection = ctx
        .select("What would you like to do?", "", &INTRO_OPTIONS)
        .await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "So you want to join us on adventures.$R;$RThen you'll need to earn my approval.$R;$P...Will you take my test?$R;", HEADMASTER)?;
                match ctx.select("Will you accept?", "", &["No problem", "I'd rather not"]).await? {
                    1 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_11::ChoseAdventurer, true))?;
                        ctx.say_t(131, "Try to gather two 'Bones'$R;and come back here.$R;", HEADMASTER)?;
                    }
                    2 => ctx.say_t(131, "...,$R;come back when you've made up your mind.$R;", HEADMASTER)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "Adventurer is a job suited only for Emils.$R;Other races aren't really suited for it!$R;$RDo you still want to hear about it?$R;", HEADMASTER)?;
                if ctx.select("Want to keep listening?", "", &["Yes please", "No thanks"]).await? == 1 {
                    ctx.say_t(131, "An 'Adventurer's' signature ability is Camping.$R;You can recover even outside of villages.$R;$PSo when they go out hunting,$R;they don't come back until their bags are full.$R;$PAdventurers have rich knowledge in many areas.$R;They can also get rare items from monsters.$R;$PIf you train as an 'Adventurer,'$R;you'll also be able to unlock locks and disarm traps.$R;$RThey're the perfect job for collecting items!$R;", HEADMASTER)?;
                }
            }
            3 => ctx.say_t(131, "Want to take on some work?$R;$RSorry, but$R;we only offer jobs to 'Adventurers' here.$R;$PSo, what do you say?$R;Want to become an 'Adventurer'?$R;", HEADMASTER)?,
            _ => {}
        }
        selection = ctx
            .select("What would you like to do?", "", &INTRO_OPTIONS)
            .await?;
    }
    Ok(())
}

/// The Bones test, then the job change once it is passed.
async fn adventurer_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_11::QuestDone))? {
        give_bones(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic_11::QuestDone),
            pc.c_mask.test_flag(JobBasic_11::JobChangeSucceeded),
        )
    })?;
    if done && !succeeded {
        return adventurer_change(ctx).await;
    }
    Ok(())
}

/// Two Bones pass the test.
async fn give_bones(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(BONE)? > 1 {
        ctx.say_t(
            131,
            "Excellent!!$R;$RYou've got the 'Bones'!$R;$PReady to become an 'Adventurer'?$R;",
            HEADMASTER,
        )?;
        if ctx
            .select(
                "Change job to 'Adventurer'?",
                "",
                &["Become an 'Adventurer'", "Maybe not yet"],
            )
            .await?
            == 1
        {
            // security: the Bones are counted again after the menu and taken before the test counts as passed
            if ctx.count_item(BONE)? < 2 {
                return Ok(());
            }
            ctx.take_item(BONE, 2)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_11::QuestDone, true))?;
        }
        return Ok(());
    }
    ctx.say_t(
        131,
        "Defeating 'Bau' will drop 'Bones'.$R;$RGather two 'Bones' and;come back to me!$R;",
        HEADMASTER,
    )
}

/// The Adventurer job change; the crest needs a PC without equipment.
async fn adventurer_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "Then I'll mark you with the$R;'Adventurer Crest' that represents the 'Adventurer.'$R;",
        HEADMASTER,
    )?;
    let (naked, job) = ctx.pc_mut(|pc| {
        (
            pc.inventory.equipments().iter().all(Option::is_none),
            pc.job,
        )
    })?;
    if !naked {
        return ctx.say_t(
            131,
            "The crest is etched onto skin,$R;so please remove your equipment first.$R;",
            HEADMASTER,
        );
    }
    // security: the PC must still be a novice after the test menu
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_11::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$POh,$R;the crest looks great on you.$R;$RFrom this day on,$R;you are an 'Adventurer' representing us.$R;", HEADMASTER)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::RANGER).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to 'Adventurer'!$R;", " ")?;
    ctx.say_t(131, "Put your gear back on, then come talk to me.$R;I have a small gift for you!$R;$RGet your inventory in order, then come see me.$R;", HEADMASTER)
}

/// After the Adventurer job change: the Goggle Cap and the Camping skill, once, to a PC wearing gear.
fn adventurer_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    let dressed = ctx.pc_mut(|pc| pc.inventory.equipments().iter().any(Option::is_some))?;
    if !dressed {
        return ctx.say_t(
            131,
            "Put your gear on first, then come talk to me.$R;",
            HEADMASTER,
        );
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_11::IsAdventurer, true))?;
    ctx.say_t(
        131,
        "Here's a 'Goggle Cap' for you,$R;$Rtrain hard.$R;",
        HEADMASTER,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsAdventurer set above
    ctx.give_item(GOGGLE_CAP, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Goggle Cap'!$R;", " ")?;
    ctx.learn_skill(713, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Camping'!$R;", " ")
}

/// The Explorer advance for Adventurers of job level 30 or more: the Ice Spirit Flower errand.
async fn explorer_advance(ctx: &mut ScriptCtx) -> ScriptResult {
    let (job, job_lv, gave_flower, started) = ctx.pc_mut(|pc| {
        (
            pc.job,
            pc.job_level1(),
            pc.c_mask.test_flag(Job2X_11::GaveIceFlower),
            pc.c_mask.test_flag(Job2X_11::JobChangeStarted),
        )
    })?;
    if job == PcJob::RANGER && job_lv >= 30 {
        if gave_flower {
            return explorer_choice(ctx).await;
        }
        if ctx.count_item(ICE_FLOWER)? >= 1 && started {
            ctx.take_item(ICE_FLOWER, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_11::GaveIceFlower, true))?;
            ctx.say(131, "Isn't that the legendary 'Ice Spirit Flower'?$R;$RIt's beautiful, may I touch it?$R;")?;
            ctx.say(131, "The 'Ice Spirit Flower' has melted.$R;")?;
            ctx.say(131, "Oh, this!$R;$PWhat, it melts the moment a human touches it?$R;I'm so sorry, what should I do?$R;Haha, but you really do$R have what it takes to be an Explorer.$R;You've passed.$R;$RFrom now on, you are an 'Explorer.'$R;")?;
            return explorer_choice(ctx).await;
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_11::JobChangeStarted, true))?;
        return ctx.say(131, "Advancing?$R;Want to become an 'Explorer'?$R;If it's brave you, you should be just about ready.$R;$PBut Explorers are people with a rich curiosity$R who seek out the world's treasures.$R;$P...If you can't prove you have such a heart,$R no one will acknowledge you.$R;$PThere's an ancient race in this world$R called the Ice Spirits.$R;$RI'd like you to find$R the 'Ice Flower' that only they can find.$R;$PBut nobody knows where they live,$R and nobody even knows$R;if such a flower truly exists.$R;$RBut hearing all that,$R doesn't your heart stir?$R;$P Try going to the florist in Aensaus.$R;There should be some news there.$R;$PI'm counting on you.$R;");
    }
    ctx.say(
        131,
        "You can't advance yet.$R;Go gain some experience first.$R;",
    )
}

/// The Explorer job change; the crest needs a PC without equipment.
async fn explorer_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    loop {
        match ctx
            .select("Really want to advance?", "", &["I want to become an Explorer", "Tell me what to watch out for", "Maybe not yet"])
            .await?
        {
            1 => {
                ctx.say(131, "Then I'll mark you with the$R;'Explorer Crest' that represents the Explorer.$R;")?;
                let (naked, ok) = ctx.pc_mut(|pc| {
                    (
                        pc.inventory.equipments().iter().all(Option::is_none),
                        pc.job == PcJob::RANGER && pc.c_mask.test_flag(Job2X_11::GaveIceFlower),
                    )
                })?;
                if naked {
                    // security: job and the handed-over flower are read again after the menu
                    if !ok {
                        return Ok(());
                    }
                    ctx.change_player_job(PcJob::EXPLORER).await?;
                    ctx.set_jexp(0)?;
                    ctx.play_sound(3087, false, 100, 50)?;
                    ctx.show_effect(4131)?;
                    ctx.wait(4000)?;
                    ctx.say(131, "...$R;$POh,$R;the crest looks great on you.$R;$RFrom this day on,$R you are an 'Explorer' representing us.$R;")?;
                    ctx.play_sound(4012, false, 100, 50)?;
                    return ctx.say(131, "You have advanced to 'Explorer.'$R;");
                }
                return ctx.say(131, "If your defense is too high, the crest can't be etched.$R;Please change into lighter clothes and come back.$R;");
            }
            2 => ctx.say(131, "Just so you know,$R if you advance, your job level resets to 1.$R;$PIt seems Adventurer skills$R can still be learned after advancing.$R;$RBut there are some things to be careful of.$R;$P'Skill Points' are completely separate per job.$R;$RAdventurer job points$R can only be earned while you're an Adventurer.$R;$PThe skill points you have before advancing will remain,$R but they won't increase after advancing.$R;$POf course, your job level won't go up either.$R;$RIf there are skills you still want to learn,$R learn them before advancing.$R;")?,
            _ => return Ok(()),
        }
    }
}

// ---- Alchemist Guild: Alchemist Headmaster (11000023) -------------------------------------------------------------

const MENU: [&str; 4] = [
    "Refine items",
    "Synthesize medicine",
    "Take me as an apprentice",
    "Nothing",
];
const COME_ANYTIME: &str = "Come find me anytime.$R;";
const QUESTION_1: &str =
    "Question 1$R;$RWhat herbs are used to make Healing Potion?$R;Bring both kinds.$R;";

/// One exam answer: the items asked for (one of each), the reply when they are handed over and the repeated question.
struct Answer {
    items: &'static [u32],
    correct: &'static str,
    retry: &'static str,
}

const Q1: Answer = Answer {
    items: &[10004901, 10004903],
    correct: "Correct.$R;$RHealing Potion is made from$R Jasmine Grass and Native Grass.$R;Question 2$R;$RWhat herbs make Magic Potion?$R;Bring both kinds.$R;",
    retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me ask again.$R;$RQuestion 1$R;$RWhat herbs make Healing Potion?$R;Bring both kinds.$R;",
};
const Q2: Answer = Answer {
    items: &[10004906, 10004907],
    correct: "Correct!$R;$RMagic Potion is made from$R Curlleaf Grass or Raindrop Grass.$R;$PQuestion 3$R;$RWhat are the materials for Endurance Potion?$R;Bring both kinds.$R;",
    retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 2$R;$RWhat herbs make Magic Potion?$R;Bring both kinds.$R;",
};
const Q3: Answer = Answer {
    items: &[10004905, 10004902],
    correct: "Correct.$R;$REndurance Potion is made from$R Sawleaf Grass and Mystic Grass.$R;$PQuestion 4$R;$RWhat are the materials for Multifunction Potion?$R;",
    retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 3$R;$RWhat are the materials for Endurance Potion?$R;Bring both kinds.$R;",
};
const Q4: Answer = Answer {
    items: &[10004904],
    correct: "Correct,$R Multifunction Potion is made from$R Axleshaft Grass.$R;$PQuestion 5$R;$RWhat are the materials for Resurrection Potion?$R;",
    retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 4$R;$RWhat are the materials for Multifunction Potion?$R;",
};
const Q5_RETRY: &str = "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 5$R;$RWhat are the materials for Resurrection Potion?$R;";

/// The ten exam questions, each in the three question sets (`QuizSet1`, `QuizSet2`, any other).
const ANSWERS: [[Answer; 3]; 10] = [
    [Q1, Q1, Q1],
    [Q2, Q2, Q2],
    [Q3, Q3, Q3],
    [Q4, Q4, Q4],
    // security: every set takes the Gong Grass it counts, so no question is passed without its item
    [
        Answer {
            items: &[10004908],
            correct: "Correct.$R;Resurrection Potion is made from$R Gong Grass.$R;$PQuestion 6$R;$RWhat is the material for Polish?$R;",
            retry: Q5_RETRY,
        },
        Answer {
            items: &[10004908],
            correct: "Correct.$R;$RResurrection Potion is made from$R Gong Grass.$R;$PQuestion 6$R;$RWhat liquid is used to make Softener?$R;",
            retry: Q5_RETRY,
        },
        Answer {
            items: &[10004908],
            correct: "Correct.$R;$RResurrection Potion is made from$R Gong Grass.$R;$PQuestion 6$R;$RWhat powder is needed to make Bleach?$R;",
            retry: Q5_RETRY,
        },
    ],
    [
        Answer {
            items: &[10014600],
            correct: "Correct.$R;$RPolish is made from$R Stone.$R;$PQuestion 7$R;$RPetrify Potion is made from Distilled Water and what?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 6$R;$RWhat is the material for Polish?$R;",
        },
        Answer {
            items: &[10000304],
            correct: "Correct,$R it's Ether.$R;$PQuestion 7$R;$RSleep Potion is made from Distilled Water and what?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 6$R;$RWhat liquid is used to make Softener?$R;",
        },
        Answer {
            items: &[10001112],
            correct: "Correct,$R the material is Colorless Powder.$R;$PQuestion 7$R;Silence Potion is made from Distilled Water and what?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 6$R;$RWhat powder is needed to make Bleach?$R;",
        },
    ],
    [
        Answer {
            items: &[10012550],
            correct: "Correct,$R the answer is Distilled Water and$R;Cockatrice Eyeball.$R;$PQuestion 8$R;$RWhat liquid is used in Hair Tonic?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 7$R;$RPetrify Potion is made from Distilled Water and what?$R;",
        },
        Answer {
            items: &[10025205],
            correct: "Correct,$R the materials are Distilled Water and Plant Thorn.$R;$PQuestion 8$R;$RWhat liquid is used to make Hair Dye?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 7$R;$RSleep Potion is made from Distilled Water and what?$R;",
        },
        Answer {
            items: &[10009150],
            correct: "$RThe materials are$R Distilled Water and Snowflake Sugar.$R;$PQuestion 8$R;$RWhat are the materials for Jellyko Potion?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 7$R;$RSilence Potion is made from Distilled Water and what?$R;",
        },
    ],
    [
        Answer {
            items: &[10001905],
            correct: "Correct.$R;It's made from a tree bark essence good for hair.$R;$PQuestion 9$R;$RWhat plant is needed to make Flame Perfume?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 8$R;$RWhat liquid is used in Hair Tonic?$R;",
        },
        Answer {
            items: &[10001907],
            correct: "Correct,$R it's Carrying Crawler Oil.$R;$PQuestion 9$R;$RWhat plant is used to make Light Perfume?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 8$R;$RWhat liquid is used to make Hair Dye?$R;",
        },
        Answer {
            items: &[10032800],
            correct: "Correct,$R the material is Jellyko.$R;$PQuestion 9$R;$RWhat plant is used to make Water Spirit Perfume?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 8$R;$RWhat are the materials for Jellyko Potion?$R;",
        },
    ],
    [
        Answer {
            items: &[10043201],
            correct: "Correct.$R;$RThe plant needed to make Flame Perfume$R is Red Petals.$R;$PFinal question$R;$RWhat liquid is used to make Glue?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 9$R;$RWhat plant is needed to make Flame Perfume?$R;",
        },
        Answer {
            items: &[10043204],
            correct: "Correct,$R it's White Petals.$R;$PFinal question$R;$RWhat liquid is used to make Gold Solution?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 9$R;$RWhat plant is used to make Light Perfume?$R;",
        },
        Answer {
            items: &[10043203],
            correct: "Correct,$R the material is Blue Petals.$R;$PFinal question$R;$RPoison Potion is made from Distilled Water and what?$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PQuestion 9$R;$RWhat plant is used to make Water Spirit Perfume?$R;",
        },
    ],
    [
        Answer {
            items: &[10008600],
            correct: "Correct,$R the liquid for making Glue is Thunderfish Sweat.$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PFinal question$R;$RWhat liquid is used to make Glue?$R;",
        },
        Answer {
            items: &[10000302],
            correct: "Correct,$R it's Poison.$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PFinal question$R;$RWhat liquid is used to make Gold Solution?$R;",
        },
        Answer {
            items: &[10045500],
            correct: "Correct,$R Poison is made from Distilled Water and Spider Wine.$R;",
            retry: "Such a shame,$R you don't seem to have the right items.$R;$RLet me repeat the question.$R;$PFinal question$R;$RPoison Potion is made from Distilled Water and what?$R;",
        },
    ],
];

/// The flag set by answering each question: the next question's, and after the last one `AllAnswersCorrect`.
const NEXT: [Job2X_10; 10] = [
    Job2X_10::Question2,
    Job2X_10::Question3,
    Job2X_10::Question4,
    Job2X_10::Question5,
    Job2X_10::Question6,
    Job2X_10::Question7,
    Job2X_10::Question8,
    Job2X_10::Question9,
    Job2X_10::Question10,
    Job2X_10::AllAnswersCorrect,
];

/// Alchemist Steward (11000023), Alchemist Guild (map 30048000): item refining, medicine synthesis, and the
/// ten-question Alchemist exam with its job change for Farmers of job level 30 or more.
pub const ALCHEMIST_STEWARD: EventDef = event_def(
    11000023,
    "Script.M30048000.S11000023",
    EventKind::Npc,
    alchemist_steward,
);

fn alchemist_steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "I'm the Alchemist Headmaster,$R;in charge of all alchemists.$R;",
        )?;
        let (job, job_lv, started, talked) = ctx.pc_mut(|pc| {
            (
                pc.job,
                pc.job_level1(),
                pc.c_mask.test_flag(Job2X_10::JobChangeStarted),
                pc.c_mask.test_flag(Job2X_10::FirstConversation),
            )
        })?;
        if job == PcJob::FARMASIST && started {
            match ctx.select("What would you like to do?", "", &MENU).await? {
                1 => ctx.synthese(2009, 3, false).await?,
                2 => ctx.synthese(2022, 5, false).await?,
                3 => exam(ctx).await?,
                4 => ctx.say(131, COME_ANYTIME)?,
                _ => {}
            }
            return Ok(());
        }

        if job == PcJob::FARMASIST && job_lv >= 30 {
            match ctx.select("What would you like to do?", "", &MENU).await? {
                1 => ctx.synthese(2009, 3, false).await?,
                2 => ctx.synthese(2022, 5, false).await?,
                3 => {
                    ctx.say(131, "I don't take apprentices.$R;$R...If you want to be like me,$R;how about becoming an Alchemist?$R;$PTo become an Alchemist$R;you must pass the medicine combination$R;technique exam held by the guild.$R;$PThe pass rate is 0.8%,$R;the exam is a bit hard,$R;$Rbut it's a great class.$R;")?;
                    match ctx
                        .select(
                            "Will you take the exam?",
                            "",
                            &["Take the exam", "I hate exams"],
                        )
                        .await?
                    {
                        1 => {
                            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_10::JobChangeStarted, true))?;
                            ctx.say(131, "Good, I'll be the examiner.$R;$RThere are quite a few questions,$R;but there's no time limit.$R;So take your time and give it your all.$R;$PWhen you're ready,$R;come talk to me again.$R;")?;
                        }
                        2 => ctx.say(131, COME_ANYTIME)?,
                        _ => {}
                    }
                }
                4 => ctx.say(131, COME_ANYTIME)?,
                _ => {}
            }
            return Ok(());
        }

        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_10::FirstConversation, true))?;
            return ctx.say(131, "We Alchemists have the power to transform matter.$R;$RWe can refine items to raise their purity,$R;and synthesize medicines from raw ingredients.$R;$PJust bring the materials$R and I'll help you anytime.$R;");
        }
        match ctx.select("What would you like to do?", "", &MENU).await? {
            1 => ctx.synthese(2009, 3, false).await,
            2 => ctx.synthese(2022, 5, false).await,
            3 => ctx.say(131, "I don't take apprentices.$R;"),
            4 => ctx.say(131, COME_ANYTIME),
            _ => Ok(()),
        }
    })
}

/// The exam: starts it with a random question set, or checks the items for the current question.
async fn exam(ctx: &mut ScriptCtx) -> ScriptResult {
    let (quiz_started, all_correct, set, question) = ctx.pc_mut(|pc| {
        let c = &pc.c_mask;
        let set = if c.test_flag(Job2X_10::QuizSet1) {
            0
        } else if c.test_flag(Job2X_10::QuizSet2) {
            1
        } else {
            2
        };
        // the highest question flag set is the current question
        let asked = [
            Job2X_10::Question1,
            Job2X_10::Question2,
            Job2X_10::Question3,
            Job2X_10::Question4,
            Job2X_10::Question5,
            Job2X_10::Question6,
            Job2X_10::Question7,
            Job2X_10::Question8,
            Job2X_10::Question9,
            Job2X_10::Question10,
        ];
        let question = asked.iter().rposition(|&f| c.test_flag(f));
        (
            c.test_flag(Job2X_10::QuizStarted),
            c.test_flag(Job2X_10::AllAnswersCorrect),
            set,
            question,
        )
    })?;

    if !quiz_started {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_10::QuizStarted, true))?;
        ctx.say(131, "Then the test begins.$R;$PFrom now on I'll give you 10 questions.$R;Just bring me the items that are the answers.$R;$RYou must get them all correct to pass.$R;")?;
        // intentional: the draw is 1 or 2, so the third question set is never picked
        let quiz_set = match ctx.random(1, 2)? {
            1 => Job2X_10::QuizSet1,
            _ => Job2X_10::QuizSet2,
        };
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(quiz_set, true);
            pc.c_mask.set_flag(Job2X_10::Question1, true);
        })?;
        return ctx.say(131, QUESTION_1);
    }
    if all_correct {
        return alchemist_change(ctx).await;
    }
    let Some(q) = question else { return Ok(()) };

    let answer = &ANSWERS[q][set];
    for &id in answer.items {
        if ctx.count_item(id)? < 1 {
            ctx.play_sound(2041, false, 100, 50)?;
            return ctx.say(131, answer.retry);
        }
    }
    for &id in answer.items {
        ctx.take_item(id, 1)?;
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(NEXT[q], true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say(131, answer.correct)?;
    if q == 9 {
        return alchemist_change(ctx).await;
    }
    Ok(())
}

/// The pass ceremony, then the Alchemist job change; the crest needs a PC without equipment.
async fn alchemist_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say(131, &format!("...$R;$PHuh?$R;All correct?$R;You're amazing.$R;$RCongratulations, you passed the exam!$R;$PGood, from now on you're an Alchemist.$R;$RNow it's time for the recognition ceremony.$R;Right here!$R;{name}! Step forward!$R;"))?;
    ctx.say(131, &format!("Heh!$R;{name}!$R;$RYou've earned the qualifications of an Alchemist.$R;Congratulations.$R;"))?;
    loop {
        match ctx
            .select("Really change jobs?", "", &["I want to become an Alchemist", "Hear about Alchemist precautions", "Maybe not yet"])
            .await?
        {
            1 => {
                ctx.say(131, "Then I'll mark you with the$R;'Alchemist Crest' that represents the class.$R;")?;
                let (naked, ok) = ctx.pc_mut(|pc| {
                    (
                        pc.inventory.equipments().iter().all(Option::is_none),
                        pc.job == PcJob::FARMASIST && pc.c_mask.test_flag(Job2X_10::AllAnswersCorrect),
                    )
                })?;
                if naked {
                    // security: job and the passed exam are read again after the menu
                    if !ok {
                        return Ok(());
                    }
                    ctx.change_player_job(PcJob::ALCHEMIST).await?;
                    ctx.set_jexp(0)?;
                    ctx.play_sound(3087, false, 100, 50)?;
                    ctx.show_effect(4131)?;
                    ctx.wait(4000)?;
                    ctx.say(131, "...$R;$PGood, the brand is etched.$R;$RFrom this day on,$R you are our 'Alchemist.'$R;")?;
                    ctx.play_sound(4012, false, 100, 50)?;
                    return ctx.say(131, "Job change successful.$R;");
                }
                return ctx.say(131, "...$R;Defense too high makes etching impossible.$R;Please change into lighter clothes and come back.$R;");
            }
            2 => ctx.say(131, "I have to be clear with you first,$R if you change jobs your job level will reset to 1.$R;$PFarmer skills can still be learned after advancing.$R;$RBut there are points to note.$R;$PSkill points are completely separate by job.$R;$RFarmer skill points$R can only be earned while you're a Farmer.$R;$PSkill points earned before advancing will remain,$R but won't increase after advancing.$R;$POf course, the previous job's level won't increase either.$R;$RIf there are skills you really want,$R learn them before advancing.$R;")?,
            3 => return ctx.say(131, COME_ANYTIME),
            _ => return Ok(()),
        }
    }
}

// ---- Guild Palace 4F: guide and idle skill shops ------------------------------------------------------------------

/// Guild Palace Guide (11000013), Guild Palace 4F (map 30113000): names the four guild rooms of the floor.
pub const GUILD_PALACE_GUIDE_4F: EventDef = event_def(
    11000013,
    "Script.M30113000.S11000013",
    EventKind::Npc,
    guild_palace_guide_4f,
);

fn guild_palace_guide_4f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome, this is Guild Palace 4F!$R;$PTo the north is the Merchant Headmaster's room.$R;To the east is the Alchemist Headmaster's room.$R;To the south is the Adventurer Headmaster's room.$R;To the west is the Doll Master Headmaster's room.$R;", "Guild Palace Guide")
    })
}

/// Skill Shop (12001070), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_070: EventDef = event_def(
    12001070,
    "Script.M30113000.S12001070",
    EventKind::Npc,
    silent,
);

/// Skill Shop (12001071), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_071: EventDef = event_def(
    12001071,
    "Script.M30113000.S12001071",
    EventKind::Npc,
    silent,
);

/// Skill Shop (12001072), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_072: EventDef = event_def(
    12001072,
    "Script.M30113000.S12001072",
    EventKind::Npc,
    silent,
);

/// Skill Shop (12001073), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_073: EventDef = event_def(
    12001073,
    "Script.M30113000.S12001073",
    EventKind::Npc,
    silent,
);

/// Skill Shop (12001074), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_074: EventDef = event_def(
    12001074,
    "Script.M30113000.S12001074",
    EventKind::Npc,
    silent,
);

/// Skill Shop (12001075), Guild Palace 4F (map 30113000): no dialog.
pub const SKILL_SHOP_075: EventDef = event_def(
    12001075,
    "Script.M30113000.S12001075",
    EventKind::Npc,
    silent,
);

pub static EVENTS: &[EventDef] = &[
    ADVENTURER_STEWARD,
    ALCHEMIST_STEWARD,
    GUILD_PALACE_GUIDE_4F,
    SKILL_SHOP_070,
    SKILL_SHOP_071,
    SKILL_SHOP_072,
    SKILL_SHOP_073,
    SKILL_SHOP_074,
    SKILL_SHOP_075,
];
