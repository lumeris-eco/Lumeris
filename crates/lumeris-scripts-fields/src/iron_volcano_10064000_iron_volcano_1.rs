//! Iron Volcano, Killer Bee Pass and Bee's Den: Mio's assassin trial, the Salamanders (skill point, heart and Flame
//! Elixir), the western subjugation soldier, and the signposts and signboards.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_03, Job2X_09, NBDLFlags, SRFSLFlags, THSFlags};

// ---- Iron Volcano: Mio (11000592) --------------------------------------------------------------------------------

const ASSASSIN_MEDICINE_4: u32 = 10000352;

/// Mio (11000592), Iron Volcano (map 10064000): asks the fourth assassin trial question and hands out Assassin's
/// Secret Medicine 4.
pub const MIO: EventDef = event_def(11000592, "Script.M10064000.S11000592", EventKind::Npc, mio);

/// Gives Assassin's Secret Medicine 4 and marks the answer as right, or records that the bag was full.
fn give_medicine(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.check_inventory(ASSASSIN_MEDICINE_4, 1)? {
        // gift: trial reward, only reachable through the fourth-question flags
        ctx.give_item(ASSASSIN_MEDICINE_4, 1, 0, 0)?;
        ctx.say(131, "Obtained one 'Assassin's Secret Medicine 4'.$R;")?;
        ctx.say(131, "Consider this part of your training!$R;")?;
        return ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Job2X_03::MissedMedicine4, false);
            pc.c_mask.set_flag(Job2X_03::Question4Correct, true);
        });
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::MissedMedicine4, true))?;
    ctx.say(131, "...Your inventory is full. Sort it out and come back.$R;")
}

fn mio(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let [q4_right, q4_wrong, missed4, q1, q2, q3, started] = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            [
                c(Job2X_03::Question4Correct),
                c(Job2X_03::Question4Wrong),
                c(Job2X_03::MissedMedicine4),
                c(Job2X_03::Question1Correct),
                c(Job2X_03::Question2Correct),
                c(Job2X_03::Question3Correct),
                c(Job2X_03::JobChangeStarted),
            ]
        })?;
        if q4_right {
            // security: the medicine is given once; a traded or sold one is not replaced
            return ctx.say(131, "Let me see,$R;you've gathered the medicine?$R;$RPlease return quickly, alright?$R;$PBe careful.$R;");
        }
        if q4_wrong {
            return ctx.say(131, "...$R;$P...$R;$RGet out of my sight.$R;");
        }
        if missed4 {
            // security: a delayed give also records the right answer, so the question is not asked again
            return give_medicine(ctx);
        }
        if q1 && q2 && q3 {
            ctx.say(131, "...$R;$P...$R;$RIt's so hot...$R;$P...$R;$PAh, it's scorching.$R;Isn't there anything that can be done?$R;")?;
            match ctx
                .select("What should I do?", "", &["Norton is cooler", "Just take off your clothes", "A calm heart cools the body"])
                .await?
            {
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question4Wrong, true))?;
                    ctx.say(131, "...$R;$P...$R;$RThat place isn't cool,$R;it's freezing cold.$R;")?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_03::Question4Wrong, true))?;
                    ctx.say(131, "...$R;$P...$R;$RAh, are you crazy?$R;")?;
                }
                3 => {
                    ctx.say(131, "...$R;$P...$R;$RA calm heart cools the body?$R;What is that?$R;$PHere, take this!$R;")?;
                    give_medicine(ctx)?;
                }
                _ => {}
            }
            return Ok(());
        }
        if started {
            return ctx.say(131, "...$R;$P...$R;$RHow annoying......$R;");
        }
        ctx.say(131, "...$R;$P...$R;$RIt's so hot...$R;")
    })
}

// ---- Iron Volcano: Salamanders (11000327, 11000328, 11000329, 11000577) -------------------------------------------

/// Salamander (11000327), Iron Volcano (map 10064000): grants one skill point on the first talk and warns about the
/// Fire Phoenix's lair.
pub const SALAMANDER_GUARD: EventDef =
    event_def(11000327, "Script.M10064000.S11000327", EventKind::Npc, salamander_guard);

fn salamander_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(THSFlags::SalamanderFirstTalk))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(THSFlags::SalamanderFirstTalk, true))?;
            ctx.say(131, "Receive the protection of the flames.$R;")?;
            ctx.skill_point_bonus(0, 1)?;
            ctx.wait(2000)?;
            ctx.play_sound(3087, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(2000)?;
            ctx.say(131, "Skill points increased by 1.$R;")?;
        }
        ctx.say(131, "...$R;This is the sacred ground of the fire spirits.$R;Our chief, the Fire Phoenix,$R;sleeps in the deepest part of the lava,$R;where the flames burn the hottest.$R;$PA human body could not withstand it.$R;Please turn back.$R;")
    })
}

/// Salamander (11000328), Iron Volcano (map 10064000): remembers the Salamander whose heart the player took.
pub const SALAMANDER_ELDER: EventDef =
    event_def(11000328, "Script.M10064000.S11000328", EventKind::Npc, salamander_elder);

fn salamander_elder(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_09::GotSalamanderHeart))? {
            return ctx.say(131, "That child has disappeared.$R;$RNow it has entered your heart$R;and is watching over you.$R;");
        }
        ctx.say(131, "...$R;")
    })
}

/// Salamander (11000329), Iron Volcano (map 10064000): a short remark.
pub const SALAMANDER_DRY: EventDef = event_def(11000329, "Script.M10064000.S11000329", EventKind::Npc, salamander_dry);

fn salamander_dry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Has it been a bit dry lately?$R;I should rub some lotion on the soles of my feet.$R;")
    })
}

const CAPTURED_SALAMANDER: u32 = 10013850;
const SALAMANDER_HEART: u32 = 10014200;
const VOLCANIC_ROCK: u32 = 10011308;
const BIRD_BEAK: u32 = 10007650;
const DIM_ASH: u32 = 10001111;
const FLAME_ELIXIR: u32 = 10000601;
const ELIXIR_MATERIALS: &str = "The materials are$R;'Volcanic Rock'$R;'Bird Beak'$R;'Dim Ash'$R;That's all of them.$R;";

/// Salamander (11000577), Iron Volcano (map 10064000): turns a captured Salamander into the Salamander's Heart for
/// the Tatarabe job change, and makes the Flame Elixir from Volcanic Rock, Bird Beak and Dim Ash.
pub const SALAMANDER_SMITH: EventDef =
    event_def(11000577, "Script.M10064000.S11000577", EventKind::Npc, salamander_smith);

/// Trades the three materials for a Flame Elixir, or lists the materials with `closing` appended.
fn flame_elixir(ctx: &mut ScriptCtx, closing: &str) -> ScriptResult {
    if ctx.count_item(VOLCANIC_ROCK)? >= 1 && ctx.count_item(BIRD_BEAK)? >= 1 && ctx.count_item(DIM_ASH)? >= 1 {
        ctx.say(131, "You've collected them all?$R;Brought everything back?$R;Wait a moment.$R;$P...$R;$P...$R;$P...$R;$PHere.$R;$RThe 'Flame Elixir' I promised you.$R;$RTake it.$R;")?;
        // security: the materials and the elixir change hands in one step
        if ctx.exchange(&[(VOLCANIC_ROCK, 1), (BIRD_BEAK, 1), (DIM_ASH, 1)], &[(FLAME_ELIXIR, 1)])? {
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(NBDLFlags::AcceptedMedicineQuest, false);
                pc.c_mask.set_flag(NBDLFlags::MedicineNotObtained, false);
            })?;
            return ctx.say(131, "Gave him one 'Volcanic Rock'.$R;Gave him one 'Bird Beak'.$R;Gave him one 'Dim Ash'.$R;Obtained one 'Flame Elixir'.$R;");
        }
        return ctx.say(131, "Your inventory is too full. Sort it out and come back.$R;");
    }
    ctx.say(131, &format!("{ELIXIR_MATERIALS}{closing}"))
}

fn salamander_smith(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (tatarabe, heart_started, got_heart, not_obtained, accepted) = ctx.pc_mut(|pc| {
            (
                pc.job == PcJob::TATARABE,
                pc.c_mask.test_flag(Job2X_09::JobChangeStarted),
                pc.c_mask.test_flag(Job2X_09::GotSalamanderHeart),
                pc.c_mask.test_flag(NBDLFlags::MedicineNotObtained),
                pc.c_mask.test_flag(NBDLFlags::AcceptedMedicineQuest),
            )
        })?;
        if tatarabe && heart_started && !got_heart {
            if ctx.count_item(CAPTURED_SALAMANDER)? >= 1 {
                if ctx.pc_mut(|pc| pc.marionette.is_some())? {
                    return ctx.say(131, "Please dismiss your marionette first.$R;");
                }
                ctx.say(131, "Are you mentally prepared?$R;$RWait a moment, that child$R;wants to speak with you.$R;Will you listen?$R;")?;
                if ctx.select("Will you listen?", "", &["Listen", "Not now"]).await? != 1 {
                    return Ok(());
                }
                // security: the captured Salamander is taken in the same step as the heart is given, after the menu
                if !ctx.exchange(&[(CAPTURED_SALAMANDER, 1)], &[(SALAMANDER_HEART, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_09::GotSalamanderHeart, true))?;
                ctx.show_effect_on(12003000, 8015)?;
                ctx.wait(3000)?;
                ctx.say(131, "Hello.$R;I think this is the first time we've spoken.$R;$RI know why you came here.$R;$P...You need my heart, don't you?$R;It's alright, don't be too sad.$R;$REven if I give you my heart,$R;I won't die.$R;$PGiving you my heart$R;means becoming one with you,$R;the closest possible bond.$R;$RSo it's not a bad thing.$R;$PBut once we become one,$R;I won't be able to bicker with you,$R;nor chat with you anymore.$R;$RThat is my only small regret.$R;$P...$R;$PCould you do one more thing for me?$R;Would you give me a name?$R;$RI'm about to disappear,$R;so please give me a name$R;to prove that I once existed.$R;")?;
                // input kind 4 is the pet rename box
                let name = ctx.input_box("Please give me a name.", 4).await?;
                ctx.say(131, &format!("{name}...$R;$PWhat a wonderful name. Thank you.$R;$RI'm truly happy.$R;$RNow, I must go.$R;Farewell!$R;"))?;
                ctx.fade(1, 0)?;
                ctx.wait(3000)?;
                ctx.fade(0, 0)?;
                return ctx.say(131, "Obtained 'Salamander's Heart'.$R;");
            }
            return ctx.say(131, "...$RYou wish to forge the embodiment of fire upon yourself?$R;$PThe embodiment of fire is the Salamander.$R;If you consume a Salamander's heart,$R;the Salamander will dwell within you,$R;and the blacksmith's flames$Rwill not harm your toughened body.$R;Go and bring back a Salamander.$R;");
        }
        if not_obtained {
            return flame_elixir(ctx, "$PI'll be waiting!$R;");
        }
        if accepted {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(NBDLFlags::MedicineNotObtained, true))?;
            ctx.say(131, "Someone asked you to fetch an elixir?$R;$RSorry, I'm out of elixirs.$R;$PAh! Don't worry.$R;If you bring the materials, I can make one for you.$R;Let me tell you the materials now.$R;Bring them and I'll make it for you.$R;The materials can be$R;dropped by monsters around here.$R;$RNow I've told you.$R;")?;
            return flame_elixir(ctx, "$PWaiting for your good news!$R;");
        }
        ctx.say(131, "...$R;")
    })
}

// ---- Iron Volcano: Signpost (12002056) ---------------------------------------------------------------------------

/// Signpost (12002056), Iron Volcano (map 10064000): points to the Iron Sauce Federation.
pub const IRON_VOLCANO_SIGNPOST: EventDef =
    event_def(12002056, "Script.M10064000.S12002056", EventKind::Npc, iron_volcano_signpost);

fn iron_volcano_signpost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Continue ahead to reach the 'Iron Sauce Federation'.$R;") })
}

// ---- Killer Bee Pass: Beehive sign, Garu, border guard, signposts, subjugation soldier ----------------------------

/// 'Beehive' sign (12002038), Killer Bee Pass (map 10020000): warns about the Bee Hive.
pub const BEEHIVE_SIGN: EventDef = event_def(12002038, "Script.M10020000.S12002038", EventKind::Npc, beehive_sign);

fn beehive_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "'Bee Hive'$R;$RA dangerous cave with many bees$R;If you're afraid of bugs, be careful$R;")
    })
}

/// Garu (11000105), Killer Bee Pass (map 10020000): talks about the killer bee nests.
pub const GARU: EventDef = event_def(11000105, "Script.M10020000.S11000105", EventKind::Npc, garu);

fn garu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the roll is always 1, so the directions never show
        match ctx.random(1, 1)? {
            1 => ctx.say(131, "There seem to be many killer bee nests around here$R;Probably why there are killer bees everywhere outside$R;It's really hard to walk through$R;"),
            2 => ctx.say(131, "Heading east leads to Acropolis$R;Heading west leads to the Isle of the Undying$R;"),
            _ => Ok(()),
        }
    })
}

/// Morgan Border Guard (11000305), Killer Bee Pass (map 10020000): blocks the way.
pub const MORGAN_BORDER_GUARD: EventDef =
    event_def(11000305, "Script.M10020000.S11000305", EventKind::Npc, morgan_border_guard);

fn morgan_border_guard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "No entry beyond this point$RPlease go back$R;") })
}

/// Signpost (12002015), Killer Bee Pass (map 10020000): points south.
pub const KILLER_BEE_SIGNPOST_SOUTH: EventDef =
    event_def(12002015, "Script.M10020000.S12002015", EventKind::Npc, killer_bee_signpost_south);

fn killer_bee_signpost_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "South: Isle of the Undying and Battleship Island$R;") })
}

/// Signpost (12002016), Killer Bee Pass (map 10020000): points west and south.
pub const KILLER_BEE_SIGNPOST_WEST: EventDef =
    event_def(12002016, "Script.M10020000.S12002016", EventKind::Npc, killer_bee_signpost_west);

fn killer_bee_signpost_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "West: Isle of the Undying$R;South: Battleship Island$R;") })
}

const SOLDIER_MENU: [&str; 3] = ["Subjugate the Bee Hive!", "Listen to Stinger Bee strategy", "Nothing"];

/// West Subjugation Soldier (11000325), Killer Bee Pass (map 10020000): explains the Bee Hive and the Stinger Bee
/// strategy to players of level 15 or less.
pub const WEST_SUBJUGATION_SOLDIER: EventDef =
    event_def(11000325, "Script.M10020000.S11000325", EventKind::Npc, west_subjugation_soldier);

fn west_subjugation_soldier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, talked) =
            ctx.pc_mut(|pc| (pc.level(), pc.c_mask.test_flag(SRFSLFlags::WestArmySoldierFirstTalk)))?;
        if level > 15 {
            return ctx.say(131, "Inside is the 'Bee Hive'$R;$RFor an experienced adventurer like you$R;it would be a bit boring$R;Let's leave this to the young adventurers!$R;");
        }
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(SRFSLFlags::WestArmySoldierFirstTalk, true))?;
            ctx.say(131, "Inside is the 'Bee Hive'$R;Bees come out from the cracks in the ground$R;$PThe investigation team determined$R;they are giant honey bees called 'Stinger Bees'$R;$RWe decided to drive them off... I was given the order...$R;$PYou'll see when you go in$R;but I hate the monsters inside...$R;It's not that I can't do it$R;but I have a fear of bugs...$R;$RCould you help drive them off?$R;")?;
        }
        // intentional: only the strategy choice loops; the quest choice ends the talk without offering the quest
        while ctx.select("What would you like to do?", "", &SOLDIER_MENU).await? == 2 {
            ctx.say(131, "Around the Stinger Bees there are bees called 'Hornets'$R;blood-red bees$R;$PIf you try to take down Stinger Bees and Hornets at once$R;you'll be wiped out instantly$R;$RFirst figure out how to separate the monsters$R;$PThe strategy we usually use is$R;the 'Marathon Plan!'$R;$RPick someone with stamina$R;and have them sprint around those monsters to draw their attention$R;$PMeanwhile, the other team members in hiding$R;pick off the Hornets one by one$R;$RBecause Hornets have high evasion$R;they're harder to hit$R;Magic attacks make it easier$R;$PAfter killing the Hornets, the whole team attacks the Stinger Bees$R;they'll go down easily$R;")?;
        }
        Ok(())
    })
}

// ---- Bee's Den: shortcut sign and signboards (12002039..12002051) -------------------------------------------------

/// Declares a Bee's Den sign that shows one text.
macro_rules! bee_sign {
    ($(#[$m:meta])* $name:ident, $f:ident, $id:literal, $text:literal) => {
        $(#[$m])*
        pub const $name: EventDef =
            event_def($id, concat!("Script.M20004002.S", stringify!($id)), EventKind::Npc, $f);

        fn $f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(async move { ctx.say(131, $text) })
        }
    };
}

bee_sign!(
    /// 'Shortcut' sign (12002039), Bee's Den (map 20004002): marks the shortcut to Killer Bee Valley.
    BEE_DEN_SHORTCUT, bee_den_shortcut, 12002039,
    "Shortcut to 'Killer Bee Valley'$R;Be careful when passing through!!$R;"
);
bee_sign!(
    /// Signboard (12002040), Bee's Den (map 20004002): a note about a strange bag.
    BEE_DEN_SIGN_BAG, bee_den_sign_bag, 12002040,
    "What's written here...?$R;$PA strange aroma comes from the bag$R;Other than strange mushrooms and Jericho$R;there's nothing in here??$R;"
);
bee_sign!(
    /// Signboard (12002041), Bee's Den (map 20004002): the Mandrake Carrot's diary.
    BEE_DEN_SIGN_MANDRAKE, bee_den_sign_mandrake, 12002041,
    "Mandrake Carrot's Diary$R;$PToday was a tiring day$R;Master made a nutrient supplement for me$R;$RHe mixed honey and herbs$R;and watered the soil with an unknown tool$R;letting me absorb it all$R;$PVery... very tasty$R;"
);
bee_sign!(
    /// Signboard (12002042), Bee's Den (map 20004002): a note on pet food.
    BEE_DEN_SIGN_PET_FOOD, bee_den_sign_pet_food, 12002042,
    "Been working on developing pet food for days...$R;Working non-stop all day... I'm exhausted$R;$PCan I make food that all pets love?$R;$RInvestigated what pets prefer$R;Crab-flavored food$R;$PCrawling bugs seem to like...$R;"
);
bee_sign!(
    /// Signboard (12002043), Bee's Den (map 20004002): Pamela's warning about the northern passage.
    BEE_DEN_SIGN_PAMELA, bee_den_sign_pamela, 12002043,
    "The northern passage is very dangerous!$R;Those without confidence should take the western passage$R;Of course, I'm going north!$R;         Adventurer Pamela$R;"
);
bee_sign!(
    /// Signboard (12002044), Bee's Den (map 20004002): Jiajia's nightmare.
    BEE_DEN_SIGN_NIGHTMARE, bee_den_sign_nightmare, 12002044,
    "Woke up in the morning, and there was a pet beside me!!!$R;$PWhat was a sweet dream......$R;turned into the worst nightmare of my life$R;               Adventurer Jiajia$R;"
);
bee_sign!(
    /// Signboard (12002045), Bee's Den (map 20004002): Jiajia on worker bees being born.
    BEE_DEN_SIGN_BIRTH, bee_den_sign_birth, 12002045,
    "Have you ever seen the moment a worker bee$R;is born among insects?$R;If you haven't seen it, you're luckier$R;$PHow are they born?$R;Those who've seen grasshoppers being born$R;can easily imagine... ugh!!$R;$PI'm never coming back here again!$R;                   Adventurer Jiajia$R;"
);
bee_sign!(
    /// Signboard (12002046), Bee's Den (map 20004002): the scent of honey.
    BEE_DEN_SIGN_HONEY, bee_den_sign_honey, 12002046,
    "Looking through the cracks of this hive$R;the scent of honey wafts out$R;$RThat's why the flying insects gather here$R;"
);
bee_sign!(
    /// Signboard (12002047), Bee's Den (map 20004002): a joke about the many signboards.
    BEE_DEN_SIGN_RENAME, bee_den_sign_rename, 12002047,
    "A dungeon covered in signboards$R;Maybe renaming it that wouldn't be a bad idea$R;"
);
bee_sign!(
    /// Signboard (12002048), Bee's Den (map 20004002): a note on worker bees.
    BEE_DEN_SIGN_WORKERS, bee_den_sign_workers, 12002048,
    "Worker bees may be weak, but they're actually dangerous$R;$RBecause they're very close to their family and companions$R;$PWorking hard to care for the next generation$R;Animals and humans are alike$R;"
);
bee_sign!(
    /// Signboard (12002049), Bee's Den (map 20004002): the sound of bee wings.
    BEE_DEN_SIGN_WINGS, bee_den_sign_wings, 12002049,
    "Because of the sound of the bees' wings$R I'm starting to feel a bit on edge$R;$RWhat should I do?$R;"
);
bee_sign!(
    /// Signboard (12002050), Bee's Den (map 20004002): the healing needle leaves.
    BEE_DEN_SIGN_NEEDLES, bee_den_sign_needles, 12002050,
    "The needle leaves in this hive help restore HP$R;How about making potions with these?$R;"
);
bee_sign!(
    /// Signboard (12002051), Bee's Den (map 20004002): bees that crash into the wall.
    BEE_DEN_SIGN_WALL, bee_den_sign_wall, 12002051,
    "Sometimes there are bees$R;that fly too fast and crash into this wall$R;So be careful not to rush too quickly!$R;"
);

pub static EVENTS: &[EventDef] = &[
    MIO,
    SALAMANDER_GUARD,
    SALAMANDER_ELDER,
    SALAMANDER_DRY,
    SALAMANDER_SMITH,
    IRON_VOLCANO_SIGNPOST,
    BEEHIVE_SIGN,
    GARU,
    MORGAN_BORDER_GUARD,
    KILLER_BEE_SIGNPOST_SOUTH,
    KILLER_BEE_SIGNPOST_WEST,
    WEST_SUBJUGATION_SOLDIER,
    BEE_DEN_SHORTCUT,
    BEE_DEN_SIGN_BAG,
    BEE_DEN_SIGN_MANDRAKE,
    BEE_DEN_SIGN_PET_FOOD,
    BEE_DEN_SIGN_PAMELA,
    BEE_DEN_SIGN_NIGHTMARE,
    BEE_DEN_SIGN_BIRTH,
    BEE_DEN_SIGN_HONEY,
    BEE_DEN_SIGN_RENAME,
    BEE_DEN_SIGN_WORKERS,
    BEE_DEN_SIGN_WINGS,
    BEE_DEN_SIGN_NEEDLES,
    BEE_DEN_SIGN_WALL,
];
