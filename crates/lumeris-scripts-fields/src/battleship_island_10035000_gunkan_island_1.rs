//! Battleship Island, Baobab Forest, the Capture Field, Continental Cave basements 4 and 5 and Demon's Rock Bed: the Thief
//! exam helper, the Veteran Merchant (cat spirit quest and dragon eggs), the Wind Spirit, an inn warp, the capture
//! receptionist, a cave shop and warp, and road talk.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{
    Crystal, Degura, JJDFlags, Job2X_03, Job2X_06, JobBasic03, Lv85Clothes, NDFlags, Neko_04, Neko_06,
};

fn c_flag<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.c_mask.test_flag(f))
}

fn a_flag<F: MaskFlags>(ctx: &mut ScriptCtx, f: F) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.a_mask.test_flag(f))
}

fn set_c<F: MaskFlags>(ctx: &mut ScriptCtx, f: F, on: bool) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(f, on))
}

// ---- Battleship Island: Thief Guild Member (11000519) -----------------------------------------------------------

const MEDICINE: u32 = 10000309;
const EXAM_HINT: &str = "I hear this exam takes a fair bit of time!$R;No matter what, do your best$R;$PThe hint I'll give is 'Don't think of it as food'$R;";
const LUGGAGE_FULL: &str = "Your luggage is too full$R;I can't give it to you$R;";
const SECRET_MEDICINE: &str = "Received 'Assassin's Secret Medicine 1'$R;";

/// Thief Guild Member (11000519), Battleship Island (map 10035000): Assassin exam hints and medicine, and lets a
/// Thief candidate give up.
pub const THIEF_GUILD_MEMBER: EventDef =
    event_def(11000519, "Script.M10035000.S11000519", EventKind::Npc, thief_guild_member);

/// Hands out the exam medicine when it fits, otherwise records that it is still owed.
async fn give_medicine(ctx: &mut ScriptCtx, received: &str) -> ScriptResult {
    // security: the first right answer is recorded only with the hand-out, so a lost or traded medicine is not replaced
    if c_flag(ctx, Job2X_03::Question1Correct)? {
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Job2X_03::MissedMedicine1, false);
            pc.c_mask.set_flag(Job2X_03::Question2Wrong, false);
        })?;
        return ctx.say(131, EXAM_HINT);
    }
    if ctx.check_inventory(MEDICINE, 1)? {
        // gift: exam item of the Assassin job change, only while the exam flags are set
        ctx.give_item(MEDICINE, 1, 0, 0)?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(Job2X_03::MissedMedicine1, false);
            pc.c_mask.set_flag(Job2X_03::Question1Correct, true);
            pc.c_mask.set_flag(Job2X_03::Question2Wrong, false);
        })?;
        ctx.say(131, received)?;
        return ctx.say(131, EXAM_HINT);
    }
    set_c(ctx, Job2X_03::MissedMedicine1, true)?;
    ctx.say(131, LUGGAGE_FULL)
}

fn thief_guild_member(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (q2_wrong, q1_right, missed, q1_wrong, started, thief) = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            (
                c(Job2X_03::Question2Wrong),
                c(Job2X_03::Question1Correct),
                c(Job2X_03::MissedMedicine1),
                c(Job2X_03::Question1Wrong),
                c(Job2X_03::JobChangeStarted),
                pc.c_mask.test_flag(JobBasic03::ChoseThief),
            )
        })?;
        if q2_wrong || q1_right {
            let received = if q2_wrong { SECRET_MEDICINE } else { "Received 'Assassin's Internal Medicine 1'$R;" };
            return give_medicine(ctx, received).await;
        }
        if missed {
            return give_medicine(ctx, SECRET_MEDICINE).await;
        }
        if q1_wrong {
            return ctx.say(131, "Why don't you go listen to the hint$R;and come back?$R;");
        }
        if started {
            ctx.say(
                131,
                "This is the Thieves' exam ground$R;$RIt's best not to help those taking the test$R;$P......$R;$PEver thought about going to see Morgo?$R;",
            )?;
            let opts = ["What's Morgo?", "Fly into the sky", "No... never thought of it"];
            match ctx.select("What do you want to do?", "", &opts).await? {
                1 => {
                    set_c(ctx, Job2X_03::Question1Wrong, true)?;
                    ctx.say(131, "You really want to do it?$R;")?;
                }
                2 => {
                    ctx.say(
                        131,
                        "Hmm... right$R;$PThen let me tell you the hint$R;$RThe hint is 'Don't think of it as food'$R;$PAh! I almost forgot$R;",
                    )?;
                    return give_medicine(ctx, SECRET_MEDICINE).await;
                }
                3 => {
                    set_c(ctx, Job2X_03::Question1Wrong, true)?;
                    ctx.say(131, "Turns out you're a guy without dreams...$R;")?;
                }
                _ => {}
            }
            return Ok(());
        }
        if thief {
            ctx.say(
                131,
                "Want to give up becoming a Thief?$R;$RHmm... it's fine to give up now$R;You can always try again later...$R;",
            )?;
            if ctx.select("What do you want to do?", "", &["Don't give up!", "Give up..."]).await? == 2 {
                set_c(ctx, JobBasic03::ChoseThief, false)?;
                ctx.set_home_point(10023400, 124, 3)?;
                ctx.warp(10023400, 124, 3)?;
            }
            return Ok(());
        }
        ctx.say(
            131,
            "This is the Thieves' exam ground$R;$RIt's best not to think about helping$R;those taking the test$R;",
        )
    })
}

// ---- Battleship Island: Veteran Merchant (11000800) -------------------------------------------------------------

const MERCHANT: u32 = 11000800;
const CAT_PET: u32 = 10017900;
const MIDORIKO: u32 = 10017902;
const AOKO: u32 = 10017903;
const BANDANA: u32 = 10017905;
const BRIEFCASE: u32 = 50071151;
const BLUE_EGG: u32 = 10050851;
const RED_EGG: u32 = 10050852;
const FIERY_DRAGON: u32 = 10052301;
const BLUE_DRAGON: u32 = 10052303;
/// The Norton quest records live under this mask key.
const ND: &str = "ND";
const YAMABUKI: &str = "\"Cat Spirit (Yamabuki)\"";
const MOMOKO: &str = "\"Cat Spirit (Momoko)\"";
const MIDORIKO_T: &str = "\"Cat Spirit (Midoriko)\"";
const AOKO_T: &str = "\"Cat Spirit (Aoko)\"";
const SISTERS: &str = "...Momoko and all of you$RTruly thank you,$RI won't forget$R;\"$REven if we part, we'll always be sisters\"$R;";
const KEEP_IT: &str = "Haha!$RIsn't that yellow cloth my sweat towel?$R;$RWhat? You want it?$RYou helped me out a lot,$Rso I'll give you anything you want$R;$PBut your luggage is too full,$Rseems you can't take it$R;$RI'll hold onto it for now$RGo reduce your luggage and come back$R;";
const TOO_EXCITED: &str = "...So...sorry...$R;$RI got a bit too worked up$R...That's enough$R;$ROh my!!$RMy tone has become almost like Yamabuki's?!$RWhat should I do!$R;";
const MACHINES: &str = "About the machines...";
const TAKE_CARE: &str = "Take good care of it$R;$RDon't go around causing trouble...$R;";

/// Veteran Merchant (11000800), Battleship Island (map 10035000): the Yamabuki cat spirit quest, the bandana reward and
/// the walking dragon egg hatching.
pub const VETERAN_MERCHANT: EventDef =
    event_def(MERCHANT, "Script.M10035000.S11000800", EventKind::Npc, veteran_merchant);

fn pet(ctx: &mut ScriptCtx) -> Result<Option<u32>, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id))
}

/// Hands over the bandana when it fits and ends the quest, otherwise keeps it for later.
async fn bandana(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.check_inventory(BANDANA, 1)? {
        // gift: quest reward, once, guarded by `Neko_04::QuestDone`
        ctx.give_item(BANDANA, 1, 0, 0)?;
        ctx.pc_mut(|pc| pc.a_mask.set_flag(Neko_04::QuestDone, true))?;
        if c_flag(ctx, Neko_04::Overweight)? {
            set_c(ctx, Neko_04::Overweight, false)?;
            ctx.play_sound(2040, false, 100, 50)?;
            ctx.say_npc(MERCHANT, 131, "If you want this yellow cloth, you've got to work hard$R;")?;
        }
        return Ok(());
    }
    set_c(ctx, Neko_04::Overweight, true)?;
    ctx.say_npc(MERCHANT, 131, KEEP_IT)
}

fn veteran_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if a_flag(ctx, Neko_06::AnzuQuestStarted)?
            && !a_flag(ctx, Neko_06::GotAnzu)?
            && a_flag(ctx, Neko_04::QuestDone)?
            && c_flag(ctx, Neko_06::LearnedRecoveryMethod)?
            && !c_flag(ctx, Neko_06::GotYamabukiShard)?
        {
            ctx.wait(990)?;
            ctx.show_effect(5058)?;
            ctx.wait(990)?;
            ctx.show_effect(5179)?;
            ctx.wait(1980)?;
            ctx.say_npc_t(
                0,
                131,
                "(......Ah!$R;$RSomehow I sense a nostalgic presence...?!$R;$RThis presence is......Yamabuki!!)$R;",
                " ",
            )?;
            ctx.say_npc_t(0, 131, "Meow~~~n!$R;", " ")?;
            ctx.wait(990)?;
            ctx.play_sound(4012, false, 100, 50)?;
            ctx.show_effect(4131)?;
            ctx.wait(5940)?;
            ctx.say_npc_t(0, 131, "Recovered the heart of$R'Backpack Spirit Nekomata (Yamabuki)'!$R;", " ")?;
            ctx.say_npc_t(0, 131, "Big sis!$R;", "Nekomata (Anzu)")?;
            ctx.say_npc_t(
                0,
                131,
                "Anzu!?$R;$RHuh? ...Me...$R;$RWhy am I in a place like this......?$R;$R...Whoa! A sweat towel!?$R;",
                "Nekomata (Yamabuki)",
            )?;
            ctx.say_npc_t(0, 131, "(Phew...$RAs I thought, here she was... thank goodness.)$R;", " ")?;
            return set_c(ctx, Neko_06::GotYamabukiShard, true);
        }

        let in_quest = a_flag(ctx, Neko_04::QuestStarted)? && !a_flag(ctx, Neko_04::QuestDone)?;
        if in_quest && c_flag(ctx, Neko_04::ReportedBack)? && c_flag(ctx, Neko_04::Overweight)? {
            return bandana(ctx).await;
        }
        if in_quest
            && c_flag(ctx, Neko_04::ReturnedUnknownPart)?
            && !c_flag(ctx, Neko_04::ReportedBack)?
            && let Some(id) = pet(ctx)?
            && id == CAT_PET
        {
            return report_back(ctx).await;
        }
        if in_quest && c_flag(ctx, Neko_04::AskedAboutCulprit)? && !c_flag(ctx, Neko_04::ToldToFindRobot)? {
            return culprit(ctx).await;
        }
        let (handed, fame, level) =
            ctx.pc_mut(|pc| (pc.c_mask.test_flag(Neko_04::HandedMerchantDelivery), pc.fame(), pc.level()))?;
        if !a_flag(ctx, Neko_04::QuestStarted)?
            && (handed || (fame > 9 && level > 29))
            && let Some(id) = pet(ctx)?
            && id == CAT_PET
        {
            return delivery(ctx).await;
        }

        let (nd_done, degura_talk, degura_egg) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test(ND, NDFlags::DesperateMerchantDone as i32),
                pc.c_mask.test_flag(Degura::FirstTalk),
                pc.c_mask.test_flag(Degura::HasCrimsonDraguEgg),
            )
        })?;
        if nd_done && (ctx.count_item(BLUE_EGG)? >= 1 || ctx.count_item(RED_EGG)? >= 1) {
            if !degura_talk {
                ctx.say(
                    131,
                    "Oh?$RInterested in this little guy?$R;$PIt's called 'Fiery Walking Dragon'$RIt's a creature hatched from a mechanical-age egg$R;",
                )?;
                set_c(ctx, Degura::FirstTalk, true)?;
            }
            if !degura_egg {
                if ctx.count_item(BLUE_EGG)? >= 1 {
                    ctx.say(
                        131,
                        "Hmm... you also have a 'Fiery Walking Dragon Egg'?$R;$PYou have one too? Let me see$RHmm... the color seems a bit different$R;$RIs it a different breed...?$R;$PI hear monsters took most of the eggs$R;$RYou rescued this one somewhere, didn't you?$R;$PAh! Did you come here on purpose?$R;$RI brought lots of machines that can hatch those eggs$R;$PWhat...? You already knew?$RHow did you...?$R;$PYou're asking where to find the machines?$R;$RWell that... at the Tower of Light on Morgo Island... Oops!$R;I shouldn't have said that$RI'll say I don't know either!$R;",
                    )?;
                } else {
                    ctx.say(
                        131,
                        "Hmm...$RYou... know about Fiery Walking Dragons?$R;$PTheir eggs were apparently all taken by monsters$R;$RYou're back again?$R;$PHmm, is that so...$R;$RI brought lots of apples that can hatch those eggs$R;$P......?$RHow do you know?$R;$PWhat? Where did you find it?$R;$RWell of course, at the Tower of Light on Morgo Island... Oops!$R;I didn't say anything!$RI didn't say anything!$R;",
                    )?;
                }
                set_c(ctx, Degura::HasCrimsonDraguEgg, true)?;
            }
            if ctx.select(MACHINES, "", &["Give me one", "Nothing"]).await? == 1 {
                return hatch(ctx).await;
            }
            return Ok(());
        }
        ctx.say(
            131,
            "Honestly~~! So slow!$R;$RI need to pick up the Merchants' Guild folks at Battleship Island airport!$R;$PMy back has been hurting lately, I can't ride this little guy there!$R;",
        )
    })
}

/// The report after the unknown part went to the guild master: Yamabuki moves to the bandana.
async fn report_back(ctx: &mut ScriptCtx) -> ScriptResult {
    set_c(ctx, Neko_04::ReportedBack, true)?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Oh! After finding that part$Ryou delivered it to the guild master, huh?$R;$RGreat work! Thank you!$R;$PBut who exactly is the culprit?$R;$P...$R;$P...$R;$REver since Acropolis was built,$Rthe 5th floor of the Guild Palace has been a kind of extraterritorial zone$R;$PEven the Council has no right to interfere$R;$RCan't see, can't hear$R;$PBut...$RFinding activity coming from the Guild Palace mystery group's room$Ris a first in my experience$R;$R...I have a bad...feeling$R;",
    )?;
    ctx.say_npc_t(0, 131, "...Momoko!$R;", YAMABUKI)?;
    ctx.say_npc_t(0, 131, "Calling me? What is it?$RYou look pretty down$R;", MOMOKO)?;
    ctx.say_npc_t(0, 131, "I'm going back to the merchant uncle$R;", YAMABUKI)?;
    ctx.say_npc_t(0, 131, "What? Why?$RWhy so suddenly?$R;", MOMOKO)?;
    ctx.say_npc_t(
        0,
        131,
        "I get it, this person is your master, Momoko$R;$RAlthough... I can't put it into words,$Rit's wrong to think of him as belonging to anyone$R;$PI don't understand$Rthe affection you have for your master$R;",
        YAMABUKI,
    )?;
    ctx.say_npc_t(
        0,
        131,
        "Mmph...!$RWe finally got together and yet...$R;$RYou'll be lonely on your own,$Rwon't you stay with me...$R;$PThat's right!$R;$RI just met the tailor lady...$R...you saw big sis, right?$R;$PJust attach to the 'Tailor Lady's Bandana'$Rand it'll work!$RI also used this method$Rto follow my current master...$R;$R...What?$R;$POh my! You already got the 'Bandana'?$R;$RSeriously...Yamabuki...don't call her 'lady'...$R;",
        MOMOKO,
    )?;
    let (midori, ao) = (ctx.count_item(MIDORIKO)? >= 1, ctx.count_item(AOKO)? >= 1);
    if midori || ao {
        if midori {
            ctx.say_npc_t(0, 131, "I don't want to part...$R;", MIDORIKO_T)?;
        }
        if ao {
            ctx.say_npc_t(0, 131, "...I don't want to part either...$R;", AOKO_T)?;
        }
        ctx.say_npc_t(0, 131, SISTERS, YAMABUKI)?;
        ctx.say_npc_t(0, 131, "Yamabuki!!!$R;", MOMOKO)?;
    } else {
        ctx.say_npc_t(
            0,
            131,
            "\"...Momoko, thank you, I won't forget you\"$R;\"$REven if we part, we'll always be sisters\"$R;",
            YAMABUKI,
        )?;
        ctx.say_npc_t(0, 131, "Yamabuki!$R;", MOMOKO)?;
    }
    ctx.say_npc(0, 131, "Meow$R;")?;
    ctx.wait(1000)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(6000)?;
    ctx.say_npc(0, 131, "Received 'Cat Spirit (Yamabuki)'$R;")?;
    ctx.say_npc_t(0, 131, "...Oh my?! What's going on?$RYamabuki! You attached yourself here?$R;", MOMOKO)?;
    ctx.say_npc_t(0, 131, "I... what's happening?$R;", YAMABUKI)?;
    ctx.say_npc_t(
        0,
        131,
        "...How can this be happening?!$RThere's no 'Tailor Lady's Bandana'$RHow could it be...$R;",
        MOMOKO,
    )?;
    ctx.say_npc(MERCHANT, 131, "Oh my! The sweat towel I had in my pocket is gone?$R;")?;
    ctx.say_npc_t(0, 131, "'Sweat towel'...$R;", YAMABUKI)?;
    ctx.say_npc_t(0, 131, "Could it be...$R;", MOMOKO)?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Last time when I went to deliver something to the Upper City tailor shop$R;$RThe shopkeeper saw my face$Rand gave me a strange piece of cloth$R;$PShe also said something about a soul$R;$RI didn't know what it meant, so I just used it as a sweat towel$R;",
    )?;
    ctx.say_npc_t(0, 131, "Wow! Master!! Master!!!$R;$RQuick!! Quick!! Wash it!!!...$R;", YAMABUKI)?;
    let (midori, ao) = (ctx.count_item(MIDORIKO)? >= 1, ctx.count_item(AOKO)? >= 1);
    const YAMABUKI_COLOR: &str =
        "Haha! This is yamabuki color!!$RIt didn't turn yellow, it's yamabuki color!!$RIt's always been this color$R;";
    if midori && ao {
        ctx.say_npc_t(0, 131, "That bandana is really...$Ryellow...$R;", MIDORIKO_T)?;
        ctx.say_npc_t(0, 131, "Yamabuki...smells a little$R;", AOKO_T)?;
        ctx.say_npc_t(
            0,
            131,
            "Haha! This is yamabuki color!!$RIt didn't turn yellow, it's yamabuki color!!$RIt's always been this color$R;$RHaha...Master!! Quick!!! Wash it for me!!!...$R;",
            YAMABUKI,
        )?;
    } else if midori {
        ctx.say_npc_t(0, 131, "I think that bandana...$Rlooks a bit yellow...$R;", MIDORIKO_T)?;
        ctx.say_npc_t(0, 131, YAMABUKI_COLOR, YAMABUKI)?;
    } else if ao {
        ctx.say_npc_t(0, 131, "Yamabuki...smells a little$R;", AOKO_T)?;
        ctx.say_npc_t(0, 131, "Enough! Enough!$RMaster~~ can you wash it for me...$R;", YAMABUKI)?;
    }
    ctx.say_npc_t(
        0,
        131,
        "At the merchant uncle's place, you'd just be treated as a sweat towel?$R;$RStay with us$RFrom now on, we sisters can be together$R;$PPlease take care of us, Yamabuki$R;",
        MOMOKO,
    )?;
    ctx.say_npc(0, 131, "...This bandana$RConsider it the reward for running my errand...$R;")?;
    bandana(ctx).await
}

/// The merchant learns the briefcase was stolen and points to the guide robot.
async fn culprit(ctx: &mut ScriptCtx) -> ScriptResult {
    set_c(ctx, Neko_04::ToldToFindRobot, true)?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Wha! What?$R;$RWhat? Your luggage was stolen?$R;$POh my! What on earth happened??$R;$RThat was extremely important research material!!$R;$RYou idiot!! You messed it all up!!$R;",
    )?;
    ctx.say_npc_t(0, 131, "Hey!$RIsn't your mouth a little too rough?!$R;", YAMABUKI)?;
    if pet(ctx)? == Some(CAT_PET) {
        ctx.say_npc_t(0, 131, "Yamabuki!?!$R;", MOMOKO)?;
    }
    ctx.say_npc(
        MERCHANT,
        131,
        "Hmm? What did I just say?$R;$R...Mm, who exactly is it,$Rand why did they steal it...$R;$PHmm? What was inside?$R;$RWant to know?$R;$RIf you want to know, I can tell you$R;",
    )?;
    ctx.say_npc(
        MERCHANT,
        131,
        "...$R;\"$RThat thing,$Ris a mechanical part excavated from the$R'Tower of Light' on the southwest island of the Acronia continent\"$R;$PThe 'Tower of Light' was$Ra scientific research institute built in the late mechanical civilization era$R;$RApparently they were researching how to revive life$Rand preserve it$Ras well as developing eternal energy$R;$P...The mechanic who excavated that thing$Rwas just picking up useful parts as usual$R;$RProbably found it then$R;$PThat excavated item is$Rsomething I'd never seen in my life$R;$PThat's right$RThat part wasn't made with our ancestors'$Rmechanical-age technology$R;$RNor was it made during the Tedania ruling period$R;$PIt was made entirely with another kind of$Rhigh-tech technology!!$R;",
    )?;
    ctx.say_npc(
        MERCHANT,
        131,
        "There's no reason for that mechanic$Rto bring the part to me$R;$PI'm thinking through the guild, examine the part in detail,$Rand send this to the$RMechanical Master Smith of Acropolis$R;$P...Imagine,$Rthis part was$Rexcavated from a layer dating to the largest$Rwar disaster in our human history$R;$PIt might give us access to$Rwar information unknown to us$R;$P...!!$RIs someone trying to cover something up...??$R;$RHmm! There seems to be a huge secret behind this$R;",
    )?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Anyway, right now we just need to find the culprit$Rand recover that part$R;$PIf it happened in the Upper City,$Rthere's a good way to catch the culprit$R;$RAsk the guide robot of Acropolis$R;They can immediately store everything shown on their displays into memory$R;$PThe guide robot in front of the Guild Palace$Rshould have data showing the culprit's image$R;",
    )
}

/// The merchant hears the cat spirit and asks the PC to deliver his briefcase, which starts the quest.
async fn delivery(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(0, 131, "Meow$R;", "\"???\"")?;
    ctx.say_npc_t(0, 131, "...!?$RMeow...!?$R;", "\"Cat Spirit\"")?;
    ctx.say_npc(
        MERCHANT,
        131,
        "What?$R;$RAnother cry coming from somewhere$R;$PThat crying I've been hearing a lot lately$Ris coming from behind me again$R;$RI thought it was just my imagination$RDid you hear it too?$R;",
    )?;
    match ctx.select("The cry...", "", &["I heard it", "Maybe you misheard"]).await? {
        1 => {}
        2 => return ctx.say_npc(MERCHANT, 131, "Really?$R;$ROh, must be old age$R;"),
        _ => return Ok(()),
    }
    ctx.say_npc(
        MERCHANT,
        131,
        "Really? So that's how it is!$R;$RLast time I went out to do business,$RI thought it was annoying,$Rturns out I wasn't the only one who heard it$R;$PAs long as it doesn't affect business, it doesn't matter$R;",
    )?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Ah, that's right!!$R;$RPerfect timing, sorry to bother you,$Rcould I ask you a favor?$R;$PPlease deliver an item to the Merchants' Guild$Ron the 4th floor of the Guild Palace in Acropolis$R;$POriginally I should deliver it myself$Rbut I can't leave this place$R;$RHow about it? Can you deliver it for me?$R;",
    )?;
    match ctx.select("What to do?", "", &["Deliver it for him", "Don't go"]).await? {
        1 => {}
        2 => {
            ctx.say_npc(MERCHANT, 131, "Then nothing can be done$R;")?;
            return ctx.say_npc_t(0, 131, "Meow...$R;", "\"???\"");
        }
        _ => return Ok(()),
    }
    ctx.say_npc(MERCHANT, 131, "Really? Thanks!$R;$RHere's what to deliver$RIt's a bit heavy, be careful$R;")?;
    if !ctx.check_inventory(BRIEFCASE, 1)? {
        return ctx.say_npc(
            MERCHANT,
            131,
            "What's going on! Your luggage seems too full$R;Reduce your luggage, then come back$R;",
        );
    }
    // security: the quest start is checked again after the menus, so the briefcase goes out once per quest
    if a_flag(ctx, Neko_04::QuestStarted)? {
        return Ok(());
    }
    // gift: quest delivery item, once, guarded by `Neko_04::QuestStarted`
    ctx.give_item(BRIEFCASE, 1, 0, 0)?;
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Neko_04::GotMerchantDelivery, true);
        pc.a_mask.set_flag(Neko_04::QuestStarted, true);
    })?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_npc(0, 131, "Received 'Merchant's Entrusted Briefcase'$R;")?;
    ctx.say_npc(
        MERCHANT,
        131,
        "Take this to the Guild Master$Rin the Acropolis Guild Palace$R;$PInside the briefcase is hidden$Ra secret that could change the future of mankind$R;Don't peek inside!$ROf course it's not that I don't trust you$R;",
    )?;
    ctx.say_npc(0, 131, "...?$R;")?;
    ctx.say_npc_t(0, 131, "Meow$R;", "\"???\"")?;
    ctx.say_npc_t(0, 131, "Yamabuki?$R;", MOMOKO)?;
    ctx.say_npc_t(0, 131, "This person seems to have business talent$R;Alright! I've drooled on him$R;", "\"??\"")?;
    ctx.say_npc_t(0, 131, "Could it be?! Yamabuki?!$R;$RYou're Yamabuki, right? Right?$R;", MOMOKO)?;
    ctx.say_npc_t(
        0,
        131,
        "It's Momoko!$R;$RIt's been a while$RHow have you been?$R;$PJust as you can see$RThis person is now my master$R;$RPlease take care of me from now on~$R;",
        YAMABUKI,
    )?;
    ctx.say_npc_t(0, 131, "\"Wha? What!!$RWait, wait a minute!\"$R;$RI found this person first!!$R;", MOMOKO)?;
    ctx.say_npc_t(
        0,
        131,
        "Oh... is that so? Good work!!$R;$RFrom now on I'll take care of him personally$RDon't worry about him$R;",
        YAMABUKI,
    )?;
    ctx.say_npc_t(0, 131, "What? What kind of talk!!$R;Why should I yield to you?!$R;", MOMOKO)?;
    let merchant_job = ctx.pc_mut(|pc| pc.job.0 > 110 && pc.job.0 < 116)?;
    if !merchant_job {
        ctx.say_npc_t(
            0,
            131,
            "And!$RThis person isn't a merchant!$R;$RWhy randomly designate someone as a merchant?!!$R;",
            MOMOKO,
        )?;
    }
    if ctx.count_item(MIDORIKO)? >= 1 {
        ctx.say_npc_t(0, 131, "...Ah$R...A...A place for me too...$R;", MIDORIKO_T)?;
        ctx.say_npc_t(0, 131, "Midori, quiet!$R;$RMidori, you're being too noisy!$R;", "\"Cat Spirit (Momoko)")?;
        ctx.say_npc_t(0, 131, TOO_EXCITED, MOMOKO)?;
    } else if ctx.count_item(AOKO)? >= 1 {
        ctx.say_npc_t(0, 131, "Um...$RThe master...is mine...$R;", AOKO_T)?;
        ctx.say_npc_t(0, 131, "Ao, quiet!$R;$RAo is so noisy!$R;", "\"Cat Spirit (Momoko)")?;
        ctx.say_npc_t(0, 131, TOO_EXCITED, MOMOKO)?;
    }
    ctx.say_npc(
        MERCHANT,
        131,
        "...?$R;$RWhat's that sound?$RSeems like an annoying cry coming from your direction$R;$RAm I hearing things?$R;",
    )?;
    ctx.say_npc(0, 131, "Meow!! Meow meow meow meow!!$R;$RMeow!! Meow meow meow meow! Meow meow meow!$R;")?;
    ctx.say_npc(0, 131, "...More annoying than usual today...$R;$RSeems like a bad omen!$R;")
}

/// Trades one egg for its hatched walking dragon.
async fn hatch_egg(ctx: &mut ScriptCtx, egg: u32, dragon: u32, lost: &str, got: &str) -> ScriptResult {
    // security: the egg is traded for the dragon in one step after the last menu; no egg, no dragon
    if !ctx.exchange(&[(egg, 1)], &[(dragon, 1)])? {
        return Ok(());
    }
    ctx.say(131, lost)?;
    ctx.say(131, got)?;
    ctx.say(131, TAKE_CARE)
}

const LOST_RED: &str = "Lost 'Fiery Walking Dragon's Egg'!$R;";
const GOT_RED: &str = "Received 'Fiery Walking Dragon'!$R;";
const LOST_BLUE: &str = "Lost 'Blue Walking Dragon's Egg'!$R;";
const GOT_BLUE: &str = "Received 'Blue Walking Dragon'!$R;";

/// The egg hatching offer.
async fn hatch(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(
        131,
        "!?$RYou want to hatch the egg?$R;$RWe have the hatching machine... but$R;$POnce hatched, in the blink of an eye$Rit'll grow this big$R;$RIt'll happily follow people around$RBut once you hatch it,$Ryou'll have responsibilities and duties$R;$PYou'll have to raise it like your own child,$Runderstand?$R;",
    )?;
    if ctx.select(MACHINES, "", &["Give me one", "Nothing"]).await? != 1 {
        return Ok(());
    }
    ctx.say(
        131,
        "...Alright$R;$RTo hatch an egg$Ryou need this hatching machine$R;$PThis machine is an ancient artifact, super hard to control$RAnyway, hand over the egg first$R;",
    )?;
    if !ctx.check_inventory(FIERY_DRAGON, 1)? {
        return ctx.say(131, "Looks like you have a lot of items$R;$RReduce them a bit and come back$R;");
    }
    let blue = ctx.count_item(BLUE_EGG)? >= 1;
    if blue && ctx.count_item(RED_EGG)? >= 1 {
        ctx.say(131, "...?? You have both kinds of eggs$R;$RWhich color egg do you want to hatch?$R;")?;
        return match ctx.select("Which egg do you want to hatch?", "", &["Red", "Blue", "Never mind"]).await? {
            1 => hatch_egg(ctx, RED_EGG, FIERY_DRAGON, LOST_RED, GOT_RED).await,
            2 => hatch_egg(ctx, BLUE_EGG, BLUE_DRAGON, LOST_BLUE, GOT_BLUE).await,
            _ => Ok(()),
        };
    }
    if blue {
        return hatch_egg(ctx, BLUE_EGG, BLUE_DRAGON, LOST_BLUE, GOT_BLUE).await;
    }
    hatch_egg(ctx, RED_EGG, FIERY_DRAGON, LOST_RED, GOT_RED).await
}

// ---- Battleship Island: Wind Spirit (11000110) ------------------------------------------------------------------

const CRYSTAL: u32 = 10014300;
const TOPAZ: u32 = 60091051;
const HUNTER_BOW: u32 = 10012000;
const WIND_BOW: u32 = 60091055;
const WIND_STONE: u32 = 10011207;
const WOODEN_ARROW: u32 = 10026400;
const WIND_ARROW: u32 = 10026507;
/// The wind spirit's first-talk record lives under this mask key.
const JJD: &str = "JJD";
const MISUNDERSTOOD: &str = "Oh dear... I misunderstood you$R;";

/// Wind Spirit (11000110), Battleship Island (map 10035000): crystal infusion, Elementalist blessing, wind bow and wind
/// arrow trades.
pub const WIND_SPIRIT: EventDef = event_def(11000110, "Script.M10035000.S11000110", EventKind::Npc, wind_spirit);

fn wind_spirit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (crystal, talked, prayed, job_started) = ctx.pc_mut(|pc| {
            let c = |f| pc.c_mask.test_flag(f);
            (
                [
                    c(Crystal::StartedCollecting),
                    c(Crystal::MetWindSpirit),
                    c(Crystal::MetLightSpirit),
                    c(Crystal::MetDarkSpirit),
                    c(Crystal::MetFireSpirit),
                    c(Crystal::MetEarthSpirit),
                    c(Crystal::MetWaterSpirit),
                ],
                pc.c_mask.test(JJD, JJDFlags::WindSpiritFirstTalk as i32),
                pc.c_mask.test_flag(Job2X_06::PrayedWindSpirit),
                pc.c_mask.test_flag(Job2X_06::JobChangeStarted),
            )
        })?;
        let [started, met_wind, others @ ..] = crystal;
        if started && !met_wind && ctx.count_item(CRYSTAL)? >= 1 {
            if !others.contains(&true) && ctx.count_item(CRYSTAL)? >= 1 {
                set_c(ctx, Crystal::MetWindSpirit, true)?;
                ctx.say(
                    131,
                    "Hello$R;$RI'm Phil! The Wind Spirit$R;$RWhat's the matter?$R;$P...$R;What? Infuse the 'Crystal' with power?$R;$RNot sure what it is,$R;but if there's anything I can do, I'll surely help you$R;$PThen~ let's begin$R;",
                )?;
                ctx.play_sound(3120, false, 100, 50)?;
                ctx.show_effect(4033)?;
                return ctx.say(
                    131,
                    "Power has been infused into the 'Crystal'$R;...?$R;Adding more power$R;is no longer possible$R;",
                );
            }
            return ctx.say(
                131,
                "Hello$R;$RMy name is Phil! The Divine Wind Spirit$R;$RWhat's the matter?$R;$P...$R;Infuse power into the 'Crystal'?$R;$R...?$R;Another spirit's power has already been infused$R;$PThe crystal cannot accept my power right now$R;",
            );
        }

        if !talked {
            ctx.say(131, "Hello$R;$RI'm Phil! The Wind Spirit$R;$RIs there something you need?$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_value(JJD, JJDFlags::WindSpiritFirstTalk as i32, true))?;
        } else {
            ctx.say(131, "Hello$R;What can I do for you?$R;")?;
        }
        if prayed {
            return ctx.say(131, "Goodbye$R;");
        }
        if job_started {
            set_c(ctx, Job2X_06::PrayedWindSpirit, true)?;
            ctx.say(
                131,
                "You're really a strange visitor$R;$PElementalist is a$R;tiring profession, please do your best$R;$PMay you be protected by the Divine Wind$R;",
            )?;
            return ctx.show_effect(4033);
        }

        if ctx.count_item(TOPAZ)? >= 1 && ctx.count_item(HUNTER_BOW)? >= 1 {
            ctx.say(
                131,
                "Ah, a 'Square Topaz', huh$R;Trade the square topaz$R;to infuse wind power$R;into the 'Hunter's War Bow'?$R;",
            )?;
            match ctx.select("What to do?", "", &["Ask him to infuse wind power", "Give up"]).await? {
                1 => {
                    if !ctx.check_inventory(WIND_BOW, 1)? {
                        return ctx.say(
                            131,
                            "Your luggage is too full, can't give it to you$R;Reduce your luggage and come back$R;",
                        );
                    }
                    ctx.play_sound(3068, false, 100, 50)?;
                    ctx.wait(2000)?;
                    // security: the topaz and the bow are traded for the wind bow in one step after the menu
                    if !ctx.exchange(&[(TOPAZ, 1), (HUNTER_BOW, 1)], &[(WIND_BOW, 1)])? {
                        return Ok(());
                    }
                    ctx.say(131, "Received 'Hunter's War Bow (Wind)'$R;")?;
                    ctx.say(131, "Handed over 'Square Topaz'$R;Thanks so much$R;Please come again!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
            return Ok(());
        }
        if ctx.count_item(WIND_STONE)? >= 1 && ctx.count_item(WOODEN_ARROW)? >= 1 {
            ctx.say(
                131,
                "Ah! $R'Wind Summoning Stone'$R;$RHehe! Want to use the summoning stone$R;to infuse wind power into 'Wooden Arrows'?$R;",
            )?;
            match ctx.select("What to do?", "", &["Infuse wind power", "Give up"]).await? {
                1 => {
                    ctx.play_sound(3068, false, 100, 50)?;
                    ctx.wait(2000)?;
                    let arrows = u16::try_from(ctx.count_item(WOODEN_ARROW)?).unwrap_or(0);
                    if arrows > 200 {
                        if !ctx.check_inventory(WIND_ARROW, 200)? {
                            return ctx.say(
                                131,
                                "Your luggage is too full, can't give it to you$R;Reduce your items and come back$R;",
                            );
                        }
                        // security: the stone and 200 arrows are traded for 200 wind arrows in one step
                        if !ctx.exchange(&[(WIND_STONE, 1), (WOODEN_ARROW, 200)], &[(WIND_ARROW, 200)])? {
                            return Ok(());
                        }
                        ctx.say(131, "'Wooden Arrows' became 'Wind Arrows'$R;")?;
                        return ctx.say(
                            131,
                            "Ahh... so tired$R;$RThat's it for today?$R;If you want to keep making them$R;bring more Wind Summoning Stones!$R;",
                        );
                    }
                    // security: the stone and the first stack of arrows are traded in one step, and nothing changes
                    // when the stone or the arrows are gone or the wind arrows do not fit
                    if !ctx.exchange(&[(WIND_STONE, 1), (WOODEN_ARROW, arrows)], &[(WIND_ARROW, arrows)])? {
                        return Ok(());
                    }
                    ctx.say(131, "'Wooden Arrows' became 'Wind Arrows'$R;")?;
                    ctx.say(131, "Thanks for the 'Wind Summoning Stone'$R;Please come again!$R;")?;
                }
                2 => ctx.say(131, MISUNDERSTOOD)?,
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "...?$R;There's nothing here$R;")
    })
}

// ---- Baobab Forest: Forest Guild Member (11001259) --------------------------------------------------------------

const INN_FEE: i64 = 360;

/// Forest Guild Member (11001259), Baobab Forest (map 10059100): a paid rest that warps into the lodge.
pub const FOREST_GUILD_MEMBER: EventDef =
    event_def(11001259, "Script.M10059100.S11001259", EventKind::Npc, forest_guild_member);

fn forest_guild_member(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Ah!$RTired, aren't you?")?;
        if ctx.select("Come in and rest a bit", "", &["Sure! Sounds good", "No thanks"]).await? != 1 {
            return Ok(());
        }
        let paid = ctx.pc_mut(|pc| {
            let ok = pc.gold() >= INN_FEE;
            if ok {
                pc.set_gold(pc.gold() - INN_FEE);
            }
            ok
        })?;
        if !paid {
            return ctx.say(131, "Not enough gold.");
        }
        ctx.say_npc_t(0, 131, "Paid 360G.", " ")?;
        ctx.fade(1, 0)?;
        ctx.wait(3000)?;
        ctx.warp(10059101, 233, 35)
    })
}

// ---- Capture Field: Capture Receptionist (11002463) -------------------------------------------------------------

const RECEPTIONIST: u32 = 11002463;
const DETECTION: [&str; 3] = ["ScoutRed", "ScoutYellow", "ScoutBlue"];
const SKILL: [&str; 3] = ["Attack", "Heal", "Support"];
const MOVEMENT: [&str; 2] = ["Follow", "Waypoint"];

/// Capture Receptionist (11002463), Capture Field (map 10099000): sets up the partner's unit instructions.
pub const CAPTURE_RECEPTIONIST: EventDef =
    event_def(RECEPTIONIST, "Script.M10099000.S11002463", EventKind::Npc, capture_receptionist);

fn capture_receptionist(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (partner, capture) = ctx.pc_mut(|pc| (pc.partner, pc.is_in_capture_mode))?;
        if partner.is_none() {
            return ctx.say_npc(
                RECEPTIONIST,
                131,
                "You don't have a partner active.$R;Please equip your partner first.$R;",
            );
        }
        if capture {
            return ctx.say_npc(
                RECEPTIONIST,
                131,
                "Your partner is already deployed as a Unit.$R;Clear the capture to deactivate unit mode.$R;",
            );
        }
        ctx.say_npc(
            RECEPTIONIST,
            131,
            "Welcome to the Capture Field!$R;Your partner will fight as a Unit NPC alongside you.$R;$RConfigure your partner's instructions first.$R;",
        )?;
        let (mut det, mut skl, mut mov) = (0usize, 0usize, 0usize);
        loop {
            let opts = [
                format!("Detection: {}", DETECTION[det]),
                format!("Skill: {}", SKILL[skl]),
                format!("Movement: {}", MOVEMENT[mov]),
                "Deploy Unit!".to_owned(),
                "Cancel".to_owned(),
            ];
            let opts: Vec<&str> = opts.iter().map(String::as_str).collect();
            match ctx.select("Unit Instructions", "", &opts).await? {
                1 => {
                    let opts = [
                        "Scout Red - actively seek enemies",
                        "Scout Yellow - retaliate when attacked",
                        "Scout Blue - never attack, just follow",
                    ];
                    let n = ctx.select("Detection Mode", "", &opts).await?;
                    if (1..=3).contains(&n) {
                        det = usize::from(n - 1);
                    }
                }
                2 => {
                    let opts = [
                        "Attack - use attack skills on enemies",
                        "Heal - cast healing on low-HP allies",
                        "Support - cast buffs on party members",
                    ];
                    let n = ctx.select("Skill Mode", "", &opts).await?;
                    if (1..=3).contains(&n) {
                        skl = usize::from(n - 1);
                    }
                }
                3 => {
                    let opts = ["Follow - follow master", "Waypoint - go to designated spot"];
                    let n = ctx.select("Movement Mode", "", &opts).await?;
                    if (1..=2).contains(&n) {
                        mov = usize::from(n - 1);
                    }
                }
                4 => {
                    // the partner may be gone after the menus; the talk then ends
                    let unit = ctx.with(|w, h| {
                        let key = w.pc(h.pc).ok()?.partner?;
                        let p = w.actor(key).ok()?.as_partner()?;
                        // tier 3 from rank 8, 2 when reborn, else 1; at most 30
                        let tier = if p.rank >= 8 { 3.0 } else if p.rebirth { 2.0 } else { 1.0 };
                        let lv = (tier * 10.0 + f32::from(p.reliability) * 0.5 + f32::from(p.rank)).min(30.0) as u8;
                        Some((p.name.clone(), lv))
                    })?;
                    let Some((name, lv)) = unit else { return Ok(()) };
                    ctx.say_npc(
                        RECEPTIONIST,
                        131,
                        &format!(
                            "Deploying {name} as Unit Lv{lv}!$R;Detection: {} / Skill: {} / Movement: {}$R;Good luck, adventurer!$R;",
                            DETECTION[det], SKILL[skl], MOVEMENT[mov]
                        ),
                    )?;
                    ctx.send_partner_as_unit()?;
                    return Ok(());
                }
                _ => return Ok(()),
            }
        }
    })
}

// ---- Continental Cave basement 4 ---------------------------------------------------------------------------------------

const SMIF: &str = "Blacksmith Smif";
const CURSED: &str = "My armor is cursed.$R;My apprentice$R;might be able to do something about it.$R;$PThe apprentice's name is...the apprentice blacksmith$R;......A, Aks?$R;Arts......?$R;$RNo good. I can't remember......$R;";

/// Blacksmith Smith (11001350), Continental Cave basement 4 (map 20003000): cursed armor shops from level 85.
pub const BLACKSMITH_SMITH: EventDef =
    event_def(11001350, "Script.M20003000.S11001350", EventKind::Npc, blacksmith_smith);

fn blacksmith_smith(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.level())? >= 85 {
            if !c_flag(ctx, Lv85Clothes::QuestStarted)? {
                set_c(ctx, Lv85Clothes::QuestStarted, true)?;
                ctx.say_t(
                    111,
                    "I'm Smif......$R;$RWhen I was alive$R;I was a skilled blacksmith......$R;$PEven living humans are fine.$R;Buy my armor......$R;",
                    SMIF,
                )?;
            }
            let opts = ["Don't buy", "Look at men's clothes", "Look at women's clothes"];
            let shop = match ctx.select("......", "", &opts).await? {
                2 => Some(260),
                3 => Some(261),
                _ => None,
            };
            if let Some(shop) = shop {
                ctx.open_shop_buy(shop).await?;
                ctx.say_t(111, CURSED, SMIF)?;
            }
        }
        ctx.say_t(111, "......$R;", SMIF)
    })
}

/// Jasmine (11000103), Continental Cave basement 4 (map 20003000): cave talk.
pub const JASMINE: EventDef = event_def(11000103, "Script.M20003000.S11000103", EventKind::Npc, jasmine);

fn jasmine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // the draw range holds only 1, so the second line never shows
        match ctx.random(1, 1)? {
            1 => ctx.say(
                131,
                "Below the 'Continental Cave'$R;I hear there's a hidden underground space$R;I'd like to go see it too$R;",
            ),
            2 => ctx.say(
                131,
                "I'm already tired of$R;the monsters here$R;Aren't there any stronger$R;monsters?$R;",
            ),
            _ => Ok(()),
        }
    })
}

/// Living Zombie (11001351), Continental Cave basement 4 (map 20003000): leads a level 85 PC deeper into the cave.
pub const LIVING_ZOMBIE: EventDef = event_def(11001351, "Script.M20003000.S11001351", EventKind::Npc, living_zombie);

fn living_zombie(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Gihihihihihi.$R;You, follow me......$R;", "Living Dead")?;
        if ctx.pc_mut(|pc| pc.level())? >= 85 && ctx.select("......", "", &["Flee", "Follow"]).await? == 2 {
            ctx.warp(20003000, 82, 23)?;
        }
        Ok(())
    })
}

// ---- Continental Cave basement 5 ---------------------------------------------------------------------------------------

/// Signpost (12002029), Continental Cave basement 5 (map 20004000): a hot pot recipe on the back.
pub const SIGNPOST_B5F: EventDef = event_def(12002029, "Script.M20004000.S12002029", EventKind::Npc, signpost_b5f);

fn signpost_b5f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc(0, 131, "Hehehe$R;$RInside here is the world of fish!$R;It's a secret…a secret…$R;")?;
        if ctx.select("What's written on the back…", "", &["Take a look!", "Don't look!"]).await? == 1 {
            ctx.say_npc(
                0,
                131,
                "When forming a party!!!$R;This dish is the most fitting$R;$PPut your favorite ingredients$R;in the pot and cook them$R;$P'Meat Bun', 'Boiled Egg'$R;'Dried Apple', 'Strange Mushroom', etc.$R;$PIf it works out, it's delicious$R;If it fails……$R;",
            )?;
        }
        Ok(())
    })
}

// ---- Demon's Rock Bed -------------------------------------------------------------------------------------------

/// Aion City Guard (11000547), Demon's Rock Bed (map 10061000): volcano road warning.
pub const AION_CITY_GUARD_ROAD: EventDef =
    event_def(11000547, "Script.M10061000.S11000547", EventKind::Npc, aion_city_guard_road);

fn aion_city_guard_road(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Follow this road$R and you'll reach the volcanic area$R;The monsters here are quite fierce$R;$RDon't push yourself too hard$R;",
        )
    })
}

/// Aion City Guard (11000548), Demon's Rock Bed (map 10061000): points south to Iron Saus.
pub const AION_CITY_GUARD_SOUTH: EventDef =
    event_def(11000548, "Script.M10061000.S11000548", EventKind::Npc, aion_city_guard_south);

fn aion_city_guard_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "South of this road$R;is Iron Saus city$R;$RBe careful out there$R;") })
}

/// Beware Volcanic Coal! (12002054), Demon's Rock Bed (map 10061000): volcanic ash sign.
pub const VOLCANIC_COAL_SIGN: EventDef =
    event_def(12002054, "Script.M10061000.S12002054", EventKind::Npc, volcanic_coal_sign);

fn volcanic_coal_sign(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Watch out for volcanic ash from here on!$R;") })
}

/// Bochian (11000549), Demon's Rock Bed (map 10061000): road talk toward the iron volcano.
pub const BOCHIAN: EventDef = event_def(11000549, "Script.M10061000.S11000549", EventKind::Npc, bochian);

fn bochian(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "You finally made it all the way here!$R;$PFrom here on, it gets more dangerous$R;Pass through here and you'll see the iron volcano$R;That means you've reached Iron Saus city$R;$RAnd watch out for volcanic ash!$R;",
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    THIEF_GUILD_MEMBER,
    VETERAN_MERCHANT,
    WIND_SPIRIT,
    FOREST_GUILD_MEMBER,
    CAPTURE_RECEPTIONIST,
    BLACKSMITH_SMITH,
    JASMINE,
    LIVING_ZOMBIE,
    SIGNPOST_B5F,
    AION_CITY_GUARD_ROAD,
    AION_CITY_GUARD_SOUTH,
    VOLCANIC_COAL_SIGN,
    BOCHIAN,
];
