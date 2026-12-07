//! Katy quest series: the robots and Riro in the Acropolis City Underground Room, the Merchant Guild robbery and the
//! suspicious boy of the Yamabuki part, plus two main story scenes (the Island of the Tower Reaching the Heavens and
//! the Rajomon Corridor).

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, pos_x8to16, pos_y8to16};
use lumeris_db::item::{EquipSlot, SearchType};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Emojie_01, Neko_03, Neko_04, saga8_01};

/// Whether the PC wears the item `id` as pet.
fn wears_pet(ctx: &mut ScriptCtx, id: u32) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).is_some_and(|i| i.id == id))
}

// ---- Acropolis City Underground Room (50008000): robots and Riro ----------------------------------------------------

const MOMOKO_PET: u32 = 10017900;
const RYOKUKO_PET: u32 = 10017902;
const AIKO_PET: u32 = 10017903;
const YAMABUKI_PET: u32 = 10017905;
const TOWER_ROBOTS: &str = "What? Aren't these the robots from the Tower of Light?$R;";
const LOWER_CITY: &str = "Why would there be such things$Rin the Acropolis lower city?......$R;";
const SCARY: &str = "Somehow this is a bit scary......$R;";

/// Mechanical Fox (11001109), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots once.
pub const MECHANICAL_FOX_1: EventDef = event_def(11001109, "Script.M50008000.S11001109", EventKind::Npc, robot);

/// Mechanical Fox (11001110), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots once.
pub const MECHANICAL_FOX_2: EventDef = event_def(11001110, "Script.M50008000.S11001110", EventKind::Npc, robot);

/// Mechanical Hound (11001111), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots
/// once.
pub const MECHANICAL_HOUND_1: EventDef = event_def(11001111, "Script.M50008000.S11001111", EventKind::Npc, robot);

/// Mechanical Hound (11001112), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots
/// once.
pub const MECHANICAL_HOUND_2: EventDef = event_def(11001112, "Script.M50008000.S11001112", EventKind::Npc, robot);

/// Gigant (11001113), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots once.
pub const GIGANT_1: EventDef = event_def(11001113, "Script.M50008000.S11001113", EventKind::Npc, robot);

/// Gigant (11001114), Acropolis City Underground Room (map 50008000): the cat spirits react to the robots once.
pub const GIGANT_2: EventDef = event_def(11001114, "Script.M50008000.S11001114", EventKind::Npc, robot);

/// The first robot seen sets the found flag; each cat spirit worn or carried comments on it.
fn robot(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(111, "......$R;")?;
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Neko_03::FoundRobot))? {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::FoundRobot, true))?;
        for (pet, msg, title) in [
            (YAMABUKI_PET, TOWER_ROBOTS, "Cat Spirit (Yamabuki)"),
            (MOMOKO_PET, LOWER_CITY, "Cat Spirit (Momoko)"),
            (RYOKUKO_PET, "......$R;", "Cat Spirit (Ryokuko)"),
        ] {
            if wears_pet(ctx, pet)? {
                ctx.say_npc_t(0, 111, msg, title)?;
            }
            if ctx.count_item(pet)? >= 1 {
                ctx.say_npc_t(0, 111, msg, title)?;
            }
        }
        if wears_pet(ctx, AIKO_PET)? || ctx.count_item(AIKO_PET)? >= 1 {
            ctx.say_npc_t(0, 111, SCARY, "Cat Spirit (Aiko)")?;
        }
        Ok(())
    })
}

const RIRO: u32 = 11001084;
/// Giant Mechanical Transistor
const TRANSISTOR: u32 = 10023509;

/// Riro (11001084), Acropolis City Underground Room (map 50008000): leaves with the PC once the barrier is broken.
pub const RIRO_EVENT: EventDef = event_def(RIRO, "Script.M50008000.S11001084", EventKind::Npc, riro);

fn riro(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_03::*;
        let (started, done, found, used, left, female) = ctx.pc_mut(|pc| {
            (
                pc.a_mask.test_flag(SumirekoQuestStarted),
                pc.a_mask.test_flag(SumirekoQuestDone),
                pc.c_mask.test_flag(FoundRiro),
                pc.c_mask.test_flag(UsedTransistor),
                pc.c_mask.test_flag(LeftWithRiro),
                pc.gender == PcGender::Female,
            )
        })?;
        if started && !done && found && !used && ctx.count_item(TRANSISTOR)? >= 1 {
            return ctx.say_npc(
                RIRO,
                131,
                "It's all taken care of...!?$R;$RWow! Amazing!$R;$P......Can we escape through the door?$R;",
            );
        }
        if started && !done && used && !left {
            ctx.say_npc(RIRO, 131, if female { "Sister...$R;" } else { "Brother...$R;" })?;
            ctx.say_npc(
                0,
                131,
                "Hurry, take Riro and escape!$R;$RAlthough Martha and Gaddo will be worried...$R;",
            )?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(LeftWithRiro, true))?;
            // the barrier usually uses the transistors up already: take what is left of the first stack, up to 10
            let held = ctx.pc_mut(|pc| {
                pc.inventory
                    .get_item_by(TRANSISTOR, SearchType::ItemId)
                    .map_or(0, |i| i.stack)
            })?;
            if held > 0 {
                ctx.take_item(TRANSISTOR, held.min(10))?;
            }
            return ctx.warp(30102001, 5, 7);
        }
        if female {
            return ctx.say_npc(RIRO, 131, "...Sister...!$RThis place is so scary...!$R;");
        }
        ctx.say_npc(RIRO, 131, "...Brother...!$RThis place is so scary...!$R;")
    })
}

// ---- Merchant Guild (50002000): the robbery at the Guild Palace ----------------------------------------------------

const RULAN: u32 = 11000877;
const EAST_KNIGHT: u32 = 11000878;
const WEST_KNIGHT: u32 = 11000879;
const SOUTH_KNIGHT: u32 = 11000880;
const NORTH_KNIGHT: u32 = 11000881;
const GUIDE: u32 = 11000882;
const STEWARD: u32 = 11000885;
const RULAN_IDLE: &str = "In peaceful upper Acropolis$Rsuch a thing actually happened$R;";
const GUIDE_IDLE: &str = "How could something like this happen...$R;";

/// Reads the Yamabuki robbery state: (quest started, quest done, the PC's step flags).
fn robbery(ctx: &mut ScriptCtx) -> Result<(bool, bool, impl Fn(Neko_04) -> bool + use<>), ScriptError> {
    let (a, c) = ctx.pc_mut(|pc| (pc.a_mask.clone(), pc.c_mask.clone()))?;
    Ok((
        a.test_flag(Neko_04::QuestStarted),
        a.test_flag(Neko_04::QuestDone),
        move |f| c.test_flag(f),
    ))
}

/// Rulan (11000877), Merchant Guild (map 50002000): tells of the attack and questions the PC about the culprit.
pub const RULAN_EVENT: EventDef = event_def(RULAN, "Script.M50002000.S11000877", EventKind::Npc, rulan);

fn rulan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_04::*;
        let (started, done, c) = robbery(ctx)?;
        if !c(HandedMerchantDelivery) {
            return ctx.say_npc(RULAN, 131, RULAN_IDLE);
        }
        if started && !done && c(ToldOfAttack) && c(TalkedToGuide) && !c(AskedAboutCulprit) {
            if started && !done && c(HandedMerchantDelivery) && !c(GotMerchantDelivery) {
                return Ok(());
            }
            if started && !done && c(GotMerchantDelivery) && !c(ToldOfAttack) {
                return Ok(());
            }
            ctx.pc_mut(|pc| pc.c_mask.set_flag(AskedAboutCulprit, true))?;
            ctx.say_npc(RULAN, 131, "Let me ask you again$RDid you really not see the criminal?$R;$R...$RUnderstood$R;$RForgive my earlier rudeness, I'll let you go now, you're free$R;$PHybrid City Knights members!$R;$RThe criminal might$Rstill be somewhere in upper Acropolis$RI suggest temporarily sealing off entry and exit to the upper city$R;")?;
            ctx.say_npc(WEST_KNIGHT, 131, "What?$R;Then whose responsibility is that?$R;")?;
            ctx.say_npc(
                RULAN,
                131,
                "Responsibility?$R;$RIsn't maintaining the security$Rof Acropolis our responsibility?!$R;",
            )?;
            ctx.say_npc(
                0,
                131,
                "Meow! Meow!! Meow meow meow!$R;$RMeow! Meow!! Meow meow meow!$R;",
            )?;
            return ctx.say_npc(
                0,
                131,
                "...The cat is crying again...$R;$R!!...Could it be... they know the cat spirit is the criminal$R;",
            );
        }
        if !started || done || (c(AskedAboutCulprit) && !c(ToldToFindRobot)) {
            return ctx.say_npc(RULAN, 131, RULAN_IDLE);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(ToldOfAttack, true))?;
        ctx.say_npc(RULAN, 131, "I came to my senses$R;$RI was attacked by someone, and passed out here$R;$RThe Merchant Manager fainted with me too$R;$PAnyway... fortunately it's not very serious$R;$RThough I don't know why I was attacked$RI wonder if anything was lost?$R;")?;
        ctx.say_npc(0, 131, "...!!$R;Where's the porcelain box?$R;")?;
        ctx.say_npc(RULAN, 131, "Oh no! It seems it was stolen$R;$RPorcelain box? Just that?$RWhat was inside?$R;$PYou don't know?...$RAh... it was something entrusted$R;")?;
        ctx.say_npc(RULAN, 131, "In this peaceful upper Acropolis...$R;$RI can hardly believe a robbery$Rhappened at the Guild Palace in the$Rcenter of Acropolis$R;$PLost an important item, what a pity$R;$RBefore investigating the scene, please stay here$R;")
    })
}

/// Mixed Castle Knight East Member (11000878), Merchant Guild (map 50002000): guards the crime scene.
pub const EAST_KNIGHT_EVENT: EventDef =
    event_def(EAST_KNIGHT, "Script.M50002000.S11000878", EventKind::Npc, east_knight);

/// Mixed Castle Knight West Member (11000879), Merchant Guild (map 50002000): guards the crime scene.
pub const WEST_KNIGHT_EVENT: EventDef =
    event_def(WEST_KNIGHT, "Script.M50002000.S11000879", EventKind::Npc, west_knight);

/// Mixed Castle Knight South Member (11000880), Merchant Guild (map 50002000): guards the crime scene.
pub const SOUTH_KNIGHT_EVENT: EventDef =
    event_def(SOUTH_KNIGHT, "Script.M50002000.S11000880", EventKind::Npc, south_knight);

/// Mixed Castle Knight North Member (11000881), Merchant Guild (map 50002000): guards the crime scene.
pub const NORTH_KNIGHT_EVENT: EventDef =
    event_def(NORTH_KNIGHT, "Script.M50002000.S11000881", EventKind::Npc, north_knight);

fn east_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(knight(ctx, EAST_KNIGHT))
}

fn west_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(knight(ctx, WEST_KNIGHT))
}

fn south_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(knight(ctx, SOUTH_KNIGHT))
}

fn north_knight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(knight(ctx, NORTH_KNIGHT))
}

/// A knight keeps the PC at the scene until Rulan has questioned it.
async fn knight(ctx: &mut ScriptCtx, npc: u32) -> ScriptResult {
    use Neko_04::*;
    let (started, done, c) = robbery(ctx)?;
    if !c(GotMerchantDelivery) {
        return ctx.say_npc(
            npc,
            131,
            "We're investigating the crime scene$RDon't interfere with the investigation$R;",
        );
    }
    if started && !done && c(AskedAboutCulprit) && !c(ToldToFindRobot) {
        return ctx.say_npc(npc, 131, "That was almost a big disaster...$RYou can leave now$R;");
    }
    ctx.say_npc(
        npc,
        131,
        "We're investigating the crime scene$RYou can't leave until we're done$R;",
    )
}

/// Guild Palace Guide (11000882), Merchant Guild (map 50002000): apologises for the intruder; the knights argue.
pub const GUIDE_EVENT: EventDef = event_def(GUIDE, "Script.M50002000.S11000882", EventKind::Npc, guide);

fn guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_04::*;
        let (started, done, c) = robbery(ctx)?;
        if !started || !c(ToldOfAttack) || (!done && c(AskedAboutCulprit) && !c(ToldToFindRobot)) {
            return ctx.say_npc(GUIDE, 134, GUIDE_IDLE);
        }
        if !done && c(TalkedToGuide) && !c(AskedAboutCulprit) {
            return ctx.say_npc(GUIDE, 134, "Boohoo... I'm sorry...$R;");
        }
        if done {
            return ctx.say_npc(GUIDE, 134, GUIDE_IDLE);
        }
        ctx.pc_mut(|pc| pc.c_mask.set_flag(TalkedToGuide, true))?;
        ctx.say_npc(GUIDE, 134, "...I'm sorry!!$R;$RI was checking the identities of those$Rentering and leaving as usual$R;$PBut I let that dangerous person slip through$R;$RI don't know what to say...$RI'm truly very sorry!!$R;")?;
        ctx.say_npc(RULAN, 131, "It's not your fault, don't cry anymore$R;$RAt the east, south, west, and north gates of upper Acropolis$Rthey are investigating suspicious people$R;$PThe peaceful upper Acropolis$Rallowing such a person to sneak in$Ris the serious problem here$R;")?;
        ctx.say_npc(SOUTH_KNIGHT, 131, "Impossible!$RYou can't say that!$R;$RDoes the council think that we$Rsecurity guards have nothing to do?$R;")?;
        ctx.say_npc(WEST_KNIGHT, 131, "Our checks are thorough!$RDon't talk nonsense$R;")?;
        ctx.say_npc(EAST_KNIGHT, 131, "Is it really impossible?$R;$RPerhaps the council$Rstaged this to put the Hybrid City Knights in a difficult position...$R;")?;
        ctx.say_npc(RULAN, 131, "What!$R;$RThis is outrageous!$R;")?;
        ctx.say_npc_t(
            0,
            131,
            "...How annoying$R;$RAdults all talk like that...$Rpushing responsibility around$R;",
            "\"Cat Spirit (Yamabuki)\"",
        )?;
        ctx.say_npc_t(
            0,
            131,
            "Yeah... that's right... eh!...$RDid you see?$R;$RThere seems to be a suspicious child$R;",
            "\"Cat Spirit (Momoko)\"",
        )?;
        ctx.say_npc_t(
            0,
            131,
            "I saw, quite suspicious$R;$RWhen the master gets talked back to$Rwe can't help but notice$R;",
            "\"Cat Spirit (Yamabuki)\"",
        )
    })
}

/// Merchant Steward (11000885), Merchant Guild (map 50002000): worries about the stolen delivery.
pub const STEWARD_EVENT: EventDef = event_def(STEWARD, "Script.M50002000.S11000885", EventKind::Npc, steward);

fn steward(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        use Neko_04::*;
        let (started, done, c) = robbery(ctx)?;
        if started && !done && c(AskedAboutCulprit) && !c(ToldToFindRobot) {
            return ctx.say_npc(STEWARD, 131, "Should we tell the merchant$Rthat the entrusted item was stolen?$R;$REven I don't know$Rwhat was inside$R;");
        }
        ctx.say_npc(
            STEWARD,
            131,
            "I'm dizzy too$RWhy is this so unreasonable...$R;$RI don't know what to say...$R;",
        )
    })
}

// ---- ---'s Room (50003000): the suspicious boy ----------------------------------------------------------------------

const SUSPICIOUS_BOY: u32 = 11000883;

/// Suspicious Boy (11000883), ---'s Room (map 50003000): the riddle voice, then a private instance of map 50004000.
pub const SUSPICIOUS_BOY_EVENT: EventDef = event_def(
    SUSPICIOUS_BOY,
    "Script.M50003000.S11000883",
    EventKind::Npc,
    suspicious_boy,
);

fn suspicious_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::TalkedToChild, true))?;
        ctx.say_npc_t(0, 131, "Ah! It's this child!!$R;", "Cat Spirit (Yamabuki)")?;
        ctx.say_npc(0, 131, "...A voice from somewhere far away?$R;")?;
        ctx.say_npc_t(0, 131, "Number 22111994... the price demanded is absolute!$R;$R...this one is the true one...$R;$RGather the things born of soil... come, collect them!$R;$RBefore me... the talisman of the grave...$R;$RThrough garden and play, into truth's radiance$R;$RThe prison nearly knows... let it be$R;$RSudden loss, no repair, lonely silk, olive heals$R;$RSettle and walk on... only one remains, walking swiftly$R;$RAmid the great chaos of trees... almost...$R;", "Mysterious Voice")?;
        ctx.say_npc(0, 131, "What does it mean...?")?;
        ctx.wait(666)?;
        ctx.show_effect_on(SUSPICIOUS_BOY, 5049)?;
        ctx.wait(666)?;
        let map = lumeris_scripts::bases::renew_instance(ctx, "Neko04_03_Map", 50004000, 30114000, 13, 1)?;
        ctx.load_spawn_file(map, "DB/Spawns/50004000.xml")?;
        // the instance has no map info of its own: tiles convert with the template's size
        let (w, h) = lumeris_db::data::gd()
            .maps
            .get(50004000)
            .map_or((0, 0), |m| (m.width, m.height));
        ctx.warp_pos(map as u32, pos_x8to16(3, w), pos_y8to16(5, h))
    })
}

// ---- Island of the Tower Reaching the Heavens (10058000): the trip to the Dominion world ----------------------------

const EMIL: u32 = 11001650;
const MARSHA: u32 = 11001651;
const RLYEH: u32 = 11001652;
const BELIAL: u32 = 11001653;

/// Belial (11001653), Island of the Tower Reaching the Heavens (map 10058000): takes the PC to the Dominion world.
pub const BELIAL_EVENT: EventDef = event_def(BELIAL, "Script.M10058000.S11001653", EventKind::Npc, belial);

fn belial(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(saga8_01::FirstTalk))? {
            ctx.say_t(131, "Hm? What do you want?$R;", "Belial")?;
            if ctx
                .select(
                    "What's wrong with you?",
                    "",
                    &["What's happening in the Dominion world?", "Nothing"],
                )
                .await?
                == 1
            {
                ctx.say_t(131, "The Dominion world, in other words$R;our homeland... the war situation$R;appears to be worsening......$R;$RTo confirm the current situation,$R;we were just thinking of returning$R;to the Dominion world.$R;", "Belial")?;
                ctx.say_npc_t(RLYEH, 131, "Our world has been at war$R;for many years now.$R;$RAnd I hear the conflict is spreading further.$R;......$R;$RI have a bad feeling about this......$R;I hope my hunch is wrong,$R;but......$R;", "Rurie")?;
                ctx.say_t(131, "Even as we stand here,$R;the situation over there might be$R;growing worse......$R;$RDamn it......$R;We have to get back, and fast......$R;", "Belial")?;
                ctx.say_npc_t(
                    RLYEH,
                    131,
                    "Panicking won't help.$R;First we need to go and see$R;the situation for ourselves.$R;",
                    "Rurie",
                )?;
                ctx.say_npc_t(
                    MARSHA,
                    131,
                    "That's right! Nothing starts$R;until we go and see for ourselves!$R;Right, Emir!$R;",
                    "Martha",
                )?;
                ctx.say_npc_t(EMIL, 131, "Yeah, I'll lend my strength too.$R;", "Emir")?;
                if ctx
                    .select("", "", &["I want to help too", "Better not get involved"])
                    .await?
                    == 1
                {
                    ctx.say_t(131, "Are you a fool? We're not going$R;for fun, you know!$R;", "Belial")?;
                    if ctx
                        .select("What will you do?", "", &["I'll come anyway", "Never mind then"])
                        .await?
                        == 1
                    {
                        ctx.say_t(131, "I see......$R;Just be sure you can protect yourself.$R;Got it?$R;$R......Come along then.$R;", "Belial")?;
                        ctx.show_effect_at(127, 153, 5306)?;
                        ctx.play_sound(2407, false, 100, 50)?;
                        ctx.wait(990)?;
                        ctx.wait(3960)?;
                        for npc in [BELIAL, EMIL, MARSHA, RLYEH] {
                            ctx.npc_hide(npc)?;
                        }
                        ctx.warp(50061000, 34, 56)?;
                    }
                }
            }
        }
        ctx.say_t(131, "Why are you lot tagging along too......$R;", "Belial")?;
        ctx.say_npc_t(
            EMIL,
            131,
            "We heard your world was in trouble,$R;so we thought we could help out.$R;",
            "Emir",
        )?;
        ctx.say_npc_t(MARSHA, 131, "When in trouble, we help each other ♪$R;", "Martha")?;
        ctx.say_t(
            131,
            "You heard about it.....?$R;$RRurie... it was you, wasn't it.....$R;",
            "Belial",
        )?;
        ctx.say_npc_t(
            RLYEH,
            131,
            "Well, isn't it more fun if$R;everyone goes together?$R;",
            "Rurie",
        )?;
        ctx.say_t(131, "In any case, this has nothing to do with you lot.$R;It's a problem for our world.$R;$REspecially the women!$R;", "Belial")?;
        ctx.say_npc_t(MARSHA, 131, "Eh? Me?$R;", "Martha")?;
        ctx.say_t(
            131,
            "A woman shouldn't come$R;to a place like this.$R;And fight, no less? Out of the question.$R;",
            "Belial",
        )?;
        ctx.say_npc_t(MARSHA, 131, "What!?$R;", "Martha")?;
        ctx.say_npc_t(0, 111, "We oppose sex discrimination~!$R;", "Rurie & Martha")?;
        ctx.say_t(111, "Ugh......$R;", "Belial")?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(saga8_01::FirstTalk, true))
    })
}

/// Emil (11001650), Island of the Tower Reaching the Heavens (map 10058000): wants to help Belial.
pub const EMIL_EVENT: EventDef = event_def(EMIL, "Script.M10058000.S11001650", EventKind::Npc, emil);

fn emil(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "It seems the world of Dominion$R;is in serious trouble.$R;$RI want to help him......$R;I want to be of use to Belial.$R;", "Emir")
    })
}

/// Marsha (11001651), Island of the Tower Reaching the Heavens (map 10058000): wonders about the way to Dominion.
pub const MARSHA_EVENT: EventDef = event_def(MARSHA, "Script.M10058000.S11001651", EventKind::Npc, marsha);

fn marsha(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "Can we really get there from a place like this?$R;It's strange.$R;",
            "Martha",
        )
    })
}

/// R'lyeh (11001652), Island of the Tower Reaching the Heavens (map 10058000): about returning home.
pub const RLYEH_EVENT: EventDef = event_def(RLYEH, "Script.M10058000.S11001652", EventKind::Npc, rlyeh);

fn rlyeh(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            131,
            "To think this is how I'd return home after so long.$R;It feels complicated.$R;",
            "Rurie",
        )
    })
}

// ---- Rajomon Corridor (32003000): the mysterious boy ---------------------------------------------------------------

const RESISTANCE_LEADER: u32 = 11001569;
const NEKOMATA_KURO: u32 = 11001646;
const BOY: &str = "Mysterious Boy";

/// Mysterious Boy (12001166), Rajomon Corridor (map 32003000): defeats the resistance leader before the PC's eyes.
pub const MYSTERIOUS_BOY_1: EventDef = event_def(12001166, "Script.M32003000.S12001166", EventKind::Npc, boy_meeting);

fn boy_meeting(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "Ugh......$R;", "Resistance Leader")?;
        ctx.say_npc_t(0, 0, "How weak.....$R;Is this all the leader has to offer?$R;", BOY)?;
        ctx.wait(990)?;
        ctx.show_effect_on(RESISTANCE_LEADER, 4501)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 0, "......So you saw.$R;", BOY)?;
        ctx.say_npc_t(
            0,
            0,
            "Uugh......$R;Get... away... quickly....$R;$RThis one... is not... human......$R;",
            "Resistance Leader",
        )?;
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Emojie_01::MetMysteriousBoy, true))
    })
}

/// Mysterious Boy (12001167), Rajomon Corridor (map 32003000): the fight after the first meeting, then the PC wakes up
/// elsewhere (map 32053000).
pub const MYSTERIOUS_BOY_2: EventDef = event_def(12001167, "Script.M32003000.S12001167", EventKind::Npc, boy_fight);

fn boy_fight(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Emojie_01::MetMysteriousBoy))? {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, "Wait.$R;", BOY)?;
        ctx.show_effect_at(6, 6, 4011)?;
        ctx.show_effect_at(7, 27, 4011)?;
        ctx.wait(2970)?;
        ctx.npc_show(NEKOMATA_KURO, 0)?;
        ctx.npc_hide(RESISTANCE_LEADER)?;
        ctx.say_npc_t(
            0,
            0,
            "......Just in time.$R;I was thinking that one alone$R;wasn't enough.$R;",
            BOY,
        )?;
        ctx.select("What will you do!!!", "", &["Run away", "Fight!"]).await?;
        ctx.show_effect(5204)?;
        ctx.wait(330)?;
        ctx.wait(1980)?;
        ctx.wait(990)?;
        ctx.say_npc_t(0, 0, "You too are weak.....$R;How... boring.....$R;", BOY)?;
        ctx.say_npc_t(
            0,
            0,
            "(Over here!$R; The young master went to see what's happening inside!$R; Hurry, come quickly!)$R;",
            "Rashomon Gate Guard",
        )?;
        ctx.say_npc_t(0, 0, "......$R;$P......My liege.$R;$RThe objective has already been achieved.$R;Causing further commotion is not$R;what Mum would wish for......$R;", "Mysterious Nekomata")?;
        ctx.say_npc_t(0, 0, "Mother!?$R;$RYou're right, Kuro.$R;Everything shall be as Mother wishes......$R;Let us withdraw for now......$R;", BOY)?;
        ctx.wait(330)?;
        ctx.show_effect_at(7, 27, 4011)?;
        ctx.wait(1980)?;
        ctx.npc_hide(NEKOMATA_KURO)?;
        ctx.say_npc_t(
            0,
            0,
            "The thread of tension snapped$R;and consciousness... began to fade......$R;",
            "",
        )?;
        ctx.wait(990)?;
        ctx.warp(32053000, 3, 6)
    })
}

pub static EVENTS: &[EventDef] = &[
    GIGANT_1,
    GIGANT_2,
    MECHANICAL_FOX_1,
    MECHANICAL_FOX_2,
    MECHANICAL_HOUND_1,
    MECHANICAL_HOUND_2,
    RIRO_EVENT,
    GUIDE_EVENT,
    STEWARD_EVENT,
    EAST_KNIGHT_EVENT,
    NORTH_KNIGHT_EVENT,
    SOUTH_KNIGHT_EVENT,
    WEST_KNIGHT_EVENT,
    RULAN_EVENT,
    SUSPICIOUS_BOY_EVENT,
    BELIAL_EVENT,
    EMIL_EVENT,
    MARSHA_EVENT,
    RLYEH_EVENT,
    MYSTERIOUS_BOY_1,
    MYSTERIOUS_BOY_2,
];
