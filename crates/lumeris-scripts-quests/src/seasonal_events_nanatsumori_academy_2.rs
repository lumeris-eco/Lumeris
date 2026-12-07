//! Nanatsumori Academy seasonal event, school maps: the ghost at the mansion entrance (map 30091007), the stairway
//! hub, the biology room aquarium (map 30152002), the art room sculpture (map 30158000) and the basement (map
//! 30159000) with their exits.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Nanatumori;

/// The mansion entrance, where every exit returns.
const MANSION_ENTRANCE: u32 = 30091007;

/// Reads one `nanatumori` flag.
fn has(ctx: &mut ScriptCtx, f: Nanatumori) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

/// Sets one `nanatumori` flag.
fn set(ctx: &mut ScriptCtx, f: Nanatumori) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// A narration or voice line with no NPC face.
fn say(ctx: &mut ScriptCtx, msg: &str, title: &str) -> ScriptResult {
    ctx.say_npc_t(0, 0, msg, title)
}

/// Ghost (18000212), Mansion Entrance (map 30091007): the ghost's story steps, setting the ghost-talk flags.
pub const GHOST: EventDef = event_def(
    18000212,
    "Script.M30091007.S18000212",
    EventKind::Npc,
    ghost,
);

/// Stairway (10001704), Mansion Entrance (map 30091007): warps to the art room, hallway, biology room or, once
/// visited, the basement.
pub const STAIRWAY: EventDef = event_def(
    10001704,
    "Script.M30091007.S10001704",
    EventKind::Npc,
    stairway,
);

/// Aquarium (18000216), Sealed Basement (map 30152002): the biology room aquarium story steps.
pub const AQUARIUM: EventDef = event_def(
    18000216,
    "Script.M30152002.S18000216",
    EventKind::Npc,
    aquarium,
);

/// Exit (10001709), Sealed Basement (map 30152002): warps back to the mansion entrance.
pub const SEALED_BASEMENT_EXIT: EventDef = event_def(
    10001709,
    "Script.M30152002.S10001709",
    EventKind::Npc,
    to_entrance,
);

/// Exit (10001705), Art Room (map 30158000): warps back to the mansion entrance.
pub const ART_ROOM_EXIT: EventDef = event_def(
    10001705,
    "Script.M30158000.S10001705",
    EventKind::Npc,
    to_entrance,
);

/// Large Sculpture (18000217), Art Room (map 30158000): the sculpture and sketchbook story steps, where the
/// school's soul asks for help.
pub const LARGE_SCULPTURE: EventDef = event_def(
    18000217,
    "Script.M30158000.S18000217",
    EventKind::Npc,
    large_sculpture,
);

/// Basement sound (18000220), Basement (map 30159000): plays two eerie sounds.
pub const BASEMENT_SOUND: EventDef = event_def(
    18000220,
    "Script.M30159000.S18000220",
    EventKind::Npc,
    basement_sound,
);

/// Exit (10001711), Basement (map 30159000): warps back to the mansion entrance.
pub const BASEMENT_EXIT: EventDef = event_def(
    10001711,
    "Script.M30159000.S10001711",
    EventKind::Npc,
    to_entrance,
);

pub static EVENTS: &[EventDef] = &[
    GHOST,
    STAIRWAY,
    AQUARIUM,
    SEALED_BASEMENT_EXIT,
    ART_ROOM_EXIT,
    LARGE_SCULPTURE,
    BASEMENT_SOUND,
    BASEMENT_EXIT,
];

fn to_entrance(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(MANSION_ENTRANCE, 8, 3) })
}

fn basement_sound(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2426, false, 50, 50)?;
        ctx.play_sound(2518, false, 60, 50)
    })
}

fn ghost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Nanatumori::TaskCompleted)? {
            ctx.play_sound(2521, false, 20, 40)?;
            ctx.wait(990)?;
            ctx.play_sound(2516, false, 30, 80)?;
            ctx.play_sound(2561, false, 40, 50)?;

            say(ctx, "Thank you……$R;Now we can also……$R;", "?")?;

            say(ctx, "A feeling of gratitude$R;was conveyed……$R;", "")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk4)? {
            ctx.play_sound(2521, false, 20, 40)?;
            ctx.wait(990)?;
            ctx.play_sound(2516, false, 30, 80)?;
            ctx.play_sound(2561, false, 40, 50)?;

            say(
                ctx,
                "I feel the presence$R;is getting weaker and weaker.$R;$PHowever, in a faint voice$R;I heard this……$R;$P\"Please……$R;  That red, scary$R;  thing,$R;  defeat it……\"$R;$PLet's hurry.$R;",
                "",
            )?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk3)? {
            ctx.play_sound(2521, false, 60, 10)?;

            say(
                ctx,
                "The presence I'd been feeling$R;until now seems to have$R;weakened a bit……$R;$PAs the owner of the presence said,$R;let's go to the art room.$R;",
                "",
            )?;
            return Ok(());
        }

        if has(ctx, Nanatumori::TalkedToMessia3)? {
            ctx.play_sound(2521, false, 60, 10)?;
            ctx.play_sound(2444, false, 60, 80)?;
            ctx.play_sound(2525, false, 90, 10)?;

            say(
                ctx,
                "I sense some kind of presence……$R;$PIs it the owner of the$R;presence I've felt here$R;several times before?$R;",
                "",
            )?;
            ctx.play_sound(2446, false, 60, 50)?;

            say(
                ctx,
                "Soon you too will be$R;in danger……$R;$PYou should run away$R;while you still can……$R;",
                "?",
            )?;

            say(
                ctx,
                "Danger……?$R;$PWhat does that mean?$R;$PIs some kind of$R;danger approaching?$R;",
                "",
            )?;
            ctx.play_sound(2446, false, 60, 50)?;

            say(
                ctx,
                "It's coming……$R;Because we are caught by it,$R;we cannot move from$R;this school……$R;",
                "?",
            )?;

            say(ctx, "What do you mean by \"it\"?$R;", "")?;

            say(ctx, "Something very scary……$R;Red, and scary……$R;", "?")?;

            say(ctx, "Red, and scary……?$R;What could that be……$R;", "")?;
            ctx.play_sound(2554, false, 100, 50)?;

            say(
                ctx,
                "Krim and Mishia$R;have been found……$R;$PSo, we won't let them$R;leave the room.$R;$PSo they won't be$R;trapped by it……$R;",
                "?",
            )?;

            say(ctx, "……Hm?$R;Which means,$R;in other words……?$R;", "")?;
            match ctx
                .select(
                    "The school's seven mysteries are",
                    "",
                    &["Protecting Mishia and Krim?", "The disaster itself?"],
                )
                .await?
            {
                1 => {
                    say(ctx, "Protecting Mishia$R;and Krim?$R;", "")?;
                    ctx.play_sound(2446, false, 60, 50)?;

                    say(
                        ctx,
                        "……$R;$PMaybe it's just my imagination,$R;but from the \"presence\" in$R;front of me,$R;agreement is conveyed.$R;",
                        "",
                    )?;
                    ctx.play_sound(2446, false, 60, 50)?;

                    say(
                        ctx,
                        "What's truly scary is$R;the red thing……$R;Something very scary……$R;$PWe are protecting$R;the two of them$R;from it……$R;",
                        "?",
                    )?;

                    say(
                        ctx,
                        "Which means, the many$R;presences I felt in the$R;basement and classroom were$R;gathering to protect Krim$R;and Mishia from that$R;\"something\".$R;$RSo, they were holding$R;Krim and Mishia back so$R;they wouldn't meet that$R;\"something\".$R;$PEven though their methods$R;seem rough……$R;",
                        "",
                    )?;

                    say(
                        ctx,
                        "……Maybe,$R;if it's you……$R;$PYou might be able$R;to do something……$R;$PPlease.$R;$PTalk to$R;the school……$R;",
                        "?",
                    )?;

                    say(ctx, "Talk to the school?$R;What do you mean?$R;", "")?;
                    ctx.play_sound(2446, false, 60, 50)?;

                    say(
                        ctx,
                        "Art room……$R;$PIf you go there, you'll understand……$R;$PWe're already$R;at our limit……$R;$PIf this continues……$R;$PKrim,$R;and Mishia too……$R;$PWhile Saya$R;is doing her best……$R;",
                        "?",
                    )?;

                    say(ctx, "Saya?$R;Did you say Saya?$R;Mishia's sister?$R;", "")?;

                    say(ctx, "Hurry……$R;$PArt room……$R;", "?")?;

                    say(
                        ctx,
                        "The presence is$R;growing weaker……$R;$PFor now, let's go to$R;the art room.$R;",
                        "",
                    )?;
                    set(ctx, Nanatumori::GhostTalk3)?;
                }
                2 => {
                    ctx.play_sound(2554, false, 100, 50)?;

                    say(
                        ctx,
                        "The disaster itself?$R;$P……$R;$PThat doesn't seem to be$R;the case……$R;",
                        "",
                    )?;
                }
                _ => {}
            }
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk2)? {
            ctx.play_sound(2521, false, 90, 40)?;
            ctx.wait(990)?;
            ctx.play_sound(2516, false, 50, 80)?;
            ctx.play_sound(2561, false, 100, 50)?;
            return Ok(());
        }
        if has(ctx, Nanatumori::TalkedToCrim1)? {
            ctx.play_sound(2521, false, 90, 40)?;
            ctx.wait(990)?;
            ctx.play_sound(2516, false, 50, 80)?;
            ctx.play_sound(2561, false, 100, 50)?;

            say(
                ctx,
                "I sense some kind of presence……$R;It feels like I'm being$R;watched constantly……$R;",
                "",
            )?;
            ctx.play_sound(2446, false, 60, 50)?;

            say(ctx, "It's dangerous……$R;", "?")?;

            say(
                ctx,
                "(I think I just heard$R;  something like a voice……?)$R;$P(……)$R;$P(Somehow, I don't really……$R;  feel a bad vibe……)$R;",
                "",
            )?;

            say(
                ctx,
                "When I thought that in my heart,$R;I felt some kind of presence.$R;$PIndeed, it doesn't feel bad……$R;",
                "",
            )?;
            ctx.play_sound(2446, false, 60, 50)?;

            say(ctx, "You can hear$R;my voice……?$R;", "?")?;

            say(ctx, "Maybe a little?$R;", "")?;
            ctx.play_sound(2446, false, 60, 50)?;

            say(
                ctx,
                "It's been so long since$R;I could speak with someone……$R;",
                "?",
            )?;
            ctx.play_sound(2446, false, 90, 50)?;

            say(
                ctx,
                "The presence has grown stronger……$R;$PSomehow, I feel$R;an atmosphere of$R;happiness.$R;",
                "",
            )?;

            say(
                ctx,
                "We can't leave$R;this place……$R;$PStill trapped……$R;$PPlease let us out.$R;",
                "?",
            )?;

            say(ctx, "(Let them out?$R;  Who is this……?)$R;", "")?;

            say(
                ctx,
                "……$R;When I strain my eyes,$R;I feel like I can faintly$R;see the figure of the voice's owner……$R;$PThey seem to be wearing$R;something like a uniform.$R;$PAre they a student of$R;this school?$R;",
                "",
            )?;

            say(ctx, "I am a student$R;of this school……$R;", "?")?;
            ctx.play_sound(2521, false, 60, 10)?;
            ctx.play_sound(2444, false, 60, 80)?;
            ctx.play_sound(2525, false, 90, 10)?;

            say(
                ctx,
                "Help me……$R;$PWe are all……$R;$PCaptured$R;by this school……$R;",
                "?",
            )?;
            ctx.play_sound(2521, false, 30, 10)?;

            say(
                ctx,
                "The presence is fading……$R;$P……$R;$PWhat was that……?$R;$PAre the students of this school$R;also being held captive?$R;$PBy whom……?$R;$PWhat dwells in$R;this school……?$R;",
                "",
            )?;
            set(ctx, Nanatumori::GhostTalk2)?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk1)? {
            ctx.play_sound(2223, false, 100, 50)?;
            return Ok(());
        }
        ctx.play_sound(2223, false, 100, 50)?;
        ctx.wait(990)?;
        ctx.play_sound(2521, false, 60, 50)?;
        ctx.wait(990)?;

        say(
            ctx,
            "I put my hand on the classroom door……$R;$PAt that moment……$R;$PI sensed some kind of presence.$R;",
            "",
        )?;
        ctx.play_sound(2521, false, 60, 10)?;
        ctx.play_sound(2444, false, 60, 80)?;
        ctx.play_sound(2525, false, 90, 10)?;

        say(
            ctx,
            "From beyond this point,$R;I sense an eerie presence.$R;$PHowever, there's no$R;turning back now……$R;$PLet's steel ourselves and$R;go forward……$R;",
            "",
        )?;
        set(ctx, Nanatumori::GhostTalk1)?;
        Ok(())
    })
}

fn stairway(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Nanatumori::BasementVisited)? {
            match ctx
                .select(
                    "Where to go?",
                    "",
                    &[
                        "Art Room",
                        "Hallway",
                        "Biology Room",
                        "Basement",
                        "Stay here",
                    ],
                )
                .await?
            {
                1 => {
                    ctx.warp(30158000, 8, 12)?;
                }
                2 => {
                    ctx.warp(20129001, 7, 42)?;
                }
                3 => {
                    ctx.warp(30152002, 6, 10)?;
                }
                4 => {
                    ctx.warp(30159000, 9, 12)?;
                }
                _ => {}
            }
            return Ok(());
        }

        match ctx
            .select(
                "Where to go?",
                "",
                &["Art Room", "Hallway", "Biology Room", "Stay here"],
            )
            .await?
        {
            1 => {
                ctx.warp(30158000, 8, 12)?;
            }
            2 => {
                ctx.warp(20129001, 7, 42)?;
            }
            3 => {
                ctx.warp(30152002, 6, 10)?;
            }
            _ => {}
        }
        Ok(())
    })
}

fn aquarium(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Nanatumori::Aquarium2)? {
            say(
                ctx,
                "Various aquariums are placed here.$R;There's a smell of preserving solution.$R;$PThis seems to be the biology room……$R;",
                "",
            )?;

            say(ctx, "What was that$R;phenomenon earlier……?$R;", "")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::Statue2)? {
            say(
                ctx,
                "Various aquariums are placed here.$R;There's a smell of preserving solution.$R;$PThis seems to be the biology room……$R;",
                "",
            )?;
            ctx.play_sound(2554, false, 100, 50)?;

            say(
                ctx,
                "I feel something is off……$R;What am I feeling it toward?$R;",
                "",
            )?;
            ctx.play_sound(2236, false, 100, 50)?;

            say(
                ctx,
                "I figured it out……$R;$PEverything is looking at me.$R;$PEvery single creature.$R;$P……All the creatures$R;in the preserving solution$R;are looking at me.$R;",
                "",
            )?;

            say(
                ctx,
                "I take a step.$R;$PAll the creatures are$R;still looking at me……$R;$PIt sent shivers down my spine,$R;and I stumbled,$R;putting my hand on the$R;large aquarium in front of me.$R;",
                "",
            )?;
            ctx.play_sound(2508, false, 50, 50)?;

            say(
                ctx,
                "……$R;$PFrom somewhere,$R;I hear a sound like$R;water splashing.$R;$P……It's a hallucination.$R;$P……I want to believe it's a hallucination.$R;",
                "",
            )?;
            ctx.play_sound(2508, false, 100, 50)?;

            say(
                ctx,
                "However, that water sound$R;grew louder.$R;$PIt's not a hallucination.$R;$PIt seems to be coming$R;from this large aquarium……$R;",
                "",
            )?;

            say(ctx, "……$R;I peeked into the aquarium.$R;", "")?;
            ctx.play_sound(2236, false, 100, 50)?;

            say(
                ctx,
                "All the biological specimens$R;of the flying fish were$R;looking at me.$R;$PYellow, cloudy eyes were$R;clearly facing me.$R;$PAnd, their mouths opened$R;and closed, as if trying$R;to tell me something.$R;",
                "",
            )?;

            say(
                ctx,
                "There's no doubt this isn't a hallucination……$R;$PWhat is happening$R;in this school$R;right now?$R;",
                "",
            )?;
            set(ctx, Nanatumori::Aquarium2)?;
            return Ok(());
        }
        if has(ctx, Nanatumori::Aquarium1)? {
            say(
                ctx,
                "Various aquariums are placed here.$R;There's a smell of preserving solution.$R;$PThis seems to be the biology room……$R;",
                "",
            )?;

            say(
                ctx,
                "Various chemicals and$R;aquariums filled with$R;preserving solution are placed here……$R;",
                "",
            )?;
            return Ok(());
        }
        say(
            ctx,
            "Various aquariums are placed here.$R;There's a smell of preserving solution.$R;$PThis seems to be the biology room.$R;",
            "",
        )?;
        if ctx
            .select("What to do?", "", &["Look around", "Examine the aquarium"])
            .await?
            == 2
        {
            ctx.play_sound(2516, false, 100, 50)?;

            say(
                ctx,
                "The liquid in the aquarium$R;appeared to be cloudy white.$R;$PIt seems something is$R;in the aquarium……$R;$PThere's something like dust$R;stuck to the aquarium,$R;and I can't see inside well.$R;",
                "",
            )?;
            if ctx
                .select("What to do?", "", &["Try to remove the dust"])
                .await?
                == 1
            {
                ctx.play_sound(2516, false, 100, 50)?;

                say(
                    ctx,
                    "Through the gaps in my fingers,$R;something is looking at me!$R;$PYellow, discolored eyeballs$R;are glaring at me!$R;$PI hurriedly let go.$R;$P……$R;$PIt was a fish-like creature$R;drifting in the$R;preserving solution.$R;$PCalming down and looking again,$R;it appears to be a$R;biological specimen of$R;a flying fish……$R;$PIts eyes just happened$R;to look like they were$R;facing me.$R;$PThe other aquariums also$R;don't seem to have$R;anything unusual……$R;",
                    "",
                )?;

                say(
                    ctx,
                    "Mishia is nowhere$R;to be seen.$R;$PLet me head back to Krim$R;to ask him about it……$R;",
                    "",
                )?;
                set(ctx, Nanatumori::Aquarium1)?;
            }
            return Ok(());
        }
        say(
            ctx,
            "Various chemicals are$R;lined up on the shelf.$R;$PThere are bottles with$R;brown discolored labels,$R;and bottles containing$R;cloudy liquid……$R;$PHowever, there doesn't$R;seem to be anything$R;particularly unusual.$R;",
            "",
        )?;
        Ok(())
    })
}

fn large_sculpture(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Nanatumori::GhostTalk4)? {
            say(
                ctx,
                "I'm counting on you,$R;adventurer……$R;$PAfter this, please$R;consult with Krim……$R;$PThere's not much time left.$R;$PBefore we disappear……$R;",
                "School's Soul",
            )?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk3)? {
            say(
                ctx,
                "(The owner of the mysterious presence$R;  in the classroom told me to come here, but……)$R;$P(The statue moved, and I feel like$R;  there's something unpleasant here,$R;  so I didn't really want to come……)$R;",
                "",
            )?;

            say(
                ctx,
                "Suddenly, my eyes were$R;drawn to the sketchbook$R;placed on the chair.$R;$P(Come to think of it,$R;  who is the girl drawn$R;  in that sketchbook?)$R;$PSomething caught$R;in my heart……$R;",
                "",
            )?;

            say(
                ctx,
                "Was it because this sketchbook$R;protected me when I was$R;attacked by some$R;unpleasant presence?$R;$PI tried picking up$R;the sketchbook……$R;",
                "",
            )?;

            say(
                ctx,
                "As expected, most of it is blank.$R;$PIs there any clue$R;somewhere……?$R;",
                "",
            )?;
            say(
                ctx,
                "Rather than the inner pages,$R;I tried examining the$R;cover of the sketchbook.$R;",
                "",
            )?;
            ctx.play_sound(2554, false, 100, 50)?;

            say(ctx, "!!$R;This is……$R;", "")?;

            say(
                ctx,
                "On the cover, a name$R;is written……$R;$PIt's Krim's name.$R;$PDid Krim draw this?$R;$PThen this half-drawn$R;girl is……!$R;",
                "",
            )?;
            match ctx
                .select("What to do?", "", &["Myself", "Mishia", "Krim", "Saya"])
                .await?
            {
                1 => {
                    say(ctx, "There's no way it's me……$R;", "")?;
                }
                2 => {
                    say(
                        ctx,
                        "The atmosphere seems$R;a bit different.$R;$PIt doesn't seem to be$R;Mishia……$R;",
                        "",
                    )?;
                }
                3 => {
                    say(
                        ctx,
                        "Of course it's not Krim.$R;He's the one who drew$R;the sketchbook,$R;and the figure in the picture$R;is a Dominion girl.$R;",
                        "",
                    )?;
                }
                4 => {
                    ctx.play_sound(2554, false, 100, 50)?;

                    say(
                        ctx,
                        "…!$R;$PPutting Mishia's story$R;together,$R;the girl Krim drew$R;is likely Saya.$R;$PMoreover, this girl,$R;I feel like I've$R;met her somewhere……$R;$P……$R;$P………$R;$P…………$R;",
                        "",
                    )?;
                    ctx.play_sound(2554, false, 100, 50)?;

                    say(
                        ctx,
                        "Could it be……$R;$PThe one I saw on the$R;stairs at the back of$R;the hallway……?$R;",
                        "",
                    )?;

                    say(
                        ctx,
                        "……$R;$PAt that time I was$R;surprised and ran away……$R;$PShe really resembles$R;the girl in this picture……$R;$PCould it be that she$R;is Saya, who Mishia$R;regretted not being$R;able to save?$R;",
                        "",
                    )?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(ctx, "!?$R;$P……From somewhere,$R;a voice echoes……$R;", "")?;

                    say(ctx, "I am the very soul of Nanatsumori Academy……$R;", "?")?;

                    say(ctx, "!$R;", "")?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "There isn't much time left……$R;Myself, and the students who$R;studied at this school,$R;have become captives.$R;$PWe have already$R;lost most of our power……$R;",
                        "School's Soul",
                    )?;

                    say(ctx, "Captives?$R;", "")?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "It's the $DHCalamity$CD.$R;We don't know where it came from.$R;It's neither a creature nor an object,$R;with only an intense will to destroy.$R;The \"$DHCalamity$CD\" has us$R;trapped in this space and won't let go.$R;$PIf this continues, we'll gradually be eroded,$R;and the entire space will be devoured.$R;",
                        "School's Soul",
                    )?;

                    say(ctx, "Why are you suddenly$R;speaking to me now?$R;", "")?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "It's Saya's power.$R;$PEven when all of us were$R;trapped in this space,$R;she alone resisted$R;against it.$R;$PHowever, after a long time,$R;Saya too has almost$R;lost all her power.$R;$PWe placed our hopes on Krim$R;and Mishia and created an$R;invitation to send them, but it was no good.$R;",
                        "School's Soul",
                    )?;

                    say(
                        ctx,
                        "(So that alumni reunion invitation$R;  was something this school$R;  created……)$R;",
                        "",
                    )?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "Most of us have lost our power,$R;and can no longer even$R;speak to you$R;properly.$R;$PYou might have$R;thought it was a strange phenomenon,$R;but it was a desperate$R;appeal.$R;$PHowever, now there's no time.$R;$PThat's why we decided$R;to speak to you directly like this.$R;",
                        "School's Soul",
                    )?;

                    say(ctx, "Why?$R;", "")?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "Because we realized$R;that you possess$R;very strong power.$R;$PEven after such a long time$R;in this space,$R;you've barely been eroded.$R;$PSaya's power helps too,$R;but we believe you have$R;enough power to resist$R;the \"Calamity\"……$R;$PThere's no time left.$R;The \"Calamity\"$R;is hiding in a space that$R;can be reached from$R;the back of the hallway.$R;$PWe want you to defeat$R;all of them……$R;$PIf there are others who$R;will cooperate with you,$R;we'd like you to do it together.$R;",
                        "School's Soul",
                    )?;

                    say(
                        ctx,
                        "You said you're trapped$R;in this space,$R;does that mean you're$R;alive?$R;",
                        "",
                    )?;
                    ctx.play_sound(3346, false, 100, 50)?;

                    say(
                        ctx,
                        "I don't know……$R;Whether something like me,$R;the \"school itself\",$R;can even be said to be alive.$R;$PThe students have been$R;confined in this space for years,$R;and their life energy$R;has been steadily drained.$R;$PTheir physical bodies no longer exist.$R;$PIn that sense,$R;perhaps we can't really$R;be called \"alive\".$R;",
                        "School's Soul",
                    )?;

                    say(
                        ctx,
                        "However,$R;if we don't remove that$R;\"Calamity\",$R;we will surely never$R;be freed……$R;$PAdventurer,$R;could you please$R;grant our wish?$R;$PWe want you to remove$R;that \"Calamity\".$R;",
                        "School's Soul",
                    )?;
                    if ctx.select("Will you accept?", "", &["Yes", "No"]).await? == 1 {
                        say(ctx, "Of course!$R;", "")?;
                        ctx.play_sound(3346, false, 100, 50)?;

                        say(ctx, "I see!$R;Thank you.$R;", "School's Soul")?;
                        ctx.play_sound(2521, false, 60, 50)?;

                        say(
                            ctx,
                            "A joyful presence is$R;conveyed from$R;all around me……$R;$PIt's not only the school's soul,$R;but the other students$R;are also here, it seems.$R;",
                            "",
                        )?;

                        say(ctx, "What should I actually do?$R;", "")?;

                        say(ctx, "……$R;", "School's Soul")?;

                        say(ctx, "I sense an atmosphere$R;of consultation……$R;", "")?;
                        ctx.play_sound(2521, false, 80, 50)?;

                        say(ctx, "……$R;", "School's Soul")?;

                        say(
                            ctx,
                            "The atmosphere of consultation$R;has gone.$R;$PHave they decided?$R;",
                            "",
                        )?;
                        ctx.play_sound(2521, false, 80, 50)?;

                        say(
                            ctx,
                            "Tell this fact to Krim,$R;and let him think about it.$R;$PIf it's Krim, he should$R;be able to think of something.$R;$PThis was decided after$R;consulting with the souls$R;of the students as well.$R;$PWhen he was at this school,$R;he didn't seem to have any motivation,$R;but the intelligence he occasionally$R;displayed was remarkable.$R;$PI'd like to count on that.$R;",
                            "School's Soul",
                        )?;

                        say(ctx, "Got it!$R;", "")?;
                        ctx.play_sound(3346, false, 100, 50)?;

                        say(
                            ctx,
                            "I'm counting on you,$R;adventurer……$R;",
                            "School's Soul",
                        )?;
                        set(ctx, Nanatumori::GhostTalk4)?;
                    }
                }
                _ => {}
            }
            return Ok(());
        }

        if has(ctx, Nanatumori::Statue2)? {
            say(
                ctx,
                "……$R;However, what was that$R;unpleasant feeling?$R;$P……$R;$PThat sketchbook also$R;concerns me……$R;",
                "",
            )?;

            say(
                ctx,
                "But it might be better$R;not to approach this$R;place right now.$R;",
                "",
            )?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GhostTalk2)? {
            say(
                ctx,
                "There's a sculpture……$R;$PHowever, something is strange.$R;",
                "",
            )?;
            ctx.select("What to do?", "", &["Try approaching"]).await?;
            say(
                ctx,
                "It feels like the sculpture moved……$R;$PI tried approaching……$R;",
                "",
            )?;
            ctx.play_sound(2234, false, 100, 50)?;

            say(
                ctx,
                "The face of the statue was$R;right in front of me.$R;$PIt's not just a matter of moving a little.$R;$PThe statue had clearly bent down at the waist,$R;and was peering into my eyes.$R;$PI couldn't move.$R;$PThe statue's pupils are wide open,$R;clearly fixed on me.$R;$PExpressionless eyes.$R;$PMy spine froze.$R;",
                "",
            )?;

            say(ctx, "Get out……$R;", "?")?;

            say(
                ctx,
                "The statue clearly$R;spoke.$R;$PA sound like stones rubbing together.$R;$PHowever, it had clearly$R;become a voice.$R;",
                "",
            )?;

            say(
                ctx,
                "And, simultaneously with the statue's voice,$R;intense dizziness hit me.$R;$PA sensation as if the world around me$R;was spinning round and round.$R;$PFaintly, I felt something$R;red was approaching.$R;$PIt's an extremely unpleasant feeling.$R;",
                "",
            )?;

            say(ctx, "Get out quickly……$R;", "?")?;

            say(
                ctx,
                "The statue's voice seems$R;to have grown more pressing.$R;$PHowever, that unpleasant thing$R;keeps drawing closer.$R;$PThe world distorts$R;even more……$R;",
                "",
            )?;
            ctx.play_sound(2684, false, 100, 50)?;

            say(
                ctx,
                "……$R;$PSuddenly, that unpleasant feeling$R;moved away.$R;$PMaybe it's my imagination,$R;but the old sketchbook$R;on the chair$R;appears to be glowing……$R;",
                "",
            )?;

            say(
                ctx,
                "……$R;However, what was that$R;unpleasant feeling?$R;$P……$R;$PIt might be better$R;not to approach this place$R;right now.$R;",
                "",
            )?;
            set(ctx, Nanatumori::Statue2)?;

            return Ok(());
        }
        if has(ctx, Nanatumori::Statue1)? {
            say(
                ctx,
                "A large sculpture is placed here……$R;$POn the chair,$R;an old sketchbook$R;is placed.$R;",
                "",
            )?;
            if ctx
                .select("What to do?", "", &["Pick it up", "Leave it"])
                .await?
                == 1
            {
                say(
                    ctx,
                    "It seems to be an old$R;sketchbook.$R;$PI tried opening the pages.$R;$PMost of them are blank.$R;However, on just one page,$R;there's something that looks like$R;a half-drawn figure of someone.$R;$PIt's still unfinished,$R;but it appears to be a girl with$R;a pin in her bangs……$R;$PFor now, this doesn't$R;seem relevant.$R;",
                    "",
                )?;
                return Ok(());
            }
            say(ctx, "For now,$R;let me leave it alone……$R;", "")?;
            return Ok(());
        }
        say(ctx, "A large sculpture is placed here……$R;", "")?;
        if ctx
            .select("What to do?", "", &["Look around", "Examine the sculpture"])
            .await?
            == 1
        {
            say(
                ctx,
                "Several paintings are$R;displayed on the walls……$R;$POn the chair near the sculpture,$R;something seems to be placed.$R;",
                "",
            )?;
            if ctx
                .select("What to do?", "", &["Try to pick it up"])
                .await?
                == 1
            {
                say(
                    ctx,
                    "It seems to be an old$R;sketchbook.$R;$PI tried opening the pages.$R;$PMost of them are blank.$R;However, on just one page,$R;there's something that looks like$R;a half-drawn figure of someone.$R;$PIt's still unfinished,$R;but it appears to be a girl with$R;a pin in her bangs……$R;$PFor now, this doesn't$R;seem relevant.$R;",
                    "",
                )?;

                say(ctx, "Let's go look$R;elsewhere……$R;", "")?;
                set(ctx, Nanatumori::Statue1)?;
                return Ok(());
            }
        }
        say(
            ctx,
            "It seems to be a sculpture made$R;of ordinary plaster.$R;$PWas it used in drawing class$R;or something?$R;$PThere doesn't seem to be$R;anything particularly unusual……$R;",
            "",
        )?;
        Ok(())
    })
}
