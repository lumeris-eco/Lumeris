//! Acronia Forest, North Acronia Plains and the North Plains Beginner School: field talk, signposts, a shop, the
//! plains quest counter, the Sky Cafe entrance and the beginner school teacher.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner02, EmilLetter, TutorialStep};

// ---- Acronia Forest ---------------------------------------------------------------------------------------------

/// Kano (11000092), Acronia Forest (map 10015000): road talk.
pub const KANO: EventDef = event_def(11000092, "Script.M10015000.S11000092", EventKind::Npc, kano);

fn kano(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // the draw range holds only 1, so the second line never shows
        match ctx.random(1, 1)? {
            1 => ctx.say(131, "If you keep going east from here$R;you'll reach Faist, the food there is delicious$R;"),
            2 => ctx.say(
                131,
                "Not long ago this road$R;was still called the safest road in the world$R;$PBut recently, with more monsters around$R;it's no longer safe, and no one calls it that anymore$R;",
            ),
            _ => Ok(()),
        }
    })
}

const MOO: &str = "Moo-Moo";

/// Moo Moo Alma (18001784), Acronia Forest (map 10015000): second tutorial step, sends the PC to Bau and takes the
/// milk report.
pub const MOO_MOO_ALMA: EventDef = event_def(
    18001784,
    "Script.M10015000.S18001784",
    EventKind::Npc,
    moo_moo_alma,
);

fn moo_moo_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step2Done),
                pc.c_int["Tutorial_SubStep"],
            )
        })?;
        if done {
            return ctx.say_t(
                131,
                "Thanks for helping us!$R;$REveryone's so happy!$R;",
                MOO,
            );
        }
        if sub >= 3 {
            ctx.say_t(
                131,
                "You got the milk!$R;$RThank you so much!$R;$PNow go talk to the Airship Craftsman$R;in Uptown, and then report$R;to Teacher Amis!$R;",
                MOO,
            )?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step2Done, true);
                pc.c_int["Tutorial_SubStep"] = 0;
            })?;
            return ctx.navigate(0, 0);
        }
        if sub >= 2 {
            ctx.say_t(
                131,
                "Have you talked to Bau yet?$R;$RShe's waiting at Far East Street$R;for you!$R;",
                MOO,
            )?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(
            131,
            "Oh hello!$R;$RI'm Moo-Moo!$R;$PTeacher Amis sent you?$R;$RHow wonderful!$R;",
            MOO,
        )?;
        ctx.say_t(
            131,
            "I have a friend named Bau$R;who needs help.$R;$RShe's at Far East Street.$R;$PCan you go talk to her?$R;",
            MOO,
        )?;
        if ctx
            .select("Go find Bau?", "", &["Sure!", "Where is Far East Street?"])
            .await?
            == 2
        {
            ctx.say_t(
                131,
                "Far East Street is east of$R;Akronia Forest.$R;$PI'll mark it on your map!$R;",
                MOO,
            )?;
        }
        ctx.pc_mut(|pc| pc.c_int["Tutorial_SubStep"] = 2)?;
        ctx.navigate(0, 0)
    })
}

/// Signpost (12002010), Acronia Forest (map 10015000): monster warning.
pub const SIGNPOST_FOREST: EventDef = event_def(
    12002010,
    "Script.M10015000.S12002010",
    EventKind::Npc,
    signpost_forest,
);

fn signpost_forest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "From now on, watch out for 'Cuckoo'$R;$PIf 'Cuckoo' sees you, it'll attack$R;It's a large monster with a fierce temper$R;Not suitable as a pet$R;",
        )
    })
}

// ---- North Acronia Plains ---------------------------------------------------------------------------------------

const CAFE: u32 = 11000438;
const CAFE_NAME: &str = "Cafe Clerk";
const EMIL_LETTER: u32 = 10043081;
const JAM: u32 = 10033900;

/// Cafe Clerk (11000438), North Acronia Plains (map 10014000): quest counter; trades the Emil letter for jam and
/// explains quests.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh, you have 0 quest points remaining.$R;Come back next time.$R;",
        least_quest_point: 1,
        quest_failed: "You failed?$R;$RWhat a shame.$R;Be sure to succeed next time.$R;",
        already_has_quest: "How is the quest going?$R;",
        got_normal_quest: "Then I'll leave it to you.$R;$RCome find me when the quest is done.;",
        got_transport_quest: "Yeah, the items are heavy,$R;so if you can't deliver everything in one trip,$R;you can split it into several runs!;",
        quest_completed: "Great work.$R;$RThe quest succeeded. Here, take your reward!;",
        transport: "Oh... did you bring everything?;",
        quest_canceled: "Hmm... I trust you can do it.$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... but for someone like you,$R;this might be too simple.$R;$RIs that all right with you?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        CAFE,
        "Script.M10014000.S11000438",
        EventKind::Npc,
        cafe_clerk,
    )
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.pc_mut(|pc| pc.c_mask.test_flag(EmilLetter::QuestDone))?;
        if !done && ctx.count_item(EMIL_LETTER)? > 0 {
            return emil_letter(ctx).await;
        }
        match ctx
            .select("Welcome to the tavern!", "", &["Quest Counter", "Nothing"])
            .await?
        {
            1 => ctx.handle_quest(6).await,
            _ => Ok(()),
        }
    })
}

const QUEST_MENU: [&str; 3] = [
    "What kinds of quests are there?",
    "Take on a quest",
    "Decline",
];

/// The Emil letter: the clerk takes it, gives jam and offers the first quest.
async fn emil_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestStarted, true))?;
    ctx.take_item(EMIL_LETTER, 1)?;
    ctx.say_npc_t(
        CAFE,
        131,
        "Oh!!$R;$RIsn't that an 'Emil's Letter of Introduction'?$R;$PSince you're carrying this letter, you must be a beginner, right?$R;$RThis is a branch of the 'Tavern' from the$R;'Acropolis Lower City'.$R;$PStarting out as an adventurer can be tough.$R;$RThis is jam I made.$R;If you don't mind, use it during your adventures.$R;",
        CAFE_NAME,
    )?;
    ctx.play_sound(2042, false, 100, 50)?;
    ctx.give_item(JAM, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Received 'Jam'!$R;", " ")?;
    ctx.say_npc_t(
        CAFE,
        131,
        "Now then, would you like to take on a quest?$R;",
        CAFE_NAME,
    )?;
    let mut sel = ctx
        .select("Would you like to take on a quest?", "", &QUEST_MENU)
        .await?;
    while sel != 3 {
        match sel {
            1 => quest_kinds(ctx).await?,
            2 => defeat_pirurus(ctx).await?,
            _ => {}
        }
        sel = ctx
            .select("Would you like to take on a quest?", "", &QUEST_MENU)
            .await?;
    }
    Ok(())
}

const KINDS_MENU: [&str; 5] = [
    "Quest precautions",
    "About 'Defeat Quests'",
    "About 'Collection Quests'",
    "About 'Delivery Quests'",
    "Nothing",
];

/// The clerk's explanation of the quest kinds.
async fn quest_kinds(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        CAFE,
        131,
        "The quests are mostly simple!$R;$RBesides selling provisions, the 'Cafe'$R;also offers jobs to adventurers.$R;$POver time, our reputation has grown,$R;so branches have opened all around 'Acropolis City'.$R;$RThere have been a lot of monsters lately, it's a bit scary...$R;$PJobs include 'Defeating Monsters',$R;'Collecting/Transporting Items', and so on.$R;$ROf course, we provide rewards based on the$R;content of each quest.$R;$PDifferent jobs are$R;carried out in different ways.$R;$RWould you like a detailed explanation?$R;",
        CAFE_NAME,
    )?;
    let mut sel = ctx
        .select("What would you like to hear about?", "", &KINDS_MENU)
        .await?;
    while sel != 5 {
        let msg = match sel {
            1 => Some(
                "When you complete a quest successfully,$R;you'll receive corresponding experience and rewards.$R;$RBut there aren't many quests to go around,$R;and sometimes there's an oversupply, throwing things off balance!$R;$PSo there's a limit on how many jobs you can take.$R;$RI'm really sorry, but since other adventurers need them too,$R;we have no choice. Please understand.$R;$PIn addition,$R;to prevent people from accepting quests but never delivering,$R;every quest has a time limit!$R;$RIf you don't finish within the allotted time,$R;the quest will count as a failure.$R;And it'll be passed on to another adventurer.$R;$PYou can check your remaining quest points and time$R;in the 'Quest Window'.$R;$RDo your best$R;to avoid failing!$R;",
            ),
            2 => Some(
                "A 'Defeat Quest' tasks you with hunting a$R;specified number of monsters in a designated area.$R;$PFor example:$R;Defeat 5 'Pirurus' in the$R;'Acronia East Plains'.$R;$RWhen you accept this kind of quest,$R;all you need to do is defeat 5 'Pirurus' in the designated area$R;and the quest will be a success!$R;$P'Pirurus' from other areas$R;will not count. Please keep that in mind.$R;$PYou can check your quest content and progress$R;anytime in the 'Quest Window'!$R;$RWhile on a quest, just open this window$R;to confirm your progress at any time. Convenient, right?$R;$PRemember to report back after a successful quest$R;to receive your reward.$R;$RAs for the 'Reward',$R;you can collect it at any nearby 'Quest Counter',$R;so just visit the closest 'Counter'.$R;",
            ),
            3 => Some(
                "A 'Collection Quest' is a quest to gather specified items!$R;$PIf you take on a quest to collect 3 'Jellicos',$R;$Rjust gather 3 'Jellicos' by any means available,$R;and the quest will be complete.$R;$POnce you've collected them,$R;bring the items to the 'Quest Counter'.$R;$RWhen accepting a 'Collection Quest',$R;selecting 'Quest Counter'$R;will open a trade window!$R;$PMove the collected items$R;from your inventory to the left side of the trade window,$R;$Rclick 'Confirm', then click 'Trade',$R;and the items will be delivered to the 'Counter'.$R;$POnce the specified amount has been delivered,$R;the quest will be a success.$R;$RIf the items are too heavy and$R;can't be delivered in one go, you can submit them in batches.$R;$PI'll count the delivered items.$R;$RDon't worry, I won't miscount!$R;",
            ),
            4 => Some(
                "A 'Delivery Quest' is when you receive items from a client$R;and bring them to the recipient!$R;$PFor example:$R;Pick up 4 'Jellicos' from the$R;'Cafe Clerk' in the$R;'Acronia East Plains'.$R;$RThen take them to the$R;'Appraiser' in the 'Acronia East Plains'.$R;$PWhen you accept this kind of quest,$R;all you need to do is get 4 'Jellicos' from me$R;and bring them to the 'Appraiser' in the$R;'Acronia East Plains' to succeed.$R;$PTo hand over the delivery,$R;just talk to the relevant person.$R;$RAfter completing the quest,$R;just like a 'Defeat Quest',$R;head to the 'Quest Counter' to claim your reward.$R;",
            ),
            _ => None,
        };
        if let Some(msg) = msg {
            ctx.say_npc_t(CAFE, 131, msg, CAFE_NAME)?;
        }
        sel = ctx
            .select("What would you like to hear about?", "", &KINDS_MENU)
            .await?;
    }
    Ok(())
}

/// The first quest offer: defeating Pirurus (quest group 1).
fn defeat_pirurus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            CAFE,
            131,
            "Lots of 'Pirurus' have been$R;appearing around 'Acropolis' lately.$R;Could you defeat some?$R;$R'Pirurus' are sky-blue, pudding-like monsters.$R;$PSelect a quest from the list,$R;click 'Confirm' and you can accept the quest.$R;$RWell, would you like to take it on?$R;",
            CAFE_NAME,
        )?;
        let opts = ["Take on the quest", "Hear the explanation again", "Decline"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(EmilLetter::QuestDone, true))?;
                ctx.handle_quest(1).await
            }
            2 => defeat_pirurus(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Food Shop Granny (11000125), North Acronia Plains (map 10014000): food shop and cooking.
pub const FOOD_SHOP_GRANNY: EventDef = event_def(
    11000125,
    "Script.M10014000.S11000125",
    EventKind::Npc,
    food_shop_granny,
);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy", "Sell", "Order Food", "Talk", "Nothing"];
        match ctx.select("Ahh, perfect timing!", "", &opts).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            4 => ctx.say_npc_t(
                11000125,
                131,
                "Foods like eggs...$R;taste even better when cooked.$R;$RI'll prepare them with care! Come find me anytime.$R;",
                "Food Shop Granny",
            ),
            _ => Ok(()),
        }
    })
}

/// Katarina (11000138), North Acronia Plains (map 10014000): one line.
pub const KATARINA: EventDef = event_def(
    11000138,
    "Script.M10014000.S11000138",
    EventKind::Npc,
    katarina,
);

fn katarina(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(11000138, 131, "...puruu puruu", "Katarina") })
}

/// North Gate Guard (11000133), North Acronia Plains (map 10014000): points the way north.
pub const NORTH_GATE_GUARD_ROAD: EventDef = event_def(
    11000133,
    "Script.M10014000.S11000133",
    EventKind::Npc,
    north_gate_guard_road,
);

fn north_gate_guard_road(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000133,
            131,
            "If you follow this road north,$R;you'll come out to the 'Acronia Continent Northern Region',$R;and across the bridge ahead is 'Northern Island'.$R;",
            "North Gate Guard",
        )
    })
}

/// North Gate Guard (11000134), North Acronia Plains (map 10014000): cold weather advice.
pub const NORTH_GATE_GUARD_COLD: EventDef = event_def(
    11000134,
    "Script.M10014000.S11000134",
    EventKind::Npc,
    north_gate_guard_cold,
);

fn north_gate_guard_cold(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000134,
            131,
            "When heading north,$R;make sure to bundle up warmly.$R;",
            "North Gate Guard",
        )
    })
}

const PLAZA: &str = "This is the plaza where warriors$R;recruit party members.$R;$RForge a tight-knit group......$R;$R                              'Guild Council'$R;";

/// Party Recruitment Plaza (12002036), North Acronia Plains (map 10014000): plaza sign.
pub const PARTY_PLAZA_1: EventDef = event_def(
    12002036,
    "Script.M10014000.S12002036",
    EventKind::Npc,
    party_plaza,
);

/// Party Recruitment Plaza (12002037), North Acronia Plains (map 10014000): plaza sign.
pub const PARTY_PLAZA_2: EventDef = event_def(
    12002037,
    "Script.M10014000.S12002037",
    EventKind::Npc,
    party_plaza,
);

fn party_plaza(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, PLAZA, " ") })
}

/// Signpost (12002008), North Acronia Plains (map 10014000): monster warning.
pub const SIGNPOST_BAUU: EventDef = event_def(
    12002008,
    "Script.M10014000.S12002008",
    EventKind::Npc,
    signpost_bauu,
);

fn signpost_bauu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "From here on, watch out for 'Bauu'.$R;$PIf 'Bauu' sees you, it will attack.$R;It's an ill-tempered monster$R;and not really suitable as a pet.$R;",
            " ",
        )
    })
}

/// Signpost (12002009), North Acronia Plains (map 10014000): shortcut sign with a recipe on the back.
pub const SIGNPOST_SHORTCUT: EventDef = event_def(
    12002009,
    "Script.M10014000.S12002009",
    EventKind::Npc,
    signpost_shortcut,
);

fn signpost_shortcut(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "Ahead is a shortcut to 'Faist'.$R;It's easy to get lost there.$R;",
            " ",
        )?;
        if ctx
            .select(
                "What's written on the back?",
                "",
                &["Take a look", "Skip it"],
            )
            .await?
            == 1
        {
            ctx.say_npc(
                0,
                0,
                "Divide a 'Jellico' into four equal parts.$R;$PMix bubbles into eggs$R;to make 'Foam Egg White'.$R;$RMix 'Foam Egg White' with 'Sugar'.$R;$RAdd 'Jellico' and stir,$R;and you'll make fluffy 'Cotton Candy'.$R;$P'Jellico' is amazing!$R;",
            )?;
        }
        Ok(())
    })
}

/// Suspicious Latent Equipment Enhancer (11002462), North Acronia Plains (map 10014000): opens latent enhancement.
pub const LATENT_ENHANCER: EventDef = event_def(
    11002462,
    "Script.M10014000.S11002462",
    EventKind::Npc,
    latent_enhancer,
);

fn latent_enhancer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = [
            "Enhance latent ability",
            "What is latent enhancement?",
            "Do nothing",
        ];
        match ctx.select("Want to draw out the latent ability of your equipment?", "", &opts).await? {
            1 => ctx.item_master_enhance(),
            2 => ctx.say_npc_t(
                11002462,
                131,
                "Heh... I can awaken the hidden power$R;sleeping inside your weapons and armor.$R;$PBring a 'Potent Stone' that matches the$R;stat you wish to draw out. You'll also$R;need to carry at least 5000 gold$R;before I'll take a look.$R;$PBe warned: once a piece of equipment$R;has its latent ability awakened,$R;it cannot be enhanced this way again.$R;",
                "Suspicious Latent Equipment Enhancer",
            ),
            _ => Ok(()),
        }
    })
}

/// Tom (11000091), North Acronia Plains (map 10014000): no dialog.
pub const TOM: EventDef = event_def(11000091, "Script.M10015002.S11000091", EventKind::Npc, tom);

fn tom(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

const SKY_CAFE_FEE: i64 = 500;

/// Traveling Cafe Clerk (11000989), North Acronia Plains (map 10014000): 500 G entry to the Sky Cafe (map 20081000).
pub const TRAVELING_CAFE_CLERK: EventDef = event_def(
    11000989,
    "Script.M10014000.S11000989",
    EventKind::Npc,
    traveling_cafe_clerk,
);

fn traveling_cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(302, "Welcome~~~ ~ ~ ~ ~ ~ ~~$R;", CAFE_NAME)?;
        ctx.say_t(
            302,
            "Our shop is the 'Sky Cafe' floating 1000m above Acronia.$R;Entry fee 500G;",
            CAFE_NAME,
        )?;
        if ctx
            .select("Want to come in?", "", &["Enter", "Don't enter"])
            .await?
            != 1
        {
            return Ok(());
        }
        // the gold is read and taken in one step after the menu
        let paid = ctx.pc_mut(|pc| {
            if pc.gold() < SKY_CAFE_FEE {
                return false;
            }
            pc.set_gold(pc.gold() - SKY_CAFE_FEE);
            true
        })?;
        if !paid {
            return ctx.say_t(302, "Sorry, you don't have enough money~~~~$R;", CAFE_NAME);
        }
        ctx.say_npc_t(0, 131, "Paid 500G.$R;", " ")?;
        ctx.say_t(302, "Mm.$R;One customer!$R;", CAFE_NAME)?;
        ctx.warp(20081000, 11, 21)
    })
}

// ---- North Plains Beginner School -------------------------------------------------------------------------------

const NOVICE_NAME: &str = "Beginner Adventurer";

/// Novice Adventurer (11000996), North Plains Beginner School (map 30091004): first-talk chat about dye and hair.
pub const NOVICE_ADVENTURER_F: EventDef = event_def(
    11000996,
    "Script.M30091004.S11000996",
    EventKind::Npc,
    novice_adventurer_f,
);

fn novice_adventurer_f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const ME: u32 = 11000996;
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToFemaleNovice))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToFemaleNovice, true))?;
            ctx.say_npc_t(
                ME,
                0,
                "Oh, hello!$R;$RIs this your first time in 'Acropolis'?$R;$PI only arrived in 'Acropolis'$R;a little earlier than you.$R;$RMaybe we won't always meet beginners.$R;$PBut here, it's easy to find$R;people around your level to form a party with.$R;So I ended up wandering here too.$R;",
                NOVICE_NAME,
            )?;
            let mut sel = ctx
                .select(
                    "Want to keep chatting?",
                    "",
                    &[
                        "Your clothes are cute!",
                        "How did you do your hair?",
                        "No thanks",
                    ],
                )
                .await?;
            while sel != 3 {
                match sel {
                    1 => ctx.say_npc_t(
                        ME,
                        0,
                        "Really? Thank you!$R;$PThis T-shirt was dyed for me by the$R;'Dyeing Shop Lady' in the 'Lower City' of 'Acropolis'.$R;$RIf you bring her a 'Smock (Male)' or 'Smock (Female)',$R;she'll dye it for free.$R;$PShe seems... a bit... fickle!$R;What color she dyes depends on her mood at the time?$R;$RIf you have time when you're in the 'Lower City', go check it out!$R;$PNot sure where the lady is?$R;Check the minimap. The red dots are NPC locations,$R;use that as a reference!$R;",
                        NOVICE_NAME,
                    )?,
                    2 => ctx.say_npc_t(
                        ME,
                        0,
                        "I got this hairstyle at the$R;'Nibelungen Hair Salon' in the 'Upper City' of 'Acropolis'!$R;$PThere's a stylist there who talks in a strange tone,$R;and he cuts hair and designs styles!$R;$POh! This hairstyle is special!$R;It was made using a 'Hair Salon Letter of Introduction'!$R;$ROnly with the letter of introduction$R;will he design a special hairstyle for you.$R;$PHmm? How do you get a 'Hair Salon Letter of Introduction'?$R;$PI smashed wooden boxes on the plains to get a 'Wooden Box',$R;then asked the 'Item Refiner' to open it for me,$R;and that's how I found the letter inside.$R;$RBesides this, there are other ways too!$R;",
                        NOVICE_NAME,
                    )?,
                    _ => {}
                }
                // intentional: the repeated menu drops the "!" of the first option
                sel = ctx
                    .select(
                        "Want to keep chatting?",
                        "",
                        &[
                            "Your clothes are cute",
                            "How did you do your hair?",
                            "No thanks",
                        ],
                    )
                    .await?;
            }
            return Ok(());
        }
        ctx.say_npc_t(
            ME,
            0,
            "Oh, hello!$R;$RAre you used to 'Acropolis' now?$R;",
            NOVICE_NAME,
        )
    })
}

/// Novice Adventurer (11000997), North Plains Beginner School (map 30091004): first-talk chat about Teddy Island.
pub const NOVICE_ADVENTURER_M: EventDef = event_def(
    11000997,
    "Script.M30091004.S11000997",
    EventKind::Npc,
    novice_adventurer_m,
);

fn novice_adventurer_m(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const ME: u32 = 11000997;
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToMaleNovice))? {
            return ctx.say_npc_t(ME, 0, "Ah, hello!$R;", NOVICE_NAME);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToMaleNovice, true))?;
        ctx.say_npc_t(
            ME,
            0,
            "Ah, hello!$R;$RIs this your first time in 'Acropolis' too?$R;$PI also arrived not long ago,$R;so I'm listening to the teacher's explanation!$R;$RJust as the teacher said,$R;for newcomers like us who just arrived in 'Acropolis',$R;it's best to ask the senior adventurers$R;about how to go on adventures.$R;$PIf there's anything you don't know,$R;just ask the teacher!$R;",
            NOVICE_NAME,
        )?;
        if ctx
            .select(
                "Want to keep chatting?",
                "",
                &["Your clothes look great!", "...All right"],
            )
            .await?
            == 1
        {
            ctx.say_npc_t(
                ME,
                0,
                "Ah, really?$R;Thanks for the compliment!$R;$PI bought this in 'Teddy Island'.$R;$RHmm? ...What's 'Teddy Island'?$R;$PWell... it's hard to believe$R;but in the 'Upper City',$R;a teddy bear started talking to me.$R;$RAfter answering, I felt dazed,$R;and when I woke up I was on an island to the south.$R;$PIt's true! It wasn't a dream!$R;$RI bought these clothes from a merchant on that island!$R;$PI didn't have much money at the time.$R;$RBut I followed the merchant's advice,$R;smashing rocks and bushes scattered across the island,$R;and selling the items I got to the merchant.$R;Made some money that way.$R;$PI took that money back to the city,$R;and was able to buy all kinds of items.$R;",
                NOVICE_NAME,
            )?;
        }
        Ok(())
    })
}

const TEACHER: u32 = 11000981;
const TEACHER_NAME: &str = "Teacher";
const ASK: &str = "What would you like to ask?";

const MAIN_MENU: [&str; 9] = [
    "What should I do at the very beginning?",
    "How to get to the Upper City",
    "What are the benefits of joining the army?",
    "Which class is better?",
    "How can I make a lot of money...",
    "How do I open a 'Wooden Box'?",
    "Skip to question page",
    "It's so hard...",
    "Never mind",
];

const QUESTION_MENU: [&str; 8] = [
    "I want to make friends...",
    "How do I form a party??",
    "What is the Knights Drill?",
    "I want to keep a pet!",
    "I want to own an Action Doll",
    "Back to main page",
    "About the difficult parts...",
    "Never mind",
];

const TROUBLE_MENU: [&str; 8] = [
    "Can't use skills",
    "Can't walk because of statues and bulletin boards...",
    "Equipment is broken",
    "Pet entered sleep state",
    "Too much luggage to carry",
    "Back to main page",
    "Question page",
    "Never mind",
];

/// Teacher (11000981), North Plains Beginner School (map 30091004): beginner advice menus.
pub const TEACHER_EVENT: EventDef = event_def(
    TEACHER,
    "Script.M30091004.S11000981",
    EventKind::Npc,
    teacher,
);

fn teacher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToTeacher))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToTeacher, true))?;
            return ctx.say_npc_t(
                TEACHER,
                131,
                "Hello!$R;$RThis is your first time here, right?$R;$PThis is the 'Beginner School'$R;set up to help beginners$R;who come to 'Acropolis'!$R;$PIf you ever need help,$R;please come here!$R;",
                TEACHER_NAME,
            );
        }
        ctx.say_npc_t(
            TEACHER,
            131,
            "Hello!$R;$RIs there anything you'd like to ask?$R;",
            TEACHER_NAME,
        )?;
        let mut sel = ctx.select(ASK, "", &MAIN_MENU).await?;
        while sel != 9 {
            let msg = match sel {
                1 => {
                    "Mm! When you're starting out,$R;doing about 3 'Quests' is a good idea!$R;$RBecause you can earn experience and gold!$R;$PAlso, talk to the people in the city,$R;and visit all the places you can go...$R;$RThese two points are also very important!$R;$POn the minimap, the 'red dots' are NPC locations,$R;and the 'blue dots' are warp point locations.$R;$RUse them as a reference!$R;"
                }
                2 => {
                    "Were you stopped by the guard$R;at the entrance to the 'Upper City'?$R;$RYou must find it strange.$R;'Acropolis' is a free trade city,$R;yet you can't move around freely...$R;$P...Go ask the$R;'Know-it-all' in the 'Lower City'.$R;$RHe'll tell you$R;how to get an 'Acropolis Pass'.$R;"
                }
                3 => {
                    "You mean the 'Acronia Mixed Knights Order'?$R;Were you recruited at the 'Knights Palace'?$R;$RHmm... as for the benefits,$R;I'd say...$R;you can freely enter and leave the country your army belongs to?$R;$PBesides that,$R;you can also take on special army 'Quests'.$R;In your home country,$R;there are also army-only special shops!$R;$PAnd even at the 'Knights Drill',$R;your army and other armies aren't restricted from participating,$R;and you won't be locked out of other countries,$R;so don't worry!$R;$PAs for downsides... well...$R;$RSome residents in the city$R;don't really like the 'Acronia Mixed Knights Order'!$R;"
                }
                4 => {
                    "If you haven't decided on a class yet...$R;$RAt the start,$R;I recommend a warrior-type class like$R;'Swordsman' or 'Knight'!$R;It's easier to get used to the environment.$R;"
                }
                5 => {
                    "You finished 3 'Quests' already?$R;Hehe!$R;$RFirst, smash the 'Wooden Boxes' in the$R;east, south, west, and north plains of 'Acropolis'!$R;$PAfter smashing the boxes, you'll get a 'Wooden Box'!$R;If you can sell it to a merchant for a good price,$R;it must be a good item!$R;"
                }
                6 => {
                    "Maybe you haven't seen a 'Wooden Box' yet?$R;$RBut 'Treasure Chests' and 'Containers'$R;also hold all kinds of items inside!$R;$PIf you ask the 'Item Refiner' for help,$R;he'll open the box for you.$R;$RIf you walk a bit toward the city,$R;you should see a person wearing glasses$R;who looks like a craftsman.$R;$PInside 'Wooden Boxes', 'Treasure Chests',$R;and 'Containers',$R;sometimes there are very rare items!$R;$PEven though you don't know the value of the items inside yet,$R;$Rwhen you find out what valuable items might be in there,$R;don't sell the 'Wooden Box' off,$R;having the refiner open it for you might be better!$R;"
                }
                7 => return question_page(ctx).await,
                8 => return trouble_page(ctx).await,
                _ => "",
            };
            if !msg.is_empty() {
                ctx.say_npc_t(TEACHER, 131, msg, TEACHER_NAME)?;
            }
            sel = ctx.select(ASK, "", &MAIN_MENU).await?;
        }
        Ok(())
    })
}

/// The question page; "Back to main page" ends the talk.
fn question_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut sel = ctx.select(ASK, "", &QUESTION_MENU).await?;
        while sel != 6 {
            let msg = match sel {
                1 => {
                    "Don't be shy, just speak up!$R;$PThat said, it does take a bit of courage, doesn't it?$R;$PIf you're afraid to talk to people,$R;let me introduce a feature!$R;$RTry using the$R;'Bulletin Board' and 'Advertisement Directory'!$R;$PThe 'Bulletin Board' can be found$R;in the 'Upper City' and many other places.$R;$RPost on the bulletin board to recruit friends or$R;ask questions, and$R;others will kindly answer you!$R;$PAs for the 'Advertisement Directory',$R;right-click on yourself to bring up the menu,$R;and select 'Advertisement Directory' from the menu.$R;$PA window for the advertisement directory will appear,$R;then choose 'Register Recruitment Ad',$R;and type whatever you want to say.$R;"
                }
                2 => {
                    "If you want to invite someone to your party,$R;right-click on them$R;and select 'Invite to Party'!$R;$RA party invite window will appear for them.$R;If you suddenly invite someone, you might startle them.$R;So before inviting,$R;it's better to talk to them first and get permission,$R;then send the invite!$R;$POnce they accept the invitation,$R;the two of you have formed a party!$R;$RThe one who sent the invite$R;becomes the 'Party Leader'.$R;So you'd be the leader, right?$R;$PThe leader can$R;'Change Party Name' and 'Disband Party'!$R;$PIf you receive an invitation instead,$R;you'll become a 'Party Member'.$R;$PWhen you don't want to be in the party anymore,$R;you can 'Leave Party'!$R;$REither way,$R;to manage your party, just click on yourself$R;and select from the menu.$R;"
                }
                3 => {
                    "Did you hear the broadcast?$R;$RThe 'Knights Drill',$R;simply put,$R;is when players are divided into east, south, west, and north armies$R;for a mock battle.$R;$PWhether or not you've joined the Knights Order,$R;you can choose any of the four groups$R;(east, south, west, north) to participate!$R;$PEquipment durability won't decrease,$R;and there's no penalty for dying,$R;so don't worry, just go and have fun!$R;$PIn the 'Lower City' of 'Acropolis',$R;to the north there's a 'Fortune Telling Shop'!$R;$RIn front of the warp point to the right of that shop,$R;they're accepting registrations!$R;$RNext time you hear the broadcast, go check it out!$R;"
                }
                4 => {
                    "Hmm, there are many kinds of pets...$R;$RBut going to the 'Player Shop' to buy one$R;is the simplest way.$R;$PIf you want to buy from a shop,$R;you can go to the 'Pet Shop' in 'East Cape'.$R;$PThey sell puppies there!$R;Some pets are also very rare.$R;$RIf you see someone on the road$R;with the type of pet you like,$R;go ask them how to get one!$R;"
                }
                5 => {
                    "I heard that in the 'Upper City' of 'Acropolis'$R;there's a girl who hands out Action Dolls...$R;$PI think her name is... Elena?$R;I heard she's a cute Tedanian girl.$R;$RGo see her sometime!$R;"
                }
                7 => return trouble_page(ctx).await,
                8 => return Ok(()),
                _ => "",
            };
            if !msg.is_empty() {
                ctx.say_npc_t(TEACHER, 131, msg, TEACHER_NAME)?;
            }
            sel = ctx.select(ASK, "", &QUESTION_MENU).await?;
        }
        Ok(())
    })
}

/// The trouble page; "Back to main page" ends the talk.
fn trouble_page(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut sel = ctx.select(ASK, "", &TROUBLE_MENU).await?;
        while sel != 6 {
            let msg = match sel {
                1 => {
                    "Can't use skills?$R;$RThere could be three reasons.$R;$PFirst,$R;you don't have enough MP or SP to use the skill.$R;$PSecond,$R;you don't meet the skill's 'Requirements'.$R;$RFor example, without even a weapon,$R;you can't use a skill like 'Whirlwind Sword',$R;of course not!$R;$PFinally, the third reason,$R;you're missing the 'Catalyst Item' required to use the skill.$R;$RFor some skills, every time you use them,$R;you need a 'Catalyst Item'.$R;Among 'Catalyst Items',$R;there are things like 'Poison' and 'Time Bomb'.$R;$PRegarding 'Requirements' or 'Catalyst Items',$R;right-click on the skill icon$R;and the 'Skill Window' will explain it.$R;Have a look when you have time!$R;"
                }
                2 => {
                    "Ah...!$R;'Acronia Eastern Plains' has a lot$R;of statues and bulletin boards,$R;so it's really hard to walk through.$R;$PIn that case, just go to the third item in the system window$R;and set 'Statue Display' to 'Hide'.$R;$PYou can also set bulletin boards to be hidden,$R;or use the mouse to set whether other people's bulletin boards$R;or ads are displayed.$R;$POr set pet speech$R;to not display in the chat log, etc.$R;$RJust set it according to your preference!$R;"
                }
                3 => {
                    "When equipment durability drops to 0,$R;the icon turns semi-transparent and you can't equip it.$R;$RThat means the item is 'Broken'.$R;$PBut it doesn't mean$R;you can never use that item again.$R;If the item is 'Broken',$R;just use a 'Repair Tool' to fix it.$R;$PDepending on the equipment,$R;there are several different 'Repair Tools'.$R;$RAlso, based on the 'Equipment Grade',$R;they're divided into 'Gold', 'Silver', and 'Bronze',$R;be careful not to mix them up!$R;$PIn the equipment's 'Item Info' window,$R;the 'Details' explain$R;the name of the repair tool that can fix the item.$R;Please check it out!$R;"
                }
                4 => {
                    "What... if your pet's icon$R;becomes semi-transparent,$R;you can't take it out anymore?$R;$RDon't worry, that doesn't mean the pet died.$R;$RIts 'Affection' just dropped to 0!$R;$PWhen affection drops to 0,$R;the pet enters a 'Sleep' state!$R;$RJust restore its affection,$R;and you can adventure together as before.$R;$PTo restore affection,$R;feed the pet 'Four-Leaf Clover Candy' or$R;'Four-Leaf Clover Bean'!$R;$RDouble-click the item,$R;then select the pet.$R;$POr you can take it to the$R;'Pet Doctor' to be treated.$R;"
                }
                5 => {
                    "'Weight' and 'Volume'$R;always feel like they're not enough.$R;$R'Weight' and 'Volume'$R;are determined by class and race!$R;$PWhen you have more items to carry$R;than the limit allows,$R;$Requip a 'Backpack'$R;or bring along a 'Pet' that can carry things.$R;$PSome classes can also use 'Skills'$R;to carry large amounts of luggage!$R;$PAlso, are you using the 'Warehouse'?$R;$RWhen talking to merchants,$R;you can ask them to use a personal warehouse$R;to store your items!$R;"
                }
                7 => return question_page(ctx).await,
                8 => return Ok(()),
                _ => "",
            };
            if !msg.is_empty() {
                ctx.say_npc_t(TEACHER, 131, msg, TEACHER_NAME)?;
            }
            sel = ctx.select(ASK, "", &TROUBLE_MENU).await?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    KANO,
    MOO_MOO_ALMA,
    SIGNPOST_FOREST,
    CAFE_CLERK,
    FOOD_SHOP_GRANNY,
    KATARINA,
    NORTH_GATE_GUARD_ROAD,
    NORTH_GATE_GUARD_COLD,
    PARTY_PLAZA_1,
    PARTY_PLAZA_2,
    SIGNPOST_BAUU,
    SIGNPOST_SHORTCUT,
    LATENT_ENHANCER,
    TOM,
    TRAVELING_CAFE_CLERK,
    NOVICE_ADVENTURER_F,
    NOVICE_ADVENTURER_M,
    TEACHER_EVENT,
];
