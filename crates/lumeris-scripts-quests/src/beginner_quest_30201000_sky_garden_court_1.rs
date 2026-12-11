//! Beginner quest, Sky Garden (maps 30201000 to 30202002): Pepen, Martha and the Flying Garden courtyard and room.
//! Amis' airship tutorial lives in `amis_tutorial`.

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

// ---- Pepen (18001597) -------------------------------------------------------------------------------------------

const PEPEN: &str = "Pepen";
const PEPEN_SET: &str = "Tutorial_PepenSet";

/// True once Pepen's starter set was handed out: the sub step is 2, or the set's own once key is held.
fn pepen_set_given(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[SUB_STEP] >= 2 || pc.c_int[PEPEN_SET] == 1)
}

/// Pepen (18001597), Sky Garden Courtyard (map 30201000): tutorial step seven, hands out a starter weapon, boots,
/// a pouch and potions, then Pepen's Hat on the report back.
pub const PEPEN_EVENT: EventDef = event_def(
    18001597,
    "Script.M10001000.S18001597",
    EventKind::Npc,
    pepen,
);

fn pepen(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, TutorialStep::Step7Done)? {
            return ctx.say_t(
                131,
                "Hello again!$R;$RDid you like the equipment?$R;",
                PEPEN,
            );
        }
        // security: the set's own once key also leads to the report back, so a sub step reset by another NPC
        // cannot repeat the set
        if pepen_set_given(ctx)? {
            ctx.say_t(131, "You got everything?$R;$RGreat! You look much better now!$R;$PHere, take this hat too!$R;", PEPEN)?;
            // gift: once: Step7Done is set below in the same segment
            ctx.give_item(10063705, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Pepen's Hat!$R;", " ")?;
            ctx.say_t(
                131,
                "Now go report to Teacher Amis$R;at the Sky Garden!$R;",
                PEPEN,
            )?;
            set(ctx, TutorialStep::Step7Done)?;
            set_sub_step(ctx, 0)?;
            return ctx.navigate(0, 0);
        }

        ctx.say_t(
            131,
            "Hello there!$R;$RI'm Pepen!$R;$PTeacher Amis sent you?$R;$RTime for some shopping!$R;",
            PEPEN,
        )?;
        ctx.say_t(
            131,
            "Let me help you pick out$R;some nice equipment.$R;$PFirst, choose a weapon!$R;",
            PEPEN,
        )?;
        let weapon = ctx
            .select("Choose a weapon:", "", &["Hammer", "Spear", "Sword"])
            .await?;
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
        let boots = ctx
            .select("Choose boots:", "", &["Long Boots", "Short Boots"])
            .await?;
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
        ctx.say_npc_t(
            0,
            0,
            "Received a Pouch!$R;Received HP Potions x10,$R;MP Potions x10, SP Potions x10!$R;",
            " ",
        )?;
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
pub const MARTHA_COURTYARD: EventDef = event_def(
    11001435,
    "Script.M30201001.S11001435",
    EventKind::Npc,
    martha_courtyard,
);

fn martha_courtyard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, Beginner01::TalkedToMarsha)? {
            set(ctx, Beginner01::TalkedToMarsha)?;
            let text = format!(
                "Welcome to the Airship Garden!$R;{MARTHA_GARDEN_TEXT}{MARTHA_GARDEN_REST}"
            );
            return ctx.say_npc_t(MARTHA_ID, 131, &text, MARTHA);
        }

        if !has(ctx, Beginner02::GotCookiesAndJuice)? {
            ctx.say_npc_t(
                MARTHA_ID,
                131,
                "Cookies are ready here!$R;Eat and rest a bit!$R;",
                MARTHA,
            )?;
            pickup_sound(ctx)?;
            // gift: once: GotCookiesAndJuice is set below in the same segment
            ctx.give_item(10009450, 1, 0, 0)?;
            // gift: same snack gift
            ctx.give_item(10001600, 1, 0, 0)?;
            set(ctx, Beginner02::GotCookiesAndJuice)?;
            ctx.say_npc_t(
                0,
                131,
                "Obtained 'Chipped Chocolate Cookie' and 'Juice'!$R;",
                " ",
            )?;
        }
        if has(ctx, Beginner01::FoundItemsUnderBed)? {
            ctx.show_effect_on(11000938, 4520)?;
            ctx.wait(990)?;
            ctx.say_npc_t(MARTHA_ID, 131, "Aaah!!$R;$RIs this a 'Failed Synthesis Item'??$R;Where did this come from?$R;$RWhat? Flying Mouse found it?$R;$PSigh...$R;$PSince it was found, can't be helped.$R;$RCooking or synthesis sometimes fails!$R;What's produced then... is a 'Failed Synthesis Item'!$R;", MARTHA)?;
            ctx.show_effect_on(11000938, 4507)?;
            ctx.wait(990)?;
            ctx.say_npc_t(
                MARTHA_ID,
                131,
                "It doesn't fail often,$R;just very~~~ rarely!!$R;",
                MARTHA,
            )?;
            ctx.say_npc_t(MARTHA_ID, 134, "Sob...$R;$RI was going to take it to the antique shop later.$R;$PSo, going to the next stage now?$R;", MARTHA)?;
        }

        match ctx
            .select(
                "Go to the next stage?",
                "",
                &[
                    "Go to the next stage",
                    "Tell me about the Airship Garden again",
                    "Rest a bit more",
                ],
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
                let text = format!(
                    "The Airship Garden is built by craftsmen of 'Tonka'!$R;{MARTHA_GARDEN_REST}"
                );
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
pub const MARTHA_HOTLINE: EventDef = event_def(
    18000181,
    "Script.M30201003.S18000181",
    EventKind::Npc,
    martha_hotline,
);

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
            ctx.say_t(
                131,
                "Yes, the snacks are ready!$R;Take a little rest.$R;",
                MARTHA,
            )?;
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
            ctx.say_t(
                131,
                "Just sometimes!$R;Just very~~~~~ rarely, okay!!$R;",
                MARTHA,
            )?;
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
pub const GARDEN_EXIT: EventDef = event_def(
    10001315,
    "Script.庭外.S10001315",
    EventKind::Npc,
    garden_exit,
);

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
pub const CONTROL_PANEL: EventDef = event_def(
    11000940,
    "Script.M30202000.S11000940",
    EventKind::Npc,
    control_panel,
);

/// Flying Mouse (11000939), Sky Garden Room (map 30202000): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE: EventDef = event_def(
    11000939,
    "Script.M30202000.S11000939",
    EventKind::Npc,
    flying_mouse_1,
);

fn flying_mouse_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 11000939))
}

/// Control Panel (11001438), Sky Garden Room (map 30202001): explains the operation panel.
pub const CONTROL_PANEL_2: EventDef = event_def(
    11001438,
    "Script.M30202001.S11001438",
    EventKind::Npc,
    control_panel,
);

/// Flying Mouse (11001437), Sky Garden Room (map 30202001): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE_2: EventDef = event_def(
    11001437,
    "Script.M30202001.S11001437",
    EventKind::Npc,
    flying_mouse_2,
);

fn flying_mouse_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 11001437))
}

/// Flying Mouse (18000182), Sky Garden Room (map 30202002): finds the Failed Synthesis Item under the bed once.
pub const FLYING_MOUSE_3: EventDef = event_def(
    18000182,
    "Script.M30202002.S18000182",
    EventKind::Npc,
    flying_mouse_3,
);

fn flying_mouse_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(flying_mouse(ctx, 18000182))
}

pub static EVENTS: &[EventDef] = &[
    PEPEN_EVENT,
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
