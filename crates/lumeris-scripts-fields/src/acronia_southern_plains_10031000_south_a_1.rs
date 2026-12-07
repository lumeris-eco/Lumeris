//! South Acronia Plains and the South Plains Beginner School: act cube machines, partner shops and advice, the
//! plains quest counter, the food shop, the latent enhancer, the Sky Cafe entrance, partner rebirth and the novice
//! adventurers.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner02, EmilLetter, Neko_02};

// ---- South Acronia Plains ---------------------------------------------------------------------------------------

const FABRICATOR: &str = "Act Cube Fabricator";

/// Act Cube Fabricator <Action> (11003337), South Acronia Plains (map 10031000): action cube shop and explanation.
pub const ACT_CUBE_ACTION: EventDef =
    event_def(11003337, "Script.M10031000.S11003337", EventKind::Npc, act_cube_action);

fn act_cube_action(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy Action Cubes", "Talk", "Do nothing"];
        match ctx.select("Welcome! I sell Act Cubes for partner AI customization.", "", &opts).await? {
            1 => ctx.g_shop_action_open(),
            2 => ctx.say_npc_t(
                11003337,
                131,
                "Action Cubes determine WHAT your partner does.$R;$RFor example:$R;'Attack <Enemy>' means$R;when the condition is met,$R;partner will attack the enemy.$R;$R'Heal <Master>' means$R;partner will heal the master.$R;$RCombine Condition and Action Cubes$R;in the AI Custom Window!$R;",
                FABRICATOR,
            ),
            _ => Ok(()),
        }
    })
}

/// Act Cube Fabricator <Condition> (11003336), South Acronia Plains (map 10031000): condition cube shop and
/// explanation.
pub const ACT_CUBE_CONDITION: EventDef =
    event_def(11003336, "Script.M10031000.S11003336", EventKind::Npc, act_cube_condition);

fn act_cube_condition(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy Condition Cubes", "Talk", "Do nothing"];
        match ctx.select("Welcome! I sell Act Cubes for partner AI customization.", "", &opts).await? {
            1 => ctx.g_shop_open(),
            2 => ctx.say_npc_t(
                11003336,
                131,
                "Act Cubes are used to customize your partner's AI behavior.$R;$RCondition Cubes determine WHEN your partner acts.$R;$RFor example:$R;'My HP <= 50% <Master>' means$R;when partner's HP drops to 50% or below,$R;use a skill targeting the master.$R;$RSet cubes in the AI Custom Window$R;to configure your partner's behavior!$R;",
                FABRICATOR,
            ),
            _ => Ok(()),
        }
    })
}

const CAFE: u32 = 11000437;
const CAFE_NAME: &str = "Cafe Clerk";
const EMIL_LETTER: u32 = 10043081;
const JAM: u32 = 10033900;

/// Cafe Clerk (11000437), South Acronia Plains (map 10031000): quest counter; takes Emil's letter for jam and the
/// first quest.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Oh my, your remaining quest points are 0$R;Come back next time$R;",
        least_quest_point: 1,
        quest_failed: "Failed?$R;$RWhat a pity$R;Be sure to succeed next time$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'll leave it to you$R;$RAfter the quest is done, come find me again;",
        got_transport_quest: "Yes, the items are too heavy$R;so if you can't transport them all at once$R;you can deliver them in several trips!;",
        quest_completed: "Thanks for your hard work$R;$RThe quest succeeded$RHere! Take the reward!;",
        transport: "Ohh... did you bring them all?;",
        quest_canceled: "Hmm... if it's you, I believe you can do it$R;I'm looking forward to it......;",
        quest_too_easy: "Hmm... but for you$R;this might be too easy$R;$RIs that okay?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(CAFE, "Script.M10031000.S11000437", EventKind::Npc, cafe_clerk)
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.pc_mut(|pc| pc.c_mask.test_flag(EmilLetter::QuestDone))?;
        if !done && ctx.count_item(EMIL_LETTER)? > 0 {
            return emil_letter(ctx).await;
        }
        match ctx.select("Welcome to the Cafe!", "", &["Quest Counter", "Do nothing"]).await? {
            1 => ctx.handle_quest(6).await,
            _ => Ok(()),
        }
    })
}

const QUEST_MENU: [&str; 3] = ["What kind of quests are there?", "Take on a quest", "No thanks"];

/// The Emil letter: the clerk takes it, gives jam and offers the first quest.
async fn emil_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.take_item(EMIL_LETTER, 1)?;
    ctx.say_npc_t(
        CAFE,
        131,
        "Oh my!!$R;$RIsn't this 'Emil's Letter of Introduction'?$R;$PSince you have this letter, you must be a beginner?$R;$RThis is a branch of the$R;'Cafe' from 'Acropolis Lower City'.$R;$PWhen you first start adventuring, it can be tough.$R;$RThis is jam I made,$R;if you don't mind, use it on your adventures.$R;",
        CAFE_NAME,
    )?;
    ctx.play_sound(2042, false, 100, 50)?;
    ctx.give_item(JAM, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Got 'Jam'!$R;", " ")?;
    ctx.say_npc_t(CAFE, 131, "So, would you like to take on a quest?$R;", CAFE_NAME)?;
    let mut sel = ctx.select("Want to take on a quest?", "", &QUEST_MENU).await?;
    while sel != 3 {
        match sel {
            1 => quest_kinds(ctx).await?,
            2 => defeat_pirurus(ctx).await?,
            _ => {}
        }
        sel = ctx.select("Want to take on a quest?", "", &QUEST_MENU).await?;
    }
    Ok(())
}

const KINDS_MENU: [&str; 5] = [
    "Quest precautions",
    "About 'Subjugation Quests'",
    "About 'Collection Quests'",
    "About 'Transport Quests'",
    "Nothing",
];

/// The explanation of the quest kinds.
async fn quest_kinds(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        CAFE,
        131,
        "The quest requirements are mostly very simple!$R;$RThe 'Cafe' not only sells food,$R;but also introduces work to adventurers!$R;$POver time, our reputation has grown,$R;so many branches have opened$R;around 'Acropolis'.$R;$RRecently there are many monsters, it's a bit scary...$R;$PWork content includes 'monster subjugation',$R;'item collection/transport', etc.$R;$ROf course, we'll give different rewards$R;based on the quest content!$R;$PDifferent work content,$R;different ways of executing quests.$R;$RWant to hear the detailed explanation?$R;",
        CAFE_NAME,
    )?;
    let mut sel = ctx.select("What explanation would you like?", "", &KINDS_MENU).await?;
    while sel != 5 {
        let msg = match sel {
            1 => "If you successfully complete a quest,$R;you can get the corresponding experience and reward.$R;$RBut there aren't many quests entrusted,$R;sometimes there's an imbalance with too many takers!$R;$PSo work has a limit on how many you can take.$R;$RWe're really sorry, since there are other adventurers,$R;we have to do this, please understand!$R;$PIn addition,$R;to avoid people taking quests without follow-through,$R;all quests have a time limit!$R;$RIf you don't complete the quest within the time limit,$R;it will count as a quest failure!$R;Then this quest will be given to another adventurer.$R;$PRemaining quest points and quest time,$R;can be checked in the 'Quest Window'.$R;$RTry not to fail,$R;please do your best!$R;",
            2 => "'Subjugation Quests' require you to catch$R;a specified number of monsters in a specified area.$R;$PFor example:$R;Subjugate 5 'Pirurus' in$R;'Acrunia East Plain'.$R;$RWhen accepting such a quest,$R;as long as you catch 5 'Pirurus' in the specified area,$R;the quest is considered successful!$R;$P'Pirurus' from other places$R;won't be counted. Please pay attention!$R;$PCommission content and progress,$R;can be checked anytime in the 'Quest Window'!$R;$RWhen executing a quest, just open this window,$R;you can check anytime, very convenient right?$R;$PAfter quest success, remember to report,$R;only then can you receive the reward.$R;$RAbout 'rewards',$R;you can get them at any nearby 'Quest Counter',$R;so just go to the nearest 'Counter'.$R;",
            3 => "'Collection Quests' are quests to collect specified items!$R;$PIf you accept a quest to collect 3 'Jericos'.$R;$RAs long as you collect 3 'Jericos' by any means,$R;the quest is complete.$R;$PAfter collecting,$R;bring the items to the 'Quest Counter'.$R;$RWhen accepting a 'Collection Quest',$R;selecting 'Quest Counter'$R;will display the trade window!$R;$PMove the collected items$R;from the item window to the left side of the trade window,$R;$Rclick 'Confirm' then click 'Trade',$R;the items will be traded to the 'Counter'.$R;$PAfter trading the specified amount,$R;the quest is considered successful.$R;$RIf the items are too heavy,$R;and can't be traded all at once, you can send them in batches.$R;$PI'll count the traded items.$R;$RI won't miscount, don't worry!!$R;",
            4 => "'Transport Quests' require taking items from a client,$R;and delivering them to a recipient!$R;$PFor example:$R;From the 'Cafe Clerk'$R;in 'Acrunia East Plain'$R;obtain 4 'Jericos'.$R;$RThen take them to the 'Appraiser'$R;in 'Acrunia East Plain'.$R;$PIf you accept such a quest,$R;just take 4 'Jericos' from me,$R;deliver them to the 'Appraiser'$R;in 'Acrunia East Plain', and it's successful.$R;$PTo give transport items,$R;just talk to the relevant person.$R;$RAfter quest success,$R;just like 'Subjugation Quests',$R;go to the 'Quest Counter' to receive the reward.$R;",
            _ => "",
        };
        if !msg.is_empty() {
            ctx.say_npc_t(CAFE, 131, msg, CAFE_NAME)?;
        }
        sel = ctx.select("What explanation would you like?", "", &KINDS_MENU).await?;
    }
    Ok(())
}

/// The first quest offer: taking it finishes the Emil letter and opens quest group 1.
fn defeat_pirurus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            CAFE,
            131,
            "Recently around 'Acropolis',$R;many 'Pirurus' have appeared,$R;could you defeat them?$R;$R'Pirurus' are sky-blue monsters that look like pudding.$R;$PAfter selecting a quest from the quest list,$R;click 'Confirm' and you can accept the quest.$R;$RSo, would you like to take on the challenge?$R;",
            CAFE_NAME,
        )?;
        let opts = ["Take on the quest", "Listen to the explanation again", "No thanks"];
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

/// Food Shop Granny (11000124), South Acronia Plains (map 10031000): food shop and cooking.
pub const FOOD_SHOP_GRANNY: EventDef =
    event_def(11000124, "Script.M10031000.S11000124", EventKind::Npc, food_shop_granny);

fn food_shop_granny(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy", "Sell", "Order cooking", "Talk", "Do nothing"];
        match ctx.select("Ah, you've come at the right time!", "", &opts).await? {
            1 => ctx.open_shop_buy(17).await,
            2 => ctx.open_shop_sell(17).await,
            3 => ctx.synthese(2040, 5, false).await,
            4 => ctx.say_npc_t(
                11000124,
                131,
                "Foods like eggs...$R;would taste even better if cooked.$R;$RI'll prepare them carefully! Come find me anytime$R;",
                "Food Shop Granny",
            ),
            _ => Ok(()),
        }
    })
}

/// Let (11000098), South Acronia Plains (map 10031000): no talk.
pub const LET: EventDef = event_def(11000098, "Script.M10031000.S11000098", EventKind::Npc, no_talk);

fn no_talk(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

/// Marc (11003308), South Acronia Plains (map 10031000): partner snack, goods and talisman shops.
pub const MARC: EventDef = event_def(11003308, "Script.M10031000.S11003308", EventKind::Npc, marc);

fn marc(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy snacks", "Buy partner goods", "Buy talismans", "Sell", "Talk", "Do nothing"];
        match ctx.select("Need something for your partner?", "", &opts).await? {
            1 => ctx.open_shop_buy(654).await,
            2 => ctx.open_shop_buy(655).await,
            3 => ctx.open_shop_buy(656).await,
            4 => ctx.open_shop_sell(654).await,
            5 => ctx.say_npc_t(
                11003308,
                131,
                "Snacks help your partner grow.$R;I also sell name plates and$R;vegi-sticks for partners.$R;Passive recovery cubes and$R;basic talismans are useful too.$R;Condition and action cubes are$R;from the cube machines nearby.$R;",
                "Marc",
            ),
            _ => Ok(()),
        }
    })
}

/// Miss Pretty (11000170), South Acronia Plains (map 10031000): no talk.
pub const MISS_PRETTY: EventDef = event_def(11000170, "Script.M10031000.S11000170", EventKind::Npc, no_talk);

/// Nagi (11003309), South Acronia Plains (map 10031000): explains act cubes and where to buy them.
pub const NAGI: EventDef = event_def(11003309, "Script.M10031000.S11003309", EventKind::Npc, nagi);

fn nagi(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["How Act Cubes work", "Where to buy cubes", "Do nothing"];
        match ctx.select("Want to learn about partner AI customization?", "", &opts).await? {
            1 => ctx.say_npc_t(
                11003309,
                131,
                "Your partner acts using AI rules.$R;Each rule is a pair of Act Cubes:$R;$RCondition Cube - decides WHEN to act.$R;Action Cube - decides WHAT to do.$R;$RExample:$R;'Own HP <= 30% <Self>' + 'Healing'$R;= partner heals itself at low HP.$R;$RSet the pairs in the AI Custom Window.$R;",
                "Nagi",
            ),
            2 => ctx.say_npc_t(
                11003309,
                131,
                "Condition Cubes - from the$R;Act Cube Fabricator <Condition>.$R;Action Cubes - from the$R;Act Cube Fabricator <Action>.$R;$RBoth machines are right next to me.$R;Marc nearby sells snacks and goods$R;to help your partner grow.$R;",
                "Nagi",
            ),
            _ => Ok(()),
        }
    })
}

/// Nicolle (11000097), South Acronia Plains (map 10031000): circuit machine repair advice of the Aoko quest and
/// transport quest texts.
pub const NICOLLE: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "Please help me deliver this to the other party,$R;I'm counting on you!;",
        transport_dest: "Got it, thank you so much;",
        transport_complete_src: "You delivered the item so quickly?$R;Thanks a lot!$R;$RPlease go to the quest counter to receive your reward!;",
        transport_complete_dest: "Thanks for your hard work;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000097, "Script.M10031000.S11000097", EventKind::Npc, nicolle)
};

fn nicolle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (ended, c) = ctx.pc_mut(|pc| {
            let t = |f| pc.c_mask.test_flag(f);
            (
                pc.a_mask.test_flag(Neko_02::AokoQuestDone),
                [
                    t(Neko_02::HeardAdvice),
                    t(Neko_02::LearnedOrigin),
                    t(Neko_02::StartedRepair),
                    t(Neko_02::LearnedRepairMethod),
                    t(Neko_02::FirstTalkTailorAunt),
                ],
            )
        })?;
        let [advice, origin, repair, method, tailor] = c;
        if !ended && advice && !origin {
            return ctx.say(
                131,
                "$R$PThe circuit machine started talking to itself?$PAnd there's no possessor either?$R;$PSuch a thing is impossible...$R;$RMaybe asking someone with powers other than animated puppets$Rwould be better$R;",
            );
        }
        if !ended && repair && !advice {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::HeardAdvice, true))?;
            return ctx.say(
                131,
                "Hey, is the circuit machine repair going well?$R;$RWhat?$PThe circuit machine started talking to itself?$PAnd there's no possessor either?$R;$RYou're not just imagining it, are you?$R;$PHmm... could it really be true?$R;$RI've never heard of such a thing...$R;$RHmm...$RI'm not an expert on animated puppets$Rso I don't know everything$Rbut...$R;$PHmm...$RYou should hear the opinion of an animated puppet expert$R;",
            );
        }
        if !ended && method && !repair {
            return ctx.say(
                131,
                "Prepare the materials for the circuit machine$RAnd you'll also need four types of strengthening crystals...$R;$RThe strengthening crystals will cause a mysterious effect$RThe installed parts will recover by themselves$R;",
            );
        }
        if !ended && tailor && !method {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_02::LearnedRepairMethod, true))?;
            return ctx.say(
                131,
                "The animated puppet needs repair$R;$PWant to repair the broken circuit machine?$R;$RRepairing animated puppets is simple$RBut can you do it?$R;$PHmm, alright!$R;$PSince you're my friend$RI'll teach you specially$R;$RYou can't teach this to anyone else!$R;$PFirst, prepare the materials for the animated puppet's circuit machine$R;$P'Tin Torso' and 'Tin Heart'$R;$PUse those to replace the broken parts$R;$RInstalling the parts is difficult$RBut don't worry too much$R;$PNext is the Tonka secret repair method!$R;$PAll 4 types of strengthening crystals are needed$R;$R'Crystal of Life'$R'Crystal of Strength'$R'Crystal of Magic Power' and finally$R'Crystal of Critical Hit'$R;$PUsing the strengthening crystals$RThe 4 crystals will cause a mysterious effect$RThe installed parts will recover by themselves$R;",
            );
        }
        // the draw range holds only 1, so the second line never shows
        if ctx.random(1, 1)? == 1 {
            return ctx.say(
                131,
                "Mother is worrying back home...$R;It's been a while since I visited home, should I go back?$R;",
            );
        }
        ctx.say(131, "I heard the Fire Spirit is hiding nearby$R;How about searching for it?$R;")
    })
}

const ELDER: u32 = 11004486;
const ELDER_NAME: &str = "Partner Elder";
/// The Ｐ・竜眼解放 act cube granted after a rebirth.
const DRAGON_EYE_CUBE: u32 = 68310327;

/// Partner Elder (11004486), South Acronia Plains (map 10031000): Chronicle Rebirth of a Lv110 partner and the
/// Ｐ・竜眼解放 act cube.
pub const PARTNER_ELDER: EventDef =
    event_def(ELDER, "Script.M10031000.S11004486", EventKind::Npc, partner_elder);

fn partner_elder(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.sid().is_none() {
            return Ok(());
        }
        // (rebirth done, level) of the summoned partner
        let partner = ctx.with(|w, h| {
            let k = w.pc(h.pc).ok()?.partner?;
            let a = w.resolve(k)?.actor.as_partner()?;
            Some((a.rebirth, a.level()))
        })?;
        let Some((reborn, level)) = partner else {
            return ctx.say_npc_t(
                ELDER,
                131,
                "Summon the partner you wish to rebirth first.$R;Chronicle Rebirth is available once at Partner Lv110.$R;",
                ELDER_NAME,
            );
        };
        if reborn {
            return ctx.say_npc_t(ELDER, 131, "This partner has already completed Chronicle Rebirth.$R;", ELDER_NAME);
        }
        if level < 110 {
            return ctx.say_npc_t(
                ELDER,
                131,
                &format!("This partner must reach Lv110 before Chronicle Rebirth.$R;Current level: {level}$R;"),
                ELDER_NAME,
            );
        }
        ctx.say_npc_t(
            ELDER,
            131,
            "Chronicle Rebirth returns the partner to Lv1.$R;Rank and reliability stay; allocated growth points are returned.$R;DEF and M.DEF percentage caps increase from 40 to 90.$R;",
            ELDER_NAME,
        )?;
        if ctx.select("Proceed with Chronicle Rebirth?", "", &["Rebirth", "Cancel"]).await? != 1 {
            return Ok(());
        }
        // the rebirth re-checks the summoned partner, its level and its rebirth state after the menu, so the cube is
        // granted once per partner
        if ctx.partner_rebirth()? {
            ctx.learn_partner_act_cube(DRAGON_EYE_CUBE)?;
            ctx.say_npc_t(
                ELDER,
                131,
                "Chronicle Rebirth is complete.$R;I grant you the [Ｐ・竜眼解放] skill cube.$R;Raise this partner again from Lv1.$R;",
                ELDER_NAME,
            )?;
        }
        Ok(())
    })
}

const RECRUIT_SIGN: &str = "This place is where you warriors$R;recruit teammates.$R;$RForm a tightly-knit......$R;$R                    'Guild Council'$R;";

/// Party Recruitment Plaza (12002034), South Acronia Plains (map 10031000): sign text.
pub const PARTY_RECRUITMENT_PLAZA_EAST: EventDef =
    event_def(12002034, "Script.M10031000.S12002034", EventKind::Npc, recruitment_sign);

fn recruitment_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_npc_t(0, 0, RECRUIT_SIGN, " ") })
}

/// Party Recruitment Plaza (12002035), South Acronia Plains (map 10031000): sign text.
pub const PARTY_RECRUITMENT_PLAZA_WEST: EventDef =
    event_def(12002035, "Script.M10031000.S12002035", EventKind::Npc, recruitment_sign);

/// Signpost (12002022), South Acronia Plains (map 10031000): no text.
pub const SIGNPOST: EventDef = event_def(12002022, "Script.M10031000.S12002022", EventKind::Npc, no_talk);

/// South Gate Guard (11000131), South Acronia Plains (map 10031000): no talk.
pub const SOUTH_GATE_GUARD_WEST: EventDef =
    event_def(11000131, "Script.M10031000.S11000131", EventKind::Npc, no_talk);

/// South Gate Guard (11000132), South Acronia Plains (map 10031000): no talk.
pub const SOUTH_GATE_GUARD_EAST: EventDef =
    event_def(11000132, "Script.M10031000.S11000132", EventKind::Npc, no_talk);

/// Suspicious Latent Equipment Enhancer (11002461), South Acronia Plains (map 10031000): opens the master enhance
/// list.
pub const LATENT_ENHANCER: EventDef =
    event_def(11002461, "Script.M10031000.S11002461", EventKind::Npc, latent_enhancer);

fn latent_enhancer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Enhance latent ability", "What is latent enhancement?", "Do nothing"];
        match ctx.select("Want to draw out the latent ability of your equipment?", "", &opts).await? {
            1 => ctx.item_master_enhance(),
            2 => ctx.say_npc_t(
                11002461,
                131,
                "Heh... I can awaken the hidden power$R;sleeping inside your weapons and armor.$R;$PBring a 'Potent Stone' that matches the$R;stat you wish to draw out. You'll also$R;need to carry at least 5000 gold$R;before I'll take a look.$R;$PBe warned: once a piece of equipment$R;has its latent ability awakened,$R;it cannot be enhanced this way again.$R;",
                "Suspicious Latent Equipment Enhancer",
            ),
            _ => Ok(()),
        }
    })
}

const SKY_CAFE_FEE: i64 = 500;

/// Traveling Cafe Clerk (11000988), South Acronia Plains (map 10031000): 500 G entry to the Sky Cafe (map 20081000).
pub const TRAVELING_CAFE_CLERK: EventDef =
    event_def(11000988, "Script.M10031000.S11000988", EventKind::Npc, traveling_cafe_clerk);

fn traveling_cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(302, "Welcome~~ ♪$R;", CAFE_NAME)?;
        ctx.say_t(302, "Our shop is the 'Sky Cafe' 1000m above Acrunia$REntrance fee 500G;", CAFE_NAME)?;
        if ctx.select("Want to go in?", "", &["Go in", "Don't go in"]).await? != 1 {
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
            return ctx.say_t(302, "Sorry, you don't have enough money~~ ♪$R;", CAFE_NAME);
        }
        ctx.say_npc_t(0, 131, "Paid 500G.$R;", " ")?;
        ctx.say_t(302, "Yes.$R;One customer!$R;", CAFE_NAME)?;
        ctx.warp(20081000, 11, 21)
    })
}

/// Victorina (11000137), South Acronia Plains (map 10031000): no talk.
pub const VICTORINA: EventDef = event_def(11000137, "Script.M10031000.S11000137", EventKind::Npc, no_talk);

/// Zanaph (11003310), South Acronia Plains (map 10031000): Union Pet advice.
pub const ZANAPH: EventDef = event_def(11003310, "Script.M10031000.S11003310", EventKind::Npc, zanaph);

fn zanaph(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Make Union Pet", "About Union Pets", "Do nothing"];
        match ctx.select("Do you want to make your pet a Union Pet?", "", &opts).await? {
            1 => {
                let (partner, pet) = ctx.pc_mut(|pc| (pc.partner.is_some(), pc.pet.is_some()))?;
                if partner {
                    return ctx.say_npc_t(
                        11003310,
                        131,
                        "This pet is already registered as a Union Pet.$R;You can customize its actions with Act Cubes.$R;",
                        "Zanaph",
                    );
                }
                if pet {
                    return ctx.say_npc_t(
                        11003310,
                        131,
                        "This is still an old pet.$R;The Union Pet conversion service is not available yet.$R;",
                        "Zanaph",
                    );
                }
                ctx.say_npc_t(11003310, 131, "Equip and summon the pet you want to make a Union Pet first.$R;", "Zanaph")
            }
            2 => ctx.say_npc_t(
                11003310,
                131,
                "Union Pets can act using AI settings.$R;Use Condition Cubes to decide when they act,$R;and Action Cubes to decide what they do.$R;",
                "Zanaph",
            ),
            _ => Ok(()),
        }
    })
}

// ---- South Plains Beginner School -------------------------------------------------------------------------------

const NOVICE_NAME: &str = "Beginner Adventurer";

/// Novice Adventurer (11000994), South Plains Beginner School (map 30091003): first-talk chat about dye and hair.
pub const NOVICE_ADVENTURER_F: EventDef =
    event_def(11000994, "Script.M30091003.S11000994", EventKind::Npc, novice_adventurer_f);

fn novice_adventurer_f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToFemaleNovice))? {
            return novice_f_first_talk(ctx).await;
        }
        ctx.say_npc_t(11000994, 0, "Oh, hello!$R;$RAre you familiar with 'Acropolis' now?$R;", NOVICE_NAME)
    })
}

/// The first talk with the female novice: chat about her clothes and hair until "No thanks".
async fn novice_f_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToFemaleNovice, true))?;
    ctx.say_npc_t(
        11000994,
        0,
        "Oh, hello!$R;$RIs this your first time at 'Acropolis City'?$R;$PI only arrived a little earlier$R;at 'Acropolis City' than you.$R;$RThough I may not be a beginner.$R;$PBut here, you can easily find$R;people of similar level to form a party.$R;That's why I ended up here.$R;",
        NOVICE_NAME,
    )?;
    let mut sel = ctx
        .select("Want to keep chatting?", "", &["Your clothes are cute!", "How did you do your hair?", "No thanks"])
        .await?;
    while sel != 3 {
        match sel {
            1 => ctx.say_npc_t(
                11000994,
                0,
                "Really? Thanks!$R;$PThis T-shirt was dyed for me by the$R;'Dye Shop Auntie' in the 'Lower City' of 'Acropolis'.$R;$RIf you bring her a 'Smock (Male)' or 'Smock (Female)',$R;she'll dye it for free.$R;$PShe seems like a... slightly... unpredictable auntie!$R;What color she dyes depends on her mood?$R;$RWhen you're at the 'Lower City' with some free time, go check it out!$R;$PIf you don't know where the auntie is?$R;Check the mini-map, red dots are NPCs,$R;use that as reference!$R;",
                NOVICE_NAME,
            )?,
            2 => ctx.say_npc_t(
                11000995,
                0,
                "I got this hairstyle at the$R;'Niebelungen Hair Salon' in the 'Upper City' of 'Acropolis'!$R;$PThere's a hairstylist there with a strange way of speaking,$R;he can cut hair and design styles!$R;$PAh! This hairstyle is special!$R;It's because I used a 'Hair Salon Referral'!$R;$ROnly with a referral$R;will he design a special hairstyle for you.$R;$PHmm? How do you get a 'Hair Salon Referral'?$R;$PI broke wooden boxes in the plains and got a 'Wooden Box',$R;then asked the 'Item Refiner' to open it for me.$R;That's when I found the referral inside.$R;$RThere are other ways too!$R;",
                NOVICE_NAME,
            )?,
            _ => {}
        }
        sel = ctx
            .select("Want to keep chatting?", "", &["Your clothes are cute", "How did you do your hair?", "No thanks"])
            .await?;
    }
    Ok(())
}

/// Novice Adventurer (11000995), South Plains Beginner School (map 30091003): first-talk chat about Teddy Island.
pub const NOVICE_ADVENTURER_M: EventDef =
    event_def(11000995, "Script.M30091003.S11000995", EventKind::Npc, novice_adventurer_m);

fn novice_adventurer_m(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToMaleNovice))? {
            return novice_m_first_talk(ctx).await;
        }
        ctx.say_npc_t(11000995, 0, "Ah, hello!$R;", NOVICE_NAME)
    })
}

/// The first talk with the male novice.
async fn novice_m_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToMaleNovice, true))?;
    ctx.say_npc_t(
        11000995,
        0,
        "Ah, hello!$R;$RIs this your first time at 'Acropolis' too?$R;$PI just arrived a short while ago,$R;so I'm listening to the teacher's explanations!$R;$RAs the teacher said,$R;we newcomers who just arrived at$R;'Acropolis'$R;should ask veteran adventurers$R;for advice on adventuring methods.$R;$PIf you have any questions you don't know,$R;just ask the teacher!$R;",
        NOVICE_NAME,
    )?;
    if ctx.select("Want to keep chatting?", "", &["Your clothes look great!", "...I'm good"]).await? == 1 {
        ctx.say_npc_t(
            11000995,
            0,
            "Ah, really?$R;Thanks for the compliment!$R;$PI bought this on 'Teddy Island'.$R;$RHmm? ...What's 'Teddy Island'?$R;$PActually... though it's hard to believe$R;in the 'Upper City'$R;a teddy doll spoke to me.$R;$RAfter answering, I felt dazed,$R;and woke up to find myself on an island to the south.$R;$PIt's true! It wasn't a dream!$R;$RI bought these clothes from a merchant on that island!$R;$PI didn't have much money at the time.$R;$RBut I followed what that merchant said,$R;and sold the items I got from$R;the rocks and grass scattered across the island,$R;earning some money.$R;$PWith that money, I returned to the city,$R;and could buy all sorts of items.$R;",
            NOVICE_NAME,
        )?;
    }
    Ok(())
}

pub static EVENTS: &[EventDef] = &[
    ACT_CUBE_ACTION,
    ACT_CUBE_CONDITION,
    CAFE_CLERK,
    FOOD_SHOP_GRANNY,
    LET,
    MARC,
    MISS_PRETTY,
    NAGI,
    NICOLLE,
    PARTNER_ELDER,
    PARTY_RECRUITMENT_PLAZA_EAST,
    PARTY_RECRUITMENT_PLAZA_WEST,
    SIGNPOST,
    SOUTH_GATE_GUARD_WEST,
    SOUTH_GATE_GUARD_EAST,
    LATENT_ENHANCER,
    TRAVELING_CAFE_CLERK,
    VICTORINA,
    ZANAPH,
    NOVICE_ADVENTURER_F,
    NOVICE_ADVENTURER_M,
];
