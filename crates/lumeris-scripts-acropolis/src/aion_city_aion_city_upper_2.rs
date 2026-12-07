//! Iron City upper floor buildings: the council lobby, the government building lobby with the deputy's Gatling gun
//! permit and the nursery rhyme grandpa's job outfit weapons, the mercenary corps lobby and commander's office, and
//! the wealthy residence of Arus's mother.

use futures::future::BoxFuture;
use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{AYEFlags, Knights};

/// The record key under which the Iron City flags are stored.
const AYE: &str = "AYE";

/// Reads the GM level of the PC's account (0 without one).
fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| {
        h.sid
            .and_then(|s| w.session(s).ok())
            .and_then(|s| s.account.as_ref())
            .map_or(0, |a| a.gm_level)
    })
}

// ---- Council Lobby: Council Staff (11000580), Receptionist Elizabeth (11000578) ----------------------------------

/// Council Staff (11000580), Council Lobby (map 30078000): sends idlers away.
pub const COUNCIL_STAFF: EventDef = event_def(
    11000580,
    "Script.M30078000.S11000580",
    EventKind::Npc,
    council_staff,
);

fn council_staff(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "Idlers, please leave$R;") })
}

/// Receptionist Elizabeth (11000578), Council Lobby (map 30078000): the closed cleaning plan menu; GMs hear that the
/// council is in recess.
pub const RECEPTIONIST_ELIZABETH: EventDef = event_def(
    11000578,
    "Script.M30078000.S11000578",
    EventKind::Npc,
    receptionist_elizabeth,
);

fn receptionist_elizabeth(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? == 0 {
            if ctx
                .select(
                    "What would you like to do?",
                    "",
                    &["Cleaning Plan", "Do Nothing"],
                )
                .await?
                == 1
            {
                ctx.say(131, "Not open yet$R;")?;
            }
            return Ok(());
        }
        ctx.say(131, "The Council is currently in recess$R;")
    })
}

// ---- Government Building Lobby: Clara (11000295), Deputy (11000294), Nursery Rhyme Grandpa (11000396) ------------

/// Clara (11000295), Government Building Lobby (map 30079000): complains about the government.
pub const CLARA: EventDef = event_def(
    11000295,
    "Script.M30079000.S11000295",
    EventKind::Npc,
    clara,
);

fn clara(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            190,
            "Too slow,$R;this is exactly why I don't like the government.$R;",
        )
    })
}

pub const KNIGHT_CERTIFICATE: u32 = 10041500;
pub const GATLING_PERMIT: u32 = 10048000;
const GATLING_TAX: i64 = 9200;

/// Deputy (11000294), Government Building Lobby (map 30079000): sells the Gatling gun sales permit for 9200 gold to
/// South Army knights holding the knight order certificate.
pub const DEPUTY: EventDef = event_def(
    11000294,
    "Script.M30079000.S11000294",
    EventKind::Npc,
    deputy,
);

fn deputy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "How may I help you?",
                "",
                &["Gatling gun sales permit", "I don't like the government!"],
            )
            .await?
        {
            1 => {}
            2 => return ctx.say(131, "Next person.$R;"),
            _ => return Ok(()),
        }
        ctx.say(131, "You're asking about a Gatling gun sales permit?$R;One moment please.$R;$P...$R;$PAccording to Iansaus Federal Law Article 36,$R;Gatling guns may only be sold to the South Army.$R;$R...That's what's written here.$R;If you're with the South Army, you should have$R;the 'Iansaus Knight Order Certificate', right?$R;$RPlease show me your credentials.$R;")?;
        match ctx
            .select("Show your credentials?", "", &["Yes", "No"])
            .await?
        {
            1 => {}
            2 => return ctx.say(131, "Next person.$R;"),
            _ => return Ok(()),
        }
        let has_cert = ctx.count_item(KNIGHT_CERTIFICATE)? >= 1;
        let south = ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::JoinedSouthArmy))?;
        if has_cert && !south {
            return ctx.say(131, "Then let me verify it.$R;Please wait while I check.$R;$P...$R;$P...$R;Your name is not in the South Army registry.$R;$PWhose permit is this anyway?$R;We can't process your passage like this.$R;$RAbsolutely not.$R;We can't allow members of other armies through.$R;Go back.$R;");
        }
        if !has_cert {
            return ctx.say(131, "Without credentials, you can't pass through.$R;$RGet the Iansaus Knight Order Certificate$R;and come back.$R;The 'Iansaus Knight Order Certificate', got it?$R;");
        }
        ctx.say(131, "Then let me verify it.$R;Please wait while I check.$R;$P...$R;$P...$R;$RVerification complete.$R;Gatling gun purchase tax: 5000 gold$R;Gatling gun registration tax: 3000 gold$R;Gatling gun ownership tax: 1200 gold$R;$RTotal Gatling gun taxes: 9200 gold.$R;Is that all right?$R;")?;
        match ctx
            .select(
                "Pay 9200 gold in Gatling gun taxes?",
                "",
                &["Pay", "Don't pay"],
            )
            .await?
        {
            1 => {}
            2 => return ctx.say(131, "Next person.$R;"),
            _ => return Ok(()),
        }
        // security: the certificate and the South Army record are checked again after the payment menu, so a
        // certificate dropped while the menu is open buys nothing
        let still = ctx.count_item(KNIGHT_CERTIFICATE)? >= 1
            && ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::JoinedSouthArmy))?;
        if !still {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.gold())? < GATLING_TAX {
            return ctx.say(131, "It seems you don't have enough money.$R;");
        }
        if !ctx.check_inventory(GATLING_PERMIT, 1)? {
            return ctx.say(
                131,
                "Your bag is too full. Come back after sorting it out.$R;",
            );
        }
        // security: the tax is taken before the permit is given
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - GATLING_TAX))?;
        // gift: paid with the gold taken on the line above, in the same step as the check
        ctx.give_item(GATLING_PERMIT, 1, 0, 0)?;
        ctx.say(131, "Here is your permit.$R;")
    })
}

const OUTFIT_WEAPON_PROMPT: &str = "Was it really better in the old days?";
const LOW_LEVEL: &str = "A low-level brat like you$R has no right to say such things.$R;";
const BAG_FULL: &str = "Your bag is too full.$R;Sort it out and come back.$R;";
const WEAK_YOUTH: &str = "What a pity!$R;The youth these days are so weak.$R;I'd love to meet someone strong enough$R;to break my weapon$R;with one hand.$R;$PThen I could give them$R;my old tragic...$R;";
const PROVE_IT: &str = "Use this to prove your strength and ability.$R;$PThis weapon will record your battles,$R;$Rand it will tell me of your prowess.$R;";
const TRUE_WARRIOR: &str = "You say you are a true warrior?$R;Then take this.$R;$RUse it to prove your strength and ability.$R;$PThis weapon will record your battles,$R;$Rand it will tell me of your prowess.$R;";

pub const SWORDMAN_WEAPON: u32 = 60010411;
pub const KNIGHT_WEAPON: u32 = 60060250;
pub const THIEF_WEAPON: u32 = 60010050;
pub const ARCHER_WEAPON: u32 = 60090150;
pub const MAGE_WEAPON: u32 = 60070164;

/// The four warrior outfit lines: the jobs, the record bit and the weapon handed out.
const WARRIOR_LINES: [([PcJob; 3], AYEFlags, u32); 4] = [
    (
        [PcJob::SWORDMAN, PcJob::BLADEMASTER, PcJob::BOUNTYHUNTER],
        AYEFlags::SwordmanOutfit,
        SWORDMAN_WEAPON,
    ),
    (
        [PcJob::FENCER, PcJob::KNIGHT, PcJob::DARKSTALKER],
        AYEFlags::KnightOutfit,
        KNIGHT_WEAPON,
    ),
    (
        [PcJob::SCOUT, PcJob::ASSASSIN, PcJob::COMMAND],
        AYEFlags::ThiefOutfit,
        THIEF_WEAPON,
    ),
    (
        [PcJob::ARCHER, PcJob::STRIKER, PcJob::GUNNER],
        AYEFlags::ArcherOutfit,
        ARCHER_WEAPON,
    ),
];

const MAGE_JOBS: [PcJob; 12] = [
    PcJob::WIZARD,
    PcJob::SORCERER,
    PcJob::SAGE,
    PcJob::SHAMAN,
    PcJob::ELEMENTER,
    PcJob::ENCHANTER,
    PcJob::VATES,
    PcJob::DRUID,
    PcJob::BARD,
    PcJob::WARLOCK,
    PcJob::GAMBLER,
    PcJob::NECROMANCER,
];

fn is_warrior(job: PcJob) -> bool {
    WARRIOR_LINES.iter().any(|(jobs, _, _)| jobs.contains(&job))
}

/// Nursery Rhyme Grandpa (11000396), Government Building Lobby (map 30079000): hands a level 45 warrior or mage the
/// weapon of its job line once, the first step of the job outfit quest.
pub const NURSERY_RHYME_GRANDPA: EventDef = event_def(
    11000396,
    "Script.M30079000.S11000396",
    EventKind::Npc,
    nursery_rhyme_grandpa,
);

fn nursery_rhyme_grandpa(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, job) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test(AYE, AYEFlags::JobOutfitQuestDone.bits()),
                pc.job,
            )
        })?;
        if done {
            ctx.say(131, "Ohhh! That's the one!$R;Oh, your weapon is speaking.$R;$RTelling me about all the sweat you've shed and the fierce battles you've fought.$R;$PMagnificent!$R;Don't you think so, young lady?$R;")?;
            return ctx.say_npc(
                11000294,
                131,
                "Yes, grandpa,$R;I think so too.$R;$RNext, please.$R;",
            );
        }
        if is_warrior(job) {
            return warrior_job_branch(ctx).await;
        }
        if MAGE_JOBS.contains(&job) {
            return mage_start(ctx).await;
        }
        ctx.say(131, "The warriors of today are no good at all.$R;They train for a bit and then complain they're tired.$R;$RI can't bear to watch.$R;I was never like this in my day.$R;$PBack then it was so much better...$R;Don't you agree, young lady?$R;")?;
        ctx.say_npc(
            11000294,
            131,
            "Yes, grandpa,$R;I think so too.$R;$RNext, please.$R;",
        )
    })
}

/// True when any warrior outfit bit is set.
fn any_warrior_outfit(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        WARRIOR_LINES
            .iter()
            .any(|(_, f, _)| pc.c_mask.test(AYE, f.bits()))
    })
}

/// A warrior who already holds a line weapon is reminded of it; otherwise a level 45 warrior who says the old days
/// were not better gets the weapon of its line.
async fn warrior_job_branch(ctx: &mut ScriptCtx) -> ScriptResult {
    let first = ctx.pc_mut(|pc| {
        WARRIOR_LINES
            .iter()
            .map(|(_, f, _)| *f)
            .find(|f| pc.c_mask.test(AYE, f.bits()))
    })?;
    if let Some(f) = first {
        if f == AYEFlags::SwordmanOutfit {
            return ctx.say(131, "$RUse it to prove your strength and ability.$R;$PThis weapon will record your battles,$R;$Rand it will tell me of your prowess.$R;");
        }
        return ctx.say(131, PROVE_IT);
    }
    ctx.say(131, "The warriors of today are no good at all,$R;they train a bit and then complain they're tired.$R;$RI can't bear to watch.$R;I was never like this in my day.$R;$PBack then it was so much better.$R;")?;
    match ctx.select(OUTFIT_WEAPON_PROMPT, "", &["No", "Yes"]).await? {
        1 => {}
        2 => return ctx.say(131, WEAK_YOUTH),
        _ => return Ok(()),
    }
    // security: the outfit bits are read again after the menu, so a weapon already handed out is not given twice
    if any_warrior_outfit(ctx)? {
        return Ok(());
    }
    let (level, job) = ctx.pc_mut(|pc| (pc.level(), pc.job))?;
    if level < 45 {
        return ctx.say(131, LOW_LEVEL);
    }
    let Some(&(_, outfit, weapon)) = WARRIOR_LINES
        .iter()
        .find(|(jobs, _, _)| jobs.contains(&job))
    else {
        return ctx.say(131, "You're not even a warrior, stop pretending!$R;");
    };
    ctx.say(131, TRUE_WARRIOR)?;
    if !ctx.check_inventory(weapon, 1)? {
        return ctx.say(131, BAG_FULL);
    }
    ctx.pc_mut(|pc| pc.c_mask.set_value(AYE, outfit.bits(), true))?;
    // gift: the line weapon, once, guarded by the outfit bit set on the line above
    ctx.give_item(weapon, 1, 0, 0)
}

/// A mage who already holds the mage weapon is reminded of it; otherwise a level 45 mage who says the old days were
/// not better gets it.
async fn mage_start(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.pc_mut(|pc| pc.c_mask.test(AYE, AYEFlags::MageOutfit.bits()))? {
        return ctx.say(131, PROVE_IT);
    }
    ctx.say(131, "The mages of today are no good at all,$R;they train a bit and then complain they're tired.$R;$RI can't bear to watch.$R;I was never like this in my day.$R;Back then it was so much better.$R;")?;
    match ctx.select(OUTFIT_WEAPON_PROMPT, "", &["No", "Yes"]).await? {
        1 => {}
        2 => return ctx.say(131, WEAK_YOUTH),
        _ => return Ok(()),
    }
    let (given, level) =
        ctx.pc_mut(|pc| (pc.c_mask.test(AYE, AYEFlags::MageOutfit.bits()), pc.level()))?;
    // security: the outfit bit is read again after the menu, so the weapon is not given twice
    if given {
        return Ok(());
    }
    if level < 45 {
        return ctx.say(131, LOW_LEVEL);
    }
    ctx.say(131, "You say you are a true mage?$R;Then take this.$R;$RUse it to prove your strength and ability.$R;$PThis weapon will record your battles,$R;$Rand it will tell me of your prowess.$R;")?;
    if !ctx.check_inventory(MAGE_WEAPON, 1)? {
        return ctx.say(
            131,
            "I want to give you a gift, but your bag is too full.$R;Sort it out and come back.$R;",
        );
    }
    ctx.pc_mut(|pc| pc.c_mask.set_value(AYE, AYEFlags::MageOutfit.bits(), true))?;
    // gift: the mage weapon, once, guarded by the outfit bit set on the line above
    ctx.give_item(MAGE_WEAPON, 1, 0, 0)
}

// ---- Mercenary Army Lobby: Bad-Impression Mercenary (11000284), Spy (11000285) ------------------------------------

/// Bad-Impression Mercenary (11000284), Mercenary Army Lobby (map 30073000): small talk with the spy.
pub const BAD_IMPRESSION_MERCENARY: EventDef = event_def(
    11000284,
    "Script.M30073000.S11000284",
    EventKind::Npc,
    bad_impression_mercenary,
);

fn bad_impression_mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "How's Acropolis been lately?$R;")?;
        ctx.say_npc(
            11000285,
            131,
            "Doesn't seem like anything special is going on.$R;",
        )
    })
}

/// Spy (11000285), Mercenary Army Lobby (map 30073000): one line about the corps.
pub const SPY: EventDef = event_def(11000285, "Script.M30073000.S11000285", EventKind::Npc, spy);

fn spy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "We are the Mercenary Corps.$R;") })
}

// ---- Mercenary Army Commander's Office: Finance Minister (11000287), Marsha (11001836), Mercenary (11001198),
// ---- Mercenary Commander (11000286) -------------------------------------------------------------------------------

/// Council Finance Minister (11000287), Mercenary Army Commander's Office (map 30075000): argues about the budget
/// with the commander.
pub const COUNCIL_FINANCE_MINISTER: EventDef = event_def(
    11000287,
    "Script.M30075000.S11000287",
    EventKind::Npc,
    council_finance_minister,
);

fn council_finance_minister(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Are you listening to me?$R;There's too much waste in the budget.$R;$RWeapon purchase costs are too high.$R;")?;
        ctx.say_npc(11000286, 131, "I got it already!$R;")
    })
}

/// Marsha (11001836), Mercenary Army Commander's Office (map 30075000): ends the dialog at once.
pub const MARSHA: EventDef = event_def(
    11001836,
    "Script.M30075000.S11001836",
    EventKind::Npc,
    marsha,
);

fn marsha(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

/// Mercenary (11001198), Mercenary Army Commander's Office (map 30075000): asks to be hired.
pub const MERCENARY: EventDef = event_def(
    11001198,
    "Script.M30075000.S11001198",
    EventKind::Npc,
    mercenary,
);

fn mercenary(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "So, want to hire me?$R;", "Mercenary") })
}

pub const MERCENARY_CONTRACT: u32 = 10009800;

/// Mercenary Commander (11000286), Mercenary Army Commander's Office (map 30075000): sells a mercenary contract to a
/// level 30 PC for the offered amount, at least level x 3000 gold.
pub const MERCENARY_COMMANDER: EventDef = event_def(
    11000286,
    "Script.M30075000.S11000286",
    EventKind::Npc,
    mercenary_commander,
);

fn mercenary_commander(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.level())? < 30 {
            return ctx.say(131, "Go back.$R;");
        }
        ctx.say(131, "You look fairly wealthy.$R;We are the Mercenary Corps.$R;For the right price, we can do anything.$R;")?;
        match ctx.select("Hire a mercenary?", "", &["OK", "No"]).await? {
            1 => {}
            2 => return ctx.say(131, "Go back.$R;"),
            _ => return Ok(()),
        }
        ctx.say(131, "Get to the point. How much?$R;")?;
        // input type 3: the item code box
        let text = ctx.input_box("Please enter the amount", 3).await?;
        // parsed as i32: bad input (or a cancel) ends the script with an error
        let count: i32 = text
            .trim()
            .parse()
            .map_err(|_| ScriptError::Msg("not a number".into()))?;
        let (level, gold) = ctx.pc_mut(|pc| (pc.level(), pc.gold()))?;
        let a = i64::from(level) * 3000;
        let count = i64::from(count);
        if count < a {
            return ctx.say(
                131,
                "Don't joke around!$R;Who would work for that little?$R;",
            );
        }
        // security: the gold must cover the offered amount, not only the minimum, so the payment never runs past zero
        if gold < a || gold < count {
            return ctx.say(131, "You don't have enough money.$R;");
        }
        if !ctx.check_inventory(MERCENARY_CONTRACT, 1)? {
            return ctx.say(131, "Your bag seems too full. Sort it out.$R;");
        }
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() - count))?;
        // gift: paid with the gold taken on the line above, in the same step as the check
        ctx.give_item(MERCENARY_CONTRACT, 1, 0, 0)?;
        ctx.say(131, "Fine, let me introduce you to a capable mercenary.$R;$RWhen summoning the mercenary, use this item.$R;")
    })
}

// ---- Wealthy Residence: Arus's Mother (11000283) ------------------------------------------------------------------

/// The armor shops of Arus's mother, one per warrior line.
const MOTHER_SHOPS: [([PcJob; 3], u32); 4] = [
    (
        [PcJob::SWORDMAN, PcJob::BLADEMASTER, PcJob::BOUNTYHUNTER],
        116,
    ),
    ([PcJob::FENCER, PcJob::KNIGHT, PcJob::DARKSTALKER], 117),
    ([PcJob::SCOUT, PcJob::ASSASSIN, PcJob::COMMAND], 118),
    ([PcJob::ARCHER, PcJob::STRIKER, PcJob::GUNNER], 119),
];

/// Arus's Mother (11000283), Wealthy Residence (map 30072000): starts the search for Arus for a wealthy level 40
/// warrior and, once he is found, sells the family armor of the PC's line.
pub const ARUS_MOTHER: EventDef = event_def(
    11000283,
    "Script.M30072000.S11000283",
    EventKind::Npc,
    arus_mother,
);

/// Opens the armor shop of the PC's line, or says there is none.
async fn mother_shop(ctx: &mut ScriptCtx, job: PcJob) -> ScriptResult {
    ctx.say(131, "Come, choose whichever you like.$R;")?;
    match MOTHER_SHOPS.iter().find(|(jobs, _)| jobs.contains(&job)) {
        Some(&(_, shop)) => ctx.open_shop_buy(shop).await,
        None => ctx.say(131, "There's nothing suitable for you.$R;"),
    }
}

fn arus_mother(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, found, started, job, level, gold) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test(AYE, AYEFlags::SearchArusDone.bits()),
                pc.c_mask.test(AYE, AYEFlags::FoundArus.bits()),
                pc.c_mask.test(AYE, AYEFlags::SearchArusStarted.bits()),
                pc.job,
                pc.level(),
                pc.gold(),
            )
        })?;
        if done {
            return mother_shop(ctx, job).await;
        }
        if !is_warrior(job) {
            return ctx.say(131, "True high-class people$R;are people like me.$R;");
        }
        if level <= 39 {
            return ctx.say(131, "I have nothing to discuss with low-level people.$R;");
        }
        if gold <= 100000 {
            return ctx.say(131, "I hate poor people the most.$R;");
        }
        if found {
            ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_value(AYE, AYEFlags::SearchArusDone.bits(), true)
            })?;
            ctx.say(131, "Thank you so much for your trouble.$R;Is my son still healthy?$R;$RHehe, when he comes back$R;I'll cook something delicious for him.$R;$PI must thank you as well.$R;$RThis is armor passed down in our family,$R;I'll sell it to you cheap.$R;")?;
            // a warrior always has a line shop, so the search lines below are never reached after it
            return mother_shop(ctx, job).await;
        }
        if started {
            return ctx.say(131, "$PMy beloved son went to Acropolis$R;and hasn't come back yet.$R;$RCould you call him$R;and tell him to come home soon?$R;");
        }
        ctx.pc_mut(|pc| {
            pc.c_mask
                .set_value(AYE, AYEFlags::SearchArusStarted.bits(), true)
        })?;
        ctx.say(131, "You look like quite a capable warrior.$R;High level and wealthy too.$R;$RAlright, I'll entrust this to you.$R;$PMy beloved son went to Acropolis$R;and hasn't come back yet.$R;$RCould you call him$R;and tell him to come home soon?$R;")
    })
}

pub static EVENTS: &[EventDef] = &[
    COUNCIL_STAFF,
    RECEPTIONIST_ELIZABETH,
    CLARA,
    DEPUTY,
    NURSERY_RHYME_GRANDPA,
    BAD_IMPRESSION_MERCENARY,
    SPY,
    COUNCIL_FINANCE_MINISTER,
    MARSHA,
    MERCENARY,
    MERCENARY_COMMANDER,
    ARUS_MOTHER,
];
