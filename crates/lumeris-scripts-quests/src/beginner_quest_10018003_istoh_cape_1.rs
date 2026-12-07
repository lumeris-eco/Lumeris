//! Beginner quest, East Cape (maps 10018003 and 10018101): the tutorial NPCs, the item box and the item ticket
//! exchanger.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Beginner01::{self, *};

fn has(ctx: &mut ScriptCtx, f: Beginner01) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn set(ctx: &mut ScriptCtx, f: Beginner01) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// The "obtained" line after a gift.
fn obtained(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(0, 0, msg, " ")
}

// ---- East Cape (10018003): Berill (11001428) ----------------------------------------------------------------------

const BERILL: u32 = 11001428;
const BERILL_T: &str = "Berill";
const BERILL_MENU: [&str; 5] = [
    "How to use 'Items'",
    "How to 'Battle'",
    "How to use 'Skills'",
    "About 'Bonus Points'",
    "Nothing to ask",
];

/// Berill (11001428), East Cape (map 10018003): explains items, battle, skills and bonus points, with trial gifts.
pub const BERILL_EVENT: EventDef = event_def(BERILL, "Script.M10018003.S11001428", EventKind::Npc, berill);

fn berill(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToBerill)? {
            berill_first_talk(ctx).await?;
        } else {
            ctx.say_npc_t(BERILL, 131, "Oh?$R;$RIs there something you want to ask?$R;", BERILL_T)?;
        }

        if has(ctx, BattleTutorialStarted)? && !has(ctx, BattleTutorialDone)? {
            return berill_battle(ctx);
        }
        if has(ctx, SkillTutorialStarted)? && !has(ctx, SkillTutorialDone)? {
            return berill_skill(ctx);
        }

        let mut sel = ctx
            .select("Which explanation would you like to hear?", "", &BERILL_MENU)
            .await?;
        while sel != 5 {
            match sel {
                1 => {
                    ctx.say_npc_t(BERILL, 131, "Before explaining how to use items,$R;let's go over the basic controls!$R;", BERILL_T)?;
                    ctx.say_npc_t(BERILL, 131, "Have you opened the 'Items', 'Skills', and 'Equipment'$R;windows?$R;$RAll three can be toggled from the main window!$R;$PYou can operate them$R;while talking with me,$R;give it a try!$R;$P...$R;$PCan't do it?$R;$PNow let me introduce$R;the 'Items' and 'Equipment' windows!$R;$PI'll explain about$R;'Equipment' and 'Consumable Items'.$R;$P'Equipment' includes$R;weapons, armor, accessories,$R;and the like.$R;$RTo equip them,$R;just double-click the item.$R;$PMost equipment changes your appearance$R;when worn!$R;$RCollecting nice-looking gear$R;is one of the joys!$R;$PTo confirm what's equipped,$R;open the 'Equipment' window.$R;$RYou can see all equipped gear$R;at a glance.$R;$PFor detailed item descriptions,$R;right-click on the item icon.$R;$RYou can check attack/defense values,$R;and any equip effects.$R;$PNext are 'Consumable Items'.$R;$PConsumables are items used$R;to obtain a specific effect.$R;$RSimply put, they're recovery items!$R;$PYou normally use them by double-clicking.$R;$RIf you can't use one,$R;it might be a 'Material Item' or 'Valuable'.$R;$PFor info on material items,$R;the 'Item Refining Master' knows a lot!$R;$RHe's always in front of 'Acropolis',$R;go see him when you have time.$R;", BERILL_T)?;
                }
                2 => {
                    if !has(ctx, HadBattleTutorial)? {
                        set(ctx, HadBattleTutorial)?;
                        set(ctx, BattleTutorialStarted)?;
                        return ctx.say_npc_t(BERILL, 131, "It's easiest to understand through actual combat,$R;but first let me tell you a few things to keep in mind!$R;Pay attention to the three values$R;'HP', 'MP', 'SP' on the main window.$R;$PIn battle, you must watch them.$R;$PEspecially when HP reaches 0, you die.$R;$PWhen you use 'skills',$R;your 'MP' and 'SP' will decrease!$R;$REven if they hit 0, you're fine,$R;but you can't fight effectively.$R;$PIn battle, click the enemy,$R;$Rso, equip your sword and$R;go fight a 'Mini Pururu'!$R;$PYou should have a sword equipped, right?$R;Equip it and head out for some practice!$R;$RJust double-click the sword in the item window to equip it.$R;$PThese guys aren't strong,$R;you won't need much effort to deal with them!$R;", BERILL_T);
                    }
                    ctx.say_npc_t(BERILL, 131, "Want to hear about combat again? Here's a quick rundown.$R;$PIn battle, watch out for these things!$R;The three values 'HP', 'MP', 'SP'$R;on the main window.$R;$PYou must watch them in battle.$R;$PEspecially when HP reaches 0, you die.$R;$PWhen you use 'skills',$R;your 'MP' and 'SP' will decrease!$R;$REven if they hit 0, you're fine,$R;but you can't fight effectively.$R;$PFirst let me tell you,$R;how to recover HP lost in battle!$R;$RYou can recover HP with items,$R;or by 'sitting down'.$R;$PJust press 'Insert' to sit down.$R;$PIf you press it again,$R;or take another action, you'll stand up automatically.$R;$PAlso, in cities or in tents,$R;you'll recover automatically!$R;$RNo cost and very effective!$R;", BERILL_T)?;
                }
                3 => {
                    if !has(ctx, HadSkillTutorial)? {
                        set(ctx, HadSkillTutorial)?;
                        ctx.say_npc_t(BERILL, 131, "Now let me explain about 'skills'!$R;$PAs a 'beginner', you can only attack normally.$R;$RAfter changing class, you can use various skills!$R;$PWhat do you say, want to try one?$R;", BERILL_T)?;
                        match ctx.select("Want to try a skill?", "", &["I'd like to try", "The explanation is enough"]).await? {
                            1 => {
                                set(ctx, SkillTutorialStarted)?;
                                ctx.play_sound(2040, false, 100, 50)?;
                                // gift: one trial skill stone, guarded by `HadSkillTutorial` set before the menu
                                ctx.give_item(20050006, 1, 0, 0)?;
                                obtained(ctx, "Obtained Skill Stone 'Power Boost'$R;")?;
                                return ctx.say_npc_t(BERILL, 131, "What I just gave you is a Skill Stone,$R;an item that lets you use a skill once!$R;$PWith this stone, you can$R;experience the 'Power Boost' skill!$R;$RIt's a skill that immediately raises$R;your latent power,$R;mainly used on yourself or party members.$R;$PUse this skill$R;and try fighting a monster!$R;", BERILL_T);
                            }
                            2 => {
                                ctx.say_npc_t(BERILL, 131, "Skills are 'techniques' and 'magic'$R;that you use by spending SP and MP$R;values!$R;", BERILL_T)?;
                                ctx.say_npc_t(BERILL, 131, "You can open the 'Skill Window' now$R;to learn or use skills.$R;$PTo know an effect,$R;click the icon in the 'Skill Window' to check.$R;Also, some skills$R;can't be used without specific equipment!$R;$RBefore learning a skill, check first!$R;$PWhen using skills,$R;always watch your MP and SP values!$R;$PRecovery is the same as HP,$R;you can sit to recover,$R;use items,$R;or recover automatically in cities/tents!$R;", BERILL_T)?;
                            }
                            _ => {}
                        }
                    } else {
                        ctx.say_npc_t(BERILL, 131, "Want to hear it again?$R;$RA second time you can't try out the items.$R;Let me give you a quick summary then!$R;Skills are 'techniques' and 'magic',$R;used by spending SP and MP values!$R;", BERILL_T)?;
                        ctx.say_npc_t(BERILL, 131, "You can open the 'Skill Window' now$R;to learn or use skills.$R;$PTo know an effect,$R;click the icon in the 'Skill Window' to check.$R;Also, some skills$R;can't be used without specific equipment!$R;$RBefore learning a skill, check first!$R;$PWhen using skills,$R;always watch your MP and SP values!$R;$PRecovery is the same as HP,$R;you can sit to recover,$R;use items,$R;or recover automatically in cities/tents!$R;", BERILL_T)?;
                    }
                }
                4 => ctx.say_npc_t(BERILL, 131, "'Bonus Points' are very important points$R;for raising your various stats!$R;$PFirst, open the Status Window for now!$R;$POpened it?$R;$PThere's a small '+' button at the bottom right of the window, right?$R;$RClick it!$R;$PHere you can allocate 'Bonus Points'.$R;$RClick the blinking 'triangle' to raise the stat,$R;and the increased value turns blue.$R;$PNever click 'Confirm' right away!$R;$RAfter clicking 'Confirm',$R;you can no longer change it,$R;so think carefully before allocating!$R;$PIf you want to revise, click 'Cancel' or$R;the '-' next to the 'Bonus Points' window,$R;and it'll go back to the starting state!$R;$PThis stat has a big effect on your future,$R;so don't allocate any for now!$R;$PWhen you level up,$R;you'll automatically gain 'Bonus Points'!$R;$RIf you don't allocate stats well, it won't do,$R;you still need to grow stronger!$R;", BERILL_T)?,
                _ => {}
            }
            sel = ctx
                .select("Which explanation would you like to hear?", "", &BERILL_MENU)
                .await?;
        }

        if !has(ctx, GotBeginnerRibbon)? {
            berill_ribbon(ctx)?;
        }

        ctx.say_npc_t(BERILL, 131, "Martha will tell you about the next map.$R;$PShe's a girl from the Emir tribe,$R;a bit of a handful, though!$R;$RDon't tell Martha what I just said!$R;$RMartha will tell you about$R;the 'Airship Garden'!$R;$PJust follow this road straight,$R;she's right ahead.$R;Watch the mini-map as you walk and you won't get lost.$R;$POh, that's right!$R;$RIf you meet others on the road, chat with them too!$R;$RThey'll tell you about this world's history$R;or things like the system!$R;$PDon't worry if you take a wrong turn.$R;$RDidn't Rurie just tell you?$R;Red dots on the mini-map mark NPC locations.$R;$PIf you get lost,$R;head toward those dots.$R;$RGood luck!!$R;", BERILL_T)
    })
}

async fn berill_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, TalkedToBerill)?;

    ctx.say_npc_t(BERILL, 131, "Nice to meet you,$R;I'm Berill.$R;$REmir asked me$R;to introduce various things to newcomers!$R;$PIt may take a while...$R;Is that okay?$R;", BERILL_T)?;

    let opts = [
        "I want to hear it from the beginning!",
        "Skip the combat tutorial part",
        "Jump to the last part of the tutorial",
    ];
    match ctx
        .select("Where would you like to start listening?", "", &opts)
        .await?
    {
        1 => ctx.say_npc_t(
            BERILL,
            131,
            "Ready? Then let's begin!$R;$RI'll only cover the basics,$R;the rest is up to you to practice!$R;",
            BERILL_T,
        )?,
        2 => {
            ctx.say_npc_t(
                BERILL,
                131,
                "Oh? Is that so?$R;Doesn't really involve me, then...$R;",
                BERILL_T,
            )?;
            match ctx.select("Want to hear the explanation?", "", &["I'd like to hear it", "Move on to the next stage"]).await? {
                1 => ctx.say_npc_t(BERILL, 131, "Ready? Then let's begin!$R;$RI'll only cover the basics,$R;the rest is up to you to practice!$R;", BERILL_T)?,
                2 => ctx.say_npc_t(BERILL, 131, "Is that so?$R;Martha will tell you about the next map.$R;$PShe's a girl from the Emir tribe,$R;a bit of a handful, though!$R;$RDon't tell Martha what I just said!$R;$RMartha will tell you about$R;the 'Airship Garden'!$R;$PFollow this road straight,$R;she's right ahead.$R;Watch the mini-map as you walk and you won't get lost.$R;$POh, that's right!$R;$RIf you meet others on the road, chat with them too!$R;$RThey'll tell you about this world's history$R;or things like the system!$R;$PDon't worry if you take a wrong turn.$R;$RDidn't Rurie just tell you?$R;Red dots on the mini-map mark NPC locations.$R;$PIf you get lost,$R;head toward those dots.$R;$RGood luck!!$R;", BERILL_T)?,
                _ => {}
            }
        }
        3 => {
            ctx.say_npc_t(BERILL, 131, "Is that so?$R;Whatever works for me.$R;", BERILL_T)?;
            match ctx
                .select("Continue listening to the explanation?", "", &["Continue", "Give up"])
                .await?
            {
                1 => ctx.say_npc_t(
                    BERILL,
                    131,
                    "Ready? Then let's begin!$R;$RI'll only cover the basics,$R;the rest is up to you to practice!$R;",
                    BERILL_T,
                )?,
                2 => {
                    ctx.say_npc_t(BERILL, 131, "Got it.$R;$RI'll send you to 'Acropolis'!$R;$PNot saying I'm chasing you out, am I?$R;$PTito is up ahead...$R;ask him for the rest,$R;$RGood luck!$R;", BERILL_T)?;
                    let x = ctx.random(18, 28)? as u8;
                    let y = ctx.random(124, 129)? as u8;
                    ctx.warp(10025001, x, y)?;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

fn berill_battle(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, HpRecoveryTutorialDone)? {
        ctx.say_npc_t(
            BERILL,
            131,
            "Got the idea, more or less, right?$R;When your HP gets low, eat this!$R;",
            BERILL_T,
        )?;
        ctx.play_sound(2040, false, 100, 50)?;
        // gift: one smoked meat, once per `HpRecoveryTutorialDone`
        ctx.give_item(10006350, 1, 0, 0)?;
        set(ctx, HpRecoveryTutorialDone)?;
        obtained(ctx, "Obtained 'Smoked Meat'!$R;")
    } else {
        set(ctx, BattleTutorialDone)?;
        ctx.say_npc_t(BERILL, 131, "HP recovered, right?$R;$RYou can recover HP with items,$R;or by 'sitting down'.$R;$PJust press 'Insert' to sit down.$R;$PIf you press it again,$R;or take another action, you'll stand up automatically.$R;$PAlso, in cities or tents,$R;you'll recover automatically!$R;$RNo cost and very effective!$R;", BERILL_T)
    }
}

fn berill_skill(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, GotSecondSkillStone)? {
        ctx.say_npc_t(
            BERILL,
            131,
            "How was it?$R;Your attack power got stronger, right?$R;",
            BERILL_T,
        )?;
        ctx.play_sound(2040, false, 100, 50)?;
        // gift: the second trial skill stone, once per `GotSecondSkillStone`
        ctx.give_item(20050005, 1, 0, 0)?;
        set(ctx, GotSecondSkillStone)?;
        obtained(ctx, "Obtained Skill Stone 'Firestorm'$R;")?;
        return ctx.say_npc_t(BERILL, 131, "The second skill is 'Firestorm'!$R;$RIt's a 'Magic' type skill,$R;used to channel various powers in the world.$R;$PChoose a Mage class$R;and you can learn it!$R;$PUse by double-clicking the skill stone,$R;the cursor turns into a wand shape,$R;then click where you want to cast it.$R;$RTiming is tricky,$R;but give it a try!$R;", BERILL_T);
    }
    if !has(ctx, GotThirdSkillStone)? {
        ctx.say_npc_t(
            BERILL,
            131,
            "How is it? Using flashy skills$R;feels great, right?$R;",
            BERILL_T,
        )?;
        ctx.play_sound(2040, false, 100, 50)?;
        // gift: the third trial skill stone, once per `GotThirdSkillStone`
        ctx.give_item(20050001, 1, 0, 0)?;
        set(ctx, GotThirdSkillStone)?;
        obtained(ctx, "Obtained Skill Stone 'Whirlwind Sword'$R;")?;
        return ctx.say_npc_t(BERILL, 131, "The third skill is 'Whirlwind Sword'!$R;$PUsing this skill$R;deals huge damage to monsters!$R;$RIt's a 'Technique' type skill,$R;mainly learned by Warrior class jobs!$R;$PThis skill is cast through a sword.$R;$RIf you don't have a sword, you can't use it, watch out!$R;$PFor a detailed explanation,$R;right-click the skill icon!$R;$RBoth requirements and effects are described in detail.$R;$PWhen surrounded by enemies,$R;this skill is very effective!$R;$RGive it a try!$R;", BERILL_T);
    }
    set(ctx, SkillTutorialDone)?;
    ctx.say_npc_t(BERILL, 131, "Find any skills you like?$R;The skill trial is over.$R;$PEvery class consumes MP and SP$R;when using skills!$R;$RSo not just HP,$R;watch your MP and SP too!$R;$PRecovery is the same as HP,$R;you can sit to recover, use items,$R;or recover automatically in cities or tents!$R;", BERILL_T)
}

fn berill_ribbon(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        BERILL,
        131,
        "You should have a basic understanding now,$R;right?$R;$POh, here, take this too...$R;",
        BERILL_T,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: one beginner ribbon, once per `GotBeginnerRibbon`
    ctx.give_item(50053600, 1, 0, 0)?;
    set(ctx, GotBeginnerRibbon)?;
    obtained(ctx, "Obtained 'Beginner Ribbon'!$R;")?;
    ctx.say_npc_t(BERILL, 131, "The 'Beginner Ribbon' I just gave you,$R;as the name suggests, is gear for beginners.$R;$RTo equip the 'Beginner Ribbon',$R;just double-click the item,$R;you can wear it later!$R;$PJust by wearing it,$R;others will be sure to help you!$R;$P...Oh right,$R;$Pafter you've grown stronger,$R;if you see someone else wearing it,$R;you'll know that person needs help!$R;$RGo help them out then,$R;beginners just starting their adventure$R;are bound to feel a bit anxious, right?$R;", BERILL_T)
}

// ---- East Cape (10018003): Earth Spirit (11001432) -----------------------------------------------------------------

const EARTH_SPIRIT: u32 = 11001432;
const SPIRIT_MENU: [&str; 3] = ["What is a 'Spirit'?", "What are you doing?", "Nothing"];

/// Earth Spirit (11001432), East Cape (map 10018003): talks about spirits and attributes.
pub const EARTH_SPIRIT_EVENT: EventDef =
    event_def(EARTH_SPIRIT, "Script.M10018003.S11001432", EventKind::Npc, earth_spirit);

fn earth_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            EARTH_SPIRIT,
            131,
            "Hello!$R;$RI'm Neo,$R;the Earth Spirit!$R;$PIs there something I can help you with?$R;",
            "Earth Spirit",
        )?;
        let mut sel = ctx.select("What would you like to ask?", "", &SPIRIT_MENU).await?;
        while sel != 4 {
            match sel {
                1 => ctx.say_npc_t(EARTH_SPIRIT, 131, "Is that so?$R;$RI'm a spirit that governs the power of 'Earth.'$R;$PDo you know about the 'Earth attribute'?$R;$PIn this world, there exist various 'attributes.'$R;$PThere are Fire, Water, Wind, and Earth,$R;and also Light and Dark attributes!$R;$PAttributes are mostly tied to regions.$R;$ROccasionally on monsters, weapons, or armor as well.$R;$PIn hot places$R;the 'Fire' attribute is stronger,$R;$Rin cold places$R;the 'Water' attribute is stronger,$R;$Pin windy places$R;the 'Wind' attribute is stronger,$R;$Rand in shaded green places$R;the 'Earth' attribute is stronger.$R;$PThere's no power-relation among them.$R;$RBut each attribute has dedicated jobs,$R;go ask them directly.$R;", "Earth Spirit")?,
                2 => ctx.say_npc_t(EARTH_SPIRIT, 131, "Around the spirits who govern attributes,$R;you'll find 'crystals' of the same attribute!$R;$PNext time you visit, try to find them.$R;$PYou can use 'summoning stones' extracted$R;from the crystals$R;to imbue 'a certain' attribute!$R;$PIf you need it, feel free to come anytime.$R;$PThe spirits governing other attributes$R;have the same ability!$R;", "Earth Spirit")?,
                3 => return ctx.say_npc_t(EARTH_SPIRIT, 131, "Is that so?$R;Come back anytime if you need anything!$R;", "Earth Spirit"),
                _ => {}
            }
            sel = ctx.select("What would you like to ask?", "", &SPIRIT_MENU).await?;
        }
        Ok(())
    })
}

// ---- East Cape (10018003): Flying Garden Rope (11001434), Martha (11001433) ----------------------------------------

const MARTHA: u32 = 11001433;

/// Flying Garden Rope (11001434), East Cape (map 10018003): Martha warps to the garden, the next tutorial or the city.
pub const GARDEN_ROPE: EventDef = event_def(11001434, "Script.M10018003.S11001434", EventKind::Npc, garden_rope);

fn garden_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(MARTHA, 131, "That's the rope connecting the Airship Garden.$RClimb up and take a look inside.$R;$PIf you'd like to end the tutorial,$R;I can send you to the city. What would you like to do?$R;", "Martha")?;
        let opts = [
            "Go to Airship Garden",
            "Proceed to the next tutorial",
            "End the tutorial",
            "Not ready yet",
        ];
        match ctx.select("Go to the Airship Garden?", "", &opts).await? {
            1 => {
                ctx.say_npc_t(
                    MARTHA,
                    131,
                    "Then let's go!$R;$ROnce inside, I'll explain in detail.$R;",
                    "Martha",
                )?;
                ctx.warp(30201000, 7, 12)?;
            }
            2 => {
                ctx.say_npc_t(MARTHA, 131, "Got all the info on the Airship Garden?$R;$RThen,$R;let me send you to the next location by Airship Garden!$R;", "Martha")?;
                let x = ctx.random(171, 173)? as u8;
                let y = ctx.random(100, 102)? as u8;
                ctx.warp(100250001, x, y)?;
            }
            3 => {
                ctx.say_npc_t(MARTHA, 131, "Got it.$R;I'll send you to the city.$R;$R;Titus is on the bridge,$R;ask him for the rest!$R;$PGood luck!!$R;", "Martha")?;
                let x = ctx.random(18, 28)? as u8;
                let y = ctx.random(124, 129)? as u8;
                ctx.warp(10025001, x, y)?;
            }
            _ => {}
        }
        Ok(())
    })
}

/// Martha (11001433), East Cape (map 10018003): introduces the flying garden.
pub const MARTHA_EVENT: EventDef = event_def(MARTHA, "Script.M10018003.S11001433", EventKind::Npc, martha);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(MARTHA, 131, "Hello, my name is Martha.$R;$REmir asked me to$R;teach beginners some basics.$R;$PNow I'll introduce the 'Airship Garden'!$R;$POnce you're ready,$R;click the 'Airship Garden Rope' next to me.$R;$RNow let me introduce the 'Airship Garden'!$R;", "Martha")
    })
}

// ---- East Cape (10018003): Novice Adventurers (11001429, 11001430) -------------------------------------------------

/// Novice Adventurer (11001429), East Cape (map 10018003): one line of small talk.
pub const NOVICE_ADVENTURER_A: EventDef = event_def(
    11001429,
    "Script.M10018003.S11001429",
    EventKind::Npc,
    novice_adventurer_a,
);

fn novice_adventurer_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11001429,
            0,
            "I've learned a lot from the senior.$R;$RWant to study together?$R;",
            "Novice Adventurer",
        )
    })
}

/// Novice Adventurer (11001430), East Cape (map 10018003): one line of small talk.
pub const NOVICE_ADVENTURER_B: EventDef = event_def(
    11001430,
    "Script.M10018003.S11001430",
    EventKind::Npc,
    novice_adventurer_b,
);

fn novice_adventurer_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11001430,
            0,
            "There's so much I don't know,$R;I really need to study hard!$R;$RWant to listen together?$R;",
            "Novice Adventurer",
        )
    })
}

// ---- East Cape (10018101): East Cape Food Vendor (11000930) --------------------------------------------------------

const VENDOR: u32 = 11000930;
const VENDOR_T: &str = "East Cape Food Vendor";
const VENDOR_SHOP: u32 = 188;
const CHOCOLATE: u32 = 10009200;
const APPLE: u32 = 10002800;

/// East Cape Food Vendor (11000930), East Cape (map 10018101): the sell and buy tutorial with shop 188.
pub const FOOD_VENDOR: EventDef = event_def(VENDOR, "Script.M10018101.S11000930", EventKind::Npc, food_vendor);

fn food_vendor(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToEmil)? {
            return ctx.say_npc_t(
                VENDOR,
                131,
                "Haven't heard Emir's explanation yet?$R;$RCome back after you've finished listening!$R;",
                VENDOR_T,
            );
        }
        if !has(ctx, ShopTutorialDone)? {
            return vendor_trade_tutorial(ctx).await;
        }
        if ctx
            .select("Want to hear it again?", "", &["Hear it again", "No thanks"])
            .await?
            == 1
        {
            ctx.say_npc_t(VENDOR, 131, "I'll explain briefly this time.$R;$PWhen you want to sell items, choose 'Sell'.$R;$RThe trade window will open,$R;move the items you want to sell to the right side,$R;and click 'Sell'.$R;$RThat's all there is to it!$R;$PWhen you want to buy something, choose 'Buy'!$R;$RThe trade window appears,$R;move the items you want to buy to the left side,$R;and click 'Buy.'$R;$RThis way you can buy what you want!$R;$PSell off the items you obtain,$R;and use that money to buy equipment.$R;$RNow good luck out there!$R;", VENDOR_T)?;
        }
        Ok(())
    })
}

async fn vendor_trade_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, SoldChocolate)? {
        return vendor_sell_tutorial(ctx).await;
    }
    if !has(ctx, BoughtApple)? {
        return vendor_buy_tutorial(ctx).await;
    }
    set(ctx, ShopTutorialDone)?;
    ctx.say_npc_t(VENDOR, 131, "Buying isn't hard either, right?$R;$PThat's how trading works, you can do it, right?$R;$PSell off the items you get and you'll have money,$R;then you can buy other equipment.$R;$RNow give it your best!$R;", VENDOR_T)
}

async fn vendor_sell_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, ShopTutorialStarted)? && !has(ctx, SoldChocolate)? {
        ctx.say_npc_t(
            VENDOR,
            131,
            "Hello!$R;$RThis is a food shop.$R;Want to know how to buy and sell items?$R;",
            VENDOR_T,
        )?;
        let opts = ["I want to hear! I want to hear!", "No thanks"];
        match ctx
            .select("How about hearing the way to trade items?", "", &opts)
            .await?
        {
            1 => {
                // security: the start flag is re-read after the menu, so a second open dialog gives no second
                // chocolate
                if !has(ctx, ShopTutorialStarted)? {
                    // gift: one chocolate to sell, once per `ShopTutorialStarted`
                    ctx.give_item(CHOCOLATE, 1, 0, 0)?;
                    set(ctx, ShopTutorialStarted)?;
                    obtained(ctx, "Obtained 'Chocolate'!$R;")?;
                }
                ctx.say_npc_t(VENDOR, 131, "First, let me teach you how to sell items!$R;$RTry selling the 'Chocolate' I just gave you!$R;$PMove the items you want to sell to the right window,$R;and click the 'Sell' button.$R;$REasy, right?$R;", VENDOR_T)?;
            }
            2 => return Ok(()),
            _ => {}
        }
    }

    ctx.open_shop_sell(VENDOR_SHOP).await?;

    if ctx.count_item(CHOCOLATE)? == 0 {
        set(ctx, SoldChocolate)?;
    }
    Ok(())
}

async fn vendor_buy_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    if !has(ctx, BoughtApple)? && !has(ctx, ShopTutorialDone)? {
        ctx.say_npc_t(VENDOR, 131, "Selling isn't hard, right?$R;$RWhen you have many of something, a window pops up$R;asking how many you want to sell!$R;$PHmm... now let's try buying items?$R;$RWith the money you just earned, buy$R;an 'Apple' from me to try it out.$R;$PMove the items you want to buy to the left window,$R;and click the 'Buy' button.$R;$REasy, right?$R;", VENDOR_T)?;
    }

    ctx.open_shop_buy(VENDOR_SHOP).await?;

    if ctx.count_item(APPLE)? > 0 {
        set(ctx, BoughtApple)?;
    }
    Ok(())
}

// ---- East Cape (10018101): Emil (11000920) -------------------------------------------------------------------------

const EMIL: u32 = 11000920;
const EMIL_T: &str = "Emir";
const EMIL_MENU: [&str; 5] = ["Talk/Attack", "Movement", "How to quit", "How to change maps", "Other"];

/// Emil (11000920), East Cape (map 10018101): explains the basic controls and gives the Emil badge.
pub const EMIL_EVENT: EventDef = event_def(EMIL, "Script.M10018101.S11000920", EventKind::Npc, emil);

fn emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToEmil)? {
            emil_first_talk(ctx).await?;
        } else {
            ctx.say_npc_t(EMIL, 131, "What, want me to explain again?$R;", EMIL_T)?;
        }

        let title = "Which kind of operation do you want to ask about?";
        let mut sel = ctx.select(title, "", &EMIL_MENU).await?;
        while sel != 5 {
            match sel {
                1 => ctx.say_npc_t(EMIL, 131, "When you want to greet villagers,$R;or attack enemies,$R;just left-click on the target.$R;$P...You greeted me already,$R;so you must already know!$R;$PWhen the target overlaps with others,$R;right-click instead.$R;$RA window with the overlapping names appears,$R;and you can choose who to greet from there!$R;", EMIL_T)?,
                2 => ctx.say_npc_t(EMIL, 131, "To move, just left-click on your destination.$R;$RIf you keep clicking continuously,$R;you'll automatically follow the mouse direction.$R;$PIt's tricky when there are many people around.$R;$RAt those times, use the keyboard arrow keys to move,$R;it'll be more convenient!$R;", EMIL_T)?,
                3 => ctx.say_npc_t(EMIL, 131, "To quit the game,$R;press the ESC key in the upper-left of the keyboard...$R;$PIf you press this key...$R;Hey! Don't click it now!$R;$PThen...$R;$Rchoose between 'Return to Game' or 'Logout'$R;$Rfrom the two options.$R;$POne thing to note,$R;if you quit during a conversation,$R;you'll miss the rest of the dialogue!$R;$PLogout takes 5 seconds,$R;$Rand if you move or get attacked during it,$R;the logout will be cancelled automatically!$R;$PIn cold, hot, or underwater zones$R;where your HP gradually decreases,$R;you can't logout!$R;", EMIL_T)?,
                4 => ctx.say_npc_t(EMIL, 131, "To move to the next map,$R;see those blue light pillars?$R;Those are 'Warp Points',$R;step on them to enter the next map!$R;$PSimilarly, step on warp points to enter shops.$R;$PIf there's no light pillar,$R;the warp point may be hidden.$R;$RIf you think there might be one,$R;try stepping around to find it,$R;you might discover something new!$R;", EMIL_T)?,
                _ => {}
            }
            sel = ctx.select(title, "", &EMIL_MENU).await?;
        }

        if !has(ctx, GotEmilBadge)? {
            return emil_badge(ctx);
        }

        ctx.say_npc_t(EMIL, 131, "Now let me explain about warp points!$R;$RJust click on that warp point,$R;and you'll proceed to the next stage!$R;$PFollow the road and you'll reach Acropolis City!$R;$RDon't worry,$R;as long as you check the mini-map, you won't get lost.$R;", EMIL_T)
    })
}

async fn emil_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, TalkedToEmil)?;

    ctx.say_npc_t(EMIL, 131, "Hello!$R;Is this your first time here?$R;$RMy name is Emir,$R;I'm here to help beginners$R;who come to the world of ECO.$R;$PIf you're ready, let's begin the personal tutorial...$R;", EMIL_T)?;

    match ctx.select("Take the tutorial?", "", &["Take the tutorial", "Return to game directly"]).await? {
        1 => ctx.say_npc_t(EMIL, 131, "First, welcome to the world of ECO!$R;$RA magical new world is about to unfold before your eyes.$R;$PNow let me teach you some basic operations!$R;", EMIL_T)?,
        2 => {
            ctx.say_npc_t(EMIL, 131, "Really, you won't hear my explanations again!$R;", EMIL_T)?;
            match ctx.select("Really not going to listen?", "", &["Listen first then go", "No need to listen!"]).await? {
                1 => {
                    ctx.say_npc_t(EMIL, 131, "Then let's begin!$R;", EMIL_T)?;
                    ctx.say_npc_t(EMIL, 131, "First, welcome to the world of ECO!$R;$RA magical new world is about to unfold before your eyes.$R;$PNow let me teach you some basic operations!$R;", EMIL_T)?;
                }
                2 => {
                    ctx.play_sound(2040, false, 100, 50)?;
                    // gift: one guidebook, guarded by `TalkedToEmil` set before the menus
                    ctx.give_item(10043081, 1, 0, 0)?;
                    set(ctx, GotEmilLetter)?;
                    obtained(ctx, "Obtained 'Emir's Guidebook'!$R;")?;

                    ctx.say_npc_t(EMIL, 131, "Got it, one last thing.$R;$PWhen you arrive at Acropolis City,$R;be sure to visit the 'Cafe' or 'Cafe Branch'.$R;$PThe 'Cafe' is in the eastern part of$R;the 'Lower Town' of 'Acropolis City'!$R;$RThe 'Cafe Branches' are in the central area$R;of the East, South, West, and North plains around 'Acropolis City'!$R;$PI gave you a guidebook,$R;check your item window for it.$R;$P'Acropolis City' is a very large city!$R;If you get lost, use the 'Guide Robot'.$R;$RThe 'Guide Robot' is a slightly strange robot,$R;and they're easy to find all over 'Acropolis City'.$R;", EMIL_T)?;
                    ctx.say_npc_t(EMIL, 131, "Now let me send you to 'Acropolis City'!$R;", EMIL_T)?;

                    let x = ctx.random(245, 249)? as u8;
                    let y = ctx.random(126, 130)? as u8;
                    ctx.warp(10023100, x, y)?;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

fn emil_badge(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(EMIL, 131, "Also...$R;$RGoing through the warp point ahead$R;will take you to the next map,$R;and following the road,$R;you'll reach a 'Checkpoint'!$R;$RMy companion is a Domini Boy.$R;$PHe'll teach you a lot about combat!$R;$RNow good luck!$R;", EMIL_T)?;
    ctx.say_npc_t(EMIL, 131, "Here's a parting gift for you!$R;", EMIL_T)?;

    ctx.play_sound(2040, false, 100, 50)?;
    // gift: one Emil badge, once per `GotEmilBadge`
    ctx.give_item(10009550, 1, 0, 0)?;
    set(ctx, GotEmilBadge)?;
    obtained(ctx, "Obtained 'Emir Badge'!$R;")?;

    ctx.say_npc_t(EMIL, 131, "Place this badge in the pink machine called$R;the 'Item Box' and you can exchange it for$R;all kinds of useful items!$R;$PTry placing the badge$R;in the 'Item Box' in front of me!$R;", EMIL_T)?;
    ctx.say_npc_t(
        EMIL,
        131,
        "Oh right!$R;$RBefore leaving, take a stroll around the village!$;You'll hear lots of useful info!$R;",
        EMIL_T,
    )
}

// ---- East Cape (10018101): Equipment Technician (11000974) ---------------------------------------------------------

const TECHNICIAN: u32 = 11000974;
const TECHNICIAN_T: &str = "Equipment Technician";
const TECHNICIAN_MENU: [&str; 3] = [
    "How to use the Item Box",
    "How to use the Item Voucher Exchange",
    "Nothing to ask",
];

/// Equipment Technician (11000974), East Cape (map 10018101): explains the item box and the item ticket exchanger.
pub const EQUIPMENT_TECHNICIAN: EventDef = event_def(
    TECHNICIAN,
    "Script.M10018101.S11000974",
    EventKind::Npc,
    equipment_technician,
);

fn equipment_technician(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !has(ctx, TalkedToEmil)? {
            return ctx.say_npc_t(
                TECHNICIAN,
                131,
                "Have you greeted Emir yet?$R;Best to talk to him first!$R;",
                TECHNICIAN_T,
            );
        }

        ctx.say_npc_t(TECHNICIAN, 131, "Alright...$R;$ROh? Hello, you're a beginner, right?$R;$PI belong to the Mechanics Guild.$R;$RCame here to check on machine status.$R;$POh? You needed something?$R;", TECHNICIAN_T)?;

        let mut sel = ctx.select("What would you like to ask?", "", &TECHNICIAN_MENU).await?;
        while sel != 3 {
            match sel {
                1 => ctx.say_npc_t(TECHNICIAN, 131, "The Item Box$R;$Rcan be used as long as you have an 'Emir Badge' or$R;'Bronze Badge'!$R;$PAfter clicking the machine,$R;choose which badge you want to use.$R;$PYou must decide which badge to use before exchanging.$R;$PAfter exchanging, items will appear!$R;$RBut what items will appear is unknown until you exchange!$R;", TECHNICIAN_T)?,
                2 => ctx.say_npc_t(TECHNICIAN, 131, "As for the Item Voucher Exchange,$R;first click the machine,$R;then select 'Item Voucher Exchange'.$R;$PWhen prompted to enter a number,$R;input the correct 'Item Number' in the input window.$R;$RPlease double-check, otherwise you won't get the item.$R;$PYou can take your time entering it,$R;but it must be correct!$R;$PAfter entering, click 'Confirm',$R;and you'll receive the item.$R;$RThe items you receive$R;can be checked in the 'Item Window'!!$R;", TECHNICIAN_T)?,
                _ => {}
            }
            sel = ctx.select("What would you like to ask?", "", &TECHNICIAN_MENU).await?;
        }
        Ok(())
    })
}

// ---- East Cape (10018101): Flame Drago (11000926) ------------------------------------------------------------------

/// Flame Drago (11000926), East Cape (map 10018101): the pet breeding researcher talks about mount pets.
pub const FLAME_DRAGO: EventDef = event_def(11000926, "Script.M10018101.S11000926", EventKind::Npc, flame_drago);

fn flame_drago(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(11000926, 0, "...$R;", "Flame Drago")?;
        if !has(ctx, TalkedToEmil)? {
            return Ok(());
        }
        ctx.say_npc_t(11000923, 131, "This pet is called 'Flame Drago',$R;it's a type of 'Mount Pet'!$R;$RIts movement speed is very fast,$R;very convenient for going far away!$R;$PI heard its eggs were discovered$R;in Norson Island, north of the Acronia Continent!!$R;", "Pet Breeding Researcher")
    })
}

// ---- East Cape (10018101): Item Box (12002070), Item Ticket Exchanger (12002071) -----------------------------------

/// Item Box (12002070), East Cape (map 10018101): badge exchange menu; the exchange itself is not available.
pub const ITEM_BOX: EventDef = event_def(12002070, "Script.M10018101.S12002070", EventKind::Npc, item_box);

fn item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        ctx.say_npc_t(
            0,
            65535,
            "What amazing item could it be?$R;What an exciting item box!$R;",
            " ",
        )?;
        match ctx
            .select(
                "Which badge to insert?",
                "",
                &["Emil Badge", "Bronze Badge", "Not interested"],
            )
            .await?
        {
            1 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Bronze Badge!$R;", " ")?;
            }
            2 => {
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "No Emil Badge!$R;", " ")?;
            }
            _ => {}
        }
        Ok(())
    })
}

/// Item Ticket Exchanger (12002071), East Cape (map 10018101): instructions; the ticket exchange is not available.
pub const ITEM_TICKET_EXCHANGER: EventDef = event_def(
    12002071,
    "Script.M10018101.S12002071",
    EventKind::Npc,
    item_ticket_exchanger,
);

fn item_ticket_exchanger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2559, false, 100, 50)?;
        match ctx.select("Welcome", "", &["Exchange Item Ticket", "View Instructions", "Nothing"]).await? {
            1 => {
                ctx.say_npc_t(0, 65535, "Wait a moment!$R;Before exchanging, please confirm$R;weight/volume/quantity carried,$R;exchange in the lightest state possible.$R;$RItems that cannot be received because$R;weight/volume/quantity exceeds the limit$R;will NOT have their item tickets restored,$R;please be careful!$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Not yet implemented$R;", " ")?;
                ctx.say_npc_t(0, 65535, "Incorrect number entered!$R;$RPlease enter the number again.$R;", " ")?;
            }
            2 => ctx.say_npc_t(0, 65535, "The 'Item Ticket Exchange Machine' uses 'Item Tickets'$R;to exchange for the items written on them.$R;$PInsert the item ticket you have$R;into the red arrow slot above,$R;being careful not to bend it.$R;$PThen enter the 'number' printed on the ticket,$R;and finally collect your item$R;from the glass box inside the machine.$R;", " ")?,
            _ => {}
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    BERILL_EVENT,
    EARTH_SPIRIT_EVENT,
    GARDEN_ROPE,
    MARTHA_EVENT,
    NOVICE_ADVENTURER_A,
    NOVICE_ADVENTURER_B,
    FOOD_VENDOR,
    EMIL_EVENT,
    EQUIPMENT_TECHNICIAN,
    FLAME_DRAGO,
    ITEM_BOX,
    ITEM_TICKET_EXCHANGER,
];
