//! Beginner quest, Istoh Cape (maps 10018001 and 10018003): the tutorial guides Berill, Martha, the Adventurer
//! Senior, the Earth Spirit and the Flying Garden rope.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::Beginner01;

const BERILL_ID: u32 = 11000931;
const MARTHA_ID: u32 = 11000936;
const ACRONIA_PLAIN: u32 = 10025001;

/// Reads one `Beginner_01` flag.
fn has(ctx: &mut ScriptCtx, f: Beginner01) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

/// Sets one `Beginner_01` flag.
fn set(ctx: &mut ScriptCtx, f: Beginner01) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))
}

/// The pickup sound played with each tutorial gift.
fn pickup_sound(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Adventurer Senior (11000934, 11001431) ---------------------------------------------------------------------

const SENIOR: &str = "Adventurer Senior";
const SENIOR_MENU: [&str; 6] = [
    "About 'Parties'",
    "About 'Guilds'",
    "About 'Chat Window'",
    "About 'Friend List Window'",
    "About 'Recruit Listings'",
    "Not necessary",
];

/// Adventurer Senior (11000934), Istoh Cape (map 10018001): explains parties, guilds, chat, friends and recruiting.
pub const ADVENTURER_SENIOR: EventDef = event_def(
    11000934,
    "Script.M10018001.S11000934",
    EventKind::Npc,
    adventurer_senior,
);

fn adventurer_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { senior_talk(ctx, RECRUIT_TEXT).await })
}

/// Adventurer Senior (11001431), Istoh Cape (map 10018003): explains parties, guilds, chat, friends and recruiting.
pub const ADVENTURER_SENIOR_2: EventDef = event_def(
    11001431,
    "Script.M10018003.S11001431",
    EventKind::Npc,
    adventurer_senior_2,
);

fn adventurer_senior_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { senior_talk(ctx, RECRUIT_TEXT_2).await })
}

const RECRUIT_TEXT: &str = "As for the recruit listings!$R;When forming a party,$R;or greeting other players,$R;or exchanging info,$R;it's a really handy feature!$R;$PRight-click yourself.$R;$RYou see 'Register Recruit Ad'$R;and 'Recruit Ad List', right?$R;$RFirst pick a list!$R;$PAfter selecting 'Recruit Ad List',$R;$Pyou can see who's currently recruiting in detail!$R;$RYou can also see where they currently are!$R;$PTo the right of the recruiter's name,$R;there are 'P' and 'W' buttons, see them?$R;$PPress 'P'$R;to apply to join that person's party.$R;$RPress 'W'$R;to bring up the whisper window.$R;$RBut applying suddenly$R;may make the other person uncomfortable,$R;talk via whisper first before inviting!$R;$PIf you want to recruit members yourself,$R;right-click yourself and from the menu$R;select 'Register Recruit Ad'.$R;";
const RECRUIT_TEXT_2: &str = "As for the recruit listings!$R;When forming a party,$R;or greeting other players on the same server,$R;or exchanging info,$R;it's a really handy feature!$R;$PRight-click yourself.$R;$RYou see 'Register Recruit Ad'$R;and 'Recruit Ad List', right?$R;$RFirst pick a list!$R;$PAfter selecting 'Recruit Ad List',$R;$Pyou can see who's currently recruiting in detail!$R;$RYou can also see where they currently are!$R;$PTo the right of the recruiter's name,$R;there are 'P' and 'W' buttons, see them?$R;$PPress 'P'$R;to apply to join that person's party.$R;$RPress 'W'$R;to bring up the whisper window.$R;$RBut applying suddenly$R;may make the other person uncomfortable,$R;talk via whisper first before inviting!$R;$PIf you want to recruit members yourself,$R;right-click yourself and from the menu$R;select 'Register Recruit Ad'.$R;";

/// The Adventurer Senior's menu loop; `recruit` is the recruit-listing text, the only line that differs per map.
async fn senior_talk(ctx: &mut ScriptCtx, recruit: &str) -> ScriptResult {
    ctx.say_t(0, "Hello!$R;$RNew adventurers$R;are talking about the Party and Guild systems!$R;$RWant to listen together?$R;", SENIOR)?;
    let mut selection = ctx
        .select("What kind of info do you want to hear?", "", &SENIOR_MENU)
        .await?;
    while selection != 6 {
        match selection {
            1 => ctx.say_t(0, "A party is a group$R;of comrades who fight or do quests together.$R;$PA party can have up to 8 members.$R;$RWhen members are in the same area,$R;they share experience points!$R;$PBut watch out for level differences.$R;$RIf your level is too low,$R;even if you defeat a high-level monster,$R;you might not get any experience!$R;$PEXP distribution$R;varies based on your own level!$R;It's best to find party members close to your level$R;or fight monsters of suitable level for fast leveling!$R;$PAs for how to form a party.$R;$PRight-click, choose the person you want to invite,$R;and select 'Invite to Party'.$R;$PSudden invitations might trouble the other person,$R;so greet them properly first before inviting!$R;If you want to leave a party,$R;right-click and select 'Leave Party'.$R;$PThe party leader who wants to disband$R;should select 'Disband Party'.$R;", SENIOR)?,
            2 => ctx.say_t(0, "Think of a guild as a semi-permanent party!$R;$PA guild can register up to 16 members at first.$R;$RAs the guild's reputation grows,$R;the member cap increases,$R;so feel free to keep making friends!$R;$PThe guild manager is at 'Acropolis',$R;if you want to form a guild, see the manager.$R;$PFor how to form a guild,$R;ask the guild manager!$R;$RI couldn't explain clearly here.$R;", SENIOR)?,
            3 => ctx.say_t(0, "The chat window is where you type messages.$R;$RThere's a long window at the side, right?$R;That's the chat window.$R;$POn the left there are 'O' 'P' 'R' 'W' keys, right?$R;$PRight!$R;$R'O' is open chat mode,$R;'P' is party chat mode,$R;'R' is guild chat mode,$R;'W' is whisper chat mode.$R;$POpen chat is for everyone around,$R;party chat is only for party members...$R;$PWhisper is for 1-on-1 chat.$R;$RJust press 'W'$R;and use the whisper window$R;to talk to a specific person!$R;", SENIOR)?,
            4 => ctx.say_t(0, "Use the 'Friend' button on the main window$R;to open the friend list.$R;$P...$R;$POpened it?$R;$PNow let me explain about$R;'Friends', 'Guild', and 'Party' in the friend list.$R;$PThe 'Friends' list stores$R;info on registered friends!$R;$PFor registered friends,$R;you can see if they're online.$R;$RIf they're online,$R;you can also see their location!$R;$PRegistration is simple!$R;$RTo become friends,$R;just right-click$R;and select 'Add to Friend List'.$R;$PIf you're a guild master,$R;you can use a similar method to invite$R;others to your guild!$R;$PIn 'Guild',$R;you can confirm guild member info.$R;$RIn 'Party',$R ;you can confirm party member info.$R;$POne small tip!$R;$RAfter selecting a name in the friend list, right-click...$R;$Rand you can use whisper chat!$R;", SENIOR)?,
            5 => ctx.say_t(0, recruit, SENIOR)?,
            _ => {}
        }
        selection = ctx
            .select("What kind of info do you want to hear?", "", &SENIOR_MENU)
            .await?;
    }
    ctx.say_t(0, "Now you understand party and guild info,$R;right?$R;$PIf there's anything unclear, ask people around you!$R;$RAsking is a great way to communicate!$R;$PGood luck!!$R;", SENIOR)
}

// ---- Berill (11000931) ------------------------------------------------------------------------------------------

const BERILL: &str = "Berill";
const BERILL_MENU: [&str; 5] = [
    "How to use 'Items'",
    "How to 'Battle'",
    "How to use 'Skills'",
    "About 'Bonus Points'",
    "Nothing to ask",
];
const SKILL_WINDOW_TEXT: &str = "You can open the 'Skill Window' now$R;to learn or use skills.$R;$PTo know an effect,$R;click the icon in the 'Skill Window' to check.$R;Also, some skills$R;can't be used without specific equipment!$R;$RBefore learning a skill, check first!$R;$PWhen using skills,$R;always watch your MP and SP values!$R;$PRecovery is the same as HP,$R;you can sit to recover,$R;use items,$R;or recover automatically in cities/tents!$R;";
const LETS_BEGIN: &str = "Ready? Then let's begin!$R;$RI'll only cover the basics,$R;the rest is up to you to practice!$R;";

/// Berill (11000931), Istoh Cape (map 10018001): the item, battle, skill and bonus point tutorials, with skill
/// stones, smoked meat and the Beginner Ribbon handed out once each.
pub const BERILL_EVENT: EventDef = event_def(
    BERILL_ID,
    "Script.M10018001.S11000931",
    EventKind::Npc,
    berill,
);

fn berill(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Beginner01::*;
        if !has(ctx, TalkedToBerill)? {
            berill_first_talk(ctx).await?;
        } else {
            ctx.say_t(
                131,
                "Oh?$R;$RIs there something you want to ask?$R;",
                BERILL,
            )?;
        }

        if has(ctx, BattleTutorialStarted)? && !has(ctx, BattleTutorialDone)? {
            return berill_battle_tutorial(ctx);
        }
        if has(ctx, SkillTutorialStarted)? && !has(ctx, SkillTutorialDone)? {
            return berill_skill_tutorial(ctx);
        }

        let mut selection = ctx
            .select(
                "Which explanation would you like to hear?",
                "",
                &BERILL_MENU,
            )
            .await?;
        while selection != 5 {
            match selection {
                1 => {
                    ctx.say_t(131, "Before explaining how to use items,$R;let's go over the basic controls!$R;", BERILL)?;
                    ctx.say_t(131, "Have you opened the 'Items', 'Skills', and 'Equipment'$R;windows?$R;$RAll three can be toggled from the main window!$R;$PYou can operate them$R;while talking with me,$R;give it a try!$R;$P...$R;$PCan't do it?$R;$PNow let me introduce$R;the 'Items' and 'Equipment' windows!$R;$PI'll explain about$R;'Equipment' and 'Consumable Items'.$R;$P'Equipment' includes$R;weapons, armor, accessories,$R;and the like.$R;$RTo equip them,$R;just double-click the item.$R;$PMost equipment changes your appearance$R;when worn!$R;$RCollecting nice-looking gear$R;is one of the joys!$R;$PTo confirm what's equipped,$R;open the 'Equipment' window.$R;$RYou can see all equipped gear$R;at a glance.$R;$PFor detailed item descriptions,$R;right-click on the item icon.$R;$RYou can check attack/defense values,$R;and any equip effects.$R;$PNext are 'Consumable Items'.$R;$PConsumables are items used$R;to obtain a specific effect.$R;$RSimply put, they're recovery items!$R;$PYou normally use them by double-clicking.$R;$RIf you can't use one,$R;it might be a 'Material Item' or 'Valuable'.$R;$PFor info on material items,$R;the 'Item Refining Master' knows a lot!$R;$RHe's always in front of 'Acropolis',$R;go see him when you have time.$R;", BERILL)?;
                }
                2 => {
                    if !has(ctx, HadBattleTutorial)? {
                        ctx.pc_mut(|pc| {
                            pc.c_mask.set_flag(HadBattleTutorial, true);
                            pc.c_mask.set_flag(BattleTutorialStarted, true);
                        })?;
                        return ctx.say_t(131, "It's easiest to understand through actual combat,$R;but first let me tell you a few things to keep in mind!$R;Pay attention to the three values$R;'HP', 'MP', 'SP' on the main window.$R;$PIn battle, you must watch them.$R;$PEspecially when HP reaches 0, you die.$R;$PWhen you use 'skills',$R;your 'MP' and 'SP' will decrease!$R;$REven if they hit 0, you're fine,$R;but you can't fight effectively.$R;$PIn battle, click the enemy,$R;$Rso, equip your sword and$R;go fight a 'Mini Pururu'!$R;$PYou should have a sword equipped, right?$R;Equip it and head out for some practice!$R;$RJust double-click the sword in the item window to equip it.$R;$PThese guys aren't strong,$R;you won't need much effort to deal with them!$R;", BERILL);
                    }
                    ctx.say_t(131, "Want to hear about combat again? Here's a quick rundown.$R;$PIn battle, watch out for these things!$R;The three values 'HP', 'MP', 'SP'$R;on the main window.$R;$PYou must watch them in battle.$R;$PEspecially when HP reaches 0, you die.$R;$PWhen you use 'skills',$R;your 'MP' and 'SP' will decrease!$R;$REven if they hit 0, you're fine,$R;but you can't fight effectively.$R;$PFirst let me tell you,$R;how to recover HP lost in battle!$R;$RYou can recover HP with items,$R;or by 'sitting down'.$R;$PJust press 'Insert' to sit down.$R;$PIf you press it again$R;or do another action, you'll stand up automatically.$R;$PAlso, in cities or in tents,$R;you'll recover automatically!$R;$RNo cost and very effective!$R;", BERILL)?;
                }
                3 => {
                    if !has(ctx, HadSkillTutorial)? {
                        set(ctx, HadSkillTutorial)?;
                        ctx.say_t(131, "Now let me explain about 'skills'!$R;$PAs a 'beginner', you can only attack normally.$R;$RAfter changing class, you can use various skills!$R;$PWhat do you say, want to try one?$R;", BERILL)?;
                        match ctx
                            .select(
                                "Want to try a skill?",
                                "",
                                &["I'd like to try", "The explanation is enough"],
                            )
                            .await?
                        {
                            1 => {
                                pickup_sound(ctx)?;
                                // gift: one skill stone, guarded by HadSkillTutorial, set before the menu
                                ctx.give_item(20050006, 1, 0, 0)?;
                                set(ctx, SkillTutorialStarted)?;
                                ctx.say_npc_t(0, 0, "Obtained Skill Stone 'Power Wall'$R;", " ")?;
                                return ctx.say_t(131, "What I just gave you is a Skill Stone,$R;an item that lets you use a skill once!$R;$PWith this stone, you can$R;experience the 'Power Boost' skill!$R;$RIt's a skill that immediately raises$R;your latent power,$R;mainly used on yourself or party members.$R;$PUse this skill$R;and try it out by fighting a monster!$R;", BERILL);
                            }
                            2 => {
                                ctx.say_t(131, "Skills are 'techniques' and 'magic'$R;that you use by spending SP and MP$R;values!$R;", BERILL)?;
                                ctx.say_t(131, SKILL_WINDOW_TEXT, BERILL)?;
                            }
                            _ => {}
                        }
                    } else {
                        ctx.say_t(131, "Want to hear it again?$R;$RA second time you can't try out the items.$R;Let me give you a quick summary then!$R;Skills are 'techniques' and 'magic',$R;used by spending SP and MP values!$R;", BERILL)?;
                        ctx.say_t(131, SKILL_WINDOW_TEXT, BERILL)?;
                    }
                }
                4 => {
                    ctx.say_t(131, "'Bonus Points' are very important points$R;for raising your various stats!$R;$PFirst, open the Status Window for now!$R;$POpened it?$R;$PThere's a small '+' button at the bottom right of the window, right?$R;$RClick it!$R;$PHere you can allocate 'Bonus Points'.$R;$RClick the blinking 'triangle' to raise the stat,$R;and the increased value turns blue.$R;$PNever click 'Confirm' right away!$R;$RAfter clicking 'Confirm',$R;you can no longer change it,$R;so think carefully before allocating!$R;$PIf you want to revise, click 'Cancel' or$R;the '-' next to the 'Bonus Points' window,$R;and it'll go back to the starting state!$R;$PThis stat has a big effect on your future,$R;so don't allocate any for now!$R;$PWhen you level up,$R;you'll automatically gain 'Bonus Points'!$R;$RIf you don't allocate stats well, it won't do,$R;you still need to grow stronger!$R;", BERILL)?;
                }
                _ => {}
            }
            selection = ctx
                .select(
                    "Which explanation would you like to hear?",
                    "",
                    &BERILL_MENU,
                )
                .await?;
        }

        if !has(ctx, GotBeginnerRibbon)? {
            berill_ribbon(ctx)?;
        }

        ctx.say_t(131, "Martha will tell you about the next map.$R;$PShe's a girl from the Emir tribe,$R;a bit of a handful, though!$R;$RDon't tell Martha what I just said!$R;$RMartha will tell you about$R;the 'Airship Garden'!$R;$PJust follow this road straight,$R;she's right ahead.$R;Watch the mini-map as you walk and you won't get lost.$R;$POh, that's right!$R;$RIf you meet others on the road, chat with them too!$R;$RThey'll tell you about this world's history$R;or things like the system!$R;$PDon't worry if you take a wrong turn.$R;$RDidn't Rurie just tell you?$R;Red dots on the mini-map mark NPC locations.$R;$PIf you get lost,$R;head toward those dots.$R;$RGood luck!!$R;", BERILL)
    })
}

/// Berill's first talk: marks it and lets the PC skip parts of the tutorial or leave for the city.
async fn berill_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    set(ctx, Beginner01::TalkedToBerill)?;
    ctx.say_t(131, "Nice to meet you,$R;I'm Berill.$R;$REmir asked me$R;to introduce various things to newcomers!$R;$PIt may take a while...$R;Is that okay?$R;", BERILL)?;
    let opts = [
        "I want to hear it from the beginning!",
        "Skip the combat tutorial part",
        "Jump to the last part of the tutorial",
    ];
    match ctx
        .select("Where would you like to start listening?", "", &opts)
        .await?
    {
        1 => ctx.say_t(131, LETS_BEGIN, BERILL)?,
        2 => {
            ctx.say_t(
                131,
                "Oh? Is that so?$R;Doesn't really involve me, then...$R;",
                BERILL,
            )?;
            match ctx.select("Want to hear the explanation?", "", &["I'd like to hear it", "Move on to the next stage"]).await? {
                1 => ctx.say_t(131, LETS_BEGIN, BERILL)?,
                2 => ctx.say_t(131, "Is that so?$R;Martha will tell you about the next map.$R;$PShe's a girl from the Emir tribe,$R;a bit of a handful, though!$R;$RHey, don't tell Martha what I just said!$R;$RMartha will tell you about$R;the 'Airship Garden'!$R;$PFollow this road straight,$R;she's right ahead.$R;Watch the mini-map as you walk and you won't get lost.$R;$POh, that's right!$R;$RIf you meet others on the road, chat with them too!$R;$RThey'll tell you about this world's history,$R;or topics like the system!$R;$PDon't worry if you take a wrong turn.$R;$RDidn't Rurie just tell you?$R;Red dots on the mini-map mark NPC locations.$R;$PIf you get lost,$R;head toward those dots.$R;$RGood luck!!$R;", BERILL)?,
                _ => {}
            }
        }
        3 => {
            ctx.say_t(131, "Is that so?$R;Whatever works for me.$R;", BERILL)?;
            match ctx
                .select(
                    "Continue listening to the explanation?",
                    "",
                    &["Continue", "Give up"],
                )
                .await?
            {
                1 => ctx.say_t(131, LETS_BEGIN, BERILL)?,
                2 => {
                    ctx.say_t(131, "Got it.$R;$RI'll send you to 'Acropolis'!$R;$PNot saying I'm chasing you out, am I?$R;$PTitus is up ahead...$R;ask him for the rest,$R;$RGood luck!$R;", BERILL)?;
                    let x = ctx.random(18, 29)? as u8;
                    let y = ctx.random(124, 130)? as u8;
                    ctx.warp(ACRONIA_PLAIN, x, y)?;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

/// The battle tutorial follow-up: smoked meat once, then the HP recovery talk that ends it.
fn berill_battle_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    if !has(ctx, HpRecoveryTutorialDone)? {
        ctx.say_t(
            131,
            "Got the idea, more or less, right?$R;When your HP gets low, eat this!$R;",
            BERILL,
        )?;
        pickup_sound(ctx)?;
        // gift: one Smoked Meat, guarded by HpRecoveryTutorialDone
        ctx.give_item(10006350, 1, 0, 0)?;
        set(ctx, HpRecoveryTutorialDone)?;
        ctx.say_npc_t(0, 0, "Obtained 'Smoked Meat'!$R;", " ")
    } else {
        set(ctx, BattleTutorialDone)?;
        ctx.say_t(131, "HP recovered, right?$R;$RYou can recover HP with items,$R;or by 'sitting down'.$R;$PJust press 'Insert' to sit down.$R;$PIf you press it again,$R;or take another action, you'll stand up automatically.$R;$PAlso, in cities or tents,$R;you'll recover automatically!$R;$RNo cost and very effective!$R;", BERILL)
    }
}

/// The skill tutorial follow-up: the second and third skill stones once each, then the closing talk.
fn berill_skill_tutorial(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    if !has(ctx, GotSecondSkillStone)? {
        ctx.say_t(
            131,
            "How was it?$R;Your attack power got stronger, right?$R;",
            BERILL,
        )?;
        pickup_sound(ctx)?;
        // gift: one skill stone, guarded by GotSecondSkillStone
        ctx.give_item(20050005, 1, 0, 0)?;
        set(ctx, GotSecondSkillStone)?;
        ctx.say_npc_t(
            0,
            0,
            "Obtained Skill Stone 'Skill Stone: Firestorm'$R;",
            " ",
        )?;
        return ctx.say_t(131, "The second skill is 'Firestorm'!$R;$RIt's a 'Magic' type skill,$R;used to channel various powers in the world.$R;$PChoose a Mage class$R;and you can learn it!$R;$PUse by double-clicking the skill stone,$R;the cursor turns into a wand shape,$R;then click where you want to cast it.$R;$RTiming is tricky,$R;but give it a try!$R;", BERILL);
    }
    if !has(ctx, GotThirdSkillStone)? {
        ctx.say_t(
            131,
            "How is it? Using flashy skills$R;feels great, right?$R;",
            BERILL,
        )?;
        pickup_sound(ctx)?;
        // gift: one skill stone, guarded by GotThirdSkillStone
        ctx.give_item(20050001, 1, 0, 0)?;
        set(ctx, GotThirdSkillStone)?;
        ctx.say_npc_t(0, 0, "Obtained Skill Stone 'Whirlwind Sword'$R;", " ")?;
        return ctx.say_t(131, "The third skill is 'Whirlwind Sword'!$R;$PUsing this skill$R;deals huge damage to monsters!$R;$RIt's a 'Technique' type skill,$R;mainly learned by Warrior class jobs!$R;$PThis skill is cast through a sword.$R;$RIf you don't have a sword, you can't use it, watch out!$R;$PFor a detailed explanation,$R;right-click the skill icon!$R;$RBoth requirements and effects are described in detail.$R;$PWhen surrounded by enemies,$R;this skill is very effective!$R;$RGive it a try!$R;", BERILL);
    }
    set(ctx, SkillTutorialDone)?;
    ctx.say_t(131, "Find any skills you like?$R;The skill trial is over.$R;$PEvery class consumes MP and SP$R;when using skills!$R;$RSo not just HP,$R;watch your MP and SP too!$R;$PRecovery is the same as HP,$R;you can sit to recover, use items,$R;or recover automatically in cities or tents!$R;", BERILL)
}

/// Hands out the Beginner Ribbon once.
fn berill_ribbon(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "You should have a basic understanding now,$R;right?$R;$POh, here, take this too...$R;",
        BERILL,
    )?;
    pickup_sound(ctx)?;
    // gift: one Beginner Ribbon, guarded by GotBeginnerRibbon
    ctx.give_item(50053600, 1, 0, 0)?;
    set(ctx, Beginner01::GotBeginnerRibbon)?;
    ctx.say_npc_t(0, 0, "Obtained 'Beginner Ribbon'!$R;", " ")?;
    ctx.say_t(131, "The 'Beginner Ribbon' I just gave you,$R;as the name suggests, is gear for beginners.$R;$RTo equip the 'Beginner Ribbon',$R;just double-click the item,$R;you can wear it later!$R;$PJust by wearing it,$R;others will be sure to help you!$R;$P...Oh right,$R;$Pafter you've grown stronger,$R;if you see someone else wearing it,$R;you'll know that person needs help!$R;$RGo help them out then,$R;beginners just starting their adventure$R;are bound to feel a bit anxious, right?$R;", BERILL)
}

// ---- Earth Spirit (11000935) ------------------------------------------------------------------------------------

const EARTH_SPIRIT: &str = "Earth Spirit";
const SPIRIT_MENU: [&str; 3] = ["What is a 'Spirit'?", "What are you doing?", "Nothing"];

/// Earth Spirit (11000935), Istoh Cape (map 10018001): explains spirits, attributes and crystals.
pub const EARTH_SPIRIT_EVENT: EventDef = event_def(
    11000935,
    "Script.M10018001.S11000935",
    EventKind::Npc,
    earth_spirit,
);

fn earth_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hello!$R;$RI'm Neo,$R;the Earth Spirit!$R;$PIs there something I can help you with?$R;", EARTH_SPIRIT)?;
        let mut selection = ctx
            .select("What would you like to ask?", "", &SPIRIT_MENU)
            .await?;
        while selection != 4 {
            match selection {
                1 => ctx.say_t(131, "Is that so?$R;$RI'm a spirit that governs the power of 'Earth.'$R;$PDo you know about the 'Earth attribute'?$R;$PIn this world, there exist various 'attributes.'$R;$PThere are Fire, Water, Wind, and Earth,$R;and also Light and Dark attributes!$R;$PAttributes are mostly tied to regions.$R;$ROccasionally on monsters, weapons, or armor as well.$R;$PIn hot places$R;the 'Fire' attribute is stronger,$R;$Rin cold places$R;the 'Water' attribute is stronger,$R;$Pin windy places$R;the 'Wind' attribute is stronger,$R;$Rand in shaded green places$R;the 'Earth' attribute is stronger.$R;$PThere's no power-relation among them.$R;$RBut each attribute has dedicated jobs,$R;go ask them directly.$R;", EARTH_SPIRIT)?,
                2 => ctx.say_t(131, "Around the spirits who govern attributes,$R;you'll find 'crystals' of the same attribute!$R;$PNext time you visit, try to find them.$R;$PYou can use 'summoning stones' extracted$R;from the crystals$R;to imbue 'a certain' attribute!$R;$PIf you need it, feel free to come anytime.$R;$PThe spirits governing other attributes$R;have the same ability!$R;", EARTH_SPIRIT)?,
                3 => return ctx.say_t(131, "Is that so?$R;Come back anytime if you need anything!$R;", EARTH_SPIRIT),
                _ => {}
            }
            selection = ctx
                .select("What would you like to ask?", "", &SPIRIT_MENU)
                .await?;
        }
        Ok(())
    })
}

// ---- Flying Garden Rope (11000937) ------------------------------------------------------------------------------

/// Flying Garden Rope (11000937), Istoh Cape (map 10018001): Martha sends the PC into the flying garden, on to the
/// next tutorial or to the city.
pub const FLYING_GARDEN_ROPE: EventDef = event_def(
    11000937,
    "Script.M10018001.S11000937",
    EventKind::Npc,
    flying_garden_rope,
);

fn flying_garden_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let m = |ctx: &mut ScriptCtx, msg: &str| ctx.say_npc_t(MARTHA_ID, 131, msg, "Martha");
        m(
            ctx,
            "That's the rope connecting the Airship Garden.$RClimb up and take a look inside.$R;$PIf you'd like to end the tutorial,$R;I can send you to the city. What would you like to do?$R;",
        )?;
        let opts = [
            "Go to Airship Garden",
            "Proceed to the next tutorial",
            "End the tutorial",
            "Not ready yet",
        ];
        match ctx.select("Go to the Airship Garden?", "", &opts).await? {
            1 => {
                m(
                    ctx,
                    "Then let's go!$R;$ROnce inside, I'll explain in detail.$R;",
                )?;
                let x = ctx.random(7, 7)? as u8;
                let y = ctx.random(12, 12)? as u8;
                ctx.warp(30201000, x, y)?;
            }
            2 => {
                m(
                    ctx,
                    "Got all the info on the Airship Garden?$R;$RThen,$R;let me send you to the next location by Airship Garden!$R;",
                )?;
                let x = ctx.random(171, 174)? as u8;
                let y = ctx.random(100, 103)? as u8;
                ctx.warp(ACRONIA_PLAIN, x, y)?;
            }
            3 => {
                m(
                    ctx,
                    "Got it.$R;I'll send you to the city.$R;$R;Titus is on the bridge,$R;ask him for the rest!$R;$PGood luck!!$R;",
                )?;
                let x = ctx.random(18, 29)? as u8;
                let y = ctx.random(124, 130)? as u8;
                ctx.warp(ACRONIA_PLAIN, x, y)?;
            }
            _ => {}
        }
        Ok(())
    })
}

// ---- Martha (11000936) ------------------------------------------------------------------------------------------

/// Martha (11000936), Istoh Cape (map 10018001): introduces the flying garden.
pub const MARTHA: EventDef = event_def(
    MARTHA_ID,
    "Script.M10018001.S11000936",
    EventKind::Npc,
    martha,
);

fn martha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Hello, my name is Martha.$R;$REmir asked me to$R;teach beginners some basics.$R;$PNow I'll introduce the 'Airship Garden'!$R;$POnce you're ready,$R;click the 'Airship Garden Rope' next to me.$R;$RNow let me introduce the 'Airship Garden'!$R;", "Martha")
    })
}

// ---- Novice Adventurers (11000932, 11000933) --------------------------------------------------------------------

/// Novice Adventurer (11000932), Istoh Cape (map 10018001): one line of small talk.
pub const NOVICE_ADVENTURER: EventDef = event_def(
    11000932,
    "Script.M10018001.S11000932",
    EventKind::Npc,
    novice_adventurer,
);

fn novice_adventurer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "I've learned a lot from the senior.$R;$RWant to study together?$R;",
            "Novice Adventurer",
        )
    })
}

/// Novice Adventurer (11000933), Istoh Cape (map 10018001): one line of small talk.
pub const NOVICE_ADVENTURER_2: EventDef = event_def(
    11000933,
    "Script.M10018001.S11000933",
    EventKind::Npc,
    novice_adventurer_2,
);

fn novice_adventurer_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "There's so much I don't know,$R;I really need to study hard!$R;$RWant to listen together?$R;", "Novice Adventurer")
    })
}

pub static EVENTS: &[EventDef] = &[
    ADVENTURER_SENIOR,
    BERILL_EVENT,
    EARTH_SPIRIT_EVENT,
    FLYING_GARDEN_ROPE,
    MARTHA,
    NOVICE_ADVENTURER,
    NOVICE_ADVENTURER_2,
    ADVENTURER_SENIOR_2,
];
