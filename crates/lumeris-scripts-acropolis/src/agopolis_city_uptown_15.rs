//! Uptown streets (Village Elder, Weiwei, the west boards), the White Sanctuary (Priest guild and its idle NPCs) and
//! the Antique Shop Clerk.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{Job2X_07, JobBasic07, MUGEN_JND, Neko_01, Puppet_01};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Uptown: Village Elder (11000070) -----------------------------------------------------------------------------

const THANKS: &str = "Hehe, thank you$R;This is to repay you$R;$RBring me more rings$R;and I'll give you even better things$R;";
const GRATITUDE: &str = "Hehe, thank you so much$R;$RTo show my gratitude, I'd like to give you a reward$R;Make sure you have enough inventory space$R;";

/// The rings in asking order, each with its item, question, once-flag, treasure group and whether the skill point
/// line is shown (one ring skips it).
const RINGS: [(u32, &str, MUGEN_JND, &str, bool); 8] = [
    (10010603, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Mola' ring?$R;", MUGEN_JND::Mora, "MUGEN40", true),
    (10010600, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Lila' ring?$R;", MUGEN_JND::Rira, "MUGEN35", true),
    (10010502, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Agura' ring?$R;", MUGEN_JND::Agura, "MUGEN30", true),
    (10010500, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Goula' ring?$R;", MUGEN_JND::Gurura, "MUGEN25", false),
    (10010400, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Nira' ring?$R;", MUGEN_JND::Nira, "MUGEN20", true),
    (10010300, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Koyla' ring?$R;", MUGEN_JND::Koira, "MUGEN15", true),
    (10010200, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Kara' ring?$R;", MUGEN_JND::Kara, "MUGEN10", true),
    (10010100, "Hehe, what a beautiful ring$R;$RWould you give me your$R;'Kiura' ring?$R;", MUGEN_JND::Kiura, "MUGEN05", true),
];

/// Village Elder (11000070), Uptown (map 10023000): takes a Mugen ring for a skill point the first time, for a
/// treasure draw afterwards.
pub const VILLAGE_ELDER: EventDef = event_def(11000070, "Script.M10023000.S11000070", EventKind::Npc, village_elder);

fn village_elder(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        for (ring, ask, flag, treasure, says_points) in RINGS {
            if ctx.count_item(ring)? < 1 {
                continue;
            }
            ctx.say(131, ask)?;
            if ctx.select("Give it to him?", "", &["No", "Give it to him"]).await? != 2 {
                return Ok(());
            }
            // security: the ring is counted again after the menu; one dropped meanwhile ends the dialog
            if ctx.count_item(ring)? < 1 {
                return Ok(());
            }
            if !ctx.pc_mut(|pc| pc.c_mask.test_flag(flag))? {
                // security: the ring is taken before the skill point is added
                ctx.take_item(ring, 1)?;
                ctx.skill_point_bonus(0, 1)?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(flag, true))?;
                ctx.play_sound(4006, false, 100, 50)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                if says_points {
                    ctx.say(131, "Skill points increased by 1$R;")?;
                }
                return ctx.say(131, THANKS);
            }
            ctx.say(131, GRATITUDE)?;
            if ctx.select("Do you have enough inventory space?", "", &["Organize items", "Receive gift"]).await? == 2 {
                // security: the ring is counted again after the menu; one dropped meanwhile ends the dialog
                if ctx.count_item(ring)? < 1 {
                    return Ok(());
                }
                ctx.take_item(ring, 1)?;
                ctx.give_random_treasure(treasure)?;
                ctx.say(131, THANKS)?;
            }
            return Ok(());
        }
        if ctx.random(1, 2)? == 1 {
            return ctx.say(131, "These flowers...$R;what are they called?$R;");
        }
        ctx.say(131, "Such beautiful flowers$R;")
    })
}

// ---- Uptown: idle NPCs --------------------------------------------------------------------------------------------

/// Weiwei (13000058), Uptown (map 10023000): no dialog.
pub const WEIWEI_058: EventDef = event_def(13000058, "Script.M10023000.S13000058", EventKind::Npc, silent);

/// Weiwei (13000073), Uptown (map 10023000): no dialog.
pub const WEIWEI_073: EventDef = event_def(13000073, "Script.M10023000.S13000073", EventKind::Npc, silent);

/// Weiwei (13000080), Uptown (map 10023000): no dialog.
pub const WEIWEI_080: EventDef = event_def(13000080, "Script.M10023000.S13000080", EventKind::Npc, silent);

/// West Board 1 (12001046), Uptown (map 10023000): no dialog.
pub const WEST_BOARD_1: EventDef = event_def(12001046, "Script.M10023000.S12001046", EventKind::Npc, silent);

/// West Board 2 (12001047), Uptown (map 10023000): no dialog.
pub const WEST_BOARD_2: EventDef = event_def(12001047, "Script.M10023000.S12001047", EventKind::Npc, silent);

// ---- White Sanctuary: idle NPCs -----------------------------------------------------------------------------------

/// Skill Shop (12001076), White Sanctuary (map 30120000): no dialog.
pub const SKILL_SHOP_076: EventDef = event_def(12001076, "Script.M30120000.S12001076", EventKind::Npc, silent);

/// Skill Shop (12001077), White Sanctuary (map 30120000): no dialog.
pub const SKILL_SHOP_077: EventDef = event_def(12001077, "Script.M30120000.S12001077", EventKind::Npc, silent);

/// Stamp Rally Member (13000003), White Sanctuary (map 30120000): no dialog.
pub const STAMP_RALLY_MEMBER: EventDef = event_def(13000003, "Script.M30120000.S13000003", EventKind::Npc, silent);

// ---- White Sanctuary: White Cathedral Priest (11000041) -----------------------------------------------------------

const PRIEST: &str = "White Cathedral Priest";
const EMPTY_HEART: u32 = 10047201;
const TIN_HEART: u32 = 10047200;
const HOLY_HAT: u32 = 50021300;
const INTRO_OPTIONS: [&str; 4] =
    ["I want to become a 'Priest'!", "What kind of job is 'Priest'?", "Quest Counter", "Nothing"];
const NORSEN: &str = "Heading to Norsen?$R;";

/// White Cathedral Priest (11000041), White Sanctuary (map 30120000): the Momoko cat spirit hints, Tin Heart
/// crafting, the Priest job change, the Priest quest counter and shop, and the Druid job change.
pub const WHITE_CATHEDRAL_PRIEST: EventDef =
    event_def(11000041, "Script.M30120000.S11000041", EventKind::Npc, white_cathedral_priest);

fn white_cathedral_priest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome!$R;$RThe White Cathedral is a sanctuary for all,$R;and the headquarters of the Priest Guild.$R;", PRIEST)?;

        let (momoko_done, light_spirit, again, remia, priest) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                pc.a_mask.test_flag(Neko_01::MomokoQuestDone),
                c.test_flag(Neko_01::TalkedToLightSpirit),
                c.test_flag(Neko_01::TalkedToPriestAgain),
                c.test_flag(Neko_01::TalkedToRemia),
                c.test_flag(Neko_01::TalkedToPriest),
            )
        })?;
        if !momoko_done && light_spirit && !again {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::TalkedToPriestAgain, true))?;
            return ctx.say(131, "What?$REven the Light Spirit's power isn't enough?$R;$RI'm sorry...$PI thought the Light Spirit's power could solve it.$R;$PIf her power doesn't work,$Rthen only when Titania becomes truly enraged$Rcan that soul be driven away$R;$PAnother method......$R;I've heard that 'Cat Spirits' have the habit$Rof attaching to objects and items they like$R;$PIf you bring an item that can attract a 'Cat Spirit',$Rperhaps you can drive her away$R;");
        }
        if !momoko_done && remia && !priest {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_01::TalkedToPriest, true))?;
            ctx.say(131, "Ah......!$R;A way to drive away cat spirits...$R;")?;
            return ctx.say(131, "......$R;$PIt's not that there isn't a way$R;If someone has the power of light,$Rthey can drive the spirit away.$R;$PBut... among priests,$Rwe disciples of light are strictly forbidden to do so.$R;$PIt's a pity, but I cannot help you.$R;");
        }

        let (succeeded, became, chose, brand, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic07::PriestChangeSucceeded),
                c.test_flag(JobBasic07::BecamePriest),
                c.test_flag(JobBasic07::ChosePriest),
                c.test_flag(Job2X_07::GotPriestBrand),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !became {
            return priest_finish(ctx);
        }

        if job == PcJob::VATES && brand {
            return druid_change(ctx, &name).await;
        }

        if ctx.count_item(EMPTY_HEART)? >= 1 {
            ctx.say(131, "Instill a soul?$R;$PHeh heh, alright$R;$RTo instill a soul into the 'Empty Heart',$R;a price must be paid$R;Come, choose one.$R;")?;
            let opts = ["Offer source of life", "Offer source of magic", "Offer source of skill", "Forget it"];
            if ctx.select("Choose the price to pay?", "", &opts).await? != 4 {
                // security: the heart is taken again after the menu; one dropped meanwhile ends the dialog
                if !ctx.exchange(&[(EMPTY_HEART, 1)], &[(TIN_HEART, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_01::GotTinHeart, true))?;
                ctx.say(131, "......$R;$RI can feel$R;your spirit of becoming human$R;$PSuch thoughts are wonderful!!$R;Let me instill a soul for you.$R;")?;
                ctx.play_sound(4006, false, 100, 50)?;
                ctx.say(131, "Got 'Tin Heart'$R;")?;
                ctx.say(131, "Hmm? You need to pay a price?$R;$RHee hee$R;$PActually, no need to worry$R;I just wanted to see your resolve$R;Sorry for startling you$R;")?;
            }
            return Ok(());
        }

        if job == PcJob::NOVICE {
            if chose && !became {
                return priest_quest(ctx).await;
            }
            return priest_intro(ctx).await;
        }

        if basic == PcJob::VATES {
            if ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))? {
                return ctx.say(131, "You're not wearing any clothes$R;");
            }
            ctx.say_t(131, &format!("{name}, isn't it?$R;$RHow can this be?$R;"), PRIEST)?;
            if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_07::JobChangeDone))? {
                match ctx.select("What would you like to do?", "", &["Quest Counter", "Buy Norsen Entry Permit", "Nothing"]).await? {
                    1 => ctx.handle_quest(14).await?,
                    2 => {
                        ctx.say(131, NORSEN)?;
                        ctx.open_shop_buy(82).await?;
                    }
                    _ => {}
                }
            }
            let opts = ["Quest Counter", "Buy Norsen Entry Permit", "Change Job", "Nothing"];
            match ctx.select("What would you like to do?", "", &opts).await? {
                1 => ctx.handle_quest(14).await?,
                2 => {
                    ctx.say(131, NORSEN)?;
                    ctx.open_shop_buy(82).await?;
                }
                3 => druid_advance(ctx).await?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Druid job change for a Priest who carries the Cleric's Brand.
async fn druid_change(ctx: &mut ScriptCtx, name: &str) -> ScriptResult {
    ctx.say(131, &format!("{name}, isn't it?$R;$ROh,$RI can see the 'Cleric's Brand' on you,$Rthat is indeed the Cleric's Brand.$R;$RIt seems you succeeded in the trial$R;Now your strength has matured.$R;$PWould you like to change to 'Cleric'?$R;"))?;
    loop {
        match ctx.select("Change job?", "", &["Change job", "Don't change"]).await? {
            1 => {
                ctx.say(131, "I give you the 'Cleric Crest', symbol of the Cleric$R;")?;
                let (naked, ok) = ctx.pc_mut(|pc| {
                    (
                        pc.inventory.equipments().iter().all(Option::is_none),
                        pc.job == PcJob::VATES && pc.c_mask.test_flag(Job2X_07::GotPriestBrand),
                    )
                })?;
                if !naked {
                    return ctx.say(131, "The crest must be branded onto the skin$R;Please remove your equipment first$R;");
                }
                // security: job and brand are read again after the menu; anything changed meanwhile ends the dialog
                if !ok {
                    return Ok(());
                }
                ctx.set_jexp(0)?;
                ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(Job2X_07::JobChangeDone, true);
                    pc.c_mask.set_flag(Job2X_07::HeardExplanation, false);
                })?;
                ctx.change_player_job(PcJob::DRUID).await?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(4000)?;
                ctx.say(131, "......$R;Congratulations$R;The crest has been branded$R;You are now a 'Cleric'.$R;")?;
                ctx.play_sound(4012, false, 100, 50)?;
                return ctx.say(131, "Successfully changed job to 'Cleric'$R;");
            }
            2 => {
                ctx.say(131, "What? You don't want to change?$R;$RIf so,$Rall your past efforts will be wasted$Ris that alright?$R;")?;
                if ctx.select("Not changing to 'Cleric'?", "", &["Not changing", "Hmm... I might change..."]).await? == 1 {
                    ctx.pc_mut(|pc| {
                        pc.c_mask.set_flag(Job2X_07::HeardExplanation, false);
                        pc.c_mask.set_flag(Job2X_07::JobChangeStarted, false);
                        pc.c_mask.set_flag(Job2X_07::GotPriestBrand, false);
                    })?;
                    return ctx.say(131, "...You know?$R;$RTraining as a Priest$Ris also a way,$RI won't force you.$R;");
                }
            }
            _ => {}
        }
    }
}

/// The Priest introduction for novices; choosing to become one marks the choice.
async fn priest_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I am the Priest Chief who leads the Priest Guild.$R;$POur guild$R;is always recruiting new members!$R;$RWould you like to become a 'Priest'?$R;", PRIEST)?;
    let mut selection = ctx.select("What would you like to do?", "", &INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic07::ChosePriest, true))?;
                ctx.say_t(131, "Ah! You want to become a 'Priest'?$R;", PRIEST)?;
                return ctx.say_t(131, "Before becoming a 'Priest',$R;you must thoroughly understand 'Healing Magic'.$R;$PIn the 'Lower City',$R;there is someone who knows 'Healing Magic' well.$R;$PHer name is 'Sayla'.$R;$RGo see her, then come back!$R;", PRIEST);
            }
            2 => {
                ctx.say_t(131, "Tadania and Dominion have strong magic power,$R;and are more suited to being priests.$R;$PEspecially Tadania!!$R;They are naturally suited to 'Healing Magic'.$R;$RAmong priests, there are many Tadanians!$R;$PWould you like a more detailed explanation?$R;", PRIEST)?;
                if ctx.select("Want to hear?", "", &["Listen", "Don't listen"]).await? == 1 {
                    ctx.say_t(131, "A 'Priest' is a job that heals people.$R;$RWhen teammates or yourself get injured,$R;you can quickly recover.$R;$PHaving even one priest in a party$R;is very helpful for the team!$R;$PHowever, attack and defense$R;and other combat abilities are weak, so unsuited for front-line combat.$R;$PBut if you keep growing,$R;one day you will obtain$R;abilities that boost strength and speed!$R;", PRIEST)?;
                }
            }
            3 => ctx.say_t(131, "If you want to take on quests here,$R;become a 'Priest'!$R;$RI'll introduce you to work that benefits people!!$R;", PRIEST)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// The healing magic quiz, then the job change once it is passed.
async fn priest_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic07::PriestQuestDone))? {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic07::HeardHealingMagicFromPhil))? {
            quiz(ctx).await?;
        } else {
            ctx.say_t(131, "In the 'Lower City',$R;there is someone who knows 'Healing Magic' well.$R;$PHer name is 'Sayla'.$R;$RGo see her, then come back!$R;", PRIEST)?;
        }
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic07::PriestQuestDone), pc.c_mask.test_flag(JobBasic07::PriestChangeSucceeded))
    })?;
    if done && !succeeded {
        return priest_change(ctx).await;
    }
    Ok(())
}

/// Three questions on healing magic and the oath; a wrong answer sends the PC back to Sayla.
async fn quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "You've heard the explanation, right?$R;$RPlease tell me what you think$R;of what she said!$R;$PDo you think having 'Healing Magic'$R;is only for yourself?$R;", PRIEST)?;
    match ctx.select("What do you think?", "", &["I hope to help everyone", "Just healing myself is enough"]).await? {
        1 => {}
        2 => return wrong_answer(ctx),
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Right!$R;$RIf you owe someone a favor,$R;you'll always want to repay it.$R;$PIf you keep that passion while adventuring,$R;as a priest, you'll have a happy life!$R;$PThen, here's the next question.$R;$R'Healing Magic'$R;uses the power of which spirit?$R;", PRIEST)?;
    match ctx.select("Which spirit is it?", "", &["Sincere Spirit", "Dark Spirit", "Light Spirit"]).await? {
        1 | 2 => return wrong_answer(ctx),
        3 => {}
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Correct answer!$R;'Healing Magic' is 'Light Element' magic.$R;$RWhen training, be careful$R;not to miss the whispers of the Light Spirit.$R;$POne day......$R;those whispers will guide you to another world.$R;$PI believe you will use the priest's power well!$R;$RI now approve your job change to priest.$R;$PFinally......$R;$RCan you swear$R;to always treat people kindly from now on?$R;", PRIEST)?;
    match ctx.select("Will you swear?", "", &["I swear", "No way"]).await? {
        1 => {}
        2 => return wrong_answer(ctx),
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Don't forget that oath in the future!$R;$RDo you really want to become a 'Priest'?$R;", PRIEST)?;
    if ctx.select("Change job to 'Priest'?", "", &["Change to 'Priest'", "Forget it"]).await? == 1 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic07::PriestQuestDone, true))?;
    }
    Ok(())
}

fn wrong_answer(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic07::HeardHealingMagicFromPhil, false))?;
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say_t(131, "......$R;$RI'm sorry,$R;you don't seem suited to be a priest?$R;$PWant to know why?$R;$RThen go listen to 'Sayla' once again!$R;Alright?$R;", PRIEST)
}

/// The Priest job change; the crest needs a PC without equipment.
async fn priest_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then,$R;I'll give you the 'Priest Crest'!$R;", PRIEST)?;
    let (naked, job) = ctx.pc_mut(|pc| (pc.inventory.equipments().iter().all(Option::is_none), pc.job))?;
    if !naked {
        return ctx.say_t(131, "The crest is branded on the skin,$R;first take off your equipment.$R;", PRIEST);
    }
    // security: the PC must still be a novice after the quiz menus
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic07::PriestChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "......$R;$PThis crest is the symbol of the 'Priest',$R;from today on you are a 'Priest'!$R;", PRIEST)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::VATES).await?;
    ctx.say_npc_t(0, 0, "You have changed job to 'Priest'!$R;", " ")?;
    ctx.say_t(131, "Whenever you have difficulties,$R;come to the White Cathedral anytime!$R;$PI have a gift for you,$R;first go organize your luggage, then come back!$R;", PRIEST)
}

/// After the Priest job change: the Holy Hat and the Recovery skill, once, to a PC wearing clothes.
fn priest_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    let dressed = ctx.pc_mut(|pc| pc.inventory.equipments().iter().any(Option::is_some))?;
    if !dressed {
        return ctx.say_t(131, "Please put on clothes first.$R;", PRIEST);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic07::BecamePriest, true))?;
    ctx.say_t(131, "This is a hat made for priests,$R;please accept it.$R;", PRIEST)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by BecamePriest set above
    ctx.give_item(HOLY_HAT, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Got 'Holy Hat'!$R;", " ")?;
    ctx.learn_skill(3054, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Recovery'!$R;", " ")
}

/// Starts the Druid trial for a Priest of job level 30 or more.
async fn druid_advance(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Job2X_07::JobChangeStarted))? {
        return ctx.say(131, "You are currently undergoing full-time training$R;");
    }
    ctx.say(131, "Hmm.$RYou want to change your job to 'Druid'?$R;")?;
    if ctx.select("Change job to 'Druid'?", "", &["Change job", "Don't change"]).await? != 1 {
        return Ok(());
    }
    let (job, job_lv, heard) =
        ctx.pc_mut(|pc| (pc.job, pc.job_level1(), pc.c_mask.test_flag(Job2X_07::HeardExplanation)))?;
    if job == PcJob::DRUID {
        return ctx.say(131, "You are already a Druid$R;");
    }
    if job_lv < 30 {
        return ctx.say(131, "It's not yet suitable for you$R;I'll come find you again$R;$RPlease wait a bit longer$R;");
    }
    ctx.say(131, "......$R;$PYou have considerable strength$R;")?;
    if !heard {
        ctx.say(131, "How much do you know about Druids?$R;Would you like an explanation$Rabout the Druid?$R;")?;
        if ctx.select("Want to listen?", "", &["Listen", "Don't listen"]).await? == 1 {
            ctx.say(131, "'Druid' is a higher-level job than Priest$R;$RNot only borrowing the power of the Light Spirit,$Rbut also able to summon Light Spirits and Light Places.$R;Able to cast more powerful magic$R;")?;
            ctx.say(131, "The abilities learned as a 'Druid'$Rwill help when adventuring with companions$R;$PSpecifically,$Rit's a skill that lends power to companions$R;$PIf you can make good use of 'Priest' skills,$Ryou will become an indispensable member of the team$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_07::HeardExplanation, true))?;
        }
    }
    ctx.say(131, "The job of 'Druid'$Ris specially selected from among priests$R;$PTo become a Druid,$Ryou must undergo the Guild's tough training$R;$RWill you take the challenge?$R;")?;
    if ctx.select("Take the challenge?", "", &["Challenge", "Don't challenge"]).await? == 1 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_07::JobChangeStarted, true))?;
        ctx.say(131, "Alright!$R;You will undergo the trials before becoming a Druid.$R;Our existence is to heal people,$RYou must use your healing power to save many people!$R;$PBecause you have the 'Druid's Brand',$R;that is a kind of brand engraved on the body$R;$PHigh-level healers, seeing this mark,$Rwill recognize you as a Druid$R;Come receive the 'Druid's Brand'$R;$PThe 'Druid's Brand' can be said to be a heart of gratitude,$Rthose you heal$Rwill gladly recognize you as a 'Druid'.$R;$PThen, I wish you good luck.$R;")?;
    }
    Ok(())
}

// ---- Antique Shop: Antique Shop Clerk (11000278) ------------------------------------------------------------------

const FAILED_SYNTHESIS: u32 = 10001250;

/// Antique Shop Clerk (11000278), Antique Shop (map 30021002): buy and sell, machinery assembly, containers and the
/// Failed Synthesis exchange.
pub const ANTIQUE_SHOP_CLERK: EventDef =
    event_def(11000278, "Script.M30021002.S11000278", EventKind::Npc, antique_shop_clerk);

fn antique_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Buy", "Sell", "Assemble Machinery", "Open 'Container'", "Exchange 'Failed Synthesis'", "Do Nothing"];
        match ctx.select("This is the antique shop.", "", &opts).await? {
            1 => {
                ctx.open_shop_buy(151).await?;
                ctx.say(131, "Take another look.$R;")
            }
            2 => ctx.open_shop_sell(151).await,
            3 => ctx.synthese(2039, 3, false).await,
            4 => ctx.open_treasure_box().await,
            5 => exchange_failed_synthesis(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Trades Failed Synthesis items for Jericho (1 each), Mold (10 each) or Red Jericho (100 each).
async fn exchange_failed_synthesis(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = ["Jericho", "Mold", "Red Jericho", "Don't exchange"];
    let (rate, item, got): (u16, u32, &str) = match ctx.select("Exchange 'Failed Synthesis'!", "", &opts).await? {
        1 => (1, 10032800, "Jericho"),
        2 => (10, 10034502, "Mold"),
        3 => (100, 10032801, "Red Jericho"),
        _ => return Ok(()),
    };
    let quantity = ctx.input_box("How many to exchange?", 2).await?;
    if quantity.is_empty() {
        return Ok(());
    }
    let n = quantity.trim().parse::<u16>().map_err(|e| ScriptError::Msg(e.to_string()))?;
    // security: a count of 0 trades nothing
    if n == 0 {
        return Ok(());
    }
    // security: the cost is computed without wrapping, so a large count never costs a few items
    match n.checked_mul(rate) {
        Some(cost) if ctx.count_item(FAILED_SYNTHESIS)? >= i32::from(cost) => {
            if !ctx.check_inventory(item, i32::from(n))? {
                return ctx.say(131, "Your inventory is full, please organize it$R;");
            }
            ctx.take_item(FAILED_SYNTHESIS, cost)?;
            ctx.say_npc_t(0, 0, &format!("'Failed Synthesis' x{quantity}.$R;"), " ")?;
            ctx.give_item(item, n, 0, 0)?;
            ctx.say_npc_t(0, 0, &format!("Exchanged '{got}' x{quantity}.$R;"), " ")
        }
        _ => ctx.say(131, "Not enough Failed Synthesis?$R;"),
    }
}

pub static EVENTS: &[EventDef] = &[
    VILLAGE_ELDER,
    WEIWEI_058,
    WEIWEI_073,
    WEIWEI_080,
    WEST_BOARD_1,
    WEST_BOARD_2,
    SKILL_SHOP_076,
    SKILL_SHOP_077,
    STAMP_RALLY_MEMBER,
    WHITE_CATHEDRAL_PRIEST,
    ANTIQUE_SHOP_CLERK,
];
