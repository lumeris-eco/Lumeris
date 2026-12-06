//! Acropolis NPCs: tavern shop + quest counter, the Sage Leader (shops, item exchange, job switch), an open-air
//! warehouse.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::item::{EquipSlot, WarehousePlace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};

use crate::flags::{Magic_Book, Technique};

// ---- Iron City Tavern: Cafe Clerk (11000270) --------------------------------------------------------------------

/// Cafe Clerk (11000270), Iron City Tavern (map 30010003): shop and quest counter.
pub const CAFE_CLERK: EventDef = EventDef {
    texts: QuestTexts {
        not_enough_quest_point: "Come take a look.$R;$RThere's nothing to help with right now$R;Why not go on an adventure first?$R;",
        least_quest_point: 1,
        quest_failed: "...$PYou failed?$R;$RThat must be hard$R;I don't know what to say$R;$PThere's nothing for it this time$R;Make sure you succeed next time! Got it?$R;",
        already_has_quest: "Is the quest going well?$R;",
        got_normal_quest: "Then I'm counting on you$R;$RWhen the quest is over$R;come tell me$R;",
        got_transport_quest: "Did you collect them all?$R;",
        quest_completed: "Good work.$R;$RThe quest succeeded,$R collect your reward.$R;",
        transport: "Oh... did you bring them all?;",
        quest_canceled: "I thought if it was you$R;you'd manage it...$R;",
        quest_too_easy: "This might be too easy for you.$R;$RIs that all right?$R;",
        quest_too_hard: "This might be too difficult for you...$R;Is that all right?$R;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(11000270, "Script.M30010003.S11000270", EventKind::Npc, cafe_clerk)
};

fn cafe_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Welcome to Tavern No. 1!", "", &["Buy", "Sell", "Quest Counter", "Do Nothing"]).await? {
            1 => ctx.open_shop_buy(4).await?,
            2 => ctx.open_shop_sell(4).await?,
            3 => return ctx.handle_quest(6).await,
            _ => {}
        }
        ctx.say(111, "Come back again$R;")
    })
}

// ---- Sage Master's House: Sage Leader (11000044) ---------------------------------------------------------------

const SAGE: u32 = 11000044;
const FORBIDDEN_BOOK: u32 = 10053800;
const CREST_PAPER: u32 = 10024900;
const JOB_OUTFIT: u32 = 50000063;
const BUSY: &str = "Alright, go take a look yourself!$R;$RI'm busy,$R;please don't bother me again.$R;";
const ETIQUETTE: &str = "You kid... you understand etiquette...$R;$RAlright!$R;How could I not sell to you?$R;Unless you don't agree with what I said!$R;";
const RECIPE: &str = "Heh heh...$R;Interested in 'Recipe Books'?$R;$PThis is a 'Recipe Collection' that records 'Synthesis Recipes'.$R;$RIt's a book divided by skill category,$R;buying skill books that interest you is a great choice!$R;$PEven without the skill,$R;skill books also record some basic recipes.$R;$PAt first you can only see very few recipes,$R;but if you do more synthesis,$R;the visible recipes will gradually increase.$R;$PAh... that's right!!$R;Eventually, even hidden recipes$R;not recorded in the literature will appear!!$RIt doesn't hurt to give it a try!$R;$RTry hard at synthesizing!$R;";
const REST: &str = "What? Don't disturb my rest!$R;This old body is so tired!$R;";

/// Sage Leader (11000044), Sage Master's House (map 30022000): bookshelf shops, book exchange and job switch.
pub const SAGE_LEADER: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "You're here?!$R;Can you help me deliver this item to someone?$R;$RSorry,$R;I've been so busy lately,$R;I haven't had time to take it there myself.$R;$PJust to remind you,$R;this is a very important item,$R;be careful not to break it!$R;",
        transport: "The recipient is my former apprentice.$R;$RI hear she now lives in 'Norsen'.$R;$PShe's a very talented kid,$R;but she insisted on continuing the family business,$R;becoming an excellent politician.$R;$RIt's really a waste of her excellent talent.$R;",
        transport_complete_src: "Did you deliver it to her?$R;I'm so grateful!!$R;$RPlease pick up your reward at the 'Quest Counter'!;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(SAGE, "Script.M30022000.S11000044", EventKind::Npc, sage_leader)
};

const FIRST_JOBS: [PcJob; 13] = [
    PcJob::NOVICE,
    PcJob::SWORDMAN,
    PcJob::FENCER,
    PcJob::SCOUT,
    PcJob::ARCHER,
    PcJob::WIZARD,
    PcJob::SHAMAN,
    PcJob::VATES,
    PcJob::WARLOCK,
    PcJob::TATARABE,
    PcJob::FARMASIST,
    PcJob::RANGER,
    PcJob::MERCHANT,
];

fn sage_leader(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let second_job = ctx.pc_mut(|pc| !FIRST_JOBS.contains(&pc.job))?;
        if second_job && ctx.count_item(FORBIDDEN_BOOK)? > 0 {
            ctx.say(131, "$RYou seem to be carrying a 'Forbidden Book'$R;$RWant to change your job?$R;")?;
            return job_change(ctx).await;
        }
        normal_talk(ctx).await
    })
}

/// The normal talk once both books of the Sage Leader's request have been given.
fn normal_talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(Magic_Book::KnowledgeBookGiven) && pc.c_mask.test_flag(Magic_Book::MagicBookGiven)
        })?;
        if !done {
            return sage_request(ctx).await;
        }
        let opts = ["Look at the right bookshelf", "Look at the left bookshelf", "Look on top of the bookshelf", "What is a 'Recipe Book'?", "Do nothing"];
        match ctx.select("What would you like to do?", "", &opts).await? {
            n @ 1..=3 => bookshelf(ctx, n).await,
            4 => ctx.say_npc_t(SAGE, 131, RECIPE, "Sage Leader"),
            5 => ctx.say_npc_t(SAGE, 131, REST, "Sage Leader"),
            _ => Ok(()),
        }
    })
}

/// Cases 1-3 of both bookshelf menus: shops 102, 103, 187.
async fn bookshelf(ctx: &mut ScriptCtx, n: u8) -> ScriptResult {
    let (msg, shop) = match n {
        1 => (BUSY, 102),
        2 => (BUSY, 103),
        _ => (ETIQUETTE, 187),
    };
    ctx.say_npc_t(SAGE, 131, msg, "Sage Leader")?;
    ctx.open_shop_buy(shop).await
}

/// The Sage Leader's request: the bookshelf menu plus "Tell a story", which offers the book exchanges.
async fn sage_request(ctx: &mut ScriptCtx) -> ScriptResult {
    let opts = [
        "Look at the right bookshelf",
        "Look at the left bookshelf",
        "Look on top of the bookshelf",
        "What is a 'Recipe Book'?",
        "Tell a story",
        "Do nothing",
    ];
    match ctx.select("What would you like to do?", "", &opts).await? {
        n @ 1..=3 => bookshelf(ctx, n).await,
        4 => ctx.say_npc_t(SAGE, 131, RECIPE, "Sage Leader"),
        5 => {
            let (magic, knowledge, level) = ctx.pc_mut(|pc| {
                (pc.c_mask.test_flag(Magic_Book::MagicBookGiven), pc.c_mask.test_flag(Magic_Book::KnowledgeBookGiven), pc.level())
            })?;
            if !magic && level >= 25 {
                return book_exchange(ctx, Magic_Book::MagicBookGiven).await;
            }
            if !knowledge && level >= 15 {
                return book_exchange(ctx, Magic_Book::KnowledgeBookGiven).await;
            }
            ctx.say_npc_t(SAGE, 131, REST, "Sage Leader")
        }
        6 => ctx.say_npc_t(SAGE, 131, REST, "Sage Leader"),
        _ => Ok(()),
    }
}

/// The Sage Leader gives the Book of Knowledge or the Book of Magic for 100 or 200 Crest Paper.
async fn book_exchange(ctx: &mut ScriptCtx, flag: Magic_Book) -> ScriptResult {
    let (n, book, name, kind) = match flag {
        Magic_Book::KnowledgeBookGiven => (100, 60080000, "'Book of Knowledge'", "Knowledge"),
        Magic_Book::MagicBookGiven => (200, 60080100, "'Book of Magic'", "Magic"),
    };
    ctx.say_npc_t(
        SAGE,
        131,
        &format!(
            "Disaster! I'm out of 'Crest Paper'...$R;$PWhat to do?$R;$PIf you bring me {n} sheets of 'Crest Paper',$R;I'll exchange it for the {name} I wrote.$R;"
        ),
        "Sage Leader",
    )?;
    if ctx.count_item(CREST_PAPER)? < n {
        return Ok(());
    }
    if ctx.select(&format!("Want to exchange for the 'Book of {kind}'?"), "", &["Exchange", "Don't exchange"]).await? != 1 {
        return Ok(());
    }
    // security: the paper is re-checked after the menu wait and exchanged for the book in one step, so paper traded
    // away during the menu gives no book
    if ctx.count_item(CREST_PAPER)? < n {
        return Ok(());
    }
    if !ctx.exchange(&[(CREST_PAPER, n as u16)], &[(book, 1)])? {
        return ctx.say_npc_t(SAGE, 131, "Your bag is too full,$Rsort it out then come find me$R;", "Sage Leader");
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(flag, true))?;
    ctx.play_sound(2030, false, 100, 50)?;
    ctx.say_npc_t(0, 0, &format!("Got {name}!$R;"), " ")?;
    ctx.say_npc_t(SAGE, 131, "Good, good...$R;$RI'm busy! Don't disturb me again.$R;", "Sage Leader")
}

const EXPLANATION: &str = "'Job Change' means$R;using the power of the 'Forbidden Book'$Rto awaken the sealed job abilities$R;$RBecause your original 'Job' has$Rmore varied abilities hidden within.$R;$PThe 'Forbidden Book' has the power$Rto awaken the latent abilities of your job.$R;$PSomewhere in this world,$Ryou will surely find a memory funnel.$R;$RIt can awaken the latent abilities$Rin your heart and body$R;$PIf you want to recover your past experience,$R;use 'Memory Sand',$R;the more you use, the less your job level will decrease.$R;$PIf you want to keep your current experience,$Rchoose the skills to maintain.$R;$PNow you should know the true meaning of that book$R;$RJust open the book and you can change job.$R;";
const NOTES: &str = "$RTwo things to note$Rwhen changing 'Job'.$R;$PFirst, when 'Changing Jobs'$Rmake sure to choose 'Save Skills' as default$R;$P'Save Skills' are the 'Skills'$Rmaintained from your previous job after 'Job Change'$R;$RWhether transitioning from 'Tech Job' to 'Specialist Job'$R;or from 'Tech Job' to 'Specialist Job',$Ryou can take skills with you$R;$POne can be used per 10 job levels$R;$RSo, if you want to 'Change Jobs',$Rit's best when your 'Level' is a multiple of 10$R;$P'Save Skills' can be selected from$Rthe transferred skills in the 'Job Change Window'$R;$PDon't 'Change Jobs' too frequently in a short time$R;$POne more thing to note$R;$RWhen changing jobs,$Rthe 'Job LV' experience that hasn't reached 100%$Rwill be lost$R;$PEven 'Memory Sand' cannot recover it$R;$P'Job Change' right after leveling up$Rresults in the least experience loss$R;";

/// The job-switch menu.
fn job_change(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Change job", "Listen to explanation", "Notes for changing jobs", "Forget it"];
        match ctx.select("Change job?", "", &opts).await? {
            1 => {
                let (outfit_on, naked) = ctx.pc_mut(|pc| {
                    let inv = &pc.inventory;
                    (
                        inv.equipment(EquipSlot::UpperBody).is_some_and(|i| i.id == JOB_OUTFIT),
                        inv.equipments().iter().all(Option::is_none),
                    )
                })?;
                if outfit_on || naked {
                    return start_switch(ctx).await;
                }
                ctx.say(131, "$RYou can't change job while wearing equipment.$R;$RTake off what you're wearing first$R;")?;
                if ctx.pc_mut(|pc| pc.c_mask.test_flag(Technique::OutfitGiven))? {
                    return ctx.say(131, "$RAh, I should have given you the 'Job Change Outfit'.$R;$RPut it on and talk to me again.$R;");
                }
                if ctx.count_item(JOB_OUTFIT)? >= 1 {
                    return ctx.say(131, "$RIsn't that the 'Job Change Outfit' you're holding?$R;$RPut it on and talk to me again.$R;");
                }
                match ctx.select("Take it off?", "", &["Take it off", "No"]).await? {
                    1 => ctx.say(131, "Talk to me again after you take it off$R;"),
                    2 => {
                        ctx.say(131, "I'm already an old man.$R;$RWhat is there to be shy about?$R;$PFine, I'll give you this$R;")?;
                        if ctx.check_inventory(JOB_OUTFIT, 1)? {
                            ctx.pc_mut(|pc| pc.c_mask.set_flag(Technique::OutfitGiven, true))?;
                            // gift: once per character, guarded by OutfitGiven
                            ctx.give_item(JOB_OUTFIT, 1, 0, 0)?;
                            ctx.say(131, "Got 'Job Change Outfit'.$R;")?;
                            return ctx.say(131, "$RWearing this you can change job directly.$R;$RPut it on and talk to me again.$R;");
                        }
                        ctx.say(131, "Your bag is too full,$Rsort it out then come find me$R;")
                    }
                    _ => Ok(()),
                }
            }
            2 => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Technique::HeardExplanation, true))?;
                ctx.say(131, EXPLANATION)?;
                job_change(ctx).await
            }
            3 => {
                ctx.say(131, NOTES)?;
                job_change(ctx).await
            }
            4 => normal_talk(ctx).await,
            _ => Ok(()),
        }
    })
}

/// Starts the job switch.
async fn start_switch(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say(131, "$RIf you want to recover your past experience,$Ruse 'Memory Sand',$Rthe more you use,$Rthe less your job level decreases.$R;$RConnecting past and present$Ris true growth.$R;")?;
    // security: the book is re-checked after the menu waits, so a book dropped meanwhile allows no switch
    if ctx.count_item(FORBIDDEN_BOOK)? <= 0 {
        return Ok(());
    }
    // security: the reply handler takes the book in the same step as the switch, never after the wait
    if !ctx.job_switch(Some(FORBIDDEN_BOOK)).await? {
        return Ok(());
    }
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(4000)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.say(131, "Gave 'Forbidden Book'.$R;")?;
    ctx.say(131, "Job changed.$R;")?;
    Ok(())
}

// ---- Lower Town: Open-Air Warehouse Merchant (13000113) --------------------------------------------------------

/// Open Storage Merchant (13000113), Downtown (map 10024000).
pub const OPEN_STORAGE: EventDef = event_def(13000113, "Script.M10024000.S13000113", EventKind::Npc, open_storage);

fn open_storage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.select("Welcome to the open-air warehouse. What would you like to do?", "", &["Use warehouse", "Nothing"]).await? == 1 {
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}
