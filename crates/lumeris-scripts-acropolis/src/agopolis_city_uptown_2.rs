//! Guild Palace 2F: the floor guide and the Archer, Knight and Swordsman guild headmasters with their basic and
//! advanced job changes.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{Job2X_01, Job2X_02, Job2X_04, JobBasic_02, JobBasic_04, JobBasic01};

/// True when the PC wears no equipment.
fn naked(pc: &mut lumeris_db::actor::ActorPc) -> bool {
    pc.inventory.equipments().iter().all(Option::is_none)
}

/// The certificate from Old Man Phoenix for the Sword Saint and Paladin job changes.
pub const ADVANCE_CERT: u32 = 10020600;

// ---- Archer Guild: Archer Headmaster (11000018) -------------------------------------------------------------------

const ARCHER: &str = "Archer Headmaster";
pub const HOMEMADE_ARROW: u32 = 10026401;
pub const PRACTICE_BOW: u32 = 60090050;
pub const WAIST_QUIVER: u32 = 50070400;
pub const HUNTER_CERT: u32 = 10020751;
const ARCHER_OPTIONS: [&str; 4] =
    ["I want to become an Archer!", "What kind of job is an Archer?", "Quest desk", "Nothing"];
const ARROW_TASK: &str = "Materials are one 'Cuckoo Feather' + one 'Branch.'$R;Find the 'Weapon Shop Clerk' to make a 'Homemade Arrow,'$R;then bring one back to show me.$R;";
const CREST_ETCHED: &str = "The crest is etched onto skin,$R;so please remove your equipment first.$R;";
const GEAR_ON: &str = "Put your gear on first, then come talk to me.";

/// Archer Headmaster (11000018), Archer Guild (map 30043000): the Archer job change, tips, the archer and
/// entry-permit shops and the Hunter job change.
pub const ARCHER_HEADMASTER: EventDef =
    event_def(11000018, "Script.M30043000.S11000018", EventKind::Npc, archer_headmaster);

fn archer_headmaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "This is the Archer Guild...$R;Heh heh!$R;", ARCHER)?;
        let (succeeded, is_archer, chose, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_04::JobChangeSucceeded),
                c.test_flag(JobBasic_04::IsArcher),
                c.test_flag(JobBasic_04::ChoseArcher),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !is_archer {
            return archer_finish(ctx);
        }
        if job == PcJob::NOVICE {
            if chose && !is_archer {
                return archer_quest(ctx).await;
            }
            return archer_intro(ctx).await;
        }
        if basic == PcJob::ARCHER {
            ctx.say(131, &format!("{name}?$R;$RHeh heh$R;How have you been?$R;"))?;
            let options =
                ["I want to advance!", "Hear adventure tips", "Buy items", "Buy entry permit", "Nothing"];
            match ctx.select("What would you like to do?", "", &options).await? {
                1 => hunter_change(ctx).await?,
                2 => ctx.say(131, "Arrows not landing accurately?$R;$RIn that case, click on a monster$R;before firing and give it a try.$R;$PWhen the red power gauge is full$R;your accuracy goes up$R;$RDefinitely give it a try.$R;")?,
                3 => ctx.open_shop_buy(67).await?,
                4 => ctx.open_shop_buy(105).await?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Archer introduction for novices; accepting the task marks the choice.
async fn archer_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I'm the Archer Headmaster, in charge of all archers.$R;$POh, are you a beginner?$R;$RWould you like to become an Archer?$R;Listen to my explanation first.$R;", ARCHER)?;
    let mut selection = ctx.select("What would you like to do?", "", &ARCHER_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "Want to become an Archer?$R;$Is that so,$R;then try crafting one 'Homemade Arrow.'$R;$PShow me you've got the talent to be an Archer.$R;", ARCHER)?;
                match ctx.select("Will you accept?", "", &["No problem", "I'd rather not"]).await? {
                    1 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_04::ChoseArcher, true))?;
                        ctx.say_t(131, ARROW_TASK, ARCHER)?;
                    }
                    2 => ctx.say_t(131, "Is that so?$R;$RAn Archer making their own weapons is essential.$R;", ARCHER)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "The Archer class suits$R;Emils and Dominions best!$R;$RDo you want to keep listening?$R;", ARCHER)?;
                if ctx.select("Want to hear more?", "", &["Yes please", "No thanks"]).await? == 1 {
                    ctx.say_t(131, "An 'Archer' is a class that uses arrows.$R;$RGreat at long-range attacks,$R;so you basically can't be hurt.$R;$POn the flip side, in close combat,$R;you're at a real disadvantage.$R;$PBut in the future you can become$R;a 'Gunslinger' who uses pistols!$R;$RSo just hang in there for now!$R;$PThe Archer Guild doesn't hand out quests like other guilds.$R;$RTo find work,$R;head to the Cafe$R;or take on escort jobs for production classes,$R;to earn your pay!$R;", ARCHER)?;
                }
            }
            3 => ctx.say_t(131, "Once you become an Archer, I'll introduce you to quests.$R;", ARCHER)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &ARCHER_OPTIONS).await?;
    }
    Ok(())
}

/// The Homemade Arrow task, then the job change once it is handed over.
async fn archer_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_04::QuestDone))? {
        hand_over_arrow(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_04::QuestDone), pc.c_mask.test_flag(JobBasic_04::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return archer_change(ctx).await;
    }
    Ok(())
}

async fn hand_over_arrow(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(HOMEMADE_ARROW)? <= 0 {
        return ctx.say_t(131, ARROW_TASK, ARCHER);
    }
    ctx.say_t(131, "That really is a 'Homemade Arrow.'$R;$RYou're really impressive!$R;$PI'm starting to look forward to your future.$R;$RSince you've completed the task,$R;from now on, you're an Archer.$R;", ARCHER)?;
    match ctx.select("Become an Archer?", "", &["Become an Archer", "Maybe not yet"]).await? {
        1 => {
            // security: the arrow is counted again after the menu; without it nothing is marked
            if ctx.count_item(HOMEMADE_ARROW)? < 1 {
                return Ok(());
            }
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.take_item(HOMEMADE_ARROW, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_04::QuestDone, true))?;
            ctx.say_npc_t(0, 0, "Handed over 'Homemade Arrow'!$R;", " ")
        }
        2 => ctx.say_t(131, "If you change your mind, come talk to me again.$R;", ARCHER),
        _ => Ok(()),
    }
}

/// The Archer job change; the crest needs a PC without equipment.
async fn archer_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then! I'll give you the$R;'Archer Crest' that represents the class!$R;", ARCHER)?;
    let (bare, job) = ctx.pc_mut(|pc| (naked(pc), pc.job))?;
    if !bare {
        return ctx.say_t(131, CREST_ETCHED, ARCHER);
    }
    // security: the PC must still be a novice after the task menu
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_04::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PWonderful!$R;A beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our Archer.$R;", ARCHER)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::ARCHER).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to Archer!$R;", " ")?;
    ctx.say_t(131, "I have a small gift for you!$R;Put your gear back on, then come talk to me.$R;$RAnd don't forget to sort out your inventory!$R;", ARCHER)
}

/// After the Archer job change: the Practice Bow, the Waist Quiver and a skill, once, to a PC wearing gear.
fn archer_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(naked)? {
        return ctx.say_t(131, GEAR_ON, ARCHER);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_04::IsArcher, true))?;
    ctx.say_t(131, "Here's the 'Practice Bow' and 'Waist Quiver' for you.$R;$RYou'd better keep up the good work!$R;", ARCHER)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsArcher set above
    ctx.give_item(PRACTICE_BOW, 1, 0, 0)?;
    // gift: once per character, guarded by IsArcher set above
    ctx.give_item(WAIST_QUIVER, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Practice Bow' and 'Waist Quiver'!$R;", " ")?;
    ctx.learn_skill(2035, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Throwing Weapon Crafting'!$R;", " ")
}

/// The Hunter job change for Archers of job level 30 or more, paid with the Hunter Certification.
async fn hunter_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let (started, job, job_lv) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(Job2X_04::JobChangeStarted), pc.job, pc.job_level1()))?;
    if ctx.count_item(HUNTER_CERT)? >= 1 && started && job == PcJob::ARCHER {
        ctx.say(131, "There you are, how did the exam go?$R;$PHeh heh! That's the 'Hunter Certification.'$R;$RFrom now on,$R you'll be the much-envied 'Hunter.'$R;")?;
        return hunter_choice(ctx).await;
    }
    if started && job == PcJob::ARCHER {
        return ctx.say(131, "The Hunter advancement exam is at$R;the 'Acronia East Coast.'$R;$RGo to the merchant tent on the east coast$R;and find 'Miss Pamela,'$R;take the advancement exam from her.$R;$POnce you get the Hunter Certification from her$R;you'll be recognized as a 'Hunter.'$R;");
    }
    if job_lv > 29 && job == PcJob::ARCHER {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_04::JobChangeStarted, true))?;
        return ctx.say(131, "You've finally met the requirements for an advanced class$R;$PYes.$R;$RFrom Archer to 'Hunter.'$R;");
    }
    ctx.say(131, "No good,$R;with your current strength, advancing is too much,$R;go gather more experience first.$R;")
}

async fn hunter_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = ["I want to become a Hunter", "Hear about Hunter precautions", "Maybe not yet"];
    loop {
        match ctx.select("Really change jobs?", "", &options).await? {
            1 => {
                ctx.say(131, "Then I'll mark you with the$R;'Hunter Crest' that represents the class.$R;")?;
                let (bare, ok) = ctx.pc_mut(|pc| {
                    (naked(pc), pc.job == PcJob::ARCHER && pc.c_mask.test_flag(Job2X_04::JobChangeStarted))
                })?;
                if !bare {
                    return ctx.say(131, "...$R;Defense too high makes etching impossible.$R;Please change into lighter clothes and come back.$R;");
                }
                // security: job and quest state are read again after the menu; a change meanwhile ends the dialog
                if !ok {
                    return Ok(());
                }
                ctx.take_item(HUNTER_CERT, 1)?;
                ctx.change_player_job(PcJob::STRIKER).await?;
                ctx.set_jexp(0)?;
                ctx.play_sound(3087, false, 100, 50)?;
                ctx.show_effect(4131)?;
                ctx.wait(4000)?;
                ctx.say(131, "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Hunter.'$R;")?;
                ctx.play_sound(4012, false, 100, 50)?;
                ctx.say(131, "You've changed jobs to Hunter.$R;")?;
                return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_04::JobChangeDone, true));
            }
            2 => ctx.say(131, "Let me make this clear first.$R;If you become a 'Hunter,'$R your job level resets to 1.$R;$PArcher skills can still be learned after advancing.$R;$RBut there's something to note,$R listen carefully.$R;$P'Skill points' are completely separate$R from job level.$R;$RSkill points earned learning Archer skills$R;only accumulate while your class is Archer$R;$PAfter advancing they don't disappear$R;but Archer skill points won't go up anymore$R;$PSame as skill points,$R;after advancing the Archer skill learning level$R won't go up either.$R;$PIn other words,$R aside from skills you learn now,$R;you can't learn them later.$R;$RIf there are skills you still want,$R learn them before advancing.$R;")?,
            _ => return Ok(()),
        }
    }
}

// ---- Guild Palace 2F: Guild Palace Guide (11000011) ---------------------------------------------------------------

/// Guild Palace Guide (11000011), Guild Palace 2F (map 30111000): names the guild on each side of the floor.
pub const GUILD_PALACE_GUIDE_2F: EventDef =
    event_def(11000011, "Script.M30111000.S11000011", EventKind::Npc, guild_palace_guide_2f);

fn guild_palace_guide_2f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to the 2nd floor of the Guild Palace!$R;$PTo the north is the Archer Headmaster's room.$R;To the east is the Swordsman Headmaster's room.$R;To the south is the Thief Headmaster's room.$R;To the west is the Knight Headmaster's room.$R;", "Guild Palace Guide")
    })
}

// ---- Knight Guild: Knight Headmaster (11000016) -------------------------------------------------------------------

const KNIGHT: &str = "Knight Headmaster";
pub const BEE_STINGER: u32 = 10035200;
pub const PHANTOM_MASK: u32 = 50040400;
const KNIGHT_OPTIONS: [&str; 4] =
    ["I want to become a Knight!", "What kind of job is a Knight?", "Quest desk", "Nothing"];
const BEE_TASK: &str = "There's a monster to the west called 'Killer Bee.'$R;It looks just like a bee.$R;$RYour task is just to kill a Killer Bee.$R;$POh, and don't forget!!$R;Bring back its 'Bee Stinger'$R;as proof of your victory!$R;$PIf you really can defeat a Killer Bee,$R;then you'll be able to become a Knight.$R;";
const DRESS_PROPERLY: &str = "Really now!$R;Get dressed properly!$R;";
const KNIGHT_NOT_YET: &str = "With your current strength it's no good,$R;go gather more experience first.$R;";
const PALADIN_PHOENIX: &str = "Just go to 'Old Man Phoenix'$R in 'Einsaus' and$R;get the certification,$R;then you'll be recognized as a 'Paladin.'$R;";
const PALADIN_LATER: &str = "Hadn't thought about being a Paladin?$R;$RHmm...$R;Alright, give it some thought.$R;";

/// Knight Headmaster (11000016), Knight Guild (map 30041000): the Knight job change, the entry-permit shop and the
/// Paladin job change.
pub const KNIGHT_HEADMASTER: EventDef =
    event_def(11000016, "Script.M30041000.S11000016", EventKind::Npc, knight_headmaster);

fn knight_headmaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to the Knight Guild.$R;", KNIGHT)?;
        let (succeeded, is_knight, chose, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic_02::JobChangeSucceeded),
                c.test_flag(JobBasic_02::IsKnight),
                c.test_flag(JobBasic_02::ChoseKnight),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !is_knight {
            return knight_finish(ctx);
        }
        if job == PcJob::NOVICE {
            if chose && !is_knight {
                return knight_quest(ctx).await;
            }
            return knight_intro(ctx).await;
        }
        if basic == PcJob::FENCER {
            ctx.say_t(131, &format!("{name}!$R;$RIt's been a while!$R;"), KNIGHT)?;
            let options = ["Buy entry permit", "I want to advance", "Nothing"];
            match ctx.select("What would you like to do?", "", &options).await? {
                1 => ctx.open_shop_buy(105).await?,
                2 => paladin_change(ctx).await?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Knight introduction for novices; accepting the trial marks the choice.
async fn knight_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I'm the Knight Headmaster, in charge of all knights.$R;$ROh, you're still a beginner!$R;Heh heh...$R;$PIf you don't have a class in mind,$R;would you like to become a Knight?$R;$RHave a listen first!$R;", KNIGHT)?;
    let mut selection = ctx.select("What would you like to do?", "", &KNIGHT_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "Want to become a Knight?$R;It's good to hear you say that.$R;$RBut do you really have what it takes?$R;Let's test your strength first!$R;", KNIGHT)?;
                match ctx.select("Will you take the trial?", "", &["No problem", "I'd rather not"]).await? {
                    1 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_02::ChoseKnight, true))?;
                        ctx.say_t(131, BEE_TASK, KNIGHT)?;
                    }
                    2 => ctx.say_t(131, "Giving up...,$R;give it some more thought.$R;", KNIGHT)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "The Knight class suits$R;the constitutions of Emils and Dominions best!$R;$RWant to keep listening?$R;", KNIGHT)?;
                if ctx.select("Want to hear more?", "", &["Yes please", "No thanks"]).await? == 1 {
                    ctx.say_t(131, "A 'Knight' is an elegant warrior who uses rapiers and spears.$R;$RA Knight's sharp piercing attack$R;is impossible to dodge.$R;$PUnfortunately gathering and carrying ability is low,$R;so it isn't suited to acting alone.$R;$PThey say a Knight whose heart is touched by darkness$R;can master other powers as well.$R;$PThe Knight Guild isn't open for quests yet.$R;$RSo if you're looking for work, head to the Cafe$R;or take on escort jobs for production classes,$R;to earn your pay!$R;", KNIGHT)?;
                }
            }
            3 => ctx.say_t(131, "Once you've become an honored Knight, come back for assignments.$R;", KNIGHT)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &KNIGHT_OPTIONS).await?;
    }
    Ok(())
}

/// The Bee Stinger task, then the job change once it is handed over.
async fn knight_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_02::QuestDone))? {
        hand_over_stinger(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (pc.c_mask.test_flag(JobBasic_02::QuestDone), pc.c_mask.test_flag(JobBasic_02::JobChangeSucceeded))
    })?;
    if done && !succeeded {
        return knight_change(ctx).await;
    }
    Ok(())
}

async fn hand_over_stinger(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(BEE_STINGER)? <= 0 {
        return ctx.say_t(131, BEE_TASK, KNIGHT);
    }
    ctx.say_t(131, "Wow! That really is a 'Bee Stinger.'$R;You're really impressive.$R;$RI'm starting to look forward to your future.$R;$PSince you've completed the task,$R;from now on, you're a Knight!$R;", KNIGHT)?;
    match ctx.select("Become a Knight?", "", &["Become a Knight", "Maybe not yet"]).await? {
        1 => {
            // security: the stinger is counted again after the menu; without it nothing is marked
            if ctx.count_item(BEE_STINGER)? < 1 {
                return Ok(());
            }
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.take_item(BEE_STINGER, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_02::QuestDone, true))?;
            ctx.say_npc_t(0, 0, "Handed over 'Bee Stinger.'$R;", " ")
        }
        2 => ctx.say_t(131, "Don't want to be a Knight?$R;$RHeh heh!$R;There are times like that, right?$R;$PNo problem,$R;if you change your mind, come talk to me again.$R;", KNIGHT),
        _ => Ok(()),
    }
}

/// The Knight job change; the crest needs a PC without equipment.
async fn knight_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then I'll mark you with the$R;'Knight Crest' that represents the class.$R;", KNIGHT)?;
    let (bare, job) = ctx.pc_mut(|pc| (naked(pc), pc.job))?;
    if !bare {
        return ctx.say_t(131, CREST_ETCHED, KNIGHT);
    }
    // security: the PC must still be a novice after the task menu
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_02::JobChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PWonderful!$R;A beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are our Knight.$R;", KNIGHT)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::FENCER).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to Knight!$R;", " ")?;
    ctx.say_t(131, "I have a small gift for you!$R;Put your gear back on, then come talk to me.$R;$RAnd don't forget to sort out your inventory!$R;", KNIGHT)
}

/// After the Knight job change: the Phantom Mask and a skill, once, to a PC wearing gear.
fn knight_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(naked)? {
        return ctx.say_t(131, GEAR_ON, KNIGHT);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic_02::IsKnight, true))?;
    ctx.say_t(131, "Here's the 'Phantom Mask,'$R;a face accessory only knights may wear.$R;$RTreasure it well!$R;", KNIGHT)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by IsKnight set above
    ctx.give_item(PHANTOM_MASK, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Phantom Mask'!$R;", " ")?;
    ctx.learn_skill(2138, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Wind Thrust'!$R;", " ")
}

/// The Paladin job change for Knights of job level 30 or more, paid with Old Man Phoenix's certificate.
async fn paladin_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let (done, started, bare, job, job_lv) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_02::JobChangeDone),
            pc.c_mask.test_flag(Job2X_02::JobChangeStarted),
            naked(pc),
            pc.job,
            pc.job_level1(),
        )
    })?;
    if done {
        if bare {
            return ctx.say(131, DRESS_PROPERLY);
        }
        return ctx.say(131, KNIGHT_NOT_YET);
    }
    if job == PcJob::FENCER && job_lv > 29 {
        // security: the certificate can be traded, so it only counts for a Knight who started the advancement
        if started && ctx.count_item(ADVANCE_CERT)? >= 1 {
            ctx.say(131, "Excellent, you've got the certification,$R so I can change your job now.$R;$RFrom now on,$R you'll be the much-envied 'Paladin.'$R;")?;
            return paladin_choice(ctx).await;
        }
        if started {
            return ctx.say(131, PALADIN_PHOENIX);
        }
        ctx.say(131, "Heh heh, you've grown a lot$R;$RI think it's time for you to go from 'Knight'$R;to 'Paladin,' don't you?$R;")?;
        ctx.say(131, PALADIN_PHOENIX)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_02::JobChangeStarted, true));
    }
    if bare {
        return ctx.say(131, DRESS_PROPERLY);
    }
    ctx.say(131, KNIGHT_NOT_YET)
}

async fn paladin_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = ["I want to become a Paladin", "Hear about Paladin precautions", "Maybe not yet"];
    loop {
        match ctx.select("Really change jobs?", "", &options).await? {
            1 => {
                ctx.say(131, "Then I'll mark you with the$R;'Paladin Crest' that represents the class.$R;")?;
                if !ctx.pc_mut(naked)? {
                    return ctx.say(131, "Defense too high makes etching impossible.$R;Please change into lighter clothes and come back.$R;");
                }
                ctx.say(131, "Let me confirm one last time,$R;are you sure you want to change jobs?$R;")?;
                match ctx.select("Really change jobs?", "", &["Change", "Don't change"]).await? {
                    1 => {
                        // security: job, level, quest state and bare body are read again after the menus; a change
                        // meanwhile ends the dialog with nothing taken
                        let ok = ctx.pc_mut(|pc| {
                            pc.job == PcJob::FENCER
                                && pc.job_level1() > 29
                                && pc.c_mask.test_flag(Job2X_02::JobChangeStarted)
                                && !pc.c_mask.test_flag(Job2X_02::JobChangeDone)
                                && naked(pc)
                        })?;
                        if !ok {
                            return Ok(());
                        }
                        ctx.take_item(ADVANCE_CERT, 1)?;
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_02::JobChangeDone, true))?;
                        ctx.change_player_job(PcJob::KNIGHT).await?;
                        ctx.set_jexp(0)?;
                        ctx.play_sound(3087, false, 100, 50)?;
                        ctx.show_effect(4131)?;
                        ctx.wait(4000)?;
                        ctx.say(131, "...$R;$PHeh heh, a beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Paladin.'$R;")?;
                        ctx.play_sound(4012, false, 100, 50)?;
                        ctx.say(131, "You've changed jobs to Paladin.$R;")?;
                    }
                    2 => ctx.say(131, PALADIN_LATER)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => ctx.say(131, "If you become a 'Paladin'$R your job level resets to 1.$R;However, the skills and skill points$R;$Ryou had before will not disappear.$R;$PAlso, skills you couldn't learn before changing,$R;won't be learnable after either.$R;For example, if you change at job level 30,$R;$Rskills above level 30 from before$R;can no longer be learned, please note.$R;$PThink it over carefully before changing!$R;")?,
            3 => return ctx.say(131, PALADIN_LATER),
            _ => return Ok(()),
        }
    }
}

// ---- Swordsman Guild: Swordsman Headmaster (11000015) -------------------------------------------------------------

const SWORDSMAN: &str = "Swordsman Headmaster";
pub const MEAT: u32 = 10006300;
pub const PROOF_OF_SWORDSMAN: u32 = 50051300;
const SWORDSMAN_OPTIONS: [&str; 4] =
    ["I want to become a Swordsman!", "What kind of job is a Swordsman?", "Quest desk", "Nothing"];
const GEAR_BACK_ON: &str = "Put your gear back on!!!$R;";
const SAINT_PHOENIX: &str = "Just go to 'Old Man Phoenix'$R in 'Einsaus' and$R;get the certification,$R;then you'll be recognized as a 'Sword Saint.'$R;";
const SAINT_LATER: &str = "Not ready to change jobs after all?$R;Understandable, a decision this big$R deserves careful thought.$R;";

/// Swordsman Headmaster (11000015), Swordsman Guild (map 30040000): the Swordsman job change, the entry-permit shop
/// and the Sword Saint job change.
pub const SWORDSMAN_HEADMASTER: EventDef =
    event_def(11000015, "Script.M30040000.S11000015", EventKind::Npc, swordsman_headmaster);

fn swordsman_headmaster(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(131, "Welcome to the Swordsman Guild.$R;", SWORDSMAN)?;
        let (succeeded, became, chose, job, basic, name) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(JobBasic01::SwordsmanChangeSucceeded),
                c.test_flag(JobBasic01::BecameSwordsman),
                c.test_flag(JobBasic01::ChoseSwordsman),
                pc.job,
                pc.job_basic(),
                pc.name.clone(),
            )
        })?;
        if succeeded && !became {
            return swordsman_finish(ctx);
        }
        if job == PcJob::NOVICE {
            if chose && !became {
                return swordsman_quest(ctx).await;
            }
            return swordsman_intro(ctx).await;
        }
        if basic == PcJob::SWORDMAN {
            ctx.say_t(131, &format!(" If it isn't {name}!$R;$RGood to see you,$R;what brings you here today?$R;"), SWORDSMAN)?;
            let options = ["Quest desk", "I want to advance", "Buy entry permit", "Nothing"];
            match ctx.select("What would you like to do?", "", &options).await? {
                // the job-only quests (group 29); the list shows only the Swordsman one
                1 => ctx.handle_quest(29).await?,
                2 => sword_saint_change(ctx).await?,
                3 => ctx.open_shop_buy(105).await?,
                _ => {}
            }
        }
        Ok(())
    })
}

/// The Swordsman introduction for novices; accepting the trial with STR 10 or more marks the choice.
async fn swordsman_intro(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "I'm the Swordsman Headmaster, in charge of all swordsmen.$R;$PYou don't seem to belong to our guild yet.$R;$RWell then...$R;Would you like to become a Swordsman?$R;", SWORDSMAN)?;
    let mut selection = ctx.select("What would you like to do?", "", &SWORDSMAN_OPTIONS).await?;
    while selection != 4 {
        match selection {
            1 => {
                ctx.say_t(131, "Want to become a Swordsman?$R;$RYou look like you've got some potential,$R;let's test your strength first!$R;", SWORDSMAN)?;
                if ctx.select("Will you take the trial?", "", &["No problem", "I'd rather not"]).await? == 1 {
                    if ctx.pc_mut(|pc| pc.str > 9)? {
                        ctx.say_t(131, "Don't worry, the task is simple.$R;$PThere's a monster called a 'Bow,'$R;it looks like a vicious dog.$R;Your task is just to defeat one.$R;$POh, and don't forget!!$R;Bring back its 'Meat' as proof of your victory!$R;$RDo that and you'll be a Swordsman.$R;", SWORDSMAN)?;
                        match ctx.select("Will you take the trial?", "", &["No problem", "I'd rather not"]).await? {
                            1 => {
                                ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic01::ChoseSwordsman, true))?;
                                ctx.say_t(131, "...$R;$PVery good,$R;I'll be waiting for your return.$R;", SWORDSMAN)?;
                            }
                            2 => ctx.say_t(131, "A Swordsman represents bravery,$R;come back when you've found your courage.$R;", SWORDSMAN)?,
                            _ => {}
                        }
                    } else {
                        ctx.say_t(131, "Becoming a Swordsman takes a bit of strength!$R;$PCome see me again once your STR reaches 10.$R;", SWORDSMAN)?;
                    }
                }
                return Ok(());
            }
            2 => {
                ctx.say_t(131, "The Swordsman class suits$R;the constitutions of Emils and Dominions best!$R;$RKnowing whether a class fits$R;your race is very important.$R;Want to keep listening?$R;", SWORDSMAN)?;
                if ctx.select("Want to hear more?", "", &["Yes please", "No thanks"]).await? == 1 {
                    ctx.say_t(131, "A Swordsman is a warrior who mainly uses sword and shield!$R;Of course, other weapons can be used too.$R;$RThe Swordsman's biggest strength$R;is having very high attack power.$R;$POf course, defense is high too.$R;That makes you the shield of any party,$R;able to fight while protecting your allies!$R;$PUnfortunately, gathering and carrying ability is low,$R;so it isn't suited to acting alone.$R;$RIt's a class that shines$R;when working together with companions.$R;", SWORDSMAN)?;
                }
            }
            3 => ctx.say_t(131, "If you want to take quests here,$R;you need to meet a few requirements first.$R;$PAs for what those are,$R;$Rcome back once you've become a Swordsman$R;and I'll tell you then.$R;", SWORDSMAN)?,
            _ => {}
        }
        selection = ctx.select("What would you like to do?", "", &SWORDSMAN_OPTIONS).await?;
    }
    Ok(())
}

/// The Meat task, then the job change once it is handed over.
async fn swordsman_quest(ctx: &mut ScriptCtx) -> ScriptResult {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic01::SwordsmanQuestDone))? {
        hand_over_meat(ctx).await?;
    }
    let (done, succeeded) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic01::SwordsmanQuestDone),
            pc.c_mask.test_flag(JobBasic01::SwordsmanChangeSucceeded),
        )
    })?;
    if done && !succeeded {
        return swordsman_change(ctx).await;
    }
    Ok(())
}

async fn hand_over_meat(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(MEAT)? <= 0 {
        return ctx.say_t(131, "Past the 'Acronia North Plains'$R;lies the 'Snopps Mountain Pass.'$R;$RPlenty of 'Bows' live there,$R;but Bows are tough!$R;I'd suggest bringing some friends to help!$R;", SWORDSMAN);
    }
    ctx.say_t(131, "Wow!! You really brought back the 'Meat,'$R;looks like you did pretty well.$R;$RI'm starting to look forward to your future.$R;$PSince you've completed the task,$R;from now on, you're a Swordsman!$R;", SWORDSMAN)?;
    match ctx.select("Become a Swordsman?", "", &["Become a Swordsman", "Maybe not yet"]).await? {
        1 => {
            // security: the meat is counted again after the menu; without it nothing is marked
            if ctx.count_item(MEAT)? < 1 {
                return Ok(());
            }
            ctx.play_sound(2030, false, 100, 50)?;
            ctx.take_item(MEAT, 1)?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic01::SwordsmanQuestDone, true))?;
            ctx.say_npc_t(0, 0, "Handed over 'Meat'!$R;", " ")
        }
        2 => ctx.say_t(131, "Come back when you've thought it over.$R;", SWORDSMAN),
        _ => Ok(()),
    }
}

/// The Swordsman job change; the crest needs a PC without equipment.
async fn swordsman_change(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(131, "Then I'll mark you with the$R;'Swordsman Crest' that represents the class.$R;", SWORDSMAN)?;
    let (bare, job) = ctx.pc_mut(|pc| (naked(pc), pc.job))?;
    if !bare {
        return ctx.say_t(131, CREST_ETCHED, SWORDSMAN);
    }
    // security: the PC must still be a novice after the task menu
    if job != PcJob::NOVICE {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic01::SwordsmanChangeSucceeded, true))?;
    ctx.play_sound(3087, false, 100, 50)?;
    ctx.show_effect(4131)?;
    ctx.wait(3960)?;
    ctx.say_t(131, "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R;you are a Swordsman.$R;", SWORDSMAN)?;
    ctx.play_sound(4012, false, 100, 50)?;
    ctx.change_player_job(PcJob::SWORDMAN).await?;
    ctx.say_npc_t(0, 0, "You have changed jobs to Swordsman!$R;", " ")?;
    ctx.say_t(131, "Put your gear back on, then come talk to me.$R;I have a small gift for you!$R;$RSort out your inventory, then come find me.$R;", SWORDSMAN)
}

/// After the Swordsman job change: the Proof of Swordsman and a skill, once, to a PC wearing gear.
fn swordsman_finish(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(naked)? {
        return ctx.say_t(131, "Put your gear on first, then come talk to me.$R;", SWORDSMAN);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic01::BecameSwordsman, true))?;
    ctx.say_t(131, "Here's the 'Proof of Swordsman' for you,$R;$Rit represents the honor of all swordsmen.$R;Keep up the good work.$R;", SWORDSMAN)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by BecameSwordsman set above
    ctx.give_item(PROOF_OF_SWORDSMAN, 1, 0, 0)?;
    ctx.say_npc_t(0, 0, "Obtained 'Proof of Swordsman'!$R;", " ")?;
    ctx.learn_skill(2115, false)?;
    ctx.say_npc_t(0, 0, "Learned 'Concentrated Strike I'!$R;", " ")
}

/// The Sword Saint job change for Swordsmen, paid with Old Man Phoenix's certificate.
async fn sword_saint_change(ctx: &mut ScriptCtx) -> ScriptResult {
    let (done, started, bare, job, job_lv) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(Job2X_01::JobChangeDone),
            pc.c_mask.test_flag(Job2X_01::JobChangeStarted),
            naked(pc),
            pc.job,
            pc.job_level1(),
        )
    })?;
    if done {
        if bare {
            return ctx.say(131, GEAR_BACK_ON);
        }
        return ctx.say(131, "You can't change jobs yet,$R;go gather more experience first.$R;");
    }
    // security: the certificate can be traded, so it only counts for a Swordsman past job level 29 who started
    if started && job == PcJob::SWORDMAN && job_lv > 29 && ctx.count_item(ADVANCE_CERT)? >= 1 {
        ctx.say(131, "Excellent, you've got the certification,$R so I can change your job now.$R;$RFrom now on,$R you'll be the much-envied 'Sword Saint.'$R;")?;
        return sword_saint_choice(ctx).await;
    }
    if bare {
        return ctx.say(131, GEAR_BACK_ON);
    }
    if started {
        return ctx.say(131, SAINT_PHOENIX);
    }
    if job == PcJob::SWORDMAN && job_lv > 29 {
        ctx.say(131, "You've finally met the requirements for an advanced class$R;from Swordsman to Sword Saint.$R;")?;
        ctx.say(131, SAINT_PHOENIX)?;
        return ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_01::JobChangeStarted, true));
    }
    ctx.say(131, "You haven't met the requirements yet.$R;Keep building strength as a Swordsman first.$R;")
}

async fn sword_saint_choice(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = ["I want to become a Sword Saint", "Hear about Sword Saint precautions", "Maybe not yet"];
    loop {
        match ctx.select("Really change jobs?", "", &options).await? {
            1 => {
                ctx.say(131, "Then I'll etch the$R;'Sword Saint Crest' onto you.$R;")?;
                if !ctx.pc_mut(naked)? {
                    return ctx.say(131, "Defense too high makes etching impossible.$R;Please change into lighter clothes and come back.$R;");
                }
                ctx.say(131, "Let me confirm one last time,$R;are you sure you want to change jobs?$R;")?;
                match ctx.select("Really change jobs?", "", &["Become a Sword Saint", "Maybe not"]).await? {
                    1 => {
                        // security: only a started Swordsman past job level 29 who has not advanced yet and wears
                        // nothing changes; job, level, quest state and bare body are read again after the menus
                        let ok = ctx.pc_mut(|pc| {
                            pc.job == PcJob::SWORDMAN
                                && pc.job_level1() > 29
                                && pc.c_mask.test_flag(Job2X_01::JobChangeStarted)
                                && !pc.c_mask.test_flag(Job2X_01::JobChangeDone)
                                && naked(pc)
                        })?;
                        if !ok {
                            return Ok(());
                        }
                        ctx.take_item(ADVANCE_CERT, 1)?;
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(Job2X_01::JobChangeDone, true))?;
                        ctx.change_player_job(PcJob::BLADEMASTER).await?;
                        ctx.set_jexp(0)?;
                        ctx.play_sound(3087, false, 100, 50)?;
                        ctx.show_effect(4131)?;
                        ctx.wait(4000)?;
                        ctx.say(131, "...$R;$PWonderful,$R;a beautiful crest is now etched on you.$R;$RFrom this day on,$R you are our 'Sword Saint.'$R;")?;
                        ctx.play_sound(4012, false, 100, 50)?;
                        ctx.say(131, "You've changed jobs to Sword Saint.$R;")?;
                    }
                    2 => ctx.say(131, SAINT_LATER)?,
                    _ => {}
                }
                return Ok(());
            }
            2 => ctx.say(131, "If you become a 'Sword Saint,'$R your job level resets to 1.$R;However, the skills and skill points$R;$Ryou had before will not disappear.$R;$PAlso, skills you couldn't learn before changing,$R;won't be learnable after either.$R;For example, if you change at job level 30,$R;$Rskills above level 30 from before$R;can no longer be learned, please note.$R;")?,
            3 => return ctx.say(131, SAINT_LATER),
            _ => return Ok(()),
        }
    }
}

pub static EVENTS: &[EventDef] =
    &[ARCHER_HEADMASTER, GUILD_PALACE_GUIDE_2F, KNIGHT_HEADMASTER, SWORDSMAN_HEADMASTER];
