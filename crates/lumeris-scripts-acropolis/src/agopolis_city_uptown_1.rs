//! Uptown interiors: the Black Cathedral (Warlock guild and its idle NPCs), the Gem Shop and the Guild Palace lobby.

use futures::future::BoxFuture;
use lumeris_db::global::{PcJob, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Acropolisut_01, Job2X_08, JobBasic_08, Puppet_01, Sinker};

/// The body of an NPC without dialog: the click only ends the event.
fn silent(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Black Sanctuary: Black Cathedral Priest (11000042) -----------------------------------------------------------

const PRIEST: &str = "Black Cathedral Priest";
const EMPTY_HEART: u32 = 10047201;
const TIN_HEART: u32 = 10047200;
const DARK_BROOCH: u32 = 50050600;
const CINNAMON_CAN: u32 = 10034000;
const DARK_FEATHER: u32 = 10018209;
const INTRO_OPTIONS: [&str; 4] =
    ["I want to become a 'Warlock'!", "What kind of job is a 'Warlock'?", "Quest Counter", "Nothing"];
const SEE_BLACK: &str = "In the 'Lower City' of this town,$R;there's a person familiar with 'Dark Magic'.$R;$PHis name is 'Black'.$R;$RGo see that fellow first,$R;then come back to me!$R;";
const TOO_DIFFICULT: &str = "......$R;$PIt's still too difficult for you$R;";
const PUT_ON_CLOTHES: &str = "......$R;$PPut on some clothes...$R;";
const OFFERINGS: &str = "The offerings to darkness$R;'Cinnamon Can' and 'Dark Wing Feather'$R;are all prepared!$R;$PIn that case, I'll recognize you as$R;a 'Cabalist'...$R;";
const SCARED: &str = "...Scared?$RHeh heh heh...$R;";

/// Black Cathedral Priest (11000042), Black Sanctuary (map 30121000): Tin Heart crafting, the Warlock job change,
/// the Warlock quest counter and shop, and the Cabalist job change.
pub const BLACK_CATHEDRAL_PRIEST: EventDef =
    event_def(11000042, "Script.M30121000.S11000042", EventKind::Npc, black_cathedral_priest);

fn black_cathedral_priest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "......$R;$PThis is the Black Cathedral,$R;the headquarters of the Warlock Guild.$R;", PRIEST)?;

        if ctx.count_item(EMPTY_HEART)? >= 1 {
            ctx.say(131, "......$R;$PYou want to instill a soul into the 'Heart Vessel'??$R;$RHeh heh heh...$R;There must be a price to pay, right?$R;")?;
            if ctx.select("What will you offer?", "", &["Attack 1", "Magic 1", "Agility 1", "Give up"]).await? != 4 {
                // security: the vessel is taken again after the menu; one dropped meanwhile ends the dialog
                if !ctx.exchange(&[(EMPTY_HEART, 1)], &[(TIN_HEART, 1)])? {
                    return Ok(());
                }
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Puppet_01::GotTinHeart, true))?;
                ctx.say(131, "Hmm...$R;Since you're already prepared, then accept it$R;")?;
                ctx.play_sound(4006, false, 100, 50)?;
                ctx.say(131, "Got 'Tin Heart'!$R;")?;
                ctx.say(131, "I admire those who give their all and never give up$R;So no extra requirements$R;$RThis time, consider it half-paid, half-gifted$R;")?;
            }
            return Ok(());
        }

        let (succeeded, is_warlock, chose, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_08::JobChangeSucceeded),
                c.test_flag(JobBasic_08::IsMagicStriker),
                c.test_flag(JobBasic_08::ChoseMagicStriker),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !is_warlock {
            return warlock_finish(ctx);
        }

        if job == PcJob::NOVICE {
            if chose && !is_warlock {
                return warlock_quest(ctx).await;
            }
            return warlock_intro(ctx).await;
        }

        if basic == PcJob::WARLOCK {
            ctx.say_t(131, &format!("{name}......$R;...... what is it?$R;"), PRIEST)?;
            match ctx.select("What do you want?", "", &["Quest Counter", "Buy Norsen Entry Permit", "Change Job", "Nothing"]).await? {
                1 => {
                    // intentional: the first branch runs only when the flag is already set, and nothing else sets it
                    if ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::AskedPriestAboutQuestCounter))? {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::AskedPriestAboutQuestCounter, true))?;
                        ctx.say_t(131, "......$R;$PFor those belonging to the guild,$R;I introduce various matters...$R;$PYou know what happens after a failure?$R;$RHe really is far too arrogant.$R;", PRIEST)?;
                    } else {
                        ctx.say_t(131, "......$R;Already done...$R;", PRIEST)?;
                        ctx.handle_quest(12).await?;
                    }
                }
                2 => ctx.say(131, "Heading to Norsen?$R;")?,
                3 => {
                    cabalist_change(ctx).await?;
                    ctx.open_shop_buy(82).await?;
                }
                _ => {}
            }
            return Ok(());
        }
        ctx.say(131, "...... It's already too late...... everything is too late...$R;")
    })
}

/// The Warlock introduction for novices; choosing to become one marks the choice.
async fn warlock_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I am...$R;$Rthe Warlock Master who runs the Warlock Guild.$R;$PYou're a beginner, aren't you?$R;", PRIEST)?;
    let mut selection = ctx.select("What do you want?", "", &INTRO_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                let (race, darkened) = ctx.pc_mut(|pc| {
                    pc.c_mask.set_flag(JobBasic_08::ChoseMagicStriker, true);
                    (pc.race, pc.c_mask.test_flag(JobBasic_08::HeartDarkenedBySpirit))
                })?;
                if race == PcRace::Titania {
                    if !darkened {
                        ctx.say_t(131, "To become a qualified Warlock,$R;you must possess the 'Dark Attribute' within your heart.$R;$PSeek out the 'Dark Spirit' that exists$R;somewhere in this world,$R;have it bestow the 'Dark Attribute' upon you,$R;and then come find me again...$R;", PRIEST)?;
                    } else {
                        ctx.say_t(131, "......$R;$PHave you understood?$R;", PRIEST)?;
                        ctx.say_t(131, "In the 'Lower City' of this town,$R;there's a person familiar with 'Dark Magic'.$R;$PHis name is 'Heibaite'.$R;$RGo see that fellow first,$R;then come back to me!$R;", PRIEST)?;
                    }
                } else {
                    ctx.say_t(131, SEE_BLACK, PRIEST)?;
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "......$R;$PWe are mages of the dark...$R;$RWarlocks suit Titania or Dominion better,$R;the races with stronger magic power.$R;$PEspecially Dominion has the greatest advantage!$R;Because they innately possess the 'Dark Attribute'...$R;$RSo there are many Dominions among Warlocks...$R;$PConversely, races other than Dominion$R;have to suffer a lot to become Warlocks!$R;$RDo you understand?$R;", PRIEST)?;
                if ctx.select("Any further questions?", "", &["Could you explain in more detail?", "I understand"]).await? == 1 {
                    ctx.say_t(131, "A 'Warlock' is a job that uses 'Dark Magic'.$R;$PIn 'Dark Magic', offensive magic is more common.$R;$RBy using 'Dark Magic' from a distance,$R;you can secure victory with ease$R;without taking any damage...$R;$PAt the same time, Warlocks are versatile...$R;$RIf you prefer, you can take up a weapon$R;and engage enemies in close combat...$R;$PIf the Warlock chooses to enhance their own power,$R;even undead monsters will steer clear of them.$R;", PRIEST)?;
                }
            }
            3 => ctx.say_t(131, "......$R;$PThis place only handles quests for 'Warlocks'...$R;", PRIEST)?,
            _ => {}
        }
        selection = ctx.select("What do you want?", "", &INTRO_OPTIONS).await?;
    }
    Ok(())
}

/// The Warlock quiz, then the job change once it is passed.
async fn warlock_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_08::QuestDone))? {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_08::HeardDarkMagicLesson))? {
            quiz(ctx).await?;
        } else {
            ctx.say_t(131, "In the 'Lower City' of this town,$R;there's a person familiar with dark knowledge.$R;$PHis name is 'Black'.$R;$RGo see that fellow first,$R;then come back to me!$R;$PDon't make me repeat myself...$R;", PRIEST)?;
        }
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_08::QuestDone), pc.c_mask.test_flag(JobBasic_08::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return warlock_change(ctx).await;
    }
    Ok(())
}

/// Three questions on dark magic; a wrong answer sends the PC back to Black.
async fn quiz(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "...$R;$RIt seems you've come after hearing the news...$R;$RThen let me give you a small test!$R;Please answer the questions I ask.$R;$PWhat is the opposing attribute of 'Dark Attribute'?$R;", PRIEST)?;
    match ctx.select("What is the opposing attribute of 'Dark Attribute'?", "", &["Light Attribute", "Holy Attribute", "None"]).await? {
        1 | 2 => return wrong_answer(ctx),
        3 => {}
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Indeed...$R;$RAt first glance, all attributes seem to have opposing relationships,$R;but in reality that's not the case...,;$PPlease answer my next question.$R;$RWhich attribute is incompatible with 'Dark Magic'?$R;", PRIEST)?;
    match ctx.select("Which attribute is incompatible with 'Dark Magic'?", "", &["Light Attribute", "Water Attribute", "Dark Attribute"]).await? {
        1 => {}
        2 | 3 => return wrong_answer(ctx),
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Correct! That's a very commonly used spell...$R;Be sure to remember it well!$R;$PNow the next question...;What equipment can a Warlock use?$R;", PRIEST)?;
    match ctx.select("What equipment can a Warlock use?", "", &["Dagger", "Axe", "Spear"]).await? {
        1 => {}
        2 | 3 => return wrong_answer(ctx),
        _ => return Ok(()),
    }

    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(131, "Correct answer...$R;$PHmm... seems your information gathering wasn't bad.$R;$PVery well! I'll let you join the ranks of Warlocks...;$RDo you really wish to become a 'Warlock'?$R;", PRIEST)?;
    if ctx.select("Change job to 'Warlock'?", "", &["Become a 'Warlock'", "Forget it"]).await? == 1 {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::QuestDone, true))?;
    }
    Ok(())
}

fn wrong_answer(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::HeardDarkMagicLesson, false))?;
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say_t(131, "......$R;$RGo back to 'Black' and$R;learn more before returning!$R;", PRIEST)
}

/// The Warlock job change; the crest needs a PC without equipment.
async fn warlock_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "This is the 'Warlock Crest', symbol of the 'Warlock',$R;please keep it safe!$R;", PRIEST)?;
    let (naked, job) = ctx.pc_mut(|pc| (pc.inventory.equipments().iter().all(Option::is_none), pc.job))?;
    if !naked {
        return ctx.say_t(131, "The crest is branded onto the skin,$R;remove your equipment first.$R;", PRIEST);
    }
    // security: the PC must still be a novice after the quiz menus
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "......$R;$P...... It's done,$R;you have become a 'Warlock'.$R;Heh heh heh...$R;", PRIEST)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::WARLOCK).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to 'Warlock'!$R;", " ")?;
    ctx.say_t(131, "$PI'll give you the symbol of darkness's companion.$R;$RPut on some clothes first...$R;", PRIEST)
}

/// After the Warlock job change: the Dark Brooch and the Dark Magic skill, once, to a PC wearing clothes.
fn warlock_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    let dressed = ctx.pc_mut(|pc| pc.inventory.equipments().iter().any(Option::is_some))?;
    if !dressed {
        return ctx.say_t(131, "Please put on your clothes first.$R;", PRIEST);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_08::IsMagicStriker, true))?;
    ctx.say_t(131, "Here's the proof of being darkness's companion...$R;", PRIEST)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsMagicStriker set above
    ctx.give_item(DARK_BROOCH, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Got 'Dark Brooch'!$R;", " ")?;
    ctx.learn_skill(3083, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Dark Magic'!$R;", " ")?;
    ctx.say_t(131, "There's no turning back now...$R;$RHeh heh heh...$R;", PRIEST)
}

/// The Cabalist job change for Warlocks of job level 30 or more, paid with a Cinnamon Can and a Dark Wing Feather.
async fn cabalist_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, done, naked, job, job_lv) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_08::JobChangeStarted),
            pc.c_mask.test_flag(Job2X_08::JobChangeDone),
            pc.inventory.equipments().iter().all(Option::is_none),
            pc.job,
            pc.job_level1(),
        )
    })?;
    if done {
        if naked {
            return ctx.say(131, PUT_ON_CLOTHES);
        }
        return ctx.say(131, TOO_DIFFICULT);
    }
    if job != PcJob::WARLOCK || job_lv <= 29 {
        return ctx.say(131, TOO_DIFFICULT);
    }
    if !started {
        if naked {
            return ctx.say(131, PUT_ON_CLOTHES);
        }
        ctx.say(131, "......$R;$PYour darkness has also... grown quite deep...$R;")?;
        ctx.say(131, OFFERINGS)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_08::JobChangeStarted, true));
    }
    if ctx.count_item(CINNAMON_CAN)? < 1 || ctx.count_item(DARK_FEATHER)? < 1 {
        return ctx.say(131, OFFERINGS);
    }
    ctx.say(131, "......$R;$PHmm...$R;$PVery well...$R;I recognize you as a 'Cabalist'!$R;$RDo you really wish to become a Cabalist?$R;")?;
    loop {
        match ctx.select("Change job?", "", &["Become a Cabalist!", "Notes on changing jobs", "No"]).await? {
            1 => {
                ctx.say(131, "I give you the 'Cabalist Crest',$R;symbol of the 'Cabalist'$R;")?;
                if !ctx.pc_mut(|pc| pc.inventory.equipments().iter().all(Option::is_none))? {
                    return ctx.say(131, "The crest is branded onto the skin$R;Remove your equipment first$R;");
                }
                match ctx.select("Change job?", "", &["Become a Cabalist!", "No"]).await? {
                    1 => {
                        // security: job, level, quest state, bare body and both offerings are read again after the
                        // menus; anything changed meanwhile ends the dialog with nothing taken
                        let ok = ctx.pc_mut(|pc| {
                            pc.job == PcJob::WARLOCK
                                && pc.job_level1() > 29
                                && !pc.c_mask.test_flag(Job2X_08::JobChangeDone)
                                && pc.inventory.equipments().iter().all(Option::is_none)
                        })?;
                        if !ok || ctx.count_item(CINNAMON_CAN)? < 1 || ctx.count_item(DARK_FEATHER)? < 1 {
                            return Ok(());
                        }
                        ctx.take_item(CINNAMON_CAN, 1)?;
                        ctx.take_item(DARK_FEATHER, 1)?;
                        ctx.set_jexp(0)?;
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_08::JobChangeDone, true))?;
                        ctx.change_player_job(PcJob::CABALIST).await?;
                        ctx.play_sound(3087, false, 100, 50)?;
                        ctx.show_effect(4131)?;
                        ctx.wait(4000)?;
                        ctx.say(131, "......$R;$P...... It's done$R;You are now a 'Cabalist'!$R;$RHeh heh heh...$R;")?;
                        ctx.play_sound(4012, false, 100, 50)?;
                        ctx.say(131, "Changed job to 'Cabalist'!$R;")?;
                    }
                    2 => ctx.say(131, SCARED)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => ctx.say(131, "If you change job to 'Cabalist'$R;your level will become 1...$R;$RBut after the change, the skills$R;and skill points you have won't change$R;$PAlso... skills you haven't mastered before changing$R;can no longer be trained after the change$R;$RFor example, if you change at Job LV 30,$R;skills above the original Job LV 30$R;can no longer be trained after the change...$R;$PThink it over carefully...$R;")?,
            3 => return ctx.say(131, SCARED),
            _ => {}
        }
    }
}

// ---- Black Sanctuary: idle NPCs -----------------------------------------------------------------------------------

/// Skill Shop (12001078), Black Sanctuary (map 30121000): no dialog.
pub const SKILL_SHOP_078: EventDef = event_def(12001078, "Script.M30121000.S12001078", EventKind::Npc, silent);

/// Skill Shop (12001079), Black Sanctuary (map 30121000): no dialog.
pub const SKILL_SHOP_079: EventDef = event_def(12001079, "Script.M30121000.S12001079", EventKind::Npc, silent);

/// Stamp Rally Member (13000004), Black Sanctuary (map 30121000): no dialog.
pub const STAMP_RALLY_MEMBER: EventDef = event_def(13000004, "Script.M30121000.S13000004", EventKind::Npc, silent);

// ---- Jewelry Shop: Gem Merchant (11000043) ------------------------------------------------------------------------

const JEWELER: &str = "Jewel Merchant";
const ALLOY: u32 = 10019302;
const PIN: u32 = 10038101;
const PENDANT: u32 = 50050102;
const GEM_WITH_OBJECT: u32 = 10011501;
const ORE_SPIRIT: u32 = 10011500;
const COME_AGAIN: &str = "Please come again!$R;";

/// Gem Merchant (11000043), Jewelry Shop (map 30021000): Sidi's Pendant commission, the Ore Spirit polish, the
/// accessory shop and accessory crafting.
pub const GEM_MERCHANT: EventDef = event_def(11000043, "Script.M30021000.S11000043", EventKind::Npc, gem_merchant);

fn gem_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // intentional: the entry test reads the account mask, the pendant steps the character mask
        let pendant = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(Sinker::GotPin) && !pc.a_mask.test_flag(Sinker::JewelerGavePendant)
        })?;
        if pendant && ctx.count_item(ALLOY)? > 0 && ctx.count_item(PIN)? > 0 {
            sidi_pendant(ctx).await?;
        }
        if ctx.count_item(GEM_WITH_OBJECT)? > 0 {
            ore_spirit(ctx).await?;
        }
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::TalkedToJeweler))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToJeweler, true))?;
            ctx.say_t(131, "We offer Accessory Crafting, Gem Polishing,$R;and Metalworking services here.$R;$PIf you bring your own materials,$R;we will craft them for you free of charge.$R;", JEWELER)?;
        }
        match ctx.select("What are you looking for?", "", &["Buy", "Sell", "Commission Accessory Crafting", "Nothing"]).await? {
            1 => {
                ctx.open_shop_buy(18).await?;
                ctx.say_t(131, COME_AGAIN, JEWELER)
            }
            2 => {
                ctx.open_shop_sell(18).await?;
                ctx.say_t(131, COME_AGAIN, JEWELER)
            }
            3 => ctx.synthese(2018, 5, false).await,
            4 => ctx.say_t(131, COME_AGAIN, JEWELER),
            _ => Ok(()),
        }
    })
}

/// Polishes a Gem Containing Unknown Object into an Action Doll Ore Spirit.
async fn ore_spirit(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Customer!$R;$RIs that thing in your hand$R;a 'Gem Containing Unknown Object'?$R;", JEWELER)?;
    match ctx.select("Is that a 'Gem Containing Unknown Object' in your hand?", "", &["Yes", "No"]).await? {
        1 => {
            ctx.say_t(131, "Inside this gem,$R;the soul of an otherworldly creature$R;from another world resides.$R;$PIf you polish it sincerely,$R;legend says it will lend its great power$R;to the one who polishes it.$R;$PHow about it?$R;$RI can't promise it'll work,$R;but would you like to try polishing it?$R;", JEWELER)?;
            match ctx.select("Want to try polishing it?", "", &["Polish it", "Forget it"]).await? {
                1 => {
                    // fade out = 1, in = 0; effect black = 0
                    ctx.fade(1, 0)?;
                    ctx.wait(1000)?;
                    ctx.play_sound(2213, false, 100, 50)?;
                    ctx.wait(3000)?;
                    ctx.play_sound(2213, false, 100, 50)?;
                    ctx.wait(3000)?;
                    ctx.fade(0, 0)?;
                    ctx.play_sound(4006, false, 100, 50)?;
                    // security: the gem is taken in the same step as the reward; one dropped meanwhile ends the dialog
                    if !ctx.exchange(&[(GEM_WITH_OBJECT, 1)], &[(ORE_SPIRIT, 1)])? {
                        return Ok(());
                    }
                    ctx.say_npc_t(0, 0, "The 'Gem Containing Unknown Object'$R;transformed into 'Action Doll Ore Spirit'!$R;", " ")?;
                    ctx.say_t(131, "Wow... it's truly beautiful!$R;$RBe sure to treasure it well!!$R;", JEWELER)
                }
                2 => ctx.say_t(131, "You think the original looks pretty too?$R;", JEWELER),
                _ => Ok(()),
            }
        }
        2 => ctx.say_t(131, "Ah... my apologies!!$R;$RIt seems I was... mistaken.$R;", JEWELER),
        _ => Ok(()),
    }
}

/// Sidi's Pendant: hands over a crafted pendant, or crafts one from the alloy, the pin and 10,000 gold.
async fn sidi_pendant(ctx: &mut ScriptCtx) -> ScriptResult {
    let ready = ctx.pc_mut(|pc| {
        pc.c_mask.test_flag(Sinker::PendantCrafted) && !pc.c_mask.test_flag(Sinker::JewelerGavePendant)
    })?;
    if ready {
        return hand_over_pendant(ctx);
    }
    ctx.say_t(131, "What lovely metal!$R;And you also have a 'Pin'?!$R;$RLet me craft it into a 'Pendant' for you!$R;$PJust give me 'that metal', the 'Pin',$R;and a crafting fee of 10,000 gold,$R;and I'll make it into a 'Pendant' for you!!", JEWELER)?;
    if ctx.select("Want it crafted?", "", &["Craft", "Don't craft"]).await? != 1 {
        return Ok(());
    }
    ctx.say_t(131, "Then hand everything over to me!$R;", JEWELER)?;
    if ctx.pc_mut(|pc| pc.gold())? < 10000 {
        return ctx.say_t(131, "Really now! You don't have enough money!$R;", JEWELER);
    }
    // security: the alloy and the pin are counted again after the menu; without them nothing is taken or crafted
    if ctx.count_item(ALLOY)? < 1 || ctx.count_item(PIN)? < 1 {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Sinker::PendantCrafted, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.take_item(ALLOY, 1)?;
    ctx.take_item(PIN, 1)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 10000))?;
    ctx.say_npc_t(0, 0, "Gave him the 'Unknown Alloy Fragment' and the 'Pin'!$R;", " ")?;
    ctx.say_t(131, "Here! All done!$R;", JEWELER)?;
    if ctx.check_inventory(PENDANT, 1)? {
        return hand_over_pendant(ctx);
    }
    ctx.say_t(131, "Your bag is too full, I can't give it to you!$R;", JEWELER)
}

fn hand_over_pendant(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Sinker::JewelerGavePendant, true))?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: paid by the crafting commission; JewelerGavePendant set above stops a second pickup
    ctx.give_item(PENDANT, 1, 0, 0)?;
    ctx.say_t(131, "Got 'Sidi's Pendant'!$R;", " ")?;
    ctx.say_t(131, "This metal seems to hold a special power!$R;$RThis power will surely protect you well!$R;$PWe look forward to seeing you again!!$R;", JEWELER)
}

// ---- Guild Palace Lobby 1F: Guild Palace Guide (11000000) ---------------------------------------------------------

const GUIDE: &str = "Guild Palace Guide";
const FLOORS: [&str; 6] = ["Main Atrium", "2nd Floor", "3rd Floor", "4th Floor", "5th Floor", "Nothing"];
const LOOK_AROUND: &str = "Feel free to look around then.$R;";

/// Guild Palace Guide (11000000), Guild Palace Lobby 1F (map 30110000): explains the Guild Palace and its floors.
pub const GUILD_PALACE_GUIDE: EventDef =
    event_def(11000000, "Script.M30110000.S11000000", EventKind::Npc, guild_palace_guide);

fn guild_palace_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Acropolisut_01::TalkedToGuildPalaceGuide))? {
            return guide_first_talk(ctx).await;
        }
        ctx.say_t(131, "Welcome to the Guild Palace!$R;", GUIDE)?;
        let mut selection = ctx.select("Which area would you like to hear about?", "", &FLOORS).await?;
        while selection != 6 {
            let text = match selection {
                1 => "This is the Main Atrium!$R;$RI'm the Guild Palace Guide,$R;and the teleporters to each floor are right here.$R;",
                2 => "The 2nd floor houses the warrior-class guilds!$R;$RIf you'd like to visit the Swordsman, Knight, Thief,$R;or Archer guilds,$R;please head up to the 2nd floor.$R;",
                3 => "The 3rd floor is mostly production-class guilds!$R;$RIn addition,$R;there's the Magic Guild for mages and elementalists.$R;$PIf you'd like to visit the Magic, Farmer, Miner,$R;or Smith guilds,$R;please head up to the 3rd floor.$R;",
                4 => "The 4th floor is full of production-class guilds!$R;$RIf you'd like to visit the Merchant, Alchemist, Adventurer,$R;or Doll Master guilds,$R;please head up to the 4th floor.$R;",
                5 => "The 5th floor is a dedicated area$R;set aside to host friends from other worlds!$R;$RSo our Emil friends$R;are unable to enter.$R;",
                _ => "",
            };
            if !text.is_empty() {
                ctx.say_t(131, text, GUIDE)?;
            }
            selection = ctx.select("Which area would you like to hear about?", "", &FLOORS).await?;
        }
        ctx.say_t(131, LOOK_AROUND, GUIDE)
    })
}

async fn guide_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    ctx.say_t(131, &format!("{name}, welcome!$R;$RWelcome to the Guild Palace!$R;$PIs this your first time here?$R;$RWould you like to hear about the Guild Palace?$R;"), GUIDE)?;
    match ctx.select("Want to hear about the Guild Palace?", "", &["Yes, please", "No thanks"]).await? {
        1 => {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Acropolisut_01::TalkedToGuildPalaceGuide, true))?;
            ctx.say_t(131, "The Guild Palace is a five-story building$R;filled with offices for various guilds!$R;$POur main business is processing$R;guild membership applications$R;and handling quest assignments.$R;$PFor information on each profession,$R;ask at the guild headquarters from the 2nd to 4th floor!$R;$POh, and the 5th floor is reserved$R;for friends from other worlds!$R;$RSo our Emil friends$R;are unable to enter.$R;", GUIDE)
        }
        2 => ctx.say_t(131, LOOK_AROUND, GUIDE),
        _ => Ok(()),
    }
}

pub static EVENTS: &[EventDef] = &[
    BLACK_CATHEDRAL_PRIEST,
    SKILL_SHOP_078,
    SKILL_SHOP_079,
    STAMP_RALLY_MEMBER,
    GEM_MERCHANT,
    GUILD_PALACE_GUIDE,
];
