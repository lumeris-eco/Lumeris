//! Beginner quest, East Acronia Plains (map 10025001): the job seniors, the knight officers, the possession girls,
//! the thank-you letter errand, Titus's gifts, Teddy and the adventurer's tent.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Beginner01, Beginner02};

/// The narrator line (no NPC face).
fn narrate(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.say_npc_t(0, 0, msg, " ")
}

// ---- Miner Senior (11000954) --------------------------------------------------------------------------------------

const MINER_T: &str = "Miner Senior";
const PRODUCTION_TITLE: &str = "Which class would you like to hear about?";
const PRODUCTION_OPTS: [&str; 6] = [
    "Production-type features?",
    "What's a 'Miner'?",
    "What's a 'Farmer'?",
    "What's a 'Merchant'?",
    "What's an 'Adventurer'?",
    "No thanks",
];

/// Miner Senior (11000954), East Acronia Plains (map 10025001): explains the production-type jobs.
pub const MINER_SENIOR: EventDef = event_def(
    11000954,
    "Script.M10025001.S11000954",
    EventKind::Npc,
    miner_senior,
);

fn miner_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000954,
            0,
            "A beginner?$R;$RLet us tell you what production-type$R;classes are!$R;",
            MINER_T,
        )?;
        if ctx
            .select(
                "Want to hear about production-type classes?",
                "",
                &["Sure!", "No thanks"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        let mut selection = ctx.select(PRODUCTION_TITLE, "", &PRODUCTION_OPTS).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(
                    11000954,
                    0,
                    "Let me first explain the features of production-type!$R;$PProduction-type are classes with super strong abilities$R;in gathering/transport!$R;$PThey can also learn various knowledge,$R;and carry lots of luggage!$R;$PThey can also create$R;'Campfire' and 'Tent' that can recover HP$R;within a certain range!$R;All production-type classes$R;can learn how to set up a 'Tent'.$R;$RWhen resting, it's best to be in a Tent.$R;$PAfter the 2nd job change for production-type,$R;you can give attack commands to pets!$R;",
                    MINER_T,
                )?,
                2 => ctx.say_npc_t(
                    11000954,
                    0,
                    "Let me introduce the 'Miner'!$R;$PThe 'Miner' is the expert on 'Minerals'!$R;$PThe strongest at collecting minerals.$R;$RAnd they can directly smelt the minerals they gather!$R;$PThough they can't compare with warrior-type,$R;as long as they boost their combat ability,$R;they can fight to a certain degree!$R;$RThe 'Earth Wall' that summons rock walls$R;to block enemy attacks is quite practical.$R;",
                    MINER_T,
                )?,
                3 => ctx.say_npc_t(
                    11000955,
                    0,
                    "Let me introduce the 'Farmer'!$R;$PThe 'Farmer' is a class that shines throughout life!$R;$RSkills like 'Cultivation', 'Refining', 'Cooking'$R;are the pride of farmers.$R;$PTake cooking for example.$R;$REven on the road,$R:as long as you collect materials,$R;you can immediately make recovery items!$R;$RFarmers can also help reduce your luggage,$R;their refining skill is not to be underestimated!$R;$PCombat ability isn't very low either,$R;so you can fight while gathering items!$R;",
                    "Farmer Senior",
                )?,
                4 => ctx.say_npc_t(
                    11000956,
                    0,
                    "Let me introduce the 'Merchant'!$R;$PThe 'Merchant' is a trade-focused class!$R;$PYou can put lots of luggage in your bag,$R;and take items bought at low prices,$R;to sell at other shops at high prices.$R;$RThis is what we call the 'Buy Low' and$R;'Sell High' skills!$R;$PThough not suited for combat...$R;$RAs long as you have companions,$R;there are skills that can demonstrate huge power!$R;",
                    "Merchant Senior",
                )?,
                5 => ctx.say_npc_t(
                    11000954,
                    0,
                    "Where did that Adventurer go...$R;$RAh, that's right!$R;That guy isn't here,$R;let me introduce on his behalf!$R;$PBecause that Adventurer$R;is still inside the 'Tent' over there.$R;$RGo say hi later, okay?$R;$PThe 'Adventurer'$R;is a class with abundant monster knowledge.$R;$RCan collect lots of materials$R;from various types of enemies!$R;$PSince combat ability is quite high,$R;you can fight alone too!$R;$RBut of course, can't compare with...$R;warrior-type!$R;$PAmong 'Adventurer' skills,$R;the most distinctive is 'Camp'.$R;$RYou learn it when you change jobs.$R;$PUsing recovery-type skills,$R;is faster than sitting down to recover!$R;$RIf built in a reliable place like rocks,$P;the recovery amount will increase!$R;",
                    MINER_T,
                )?,
                _ => {}
            }
            selection = ctx.select(PRODUCTION_TITLE, "", &PRODUCTION_OPTS).await?;
        }
        ctx.say_npc_t(
            11000954,
            0,
            "If you want to change jobs,$R;go to the 'Guild Palace' in 'Upper City'!$R;$RBecause most class 'Guild Chiefs',$R;are in the 'Guild Palace'.$R;$POf course there are exceptions.$R;$RLike 'Priest' must change jobs at 'White Cathedral',$R;$Rand 'Magic Striker' must change jobs at 'Black Cathedral'.$R;",
            MINER_T,
        )
    })
}

// ---- Memu (11000960) ----------------------------------------------------------------------------------------------

/// Memu (11000960), East Acronia Plains (map 10025001): the Guild Merchant's Faust.
pub const MUMU: EventDef = event_def(11000960, "Script.M10025001.S11000960", EventKind::Npc, mumu);

fn mumu(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000959,
            131,
            "Whoa!$R;Don't hit our Memu!$R;",
            "Guild Merchant",
        )?;
        ctx.say_npc_t(11000960, 364, "Moo!$R;", "Memu")?;
        ctx.say_npc_t(
            11000959,
            131,
            "Cute, isn't she?$R;$RShe is a 'Faust', sent from someone I know.$R;",
            "Guild Merchant",
        )
    })
}

// ---- Knight officers: North (11000970) and South (11000969) -------------------------------------------------------

const NORTH_T: &str = "North Army Knights Officer";
const SOUTH_T: &str = "South Army Knights Officer";
const EAST_T: &str = "East Army Knights Officer";
const WEST_T: &str = "West Army Knights Officer";

/// The first talk with any knight officer: the four armies argue once per character.
async fn knight_officers_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToKnightOfficers, true))?;
    ctx.say_npc_t(11000970, 131, "Welcome to Acropolis!$R;", NORTH_T)?;
    ctx.say_npc_t(
        11000967,
        131,
        "Oh ho! Did you come from the eastern cape??$R;$RIf you join our East Army,$R;you can immediately enter Faist! How about it!?$R;",
        EAST_T,
    )?;
    ctx.say_npc_t(
        11000970,
        131,
        "Hey, you say Faist,$R;but it's a country with only trees and hills!$R;$PIf you join our North Army,$R;you can freely come and go to Norsen!$R;How about it? Our North Army...$R;",
        NORTH_T,
    )?;
    ctx.say_npc_t(
        11000969,
        131,
        "Isn't Norsen just cold wilderness!?$R;$RCome join our South Army!$R;Einsaus is the warriors' paradise!$R;There are lots of strong enemies,$R;it's a great place to show your strength!$R;",
        SOUTH_T,
    )?;
    ctx.say_npc_t(
        11000968,
        131,
        "Einsaus is just hot like a steamer!$R;$RAnd reports of accidents in the dungeons$R;never stop coming!$R;$P...How about it?$R;$RIf you join our West Army,$R;you can freely enter Mogo Island in the west!$R;You can earn money in the coal mine.$R;In the Tower of Light, you can also find$R;ruins of mechanical civilization!$R;",
        WEST_T,
    )?;
    ctx.say_npc_t(
        11000967,
        131,
        "Mogo Island, in one phrase,$R;isn't it just dirt everywhere!$R;",
        EAST_T,
    )?;
    ctx.say_npc_t(11000968, 131, "Ugh...$R;", WEST_T)?;
    narrate(
        ctx,
        "Even though I know they don't get along...$R;$Rdo I really have to ask each one separately$R;about the army info?$R;",
    )
}

/// North Army Knights Officer (11000970), East Acronia Plains (map 10025001): talks about Norsen Island.
pub const NORTH_ARMY_OFFICER: EventDef = event_def(
    11000970,
    "Script.M10025001.S11000970",
    EventKind::Npc,
    north_army_officer,
);

fn north_army_officer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToKnightOfficers))? {
            return knight_officers_first_talk(ctx).await;
        }
        ctx.say_npc_t(11000970, 131, "Interested in our North Army?$R;", NORTH_T)?;
        match ctx.select("Want to ask?", "", &["What's Norsen Island?", "... No thanks"]).await? {
            1 => ctx.say_npc_t(
                11000970,
                131,
                "It's an island located in the north of Acronia continent,$R;surrounded by icebergs.$R;$PMagic is highly developed there,$R;and you must see the romantic scenery in the city!$R;$PI hear there are many people$R;adventuring solo in Norsen.$R;$PThough adventuring with companions is nice,$R;sometimes you also want to act alone...$R;there are times like that!$R;",
                NORTH_T,
            ),
            2 => ctx.say_npc_t(
                11000970,
                131,
                "I see...$R;$RIf you want to join the North Army,$R;come to the North Army Knights Officer's Office$R;on the north side of the city anytime!$R;$ROn the north side of the city,$R;the gorgeous blue building is it.$R;",
                NORTH_T,
            ),
            _ => Ok(()),
        }
    })
}

/// South Army Knights Officer (11000969), East Acronia Plains (map 10025001): talks about Einsaus.
pub const SOUTH_ARMY_OFFICER: EventDef = event_def(
    11000969,
    "Script.M10025001.S11000969",
    EventKind::Npc,
    south_army_officer,
);

fn south_army_officer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToKnightOfficers))? {
            return knight_officers_first_talk(ctx).await;
        }
        ctx.say_npc_t(11000969, 131, "Interested in our South Army?$R;", SOUTH_T)?;
        match ctx.select("Want to ask?", "", &["What's Einsaus?", "... No thanks"]).await? {
            1 => ctx.say_npc_t(
                11000969,
                131,
                "It's an active volcanic island$R;located in the south of Acronia continent.$R;$PIt's really hot...$R;$PBut the steel industry is well-developed,$R;and weapons manufacturing is also very advanced!$R;$PWeapons are strong, and so are enemies!!$R;$RTo really go all out,$R;you have to go to Einsaus! Yeah!$R;$P...Don't worry too much about accidents,$R;as long as you're careful, you'll be fine.$R;",
                SOUTH_T,
            ),
            2 => ctx.say_npc_t(
                11000969,
                131,
                "I see...$R;$RIf you want to join the South Army,$R;come to the South Army Knights Officer's Office$R;on the south side of the city anytime!$R;$ROn the south side of the city,$R;the gorgeous red building is it.$R;",
                SOUTH_T,
            ),
            _ => Ok(()),
        }
    })
}

// ---- Possession Target Girl (11000945) ----------------------------------------------------------------------------

const POSSESSOR: u32 = 11000944;
const POSSESSOR_T: &str = "Girl to be Possessed";
const TARGET_T: &str = "Possession Target Girl";
const POSSESSION_TITLE: &str = "Want to ask about Possession?";
const POSSESSION_OPTS: [&str; 6] = [
    "About the Possession System",
    "What are the advantages?",
    "Cautions during Possession",
    "What you can/can't do after Possession",
    "What if you log out?",
    "Nothing to ask",
];

/// Possession Target Girl (11000945), East Acronia Plains (map 10025001): explains possession.
pub const POSSESSION_TARGET_GIRL: EventDef = event_def(
    11000945,
    "Script.M10025001.S11000945",
    EventKind::Npc,
    possession_target_girl,
);

fn possession_target_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::TalkedToPossessionGirl))? {
            possession_first_talk(ctx)?;
        } else {
            ctx.say_npc_t(POSSESSOR, 131, "Want to hear it again?$R;", POSSESSOR_T)?;
        }
        let mut selection = ctx.select(POSSESSION_TITLE, "", &POSSESSION_OPTS).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(
                    POSSESSOR,
                    131,
                    "'Possession' means after the soul separates from the body,$R;the soul attaches to a weapon, armor, or accessory.$R;$RIn that state,$R;as long as someone wears or equips that gear,$R;they will act together with you!$R;$PRight-click on yourself,$R;select 'Possess Self',$R;or right-click on a target,$R;select 'Possess Other',$R;and you're done.$R;$PWhen possessing your own or another's gear directly,$R;the effect is the same.$R;$PThe gear types you can possess are:$R;'Top', 'Right Hand', 'Left Hand',$R;and 'Chest Accessory' - 4 places.$R;$PPossession gear has different colors in the equipment window,$R;so you can spot it at a glance!$R;$PA single person can have at most 3 people possessing them.$R;$RSo even though it looks like one person,$R;in reality it could be 4 people!$R;",
                    POSSESSOR_T,
                )?,
                2 => {
                    ctx.say_npc_t(
                        POSSESSOR,
                        131,
                        "The possessing person...$R;means the possession target,$R;if they defeat monsters and gain experience,$R;$Rthe possessing person gets 'Possession Experience'!$R;$PBut for 'Material Monsters' like flowers and grass,$R;you can't get experience...$R;$Rso you also can't get 'Possession Experience'.$R;$PIf you want to level up,$R;you shouldn't fight 'Material Monsters',$R;but other monsters with high experience!$R;",
                        POSSESSOR_T,
                    )?;
                    ctx.say_npc_t(
                        11000945,
                        131,
                        "Also during Possession,$R;the possessing person's HP/MP/SP$R;will recover naturally!$R;$RSo when using magic, possession is more advantageous!$R;$PAnd possessed gear won't break!$R;$RWhen facing strong enemies,$R;isn't this even more advantageous?$R;",
                        TARGET_T,
                    )?;
                }
                3 => ctx.say_npc_t(
                    POSSESSOR,
                    131,
                    "If the level difference between possession target$R;and possessor is too great,$R;possession can't be performed!$R;$RSo before possession,$R;best to confirm the other party's level.$R;$PAlso...$R;$REven possessed, you can't be considered absolutely safe,$R;because depending on where you possess,$R;the damage situation is also different!$R;$PWhen possessing someone with low HP,$R;be extra careful!$R;$PAlso when the possessing person uses magic or skills,$R;MP/SP consumption increases.$R;$PIf you can only recover naturally,$R;overusing will be very wasteful.$R;",
                    POSSESSOR_T,
                )?,
                4 => ctx.say_npc_t(
                    POSSESSOR,
                    131,
                    "Even during Possession you can use items!$R;$RThe used item's effect$R;will take effect on the possession target.$R;$PMeaning if the possessor uses recovery medicine,$R;the one recovering is the possession target!$R;$RWhen using magic,$R;similarly the possessor doesn't recover.$R;$PBut some skills can't be used during Possession!$R;$RSo before using, it's better to check$R;the skill description!$R;$PAlso during Possession you can't pick up items,$R;and can't talk to NPCs!$R;$RWhen you want to talk, you must release Possession first!$R;",
                    POSSESSOR_T,
                )?,
                5 => ctx.say_npc_t(
                    POSSESSOR,
                    131,
                    "If you log out while possessed in gear,$R;the gear won't disappear!$R;$PFor example,$R;if you possess your own gear and then log out.$R;$RThough you can't see it with your own eyes,$R;the possessed gear$R;will temporarily remain in its original place!$R;$PSuppose someone uses that gear,$R;the possessed gear will still remain in the game.$R;$RIf no one uses the possessed gear,$R;after a while it will disappear from the game.$R;$PEven if someone uses it,$R;that gear won't become someone else's,$R;so you can rest assured.$R;$RNext time you log in,$R;the possessed item will return to your body again.$R;$PAlso during logout,$R;the possessed weapon or you,$R;won't take damage.$R;$RSo don't worry about others using your gear!$R;",
                    POSSESSOR_T,
                )?,
                _ => {}
            }
            selection = ctx.select(POSSESSION_TITLE, "", &POSSESSION_OPTS).await?;
        }
        Ok(())
    })
}

/// The first talk: the necklace blocks the possession demo.
fn possession_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::TalkedToPossessionGirl, true))?;
    ctx.say_npc_t(
        POSSESSOR,
        131,
        "Now starting Possession, don't move!$R;",
        POSSESSOR_T,
    )?;
    ctx.say_npc_t(11000945, 131, "Got it!$R;", TARGET_T)?;
    ctx.say_npc_t(
        POSSESSOR,
        131,
        "...??$R;$RHuh? Someone's already in there?$R;Can't possess?$R;",
        POSSESSOR_T,
    )?;
    ctx.say_npc_t(
        11000945,
        131,
        "...Ah! Sorry, sorry!$R;$RIt might be because of this necklace!$R;That's possession gear from someone else.$R;$PI picked it up on the road! Pretty, right?$R;",
        TARGET_T,
    )?;
    ctx.show_effect_on(POSSESSOR, 4506)?;
    ctx.wait(660)?;
    ctx.say_npc_t(
        POSSESSOR,
        131,
        "You should have said earlier!$R;$R...Hello!$R;Got anything to ask?$R;",
        POSSESSOR_T,
    )
}

// ---- Priest Senior (11000952) -------------------------------------------------------------------------------------

const MAGIC_TITLE: &str = "Which one would you like to hear about?";
const MAGIC_OPTS: [&str; 6] = [
    "Magic-type features",
    "What's a 'Mage'?",
    "What's an 'Elementalist'?",
    "What's a 'Priest'?",
    "What's a 'Dark Arts User'?",
    "No thanks",
];

/// Priest Senior (11000952), East Acronia Plains (map 10025001): explains the magic-type jobs.
pub const PRIEST_SENIOR: EventDef = event_def(
    11000952,
    "Script.M10025001.S11000952",
    EventKind::Npc,
    priest_senior,
);

fn priest_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000952,
            0,
            "Hello!$R;Anything you want to ask?$R;",
            "Priest Senior",
        )?;
        if ctx
            .select(
                "Want to ask about magic-type classes?",
                "",
                &["Sure", "No thanks"],
            )
            .await?
            != 1
        {
            return Ok(());
        }
        let mut selection = ctx.select(MAGIC_TITLE, "", &MAGIC_OPTS).await?;
        while selection != 6 {
            match selection {
                1 => ctx.say_npc_t(
                    11000950,
                    131,
                    "Then I'll begin the explanation!$R;$PMagic-type classes use magic skills.$R;$RAttack/Support/Recovery/Revival...$R;different classes use different magic.$R;$PThough some classes$R;can obtain valuable 'Knowledge Skills',$R;their gathering ability is not so high!$R;$RThe amount of luggage they can carry is also small,$R;so it's better to act with companions.$R;",
                    "Mage Senior",
                )?,
                2 => ctx.say_npc_t(
                    11000950,
                    131,
                    "Let me introduce the 'Mage'!$R;$PThe 'Mage' can use$R;non-elemental magic called 'Newborn Magic'!$R;$PSince it's not affected by elements,$R;it can demonstrate stable power anywhere.$R;$PThere are also many skills that$R;use status ailments to mess with enemies,$R;or support companions.$R;$RThe 'Mage Afterimage' that creates a small clone$R;is not only fun to look at,$R;but also a very convenient skill to use!$R;",
                    "Mage Senior",
                )?,
                3 => ctx.say_npc_t(
                    11000951,
                    0,
                    "Let me introduce the 'Elementalist'!$R;$PThe 'Elementalist' uses$R;$Rfour types of elemental magic: fire/water/wind/earth!$R;$RLight elemental magic is exclusive to the 'Priest',$R;and dark elemental magic is exclusive to the 'Dark Arts User'.$R;$PElementalists can learn support skills that grant elements,$R;which can power up our team members!$R;$PCasting four types of elemental area magic$R;is really exhilarating!$R;",
                    "Elementalist Senior",
                )?,
                4 => ctx.say_npc_t(
                    11000952,
                    0,
                    "Let me introduce the 'Priest'!$R;$PThe 'Priest' is a unique light elemental class!$R;$PIt mainly learns recovery/support-type skills!$R;$PFighting alone would be a bit difficult,$R;so it mainly takes on the role of healing companions.$R;$RHaving many spells that can cure status ailments,$R;even one Priest in the party is fine.$R;",
                    "Priest Senior",
                )?,
                5 => ctx.say_npc_t(
                    11000953,
                    131,
                    "Let me introduce the 'Dark Arts User'!$R;$PThe 'Dark Arts User' is a unique dark elemental class.$R;$RAmong magic types, it's the only one that can use defense skills.$R;Dark Arts Users skillfully use short swords and maces,$R;and they're magic users that can cast advanced magic$R;even at close range.$R;",
                    "Dark Arts User Senior",
                )?,
                _ => {}
            }
            selection = ctx.select(MAGIC_TITLE, "", &MAGIC_OPTS).await?;
        }
        Ok(())
    })
}

// ---- Mission Report Girl (11000982) -------------------------------------------------------------------------------

const REPORT_GIRL: u32 = 11000982;
const REPORT_T: &str = "Mission Report Girl";
const LETTER_OF_THANKS: u32 = 10043190;
const EGG_SANDWICH: u32 = 10043302;

/// Mission Report Girl (11000982), East Acronia Plains (map 10025001): the thank-you letter errand.
pub const QUEST_REPORT_GIRL: EventDef = event_def(
    REPORT_GIRL,
    "Script.M10025001.S11000982",
    EventKind::Npc,
    quest_report_girl,
);

fn quest_report_girl(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::ThankYouLetterDone))? {
            return thank_you_letter(ctx).await;
        }
        ctx.say_npc_t(
            REPORT_GIRL,
            131,
            "Past the bridge at the end of this road,$R;is 'Acropolis' at the center of the continent!$R;$RWell then, good luck~!!$R;",
            REPORT_T,
        )
    })
}

async fn thank_you_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner02::*;
    let (started, delivered) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(ThankYouLetterStarted),
            pc.c_mask.test_flag(LetterGivenToGuide),
        )
    })?;
    if !started {
        ctx.say_npc_t(
            REPORT_GIRL,
            131,
            "Hello, beginner~!$R;$RHm? Me?$R;I'm here to report on 'Mission' progress$R;at the tavern branch.$R;$P'Mission' refers to$R;events that happen in the ECO world.$R;$RFor details, ask the Tavern Clerk?$R;Go ask after the guidance ends!$R;$POh, really.$R;$RThough it's not a 'Mission'...$R;could I ask you a favor?$R;$PThere's something I want to give$R;to that 'Beginner Guide' over there!$R;",
            REPORT_T,
        )?;
        match ctx
            .select("What to do?", "", &["Sure", "I'm a bit busy..."])
            .await?
        {
            1 => {
                // security: the start flag is read again after the menu, so the letter is handed out once
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(ThankYouLetterStarted))? {
                    return Ok(());
                }
                ctx.say_npc_t(
                    REPORT_GIRL,
                    131,
                    "Really?$R;$RWow! Thank you so much!!$R;$PThis letter...$R;$RJust thinking about giving it to him makes me a bit shy!$R;$PHe's helped me a lot,$R;so I want to give him a thank-you letter. But...$R;$RWow! My face is getting red again!$R;Please! Hand this to him!!$R;",
                    REPORT_T,
                )?;
                ctx.play_sound(2040, false, 100, 50)?;
                // gift: the errand letter, once per character, guarded by ThankYouLetterStarted
                ctx.give_item(LETTER_OF_THANKS, 1, 0, 0)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(ThankYouLetterStarted, true))?;
                return narrate(ctx, "Received 'Letter of Thanks'!$R;");
            }
            2 => {
                return ctx.say_npc_t(
                    REPORT_GIRL,
                    131,
                    "Is that so? Then there's nothing I can do.$R;$PPast the bridge at the end of this road,$R;is 'Acropolis'.$R;$RWell then, good luck~!!$R;",
                    REPORT_T,
                );
            }
            _ => {}
        }
    }
    if delivered {
        ctx.say_npc_t(REPORT_GIRL, 131, "Ah? You gave it to him!?$R;", REPORT_T)?;
        narrate(
            ctx,
            "Tell her you've already given the letter to him,$R;and that you brought a message from the 'Beginner Guide'.$R;",
        )?;
        ctx.say_npc_t(
            REPORT_GIRL,
            131,
            "He said he was happy? That's wonderful!!$R;$RReally, thank you so much,$R;ah... let me give you this as thanks!$R;",
            REPORT_T,
        )?;
        ctx.play_sound(2040, false, 100, 50)?;
        // gift: the errand reward, once per character, guarded by ThankYouLetterDone
        ctx.give_item(EGG_SANDWICH, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(ThankYouLetterDone, true))?;
        narrate(ctx, "Obtained 'Egg Sandwich'!$R;")?;
        ctx.say_npc_t(
            REPORT_GIRL,
            131,
            "I was going to eat it later, that's why I brought it,$R;but I don't know why, my heart is pounding.$R;$R...Sorry, sorry!$R;Saying these things is boring, isn't it?$R;$PWhat I'm asking you to do now,$R;is just like a 'Mission'.$R;$RThere are three types of 'Missions':$R;'Defeat Mission',$R;'Gathering Mission',$R;and 'Transport Mission'!$R;$PJust now, the letter delivery is similar to a 'Transport Mission'.$R;$RIn simple terms, it's doing 'errands'.$R;$PFor detailed explanation about 'Missions',$R;go listen to the Tavern Clerk?$R;$RI also heard the clerk's explanation,$R;it was simple and easy to understand!$R;$PPast the bridge at the end of this road,$R;is 'Acropolis'!$R;$RWell then, good luck~!!$R;",
            REPORT_T,
        )
    } else {
        ctx.say_npc_t(
            REPORT_GIRL,
            131,
            "The 'Beginner Guide'$R;is right in front of the school behind!$R;$RTake this letter over! Please!$R;",
            REPORT_T,
        )
    }
}

// ---- Seniors of the warrior-type jobs: Swordsman (11000946) and Thief (11000948) ----------------------------------

const WARRIOR_TITLE: &str = "Which one would you like to hear about?";
const WARRIOR_OPTS: [&str; 6] = [
    "Warrior-type features",
    "What's a 'Swordsman'?",
    "What's a 'Knight'?",
    "What's a 'Thief'?",
    "What's an 'Archer'?",
    "No thanks",
];

/// The warrior-type menu shared by the Swordsman and Thief seniors.
async fn warrior_classes(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx
        .select(
            "Want to ask about warrior-type classes?",
            "",
            &["Sure", "No thanks"],
        )
        .await?
        != 1
    {
        return Ok(());
    }
    let mut selection = ctx.select(WARRIOR_TITLE, "", &WARRIOR_OPTS).await?;
    while selection != 6 {
        match selection {
            1 => ctx.say_npc_t(
                11000946,
                131,
                "Let me first explain the features of warrior-type!$R;$PThe warrior-type has comprehensively superb attack power!$R;$REach person's method may be different,$R;but they can act alone too!$R;$PHowever, they can't learn 'Knowledge Skills',$R;and can't carry much luggage,$R;so... they're not suited for gathering or transport.$R;$RWhen training,$R;you might need a companion to help carry luggage.$R;",
                "Swordsman Senior",
            )?,
            2 => ctx.say_npc_t(
                11000946,
                131,
                "Let me introduce the 'Swordsman'!$R;$PThe 'Swordsman' is on the front lines,$R;attacking enemies with swords or axes!!$R;$ROnly Swordsmen can use two-handed swords!$R;$PThey can have high attack power and reinforcement skills.$R;$RIf you want to use them continuously,$R;I'd recommend$R;the 'Iaiwa' series skills that pack tremendous power!$R;",
                "Swordsman Senior",
            )?,
            3 => ctx.say_npc_t(
                11000947,
                0,
                "Let me introduce the 'Knight'!$R;$PThe 'Knight' is on the front lines,$R;fighting with sharp swords or long spears!$R;$RIt's the only class that can equip spear-type weapons!$R;$PThey can learn many skills with high defense$R;and skills related to boosting defense.$R;$PLearning 'Heavy Armor Reinforcement' that boosts defense$R;is also nice!$R;$RWith this skill,$R;even getting attacked won't hurt!$R;",
                "Knight Senior",
            )?,
            4 => ctx.say_npc_t(
                11000948,
                0,
                "Let me introduce the 'Thief'!$R;$PThe 'Thief' is a class specialized in attack power$R;and quick movement!$R;$RGood at using throwing weapons and short swords,$R;and there are reinforcement skills to learn!$R;$PJust by learning 'Stealth' that hides the body,$R;you can easily avoid combat.$R;",
                "Thief Senior",
            )?,
            5 => ctx.say_npc_t(
                11000949,
                0,
                "Sure, sure~!$R;Let me introduce the 'Archer'!$R;$PThe 'Archer' is characterized by attacking$R;long-range targets with bow and arrow!$R;$RBut because defense is a bit low,$R;when there are many monsters,$R;it might get a bit tricky.$R;$PThere are many skills to enhance bow attack power,$R;so it won't lose to other classes!$R;$RThe 'Impact Arrow' that can knock opponents away$R;is really amazing!$R;",
                "Archer Senior",
            )?,
            _ => {}
        }
        selection = ctx.select(WARRIOR_TITLE, "", &WARRIOR_OPTS).await?;
    }
    Ok(())
}

/// Swordsman Senior (11000946), East Acronia Plains (map 10025001): explains the warrior-type jobs.
pub const SWORDSMAN_SENIOR: EventDef = event_def(
    11000946,
    "Script.M10025001.S11000946",
    EventKind::Npc,
    swordsman_senior,
);

fn swordsman_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000946,
            131,
            "Hello!$R;$RWe're warrior-type classes!$R;$RAnything you're curious about regarding our classes?$R;",
            "Swordsman Senior",
        )?;
        warrior_classes(ctx).await
    })
}

// ---- Teddy (11000972) ---------------------------------------------------------------------------------------------

/// Teddy (11000972), East Acronia Plains (map 10025001): points to his brother in Upper City.
pub const TEDDY: EventDef = event_def(
    11000972,
    "Script.M10025001.S11000972",
    EventKind::Npc,
    teddy,
);

fn teddy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000972,
            131,
            "I have a brother$R;in the Acropolis Upper City!$R;When you're familiar with this world,$R;if you want to go to Teddy Island,$R;go find him over there!$R;",
            "Teddy",
        )
    })
}

// ---- Tent (11000957) ----------------------------------------------------------------------------------------------

/// Tent (11000957), East Acronia Plains (map 10025001): enters the adventurer's tent (map 30200000).
pub const TENT: EventDef = event_def(11000957, "Script.M10025001.S11000957", EventKind::Npc, tent);

fn tent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000954,
            0,
            "Ahh, that 'Tent'?$R;$RIt was set up by that adventurer guy,$R;he should still be inside, right?$R;$RWe only came out after our stamina recovered.",
            MINER_T,
        )?;
        if ctx
            .select("Want to enter the 'Tent'?", "", &["Enter", "Don't enter"])
            .await?
            == 1
        {
            ctx.warp(30200000, 2, 5)?;
        }
        Ok(())
    })
}

// ---- Thief Senior (11000948) --------------------------------------------------------------------------------------

/// Thief Senior (11000948), East Acronia Plains (map 10025001): explains the warrior-type jobs.
pub const THIEF_SENIOR: EventDef = event_def(
    11000948,
    "Script.M10025001.S11000948",
    EventKind::Npc,
    thief_senior,
);

fn thief_senior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            11000948,
            0,
            "...A beginner?$R;$RAnything you want to know about warrior-type classes?$R;",
            "Thief Senior",
        )?;
        warrior_classes(ctx).await
    })
}

// ---- Titus (11000973) ---------------------------------------------------------------------------------------------

const TITUS: u32 = 11000973;
const TITUS_T: &str = "Titus";
const BEGINNER_RIBBON: u32 = 50053600;
const EMIL_LETTER: u32 = 10043081;

/// Titus (11000973), East Acronia Plains (map 10025001): hands out the beginner ribbon and Emir's letter.
pub const TIDO: EventDef = event_def(TITUS, "Script.M10025001.S11000973", EventKind::Npc, tido);

fn tido(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Beginner01::*;
        let (letter, ribbon) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(GotEmilLetter),
                pc.c_mask.test_flag(GotBeginnerRibbon),
            )
        })?;
        if !letter && !ribbon {
            return titus_ribbon_and_letter(ctx);
        }
        if !letter {
            return titus_letter(ctx);
        }
        ctx.say_npc_t(
            TITUS,
            131,
            "Going through the warp point over there,$R;you can reach the city.$R;$RWishing you success in battle!!$R;",
            TITUS_T,
        )
    })
}

fn titus_ribbon_and_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    use Beginner01::*;
    ctx.say_npc_t(
        TITUS,
        131,
        "Hello!$R;$RYou know the basic concepts$R;by now, right?",
        TITUS_T,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by GotEmilLetter and GotBeginnerRibbon
    ctx.give_item(BEGINNER_RIBBON, 1, 0, 0)?;
    // gift: once per character, guarded by GotEmilLetter
    ctx.give_item(EMIL_LETTER, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(GotEmilLetter, true);
        pc.c_mask.set_flag(GotBeginnerRibbon, true);
    })?;
    narrate(
        ctx,
        "Obtained 'Beginner Ribbon'$R;and 'Emir Letter of Introduction'!$R;",
    )?;
    ctx.say_npc_t(
        TITUS,
        131,
        "This is gear used by beginners.$R;When you're looking for companions,$R;I hope it can help you a bit.$R;$PAh! Also this!$R;This Letter of Introduction!$R;Emir seems to have forgotten.$R;$R...Don't know where his soul went?$R;Didn't take his medicine...$R;$POh! Off-topic,$R;$Rgive the Letter of Introduction to$R;the 'Tavern Owner' of 'Acropolis'$R;or the 'Tavern Branch Clerk'!$R;They'll introduce you to work!$R;$PThe 'Tavern Owner'$R;is on the east side of 'Lower City' in 'Acropolis'.$R;The 'Tavern Branch Clerks'$R;are in the centers of the east, south, west, and north plains of 'Acropolis'.$R;$PAlso...$R;When you're familiar with this world,$R;go to the 'Bee Hive' in the west!$R;I hear they help beginners$R;find suitable work!$R;$RIt might be a good place to find companions!$R;$PAh! That's right!$R;There's a person called 'Resurrected Warrior' on the bridge ahead.$R;$PGo and talk to him!$R;He once said he had convenient items!$R;Going through the warp point over there,$R;you can reach the city.$R;$RGood luck!!$R;",
        TITUS_T,
    )
}

fn titus_letter(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        TITUS,
        131,
        "Hello!$R;$RI'm Titus.$R;$P...Take this!$R;This is the 'Emir Letter of Introduction'.$R;",
        TITUS_T,
    )?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by GotEmilLetter
    ctx.give_item(EMIL_LETTER, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilLetter, true))?;
    narrate(ctx, "Obtained 'Emir Letter of Introduction'!$R;")?;
    ctx.say_npc_t(
        TITUS,
        131,
        "Emir seems to have forgotten.$R;$R...Don't know where his soul went?$R;Didn't take his medicine...$R;$POh! Off-topic,$R;$Rgive the Letter of Introduction to$R;the 'Tavern Owner' of 'Acropolis'$R;or the 'Tavern Branch Clerk'!$R;They'll introduce you to work!$R;$PThe 'Tavern Owner'$R;is on the east side of 'Lower City' in 'Acropolis'.$R;The 'Tavern Branch Clerks'$R;are in the centers of the east, south, west, and north plains of 'Acropolis'.$R;$PAlso...$R;When you're familiar with the ECO world,$R;go to the 'Bee Hive' in the west!$R;I hear they help beginners$R;find suitable work!$R;$RIt might be a good place to find companions!$R;$PAh! That's right!$R;There's a person called 'Resurrected Warrior' on the bridge ahead.$R;$PGo and talk to him!$R;He once said he had convenient items!$R;Going through the warp point over there,$R;you can reach the city.$R;$RGood luck!!$R;",
        TITUS_T,
    )
}

pub static EVENTS: &[EventDef] = &[
    MINER_SENIOR,
    MUMU,
    NORTH_ARMY_OFFICER,
    POSSESSION_TARGET_GIRL,
    PRIEST_SENIOR,
    QUEST_REPORT_GIRL,
    SOUTH_ARMY_OFFICER,
    SWORDSMAN_SENIOR,
    TEDDY,
    TENT,
    THIEF_SENIOR,
    TIDO,
];
