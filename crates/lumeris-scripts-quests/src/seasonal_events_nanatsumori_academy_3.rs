//! Nanatsumori Academy: Mishia in the basement and the farewell scene in the attic.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Nanatumori;

const ATTIC: u32 = 50065000;

fn has(ctx: &mut ScriptCtx, f: Nanatumori) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set(ctx: &mut ScriptCtx, f: Nanatumori) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

// ---- Basement (30159000) -----------------------------------------------------------------------------------------

/// Mishia (18000202), Basement (map 30159000): tells her side of the academy story and gives the quest's last
/// reward.
pub const MISHIA: EventDef = event_def(18000202, "Script.M30159000.S18000202", EventKind::Npc, mishia);

fn mishia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has(ctx, Nanatumori::GotItem2)? {
            ctx.say_t(131, "I have to do my best$R;for that girl's sake too!$R;$PBut I'm really glad.$R;$PIt had been weighing$R;on my mind for so long.$R;$PAnd I got to see$R;everyone from school again.$R;$PThe future grand executive of$R;the Mystery Squad, Mishia,$R;can't be down in a place like this!$R;$PI'll keep doing my best.$R;Ohohohohoho!$R;", "Mishia")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::GotItem)? {
            ctx.say_t(131, "Thanks to you, I really$R;got out of a tight spot.$R;$PI want to give you a$R;little token of thanks,$R;but it's pretty heavy.$R;Do you have room in your bag?$R;", "Mishia")?;
            if ctx.select("How will you answer", "", &["Plenty of room!", "Let me check"]).await? == 1 {
                // security: the reward state is read again after the answer, so it is paid once per character
                if has(ctx, Nanatumori::GotItem2)? || !has(ctx, Nanatumori::GotItem)? {
                    return Ok(());
                }
                ctx.play_sound(4004, false, 100, 50)?;

                ctx.say_npc_t(
                    0,
                    131,
                    "Received a Mysterious$R;Sculpture and a Legendary$R;Summoning Magic Card!$R;",
                    " ",
                )?;
                // gift: quest reward, once per character, guarded by GotItem2
                ctx.give_item(20050065, 1, 0, 0)?;
                // gift: second part of the same reward
                ctx.give_item(31162900, 1, 0, 0)?;
                set(ctx, Nanatumori::GotItem2)?;
                ctx.say_t(131, "Somehow, ever since that$R;\"Fragment of Calamity\"$R;was exterminated,$R;my energy has completely$R;come back.$R;", "Mishia")?;
                ctx.show_effect(4506)?;

                ctx.say_npc_t(0, 131, "(Her tone of voice has$R;  gone back to normal……)$R;", " ")?;

                ctx.say_t(131, "I also got to see that$R;girl who had been weighing$R;on my mind for so long.$R;Now,$R;I feel like I can keep$R;trying my best at lots of things.$R;$PI have to do my best$R;for that girl's sake too!$R;$POh, that sculpture.$R;I found it here in$R;the basement.$R;$PIt's a sculpture in the$R;shape of Lord Bull.$R;$PActually, that thing……$R;", "Mishia")?;
                ctx.play_sound(2236, false, 100, 50)?;

                ctx.say_t(131, "There's a story that$R;it moves at night, so……$R;$Pbe careful.$R;", "Mishia")?;
            }
            return Ok(());
        }
        if has(ctx, Nanatumori::TaskCompleted)? {
            ctx.say_t(131, "Thank you,$R;you really helped me.$R;$PI really wanted to defeat$R;the \"Fragment of Calamity\"$R;myself,$R;but with my strength$R;drained like this……$R;$PSomehow, just being in$R;this school,$R;I felt my energy and$R;stamina being drained$R;more and more.$R;", "Mishia")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::TalkedToMessia3)? {
            ctx.say_t(131, "This basement……$R;I sense something here,$R;but it doesn't feel$R;all that unpleasant.$R;$PBut……$R;I can't get outside.$R;What is the point of$R;keeping us trapped here……?$R;", "Mishia")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::TalkedToCrim2)? {
            ctx.say_t(131, "Sorry, I've calmed$R;down quite a bit.$R;$PThis presence filling$R;the basement……$R;$PSomehow, it seems like$R;it's trying to keep me$R;from leaving,$R;but it doesn't really$R;feel hostile.$R;$PI know it's a strange$R;thing to say.$R;", "Mishia")?;

            ctx.say_t(131, "So?$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "??$R;", " ")?;

            ctx.say_t(131, "You were investigating, right?$R;What happened after that?$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "I told Mishia everything$R;that had happened.$R;", " ")?;

            ctx.say_t(
                131,
                "Just to confirm,$R;Krim is also captured,$R;but he hasn't been$R;harmed, right?$R;",
                "Mishia",
            )?;

            ctx.say_npc_t(0, 131, "It seems that way.$R;", " ")?;

            ctx.say_t(131, "And you've also encountered$R;various seven-mysteries-like$R;phenomena in different$R;places, but you weren't$R;actually harmed,$R;right?$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "True……$R;", " ")?;

            ctx.say_t(
                138,
                "Something feels off.$R;Hmmmm!$R;$PIt's right on the$R;tip of my tongue,$R;but I just can't get it!$R;",
                "Mishia",
            )?;

            ctx.say_npc_t(
                0,
                131,
                "(Come to think of it,$R;  wasn't there something$R;  I needed to ask$R;  Mishia about?)$R;",
                " ",
            )?;
            if ctx
                .select(
                    "What to ask?",
                    "",
                    &[
                        "Who is 'that girl'?",
                        "Who am I?",
                        "Who's that behind you?",
                        "Mishia, you're cute",
                        "Possess you",
                        "Forget it",
                    ],
                )
                .await?
                == 1
            {
                ctx.say_t(131, "[Mishia]$R;……$R;$DH'That girl'$CD?$R;", "Mishia")?;

                ctx.say_npc_t(0, 131, "Mishia, you said it$R;yourself just now.$R;Something like, \"This must be$R;  $DHthat girl$CD doing this.\"$R;", " ")?;
                ctx.play_sound(2554, false, 100, 50)?;

                ctx.say_t(131, "……$R;$PI must have been pretty$R;out of my mind.$R;$POf all the things to say……$R;$P$DH'That girl'$CD refers$R;to my younger sister.$R;", "Mishia")?;

                ctx.say_npc_t(0, 131, "Sister?$R;", " ")?;

                ctx.say_t(131, "Did you know that Krim$R;and I are graduates of$R;this school?$R;", "Mishia")?;
                if ctx.select("How to answer?", "", &["I didn't know", "I knew"]).await? == 2 {
                    ctx.say_t(131, "Then this will be$R;easier to explain.$R;", "Mishia")?;

                    ctx.say_t(131, "Krim and I are graduates$R;of this $DM\"Nanatsumori$R;Academy\"$CD.$R;$POn the surface, this school$R;was an adventurer training$R;school.$R;$PBut actually, the Mystery$R;Squad ran it behind$R;the scenes.$R;To recruit talented students$R;as members.$R;", "Mishia")?;

                    ctx.say_npc_t(
                        0,
                        131,
                        "(Come to think of it,$R;  Krim mentioned something$R;  like that too……)$R;",
                        " ",
                    )?;

                    ctx.say_t(131, "Greedy isn't a$R;graduate of here.$R;$P……$R;$P\"$DHThat girl$CD\", that is,$R;my sister's name is……$R;", "Mishia")?;
                    ctx.play_sound(2554, false, 100, 50)?;

                    ctx.say_t(131, "\"$DHSaya$CD\".$R;", "Mishia")?;

                    ctx.say_t(131, "Saya was an incredibly$R;talented girl.$R;Bright and good-natured.$R;", "Mishia")?;

                    ctx.say_t(131, "You know what?$R;Actually, back then, Krim$R;was pretty surly……$R;$PNot quite a delinquent,$R;but he had no motivation.$R;$PMaybe she was concerned$R;about him, because she$R;always looked after him.$R;", "Mishia")?;

                    ctx.say_npc_t(0, 131, "That's surprising……$R;", " ")?;

                    ctx.say_t(131, "When that disaster happened……$R;$PWhether it was a tectonic$R;shift, an underground$R;volcanic eruption, or what,$R;along with terrible quaking,$R;volcanic bombs rained down$R;in massive amounts.$R;$PEven now there are ruins$R;in the Acronia Plains, right?$R;That area is originally$R;where this school stood.$R;", "Mishia")?;

                    ctx.say_t(131, "It was truly tragic.$R;Most of the students were$R;swallowed up in it.$R;$PBy chance, Krim was$R;skipping outside the school,$R;and Saya and I, who were$R;out looking for him,$R;were the only ones safe.$R;$PBut……$R;", "Mishia")?;

                    ctx.say_t(131, "Saya, watching the school$R;buildings collapse from the$R;disaster,$R;suddenly rushed inside.$R;$PAnd then, just like that……$R;", "Mishia")?;

                    ctx.say_t(134, "I still regret$R;not being able to$R;stop her.$R;$PWhy did she$R;rush back into$R;the school……?$R;", "Mishia")?;

                    ctx.say_t(131, "Even now when I close$R;my eyes, I can see$R;my sister's face.$R;$PA hairpin$R;was her favorite.$R;Short hair,$R;black hair……$R;", "Mishia")?;
                    ctx.play_sound(2554, false, 100, 50)?;

                    ctx.say_npc_t(0, 131, "……$R;Maybe it's just my$R;imagination, but I feel$R;like I've seen her$R;somewhere before……$R;$PWhere was it……?$R;", " ")?;

                    ctx.say_t(131, "There must be a reason$R;we appear to be$R;trapped in this school.$R;$PPlease keep$R;investigating a bit more.$R;$PI'll also look into$R;this room some more.$R;", "Mishia")?;

                    ctx.say_npc_t(0, 131, "……Let's investigate$R;a bit more.$R;", " ")?;
                    set(ctx, Nanatumori::TalkedToMessia3)?;
                }
            }
            return Ok(());
        }
        if has(ctx, Nanatumori::TalkedToMessia2)? {
            ctx.say_t(131, "……$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "Mishia seems to be$R;quite worn out……$R;$PMaybe I shouldn't$R;talk to her now……$R;$PStill, who could$R;$DHthat girl$CD$R;be?$R;", " ")?;
            return Ok(());
        }
        if has(ctx, Nanatumori::Corridor2)? {
            ctx.say_t(134, "……$R;", "Mishia")?;
            ctx.select("What to do?", "", &["What's wrong?"]).await?;
            ctx.say_npc_t(0, 131, "Mishia glared sharply$R;at me!$R;$PHer expression is intense.$R;$PA piercing gaze……$R;$PBut after staring at me$R;for a while,$R;her expression softly$R;relaxed……$R;", " ")?;

            ctx.say_t(134, "Sorry,$R;I think I'm pretty$R;worn out too.$R;$P……But,$R;this must surely be……$R;$P$DHthat girl$CD doing this.$R;", "Mishia")?;
            if ctx.select("What to do?", "", &["Hang in there", "Who is that girl?"]).await? == 1 {
                ctx.say_t(134, "[Mishia]$R;……$R;Right……$R;$PMishia has an$R;exhausted$R;expression……$R;", "Mishia")?;
                return Ok(());
            }
            ctx.say_t(131, "Did I say$R;something like that?$R;$PSorry,$R;lately I've been so$R;exhausted that I don't$R;even know myself.$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "Something feels off about$R;Mishia……$R;$PLooking closely,$R;Mishia isn't looking$R;me in the eye.$R;$PShe seems to be$R;staring into the void.$R;$RShe's completely zoned out.$R;", " ")?;

            ctx.say_npc_t(0, 131, "But, nothing I say$R;right now seems to$R;have much meaning.$R;$PI'll just remember$R;the words$R;$DHthat girl$CD……$R;", " ")?;
            set(ctx, Nanatumori::TalkedToMessia2)?;
            return Ok(());
        }
        if has(ctx, Nanatumori::TalkedToMessia1)? {
            ctx.say_t(
                131,
                "……Even now$R;her face$R;comes to mind.$R;$PMaybe she came to$R;take us with her……$R;",
                "Mishia",
            )?;

            ctx.say_t(134, "If only we hadn't$R;left her behind……$R;$PWhy did we$R;leave her behind……?$R;$PI'm sorry, I'm sorry……$R;", "Mishia")?;

            ctx.say_npc_t(0, 131, "She just keeps$R;repeating apologies……$R;Mishia is also pretty$R;worn out……$R;For now,$R;let's go to Krim.$R;I have to tell him$R;I found Mishia……$R;", " ")?;
            return Ok(());
        }
        ctx.say_npc_t(
            0,
            131,
            "There's a Dominion girl$R;here……$R;$PWhen she notices me, she$R;glares with a threatening look.$R;",
            " ",
        )?;

        ctx.say_t(331, "Don't move!$R;$PDon't come any closer!$R;", "Mishia")?;

        ctx.say_npc_t(
            0,
            131,
            "The girl readied herself!$R;$P……$R;$PAfter staring for a while,$R;she suddenly relaxed$R;her stance.$R;",
            " ",
        )?;

        ctx.say_t(131, "Hmm,$R;looks like you're not$R;some suspicious ghost$R;or something.$R;$PMaybe just$R;an ordinary adventurer?$R;$P……You can move now.$R;I'm Mishia, the Mystery$R;Squad Vice Captain.$R;I'm off duty right now,$R;so I'm not wearing my mask$R;and I'm in casual clothes.$R;", "Mishia")?;
        ctx.show_effect(4520)?;

        ctx.say_npc_t(0, 131, "Whaaat!?$R;$PT-the Mishia!?$R;", " ")?;

        ctx.say_t(131, "What?$R;Are my casual clothes$R;that strange?$R;", "Mishia")?;

        ctx.say_npc_t(
            0,
            131,
            "(So this is what her$R;  bare face looks like……)$R;$PYour way of speaking$R;is different too.$R;",
            " ",
        )?;

        ctx.say_t(131, "Of course.$R;Which one is the real me,$R;you can imagine as you like.$R;$PCome to think of it,$R;have we met somewhere?$R;$PAh!$R;", "Mishia")?;

        ctx.say_t(131, "We met at that$R;haunted house.$R;$PHave you been well?$R;", "Mishia")?;

        ctx.say_t(131, "By the way, why are you here?$R;", "Mishia")?;

        ctx.say_npc_t(0, 131, "Krim asked me to$R;come look for you.$R;", " ")?;

        ctx.say_t(131, "……He's such a worrier$R;as always.$R;$PHe should worry about$R;himself first.$R;$P……$R;$PWell, honestly,$R;we're in quite a$R;tough spot too.$R;$PYou could call it fate.$R;Krim and I are bound$R;to something in this$R;school.$R;$PWe can't get out$R;of the school.$R;", "Mishia")?;

        ctx.say_npc_t(0, 131, "Can't get out……?$R;", " ")?;

        ctx.say_t(131, "Right.$R;Krim seemed to feel$R;ill in the classroom,$R;so I left him there.$R;$PEven if you try to$R;leave through the exit,$R;some force pulls you$R;right back.$R;$PSo I was looking around$R;for a way out, but……$R;$PI got trapped$R;down here.$R;", "Mishia")?;

        ctx.say_npc_t(0, 331, "Trapped……?$R;$PThe basement door$R;was open, you know?$R;", " ")?;

        ctx.say_npc_t(0, 131, "Mishia stared at me$R;with a look as if seeing$R;something strange.$R;", " ")?;
        ctx.play_sound(2521, false, 20, 50)?;

        ctx.say_t(131, "Could it be$R;you didn't notice?$R;", "Mishia")?;
        ctx.play_sound(2521, false, 40, 10)?;

        ctx.say_npc_t(0, 131, "Mishia suddenly$R;looked away from$R;me……$R;$P……I follow her gaze.$R;It looks like she's staring$R;intently at the wall behind me.$R;", " ")?;
        ctx.select("What to do?", "", &["Turn around"]).await?;
        ctx.say_npc_t(0, 331, "Slowly,$R;I turned around……$R;", " ")?;
        ctx.play_sound(2521, false, 80, 100)?;
        ctx.play_sound(2236, false, 100, 50)?;

        ctx.say_npc_t(0, 131, "$DHDon't go$CD  $DBNo$CD$R;$DFDon't go$CD  $DEDon't touch$CD$R;Don't leave  $DQOutside is dangerous$CD$R;$DMYou must not go$CD$R;$DHDon't touch the door$CD$R;$DMNo no$CD  Don't  $DLDon't$CD$R;Don't go outside  $DHThe red thing is scary$CD$R;$DCIf you go outside, calamity will fall$CD$R;", " ")?;
        ctx.play_sound(2521, false, 60, 20)?;

        ctx.say_npc_t(0, 131, "!!$R;$PThat wall……$R;$Pwas covered$R;in writing.$R;$PAnd, strangely,$R;around the basement……$R;$Pthere are countless$R;presences.$R;$PBeyond the basement walls$R;should just be empty earth.$R;What are these$R;presences from there……?$R;", " ")?;

        ctx.say_t(131, "That's why I$R;can't move.$R;$PAnd then……$R;$DHthat girl's$CD voice$R;comes from somewhere.$R;$PShe keeps$R;calling me.$R;$PFrom somewhere, always……$R;", "Mishia")?;
        ctx.play_sound(2443, false, 60, 50)?;

        ctx.say_npc_t(0, 131, "Mishia is muttering$R;something quietly……$R;", " ")?;

        ctx.say_t(134, "If only we hadn't$R;left her behind.$R;$PI'm sorry, I'm sorry,$R;I'm sorry……$R;$PI'm sorry, I'm sorry,$R;I'm sorry, I'm sorry,$R;I'm sorry……$R;", "Mishia")?;

        ctx.say_npc_t(0, 131, "She just keeps$R;repeating apologies……$R;Mishia is also pretty$R;worn out……$R;For now,$R;let's go to Krim.$R;I have to tell him$R;I found Mishia……$R;", " ")?;
        set(ctx, Nanatumori::TalkedToMessia1)?;
        Ok(())
    })
}

// ---- Attic (50065000) --------------------------------------------------------------------------------------------

/// Saya (18000203), Attic (map 50065000): plays the farewell scene, ends the quest and warps the PC out.
pub const SAYA: EventDef = event_def(18000203, "Script.M20032002.S18000203", EventKind::Npc, farewell);

/// Krim (18000204), Attic (map 50065000): plays the farewell scene, ends the quest and warps the PC out.
pub const KRIM: EventDef = event_def(18000204, "Script.M20032002.S18000204", EventKind::Npc, farewell);

/// Mishia (18000205), Attic (map 50065000): plays the farewell scene, ends the quest and warps the PC out.
pub const MISHIA_ATTIC: EventDef = event_def(18000205, "Script.M20032002.S18000205", EventKind::Npc, farewell);

fn farewell(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the scene plays only in the attic, so the ids grant no free quest end (the flag unlocks the
        // uniform and Mishia's reward) or warp from anywhere else
        if ctx.pc_mut(|pc| pc.map_id)? != ATTIC {
            return Ok(());
        }
        ctx.say_npc_t(0, 131, "……$R;$PKrim, Mishia,$R;and an unfamiliar girl……$R;$PNo, not entirely unfamiliar.$R;$PI met her when I climbed$R;the stairs at the back$R;of the hallway.$R;$RShe must be Saya.$R;$PNow that I think about it,$R;she was probably protecting$R;me from the \"Fragment of$R;Calamity\".$R;$PKrim and Mishia have$R;strange expressions as$R;they look at Saya.$R;", " ")?;
        ctx.show_effect_on(18000203, 5116)?;
        ctx.play_sound(2684, false, 100, 50)?;

        ctx.say_npc_t(18000203, 131, "Adventurer,$R;thank you so much.$R;$PThanks to you, the$R;\"Fragment of Calamity\"$R;lost its power, and the$R;space will no longer$R;be devoured.$R;$PThis school and the$R;souls of the students$R;should also be freed.$R;$PSome of them might even$R;be able to come back to$R;this world as they are.$R;", "Saya")?;

        ctx.say_npc_t(0, 131, "Krim made a$R;pained expression.$R;", " ")?;

        ctx.say_t(131, "You can't come back, can you?$R;", "Krim")?;

        ctx.say_npc_t(18000203, 131, "……That's right.$R;", "Saya")?;

        ctx.say_t(
            131,
            "It's because you've been$R;preventing the complete$R;collapse of this school.$R;Right?$R;",
            "Krim",
        )?;

        ctx.say_npc_t(0, 131, "Saya wore a strange$R;expression that seemed$R;both smiling and sad.$R;", " ")?;

        ctx.say_npc_t(18000203, 131, "That's right.$R;……We won't be able to$R;play together anymore.$R;$PEspecially since I've$R;used up all my power.$R;$PIt was hard to keep$R;going without a body.$R;", "Saya")?;

        ctx.say_npc_t(0, 131, "Krim tried to say$R;something but froze.$R;$PMaybe the words won't come.$R;$PIn his place,$R;Mishia opened her mouth……$R;", " ")?;

        ctx.say_npc_t(18000205, 131, "I wanted to apologize$R;to Saya.$R;$PFor so, so long……$R;$PEven now, I still regret$R;not being able to stop her$R;from running into the$R;school as it was$R;collapsing in the disaster……$R;", "Mishia")?;

        ctx.say_npc_t(18000203, 131, "No.$R;$PIt was my own decision$R;to run inside.$R;$PAt that time, I went to$R;retrieve this.$R;$PI just had to save$R;this one thing.$R;", "Saya")?;
        ctx.show_effect_on(18000203, 4047)?;
        ctx.play_sound(2684, false, 100, 50)?;

        ctx.say_npc_t(0, 131, "When Saya waved her hand,$R;a sketchbook appeared$R;in her hand.$R;$PIt's the same as the one$R;left in the art room……$R;", " ")?;

        ctx.say_t(131, "That's……$R;", "Krim")?;

        ctx.say_npc_t(18000203, 131, "Because you drew it$R;for me, Krim.$R;$PI absolutely had to$R;save this one thing.$R;$PI'm such a fool.$R;", "Saya")?;

        ctx.say_npc_t(0, 131, "Krim and Mishia$R;fell silent……$R;", " ")?;
        ctx.show_effect_on(18000203, 5116)?;
        ctx.play_sound(2684, false, 100, 50)?;

        ctx.say_npc_t(18000203, 131, "Well, I should go now.$R;I've used up too much$R;power and I'm tired.$R;$PSister, Krim,$R;please don't be sad.$R;$PI'm just setting off$R;for the next place.$R;", "Saya")?;

        ctx.say_npc_t(18000203, 131, "I loved everyone at$R;this school.$R;$PIt was so much fun.$R;I'm a little lonely, but$R;I hope……$R;we can meet somewhere again.$R;", "Saya")?;
        ctx.show_effect_on(18000203, 5116)?;
        ctx.play_sound(2684, false, 100, 50)?;

        ctx.say_npc_t(0, 131, "A faint light was$R;released from Saya.$R;$PLittle by little,$R;her presence is fading.$R;$PIs she going to$R;disappear like this?$R;", " ")?;

        ctx.say_t(122, "Wait!$R;", "Krim")?;

        ctx.say_npc_t(18000203, 131, "Don't say things like$R;\"don't go.\"$R;$PIf I leave my feelings$R;behind like this,$R;I'll really stay forever$R;and ever, like the$R;monsters of Undead Island.$R;", "Saya")?;

        ctx.say_t(122, "That's not it.$R;At least take this$R;with you.$R;", "Krim")?;

        ctx.say_npc_t(18000203, 131, "What is this……?$R;", "Saya")?;

        ctx.say_t(122, "After that, I……$R;I drew it.$R;The continuation.$R;", "Krim")?;

        ctx.say_npc_t(0, 131, "Krim handed her$R;something like a$R;sketchbook.$R;$PIt's quite worn.$R;He must have opened it$R;many, many times.$R;$PSaya opened it,$R;and stared at it for a while.$R;$PFinally, she smiled.$R;", " ")?;

        ctx.say_npc_t(18000203, 131, "Thank you.$R;$P……You've gotten$R;really good.$R;$P……It seems my time$R;has come.$R;$PGoodbye, everyone.$R;$PSister, adventurer.$R;", "Saya")?;

        ctx.say_npc_t(18000203, 113, "……And then, Krim.$R;", "Saya")?;
        ctx.show_effect_on(18000203, 5116)?;
        ctx.play_sound(2684, false, 100, 50)?;

        ctx.say_npc_t(0, 131, "Saya's figure is$R;fading……$R;$PAlong with that,$R;the light grew larger.$R;$PAt the last moment,$R;Saya seemed to say$R;something to Krim$R;and Mishia.$R;I couldn't hear it……$R;$PMishia shed a small tear,$R;and Krim was smiling……$R;", " ")?;
        ctx.play_sound(2687, false, 100, 50)?;
        ctx.show_effect_on(18000203, 7120)?;

        ctx.say_npc_t(0, 131, "When the light filled$R;the room, the surrounding$R;scenery also faded away.$R;Everything disappeared$R;into the light.$R;", " ")?;
        set(ctx, Nanatumori::Finished)?;
        ctx.warp(10023000, 167, 110)?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[MISHIA, SAYA, KRIM, MISHIA_ATTIC];
