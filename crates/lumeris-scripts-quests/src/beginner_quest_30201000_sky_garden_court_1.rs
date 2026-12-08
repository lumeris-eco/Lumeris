//! Beginner quest, Sky Garden (maps 30201000 to 30202002, Amis' Airship 20081002 and the dream 50229000): Teacher
//! Amis and her lessons, the tutorial step NPCs on her airship, Pepen, Martha and the Flying Garden courtyard and room.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Beginner01, Beginner02, TutorialStep};

/// Reads one character mask flag.
fn has<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

/// Sets one character mask flag.
fn set<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// The pickup sound played with each gift.
fn pickup_sound(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)
}

const SUB_STEP: &str = "Tutorial_SubStep";

/// Sets the tutorial sub step.
fn set_sub_step(ctx: &mut ScriptCtx, v: i32) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = v)
}

const HP_POTION: u32 = 10000103;
const MP_POTION: u32 = 10000102;
const SP_POTION: u32 = 10000108;
const ACROPOLIS: u32 = 10023100;

// ---- Teacher Amis (18001619) ------------------------------------------------------------------------------------

const AMIS: &str = "Teacher Amis";

/// Teacher Amis (18001619), Sky Garden Courtyard (map 30201000): five lessons with starter potions, a skill stone and
/// graduation gifts, then the twelve-step tutorial chain and a warp to Acropolis.
pub const TEACHER_AMIS: EventDef = event_def(18001619, "Script.M20081002.S18001619", EventKind::Npc, teacher_amis);

fn teacher_amis(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Beginner01::*;
        if has(ctx, GotEmilBadge)? {
            if !has(ctx, TutorialStep::Step12Done)? {
                return tutorial_chain(ctx).await;
            }
            ctx.say_t(131, "You've already graduated!$R;$RThe world of ECO awaits you!$R;$PWould you like me to send you$R;to Acropolis City?$R;", AMIS)?;
            if ctx.select("Warp to Acropolis?", "", &["Yes please!", "Not yet"]).await? == 1 {
                ctx.say_t(131, "Good luck out there!$R;Remember, you can always come back$R;if you need a refresher!$R;", AMIS)?;
                warp_acropolis(ctx)?;
            }
            return Ok(());
        }
        if has(ctx, SkillTutorialDone)? {
            return lesson5_graduation(ctx).await;
        }
        if has(ctx, BattleTutorialDone)? {
            return lesson4_skill(ctx);
        }
        if has(ctx, BerillExplanationStarted)? {
            return lesson3_combat(ctx).await;
        }
        if has(ctx, TalkedToEmil)? {
            return lesson2_equipment(ctx);
        }
        lesson1_welcome(ctx).await
    })
}

/// Warps to a random tile of the Acropolis landing area.
fn warp_acropolis(ctx: &mut ScriptCtx) -> ScriptResult {
    let x = ctx.random(245, 250)? as u8;
    let y = ctx.random(126, 131)? as u8;
    ctx.warp(ACROPOLIS, x, y)
}

async fn lesson1_welcome(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Hello there!$R;$RI'm Teacher Amis!$R;Welcome to my Sky Garden!$R;", AMIS)?;
    ctx.say_t(131, "Tita told me you just arrived$R;in this world. How exciting!$R;$PI'll teach you everything you need$R;to know to become a great adventurer!$R;", AMIS)?;
    ctx.say_t(131, "Let's start with the basics!$R;$P-- MOVEMENT --$R;Left-click on the ground to move there.$R;Hold the click to keep moving.$R;You can also use arrow keys!$R;", AMIS)?;
    ctx.say_t(131, "-- CAMERA --$R;Hold right-click and drag to rotate the camera.$R;Use the mouse wheel to zoom in and out.$R;", AMIS)?;
    ctx.say_t(131, "-- MENUS --$R;Press I to open your Inventory.$R;Press S to open your Status.$R;Press K to open your Skills.$R;Press M to open the Map.$R;$PGot all that?$R;", AMIS)?;
    if ctx.select("Ready to continue?", "", &["Got it! What's next?", "Can you explain again?"]).await? == 2 {
        return ctx.say_t(131, "No problem! Just talk to me again$R;whenever you're ready!$R;", AMIS);
    }
    ctx.say_t(131, "Great! You're a fast learner!$R;$PNext, let's talk about equipment!$R;Talk to me again when you're ready$R;for the next lesson!$R;", AMIS)?;
    set(ctx, Beginner01::TalkedToEmil)
}

fn lesson2_equipment(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Welcome back!$R;Ready for Lesson 2?$R;$PThis time, let's learn about$R;Equipment and Items!$R;", AMIS)?;
    ctx.say_t(131, "-- EQUIPMENT --$R;Press I to open your inventory.$R;Right-click an equipment item to equip it.$R;$PWeapons go in your right hand,$R;armor on your body,$R;and shields in your left hand!$R;", AMIS)?;
    ctx.say_t(131, "-- ITEMS --$R;Potions restore your HP, MP, or SP.$R;Right-click a potion to use it.$R;$PYou can also drag items to your$R;shortcut bar for quick access!$R;", AMIS)?;
    ctx.say_t(131, "Here, let me give you some$R;starter equipment to practice with!$R;", AMIS)?;
    if ctx.item_free_slot_count()? < 3 {
        return ctx.say_t(131, "Oh, your bags are full!$R;Free up some space and$R;come talk to me again!$R;", AMIS);
    }
    pickup_sound(ctx)?;
    // gift: starter potions, once: BerillExplanationStarted is set below in the same segment
    ctx.give_item(HP_POTION, 10, 0, 0)?;
    // gift: same lesson gift
    ctx.give_item(MP_POTION, 10, 0, 0)?;
    // gift: same lesson gift
    ctx.give_item(SP_POTION, 5, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained HP Potions x10, MP Potions x10, SP Potions x5!$R;", " ")?;
    ctx.say_t(131, "Try equipping and using those!$R;$PWhen you're done, talk to me$R;for the combat lesson!$R;", AMIS)?;
    set(ctx, Beginner01::BerillExplanationStarted)
}

async fn lesson3_combat(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Ready for Lesson 3?$R;$PThis is the exciting one...$R;COMBAT!$R;", AMIS)?;
    ctx.say_t(131, "-- ATTACKING --$R;Left-click on a monster to attack it.$R;Your character will auto-attack$R;until the enemy is defeated!$R;", AMIS)?;
    ctx.say_t(131, "-- HP & HEALING --$R;Watch your HP bar at the top-left!$R;If it gets low, use a potion!$R;$PIf your HP reaches 0, you'll faint.$R;Don't worry though, you won't lose anything!$R;", AMIS)?;
    ctx.say_t(131, "-- TARGETING --$R;If multiple monsters overlap,$R;right-click to see a list$R;and pick your target!$R;", AMIS)?;
    ctx.say_t(131, "-- TIPS --$R;Monsters on the field won't attack$R;you unless you attack them first.$R;$PBut be careful of aggressive monsters$R;in dungeons — they'll attack on sight!$R;", AMIS)?;
    if ctx.select("Ready for the next lesson?", "", &["Bring it on!", "Let me practice first"]).await? == 2 {
        return ctx.say_t(131, "Take your time!$R;Come back when you're ready!$R;", AMIS);
    }
    ctx.say_t(131, "Excellent spirit!$R;$PNext up: Skills!$R;", AMIS)?;
    set(ctx, Beginner01::BattleTutorialDone)
}

fn lesson4_skill(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Lesson 4: Skills!$R;$PSkills are special abilities$R;that make you much stronger!$R;", AMIS)?;
    ctx.say_t(131, "-- SKILL WINDOW --$R;Press K to open your skill list.$R;You can see all available skills there.$R;", AMIS)?;
    ctx.say_t(131, "-- USING SKILLS --$R;Drag a skill to your shortcut bar,$R;then press the corresponding number key$R;to activate it!$R;$POr just double-click the skill$R;in your skill window!$R;", AMIS)?;
    ctx.say_t(131, "-- SKILL POINTS --$R;You earn Skill Points when you level up.$R;Use them to learn new skills$R;or strengthen existing ones!$R;", AMIS)?;
    ctx.say_t(131, "-- JOB SYSTEM --$R;As you grow stronger, you can$R;change your Job to unlock$R;powerful new skills!$R;$PVisit the Job Masters in Acropolis$R;when you're ready!$R;", AMIS)?;
    ctx.say_t(131, "Here's a Skill Stone to get$R;you started!$R;", AMIS)?;
    if ctx.item_free_slot_count()? < 1 {
        return ctx.say_t(131, "Your bags are full!$R;Free up space and come back!$R;", AMIS);
    }
    pickup_sound(ctx)?;
    // gift: once: SkillTutorialDone is set below in the same segment
    ctx.give_item(10009550, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained a Skill Stone!$R;", " ")?;
    ctx.say_t(131, "Try it out!$R;$PWhen you're ready, come back$R;for your graduation ceremony!$R;", AMIS)?;
    set(ctx, Beginner01::SkillTutorialDone)
}

async fn lesson5_graduation(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You've completed all the lessons!$R;$RI'm so proud of you!$R;", AMIS)?;
    ctx.say_t(131, "You've learned:$R; - Basic controls$R; - Equipment and items$R; - Combat$R; - Skills$R;$PYou're ready to face the world!$R;", AMIS)?;
    ctx.say_t(131, "Before you go, let me give you$R;some graduation gifts!$R;", AMIS)?;
    if ctx.item_free_slot_count()? < 2 {
        return ctx.say_t(131, "Oh, your bags are full!$R;Please make some room!$R;", AMIS);
    }
    pickup_sound(ctx)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + 5000))?;
    // gift: graduation gift, once: GotEmilBadge is set below in the same segment
    ctx.give_item(10043081, 1, 0, 0)?;
    // gift: same graduation gift
    ctx.give_item(90000074, 1, 0, 0)?;
    // security: the graduation flag is set with the gifts, before the menu wait, so leaving at the menu cannot
    // repeat the gold and items
    set(ctx, Beginner01::GotEmilBadge)?;
    ctx.say_npc_t(0, 0, "Obtained 5000 Gold!$R;Obtained Emir's Guidebook!$R;Obtained Beginner Box!$R;", " ")?;
    ctx.say_t(131, "The Guidebook has useful info$R;about Acropolis City.$R;$PThe Beginner Box contains equipment$R;and supplies for your journey!$R;", AMIS)?;
    ctx.say_t(131, "Now then...$R;$RAcropolis City is a huge city$R;full of adventurers just like you!$R;$PThere you'll find shops, guilds,$R;quests, and friends!$R;", AMIS)?;
    ctx.say_t(131, "One last piece of advice:$R;$PIf you ever get lost, look for$R;the 'Guide Robots' around the city.$R;They'll point you in the right direction!$R;", AMIS)?;
    ctx.say_t(131, "Are you ready to begin$R;your adventure?$R;", AMIS)?;
    if ctx.select("Head to Acropolis City?", "", &["I'm ready! Let's go!", "Let me prepare a bit more"]).await? != 1 {
        return ctx.say_t(131, "No rush!$R;Come talk to me when you're ready$R;and I'll send you to the city!$R;", AMIS);
    }
    ctx.say_t(131, "Then off you go!$R;$RMay your journey be filled$R;with wonder and excitement!$R;$PGoodbye for now, adventurer!$R;I'll always be here if you need me!$R;", AMIS)?;
    warp_acropolis(ctx)
}

/// The tutorial chain after graduation: each step's lines, in step order.
const STEPS: [(TutorialStep, &[&str]); 12] = [
    (TutorialStep::Step1Done, &[
        "Welcome back, adventurer!$R;$RNow that you've graduated,$R;it's time for your first real$R;assignment!$R;",
        "There's someone I want you to meet.$R;$RDark Feather is waiting for you$R;at the East Drawbridge.$R;$PShe has a task for you!$R;",
        "Go talk to Dark Feather and$R;help her with her request.$R;$PWhen you're done, come back$R;and report to me!$R;",
    ]),
    (TutorialStep::Step2Done, &[
        "Great job on your first errand!$R;$RNow there's someone else$R;I want you to meet.$R;",
        "Moo-Moo is waiting in$R;Akronia Forest.$R;$PShe has a wonderful gift$R;for you!$R;",
    ]),
    (TutorialStep::Step3Done, &[
        "You're doing great!$R;$RNow it's time to learn about$R;something very important...$R;$PJobs!$R;",
        "Talk to Shabotan near the$R;Guild Palace in Uptown.$R;$PHe'll explain the job system$R;to you!$R;",
    ]),
    (TutorialStep::Step4Done, &[
        "Having companions makes$R;adventuring more fun!$R;$RGo find Rockey near the$R;Bullet House.$R;",
    ]),
    (TutorialStep::Step5Done, &[
        "Ready for a real adventure?$R;$RBaruru and Kokkokko are waiting$R;at East Akronia Plains!$R;",
    ]),
    (TutorialStep::Step6Done, &[
        "There's someone special$R;I want you to meet.$R;$RSeahorse is at the$R;Downtown West side.$R;",
    ]),
    (TutorialStep::Step7Done, &[
        "Time for some shopping!$R;$RPepen is at the Weapon Shop$R;in Downtown.$R;$PShe'll help you pick out$R;some nice equipment!$R;",
    ]),
    (TutorialStep::Step8Done, &[
        "This next task is a bit$R;more dangerous...$R;$RSalamander and Fish are at$R;the Southwest Akronia Coast.$R;",
    ]),
    (TutorialStep::Step9Done, &[
        "Looking good is important$R;too!$R;$RMinnie Du is right here$R;on my airship.$R;$PShow her a Lv35 job armor$R;once you have one!$R;",
    ]),
    (TutorialStep::Step10Done, &[
        "Let me introduce you to$R;someone who can make you$R;stronger!$R;$RShumid, the Weapon Enhancement$R;Teacher, is here on my airship.$R;",
    ]),
    (TutorialStep::Step11Done, &[
        "Almost there!$R;$RClose your eyes for a moment...$R;A Paper Theater is waiting$R;for you in a dream.$R;$PAfterwards, visit Auto-Medic$R;at the Card Lab!$R;",
    ]),
    (TutorialStep::Step12Done, &[
        "This is it - the final step!$R;$RYou've come so far, adventurer.$R;$PI'm so proud of you!$R;",
        "Your Tiny Zero has grown$R;alongside you.$R;$PWhen it reaches Level 50,$R;come talk to me again.$R;$PThen you'll be truly ready$R;to set out on your own!$R;",
    ]),
];

/// Points the PC to the first unfinished tutorial step and resets its sub step.
async fn tutorial_chain(ctx: &mut ScriptCtx) -> ScriptResult {
    for (i, (step, lines)) in STEPS.iter().enumerate() {
        if has(ctx, *step)? {
            continue;
        }
        for line in *lines {
            ctx.say_t(131, line, AMIS)?;
        }
        if i == 0
            && ctx
                .select("Ready to begin?", "", &["I'll go right away!", "Where is the East Drawbridge?"])
                .await?
                == 2
        {
            ctx.say_t(131, "The East Drawbridge is east$R;of Acropolis City.$R;$PI'll mark it on your map!$R;", AMIS)?;
        }
        // security: an in-progress sub step is never lowered, so a step NPC's once-only gifts cannot be repeated
        ctx.pc_mut(|pc| if pc.c_int[SUB_STEP] < 1 { pc.c_int[SUB_STEP] = 1 })?;
        if i == 10 {
            // step eleven starts in the Paper Theater's dream
            return ctx.warp(DREAM, DREAM_X, DREAM_Y);
        }
        return ctx.navigate(0, 0);
    }
    Ok(())
}

/// True while `prev` is done and `this` is not: the only time a step NPC advances `this`.
fn lesson_open(ctx: &mut ScriptCtx, prev: TutorialStep, this: TutorialStep) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(prev) && !pc.c_mask.test_flag(this))
}

fn sub_step(ctx: &mut ScriptCtx) -> Result<i32, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP])
}

/// Marks `step` done and clears the sub step.
fn finish_step(ctx: &mut ScriptCtx, step: TutorialStep) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(step, true);
        pc.c_int[SUB_STEP] = 0;
    })
}

// ---- Beginner Quest Counter (18001783) --------------------------------------------------------------------------

const COUNTER: &str = "Quest Counter";

/// Beginner Quest Counter (18001783), Amis' Airship (map 20081002): tutorial step three after Shabotan's job talk;
/// explains the quest counter on the first talk and finishes the step on the next.
pub const QUEST_COUNTER: EventDef = event_def(18001783, "Script.M20081002.S18001783", EventKind::Npc, quest_counter);

fn quest_counter(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the step advances only while step two is done and step three is not, so a lesson cannot be
        // skipped or repeated
        if !lesson_open(ctx, TutorialStep::Step2Done, TutorialStep::Step3Done)? {
            return ctx.say_t(131, "Welcome to the Quest Counter!$R;$RAdventurers come here to take on$R;requests from people in need.$R;", COUNTER);
        }
        let sub = sub_step(ctx)?;
        if sub < 2 {
            ctx.say_t(131, "Hello!$R;$RHave you heard about jobs$R;from Shabotan yet?$R;$PCome back after talking to him!$R;", COUNTER)?;
            return ctx.navigate(0, 0);
        }
        if sub == 2 {
            ctx.say_t(131, "Shabotan sent you?$R;$RThis is the Quest Counter!$R;$PHere you can take quests that$R;people in town have asked for.$R;", COUNTER)?;
            ctx.say_t(131, "Each quest uses Quest Points.$R;They refill over time,$R;so come by often!$R;$PFinish the quest, then report$R;back here for your reward.$R;", COUNTER)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 3)?;
            return ctx.say_t(131, "Talk to me once more$R;when you're ready!$R;", COUNTER);
        }
        ctx.say_t(131, "You've got the hang of it!$R;$PNow you know how jobs and$R;quests work.$R;$PGo report to Teacher Amis!$R;", COUNTER)?;
        finish_step(ctx, TutorialStep::Step3Done)?;
        ctx.navigate(0, 0)
    })
}

// ---- Minnie Du (18001694) ---------------------------------------------------------------------------------------

const MINNIE: &str = "Minnie Du";

/// The Lv35 job armors of the armor shops opened by the Lv35 armor quest.
const LV35_JOB_ARMOR: [u32; 29] = [
    60001600, 60002300, 60001400, 60002400, 60001500, 60001300, 60000050, 50005500, 50003850, 50006900, 50012600,
    50004100, 50006800, 50007500, 50004600, 50004301, 50007601, 50007700, 50004700, 50005300, 50005200, 50007000,
    50003900, 50007100, 50004000, 50004400, 50007200, 50007300, 50004500,
];

/// Minnie Du (18001694), Amis' Airship (map 20081002): tutorial step nine; finishes it when the PC shows a Lv35 job
/// armor.
pub const MINNIE_DU: EventDef = event_def(18001694, "Script.M20081002.S18001694", EventKind::Npc, minnie_du);

fn minnie_du(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, TutorialStep::Step9Done)? {
            return ctx.say_t(131, "That outfit really suits you!$R;", MINNIE);
        }
        // security: the step advances only after step eight, so a lesson cannot be skipped
        if !lesson_open(ctx, TutorialStep::Step8Done, TutorialStep::Step9Done)? {
            return ctx.say_t(131, "Hehe, I love pretty clothes!$R;", MINNIE);
        }
        let mut shown = false;
        for id in LV35_JOB_ARMOR {
            shown |= ctx.count_item(id)? > 0;
        }
        if !shown {
            ctx.say_t(131, "Hello! I'm Minnie Du.$R;$PEach job has its own clothes,$R;made just for it!$R;", MINNIE)?;
            ctx.say_t(131, "The armor shops in Uptown sell$R;Lv35 job armor once you help$R;the shopkeepers out.$R;$PGet one and show it to me!$R;", MINNIE)?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(131, "Oh! That's a Lv35 job armor!$R;$RIt looks wonderful!$R;$PJob clothes are stylish and$R;useful at the same time.$R;", MINNIE)?;
        ctx.say_t(131, "Go tell Teacher Amis$R;all about it!$R;", MINNIE)?;
        finish_step(ctx, TutorialStep::Step9Done)?;
        ctx.navigate(0, 0)
    })
}

// ---- Weapon Enhancement Teacher Shumid (18001691) ---------------------------------------------------------------

const SHUMID: &str = "Shumid";

/// Weapon Enhancement Teacher Shumid (18001691), Amis' Airship (map 20081002): tutorial step ten; explains weapon
/// enhancement on the first talk and finishes the step on the next.
pub const SHUMID_EVENT: EventDef = event_def(18001691, "Script.M20081002.S18001691", EventKind::Npc, shumid);

fn shumid(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, TutorialStep::Step10Done)? {
            return ctx.say_t(131, "Keep your weapon strong$R;and it will never let you down!$R;", SHUMID);
        }
        // security: the step advances only after step nine, so a lesson cannot be skipped
        if !lesson_open(ctx, TutorialStep::Step9Done, TutorialStep::Step10Done)? {
            return ctx.say_t(131, "A good weapon needs$R;good care.$R;", SHUMID);
        }
        if sub_step(ctx)? < 2 {
            ctx.say_t(131, "I'm Shumid, the Weapon$R;Enhancement Teacher.$R;$PWeapons and armor can be made$R;stronger with Enhancement Crystals.$R;", SHUMID)?;
            ctx.say_t(131, "The ECO Ticket Collector in Uptown$R;trades tickets for crystals.$R;$PEnhancement can fail,$R;so think it over first!$R;", SHUMID)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            return ctx.say_t(131, "Talk to me once more$R;when you've got it!$R;", SHUMID);
        }
        ctx.say_t(131, "Good! Now you know how to$R;make your gear stronger.$R;$PGo report to Teacher Amis!$R;", SHUMID)?;
        finish_step(ctx, TutorialStep::Step10Done)?;
        ctx.navigate(0, 0)
    })
}

// ---- Paper Theater (18001791), the dream ------------------------------------------------------------------------

const DREAM: u32 = 50229000;
const DREAM_X: u8 = 15;
const DREAM_Y: u8 = 22;
const THEATER: &str = "? ? ?";

/// Paper Theater (18001791), ...In a Dream...? (map 50229000): the story of tutorial step eleven, then wakes the PC
/// on Amis' Airship.
pub const PAPER_THEATER: EventDef = event_def(18001791, "Script.M50229000.S18001791", EventKind::Npc, paper_theater);

fn paper_theater(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lesson_open(ctx, TutorialStep::Step10Done, TutorialStep::Step11Done)? {
            ctx.say_t(131, "Once upon a time, a young$R;adventurer set out from a$R;floating garden...$R;", THEATER)?;
            ctx.say_t(131, "Along the way, they met$R;friends, found treasures,$R;and grew strong.$R;$PBut strength alone was not$R;what they were looking for.$R;", THEATER)?;
            ctx.say_t(131, "What do you wish for,$R;adventurer?$R;$PKeep that wish in your heart,$R;and it will guide you.$R;$P...The story ends here.$R;", THEATER)?;
        } else {
            ctx.say_t(131, "...$R;", THEATER)?;
        }
        ctx.say_npc_t(0, 0, "You wake up...$R;", " ")?;
        ctx.warp(20081002, 13, 20)
    })
}

// ---- Pepen (18001597) -------------------------------------------------------------------------------------------

const PEPEN: &str = "Pepen";
const PEPEN_SET: &str = "Tutorial_PepenSet";

/// True once Pepen's starter set was handed out: the sub step is 2, or the set's own once key is held.
fn pepen_set_given(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP] >= 2 || pc.c_int[PEPEN_SET] == 1)
}

/// Pepen (18001597), Sky Garden Courtyard (map 30201000): tutorial step seven, hands out a starter weapon, boots,
/// a pouch and potions, then Pepen's Hat on the report back.
pub const PEPEN_EVENT: EventDef = event_def(18001597, "Script.M10001000.S18001597", EventKind::Npc, pepen);

fn pepen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, TutorialStep::Step7Done)? {
            return ctx.say_t(131, "Hello again!$R;$RDid you like the equipment?$R;", PEPEN);
        }
        // security: the set's own once key also leads to the report back, so a sub step reset by another NPC
        // cannot repeat the set
        if pepen_set_given(ctx)? {
            ctx.say_t(131, "You got everything?$R;$RGreat! You look much better now!$R;$PHere, take this hat too!$R;", PEPEN)?;
            // gift: once: Step7Done is set below in the same segment
            ctx.give_item(10063705, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Pepen's Hat!$R;", " ")?;
            ctx.say_t(131, "Now go report to Teacher Amis$R;at the Sky Garden!$R;", PEPEN)?;
            set(ctx, TutorialStep::Step7Done)?;
            set_sub_step(ctx, 0)?;
            return ctx.navigate(0, 0);
        }

        ctx.say_t(131, "Hello there!$R;$RI'm Pepen!$R;$PTeacher Amis sent you?$R;$RTime for some shopping!$R;", PEPEN)?;
        ctx.say_t(131, "Let me help you pick out$R;some nice equipment.$R;$PFirst, choose a weapon!$R;", PEPEN)?;
        let weapon = ctx.select("Choose a weapon:", "", &["Hammer", "Spear", "Sword"]).await?;
        // security: a sub step of 2 is checked again after the menu, so a second run started while the menu is
        // open cannot hand out a second set
        if pepen_set_given(ctx)? {
            return Ok(());
        }
        match weapon {
            1 => {
                // gift: one weapon, once: the sub step is set to 2 below in the same segment
                ctx.give_item(50020200, 1, 0, 0)?;
                ctx.say_npc_t(0, 0, "Received a Hammer!$R;", " ")?;
            }
            2 => {
                // gift: one weapon, once: the sub step is set to 2 below in the same segment
                ctx.give_item(50020100, 1, 0, 0)?;
                ctx.say_npc_t(0, 0, "Received a Spear!$R;", " ")?;
            }
            3 => {
                // gift: one weapon, once: the sub step is set to 2 below in the same segment
                ctx.give_item(50054100, 1, 0, 0)?;
                ctx.say_npc_t(0, 0, "Received a Sword!$R;", " ")?;
            }
            _ => {}
        }
        // security: the sub step is set with the weapon, before the next menu wait, so leaving at that menu cannot
        // repeat the set
        set_sub_step(ctx, 2)?;
        // security: the set's own once key is set with the weapon, so no later sub step reset can repeat the set
        ctx.pc_mut(|pc| pc.c_int[PEPEN_SET] = 1)?;

        ctx.say_t(131, "Now choose some boots!$R;", PEPEN)?;
        let boots = ctx.select("Choose boots:", "", &["Long Boots", "Short Boots"]).await?;
        // security: the run ends when the sub step changed while the boots menu was open
        if ctx.pc_mut(|pc| pc.c_int[SUB_STEP])? != 2 || has(ctx, TutorialStep::Step7Done)? {
            return Ok(());
        }
        match boots {
            1 => {
                // gift: part of the once-only set above
                ctx.give_item(60108900, 1, 0, 0)?;
                ctx.say_npc_t(0, 0, "Received Long Boots!$R;", " ")?;
            }
            2 => {
                // gift: part of the once-only set above
                ctx.give_item(60032300, 1, 0, 0)?;
                ctx.say_npc_t(0, 0, "Received Short Boots!$R;", " ")?;
            }
            _ => {}
        }
        // gift: part of the once-only set above
        ctx.give_item(50073500, 1, 0, 0)?;
        // gift: part of the once-only set above
        ctx.give_item(HP_POTION, 10, 0, 0)?;
        // gift: part of the once-only set above
        ctx.give_item(MP_POTION, 10, 0, 0)?;
        // gift: part of the once-only set above
        ctx.give_item(SP_POTION, 10, 0, 0)?;
        ctx.say_npc_t(0, 0, "Received a Pouch!$R;Received HP Potions x10,$R;MP Potions x10, SP Potions x10!$R;", " ")?;
        ctx.say_t(131, "There! You're all set!$R;$PNow go visit the Jewelry Shop$R;and Tailor Shop in Uptown$R;to complete your outfit!$R;", PEPEN)?;
        set_sub_step(ctx, 2)?;
        ctx.navigate(0, 0)
    })
}

// ---- Flying Garden courtyard (map 30201001) ---------------------------------------------------------------------

const MARTHA_ID: u32 = 11001435;
const MARTHA: &str = "Martha";

/// Helm (11001436), Sky Garden Courtyard (map 30201001): Martha explains the helm.
pub const HELM: EventDef = event_def(11001436, "Script.M30201001.S11001436", EventKind::Npc, helm);

fn helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(MARTHA_ID, 131, "That's the Airship Garden's 'Helm'!$R;$RUsed for landing the Airship Garden,$R;or modifying it.$R;$RDon't worry,$R;no one besides me will operate it.$R;", MARTHA)
    })
}

const MARTHA_GARDEN_TEXT: &str = "$PThe Airship Garden is a flying home and garden!$R;$RIn the world of ECO,$R;you can have your own house and garden.$R;$PThe Airship Garden is built by craftsmen of 'Tonka'.$R;";

const MARTHA_GARDEN_REST: &str = "$RGathering parts is a bit difficult...$R;$POh right!$R;$RThere's a craftsman in a village, try to find him,$R;he's a really nice person,$R;and gives out parts for free every week!$R;$PI heard he's somewhere in the south...$R;$PThe Airship Garden!$R;$RIn the world of ECO,$R;is a very important means of transportation!$R;$PTo go to 'Mogo Island'$R;you must ride an Airship Garden!$R;$RThe airways are managed by armies and guilds.$R;$POrdinary people's Airship Gardens$R;can only be used as houses and gardens!$R;$ROnce the house is built, you can decorate it however you like!$R;You can let friends in,$R;or specify certain people to enter,$R;or choose not to open it.$R;$PEveryone according to their preferences,$R;can show a unique style!$R;$RAlso,$R;the Airship Garden can only land at designated locations!$R;$RIt can only land at airship-only 'Airports'!$R;$PActually, landing here isn't allowed.$R;$RWe made an exception just to show you!$R;$PWant to go inside the house?$R;$RWhen you want to go to the next stage,$R;just let me know!$R;";

/// Martha (11001435), Sky Garden Courtyard (map 30201001): explains the Flying Garden, hands out cookies and juice
/// once and flies the PC to East Acronia Plain.
pub const MARTHA_COURTYARD: EventDef = event_def(11001435, "Script.M30201001.S11001435", EventKind::Npc, martha_courtyard);

fn martha_courtyard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Beginner01::TalkedToMarsha)? {
            set(ctx, Beginner01::TalkedToMarsha)?;
            let text = format!("Welcome to the Airship Garden!$R;{MARTHA_GARDEN_TEXT}{MARTHA_GARDEN_REST}");
            return ctx.say_npc_t(MARTHA_ID, 131, &text, MARTHA);
        }

        if !has(ctx, Beginner02::GotCookiesAndJuice)? {
            ctx.say_npc_t(MARTHA_ID, 131, "Cookies are ready here!$R;Eat and rest a bit!$R;", MARTHA)?;
            pickup_sound(ctx)?;
            // gift: once: GotCookiesAndJuice is set below in the same segment
            ctx.give_item(10009450, 1, 0, 0)?;
            // gift: same snack gift
            ctx.give_item(10001600, 1, 0, 0)?;
            set(ctx, Beginner02::GotCookiesAndJuice)?;
            ctx.say_npc_t(0, 131, "Obtained 'Chipped Chocolate Cookie' and 'Juice'!$R;", " ")?;
        }
        if has(ctx, Beginner01::FoundItemsUnderBed)? {
            ctx.show_effect_on(11000938, 4520)?;
            ctx.wait(990)?;
            ctx.say_npc_t(MARTHA_ID, 131, "Aaah!!$R;$RIs this a 'Failed Synthesis Item'??$R;Where did this come from?$R;$RWhat? Flying Mouse found it?$R;$PSigh...$R;$PSince it was found, can't be helped.$R;$RCooking or synthesis sometimes fails!$R;What's produced then... is a 'Failed Synthesis Item'!$R;", MARTHA)?;
            ctx.show_effect_on(11000938, 4507)?;
            ctx.wait(990)?;
            ctx.say_npc_t(MARTHA_ID, 131, "It doesn't fail often,$R;just very~~~ rarely!!$R;", MARTHA)?;
            ctx.say_npc_t(MARTHA_ID, 134, "Sob...$R;$RI was going to take it to the antique shop later.$R;$PSo, going to the next stage now?$R;", MARTHA)?;
        }

        match ctx
            .select(
                "Go to the next stage?",
                "",
                &["Go to the next stage", "Tell me about the Airship Garden again", "Rest a bit more"],
            )
            .await?
        {
            1 => {
                ctx.say_npc_t(MARTHA_ID, 131, "Then let's go now!$R;$PHowever......$R;$RFrom that place earlier to the city,$R;it takes some time!$R;$PSo I'll use the Airship Garden$R;to take you there!$R;$PUsing the Airship Garden isn't really allowed.$R;$RBut helping a beginner should be fine!$R;$PNow let's depart!$R;", MARTHA)?;
                ctx.play_sound(2438, false, 100, 50)?;
                ctx.wait(1980)?;
                let x = ctx.random(171, 174)? as u8;
                let y = ctx.random(100, 103)? as u8;
                ctx.warp(10025001, x, y)
            }
            2 => {
                let text = format!("The Airship Garden is built by craftsmen of 'Tonka'!$R;{MARTHA_GARDEN_REST}");
                ctx.say_npc_t(MARTHA_ID, 131, &text, MARTHA)
            }
            _ => Ok(()),
        }
    })
}

// ---- Flying Garden courtyard (map 30201003) ---------------------------------------------------------------------

const HOTLINE: u32 = 10063700;

/// Martha (18000181), Sky Garden Courtyard (map 30201003): the welcome talk, cookies and juice once, and the Martha
/// Hotline while the PC holds none.
pub const MARTHA_HOTLINE: EventDef = event_def(18000181, "Script.M30201003.S18000181", EventKind::Npc, martha_hotline);

fn martha_hotline(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Beginner01::TalkedToMarsha)? {
            set(ctx, Beginner01::TalkedToMarsha)?;
            ctx.say_t(159, "Welcome to my Airship Garden!$R;My name is Martha!$R;Nice to meet you!$R;$PWasn't Emir's talk a bit long?$R;Emir is kind and thorough$R;when explaining things, that's good,$R;but the talk gets really long.$R;$PBy the way, is this your first time$R;on an Airship Garden, rookie adventurer?$R;$PThe Airship Garden,$R;to put it simply, just as the name says,$R;is a garden that flies in the sky.$R;In this world, you can have$R;your very own garden and home!$R;Once you build the house, you can freely$R;coordinate the inside too!$R;$PYou can have friends come visit,$R;or use it just by yourself.$R;$PThe Airship Garden is made by$R;craftsmen of 'Tonka'.$R;Gathering the parts might be$R;a little tough, though.$R;$POh, that's right!$R;When you go to town, ask around$R;about where the craftsman is.$R;He's a really friendly person, and they say$R;he gives out parts for free every week.$R;$PHaving an Airship Garden is convenient!$R;The places it can land are limited,$R;but you can travel to all kinds of places.$R;$PThat said, only within this world.$R;You can't travel to other worlds$R;with it, though.$R;", MARTHA)?;
            ctx.say_t(131, "By the way, did you know?$R;Unlike us Emils,$R;Titanians and Dominions,$R;once they reach a certain age,$R;come to this Emil world.$R;$PThe Titanians come to search for$R;some important 'mission'......$R;is what I've heard.$R;But what that mission is,$R;and things about the Titanian world,$R;their memories are sealed away.$R;$PSo the Titanian world$R;is still full of mysteries, and the details$R;are unknown.$R;$PThe Dominions are said to come$R;to this world seeking battle......$R;is what's said, but that's not$R;necessarily accurate.$R;$PI heard from a Dominion friend that$R;the Dominion world has been$R;at war for a very long time.$R;The invaders from other worlds are powerful,$R;and to gain the strength to oppose them$R;the Dominions come to this world.$R;$PThere are all kinds of people in both.$R;Of course, the same goes for us Emils.$R;$PSo please get along with$R;people of other races too.$R;$RThat said, nice to meet you again.$R;Let's be friends too!$R;", MARTHA)?;
            return ctx.say_t(131, "Well then, until we arrive at Acropolis$R;it'll take a little time, so$R;have a look around the house!$R;", MARTHA);
        }

        if ctx.count_item(HOTLINE)? >= 1 {
            return ctx.say_t(131, "Try selecting 'Talk to Martha'!$R;", MARTHA);
        }
        if !has(ctx, Beginner02::GotCookiesAndJuice)? {
            ctx.say_t(131, "Yes, the snacks are ready!$R;Take a little rest.$R;", MARTHA)?;
            ctx.show_effect_on(18000181, 4520)?;
            ctx.wait(990)?;
            pickup_sound(ctx)?;
            // gift: once: GotCookiesAndJuice is set below in the same segment
            ctx.give_item(10009450, 1, 0, 0)?;
            // gift: same snack gift
            ctx.give_item(10001600, 1, 0, 0)?;
            set(ctx, Beginner02::GotCookiesAndJuice)?;
        }
        if has(ctx, Beginner01::FoundItemsUnderBed)? {
            ctx.show_effect_on(11000938, 4520)?;
            ctx.wait(990)?;
            ctx.say_t(131, "Aaaah!!$R;$RTh-That's a 'Failed Synthesis Item'...!!$R;Where did you...!?$R;Eh, Momo found it!?$R;$P......haa~.$R;$PWell, if it was found, can't be helped.$R;Cooking and synthesis can fail$R;sometimes.$R;A 'Failed Synthesis Item' is what's made then......$R;", MARTHA)?;
            ctx.show_effect_on(18000181, 4507)?;
            ctx.wait(990)?;
            ctx.say_t(131, "Just sometimes!$R;Just very~~~~~ rarely, okay!!$R;", MARTHA)?;
            ctx.say_t(134, "Ugh...$R;I was going to take it to$R;the junk shop later$R;without anyone seeing......$R;", MARTHA)?;
            ctx.say_t(131, "Now then,$R;we're about to$R;head full speed toward$R;Acropolis City!$R;$POh, but before that,$R;here, take this!$R;", MARTHA)?;
            ctx.say_t(131, "That is called the$R;Martha Hotline.$R;It's a handy item that lets you$R;talk to me anytime, anywhere!$R;$PFrom now on, when you're out$R;adventuring and run into trouble,$R;or don't know what to do,$R;use the Martha Hotline!$R;$PI'll give you advice$R;about where to go and$R;what to do!$R;And as another feature,$R;there's the Multi Channel!$R;$PThe Multi Channel has a$R;'Beginner Bulletin Board' for$R;asking other adventurers questions, and$R;a 'Help Function' with all kinds of$R;hints about adventuring!$R;$PWell, even though I'm not Emir,$R;'practice makes perfect'!$R;Try using it right away and$R;select 'Talk to Martha'!$R;", MARTHA)?;
            // gift: the hotline is handed out only while the PC holds none, checked above in the same segment
            ctx.give_item(HOTLINE, 1, 0, 0)?;
        }
        Ok(())
    })
}

/// Garden exit (10001315), Sky Garden Courtyard (map 30201003): leads into the Sky Garden room (map 30202002).
pub const GARDEN_EXIT: EventDef = event_def(10001315, "Script.庭外.S10001315", EventKind::Npc, garden_exit);

fn garden_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(30202002, 9, 14) })
}

// ---- Flying Garden room (maps 30202000, 30202001, 30202002) -----------------------------------------------------

const PANEL_TEXT: &str = "This is the Airship Garden's 'Operation Panel'!$R;$ROn the Airship Garden, using this 'Operation Panel'$R;and the 'Helm' outside,$R;you can change wall or floor patterns!$R;$PTonka craftsmen sell$R;items like floors, wallpaper, furniture, etc.!$R;$RAlso, some furniture$R;is produced by skills owned by certain specific jobs.$R;$PIf you have an Airship Garden,$R;please craft a unique Airship Garden with personality!$R;";

fn control_panel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, PANEL_TEXT, " ") })
}

/// The Flying Mouse finds the Failed Synthesis Item under the bed once; `npc` is the mouse's own id.
async fn flying_mouse(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    const MOUSE: &str = "Flying Mouse";
    if has(ctx, Beginner01::FoundItemsUnderBed)? {
        return ctx.say_npc_t(npc, 0, "...$R;", MOUSE);
    }
    ctx.say_npc_t(npc, 0, "...$R;$R(Looking under the bed)$R;", MOUSE)?;
    ctx.say_npc_t(0, 0, "Huh?$R;Is there something under the bed?$R;", " ")?;
    pickup_sound(ctx)?;
    // gift: once: FoundItemsUnderBed is set below in the same segment
    ctx.give_item(10001250, 1, 0, 0)?;
    set(ctx, Beginner01::FoundItemsUnderBed)?;
    ctx.say_npc_t(0, 0, "Obtained 'Failed Synthesis Item'!$R;", " ")
}

/// Control Panel (11000940), Sky Garden Room (map 30202000): explains the operation panel.
pub const CONTROL_PANEL: EventDef = event_def(11000940, "Script.M30202000.S11000940", EventKind::Npc, control_panel);

/// Flying Mouse (11000939), Sky Garden Room (map 30202000): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE: EventDef = event_def(11000939, "Script.M30202000.S11000939", EventKind::Npc, flying_mouse_1);

fn flying_mouse_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 11000939))
}

/// Control Panel (11001438), Sky Garden Room (map 30202001): explains the operation panel.
pub const CONTROL_PANEL_2: EventDef = event_def(11001438, "Script.M30202001.S11001438", EventKind::Npc, control_panel);

/// Flying Mouse (11001437), Sky Garden Room (map 30202001): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE_2: EventDef = event_def(11001437, "Script.M30202001.S11001437", EventKind::Npc, flying_mouse_2);

fn flying_mouse_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 11001437))
}

/// Flying Mouse (18000182), Sky Garden Room (map 30202002): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE_3: EventDef = event_def(18000182, "Script.M30202002.S18000182", EventKind::Npc, flying_mouse_3);

fn flying_mouse_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 18000182))
}

pub static EVENTS: &[EventDef] = &[
    TEACHER_AMIS,
    PEPEN_EVENT,
    QUEST_COUNTER,
    MINNIE_DU,
    SHUMID_EVENT,
    PAPER_THEATER,
    HELM,
    MARTHA_COURTYARD,
    MARTHA_HOTLINE,
    GARDEN_EXIT,
    CONTROL_PANEL,
    FLYING_MOUSE,
    CONTROL_PANEL_2,
    FLYING_MOUSE_2,
    FLYING_MOUSE_3,
];
