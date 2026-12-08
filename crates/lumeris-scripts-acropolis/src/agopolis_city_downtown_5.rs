//! Agopolis Downtown: the magic lessons of Magic, Sherry and Sayla, the open-air shop clerks and warehouse, the
//! Street Boy badge quest, the tutorial almas (Salamander, Shabotan, Rokey), the recycle device and idle townsfolk.

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_db::item::{EquipSlot, WarehousePlace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, QuestTexts, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::{
    Badge01, Halloween_00, JobBasic_06, JobBasic05, JobBasic07, TutorialStep,
};

/// An event whose NPC has nothing to say: the click only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

const SUB_STEP: &str = "Tutorial_SubStep";

// ---- Lower Town: Magic (11000076) ----------------------------------------------------------------------------------

const MAGIC: &str = "Magic";
const MAGIC_OPTS: [&str; 5] = [
    "About 'Newborn Magic'",
    "How is 'Newborn Magic' different from 'Elemental Magic'?",
    "What kinds of magic are there?",
    "The origin of the name 'Newborn Magic'?",
    "No thanks",
];

/// Magic (11000076), Lower Town (map 10024000): explains Newborn Magic to a PC on the Wizard job change.
pub const MAGIC_NPC: EventDef = event_def(
    11000076,
    "Script.M10024000.S11000076",
    EventKind::Npc,
    magic,
);

fn magic(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic05::ChoseWizard))? {
            return wizard_lesson(ctx).await;
        }
        ctx.say_t(
            131,
            "The true essence of Newborn Magic...$R;Who really understands it?$R;",
            MAGIC,
        )
    })
}

async fn wizard_lesson(ctx: &mut ScriptCtx) -> ScriptResult {
    let (heard, name) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic05::HeardNoviceMagicLore),
            pc.name.clone(),
        )
    })?;
    if !heard {
        ctx.say_t(131, &format!("{name}, right?$R;$RI heard from the steward,$R;you want to learn 'Newborn Magic', is that right?$R;"), MAGIC)?;
        match ctx
            .select(
                "Do you want to learn about 'Newborn Magic'?",
                "",
                &["I'd like to know", "No thanks"],
            )
            .await?
        {
            1 => ctx.pc_mut(|pc| pc.c_mask.set_flag(JobBasic05::HeardNoviceMagicLore, true))?,
            2 => return Ok(()),
            _ => {}
        }
    } else {
        ctx.say_t(131, "Still something you don't understand?$R;", MAGIC)?;
    }
    ctx.say_t(131, "Let me introduce 'Newborn Magic' to you!$R;", MAGIC)?;
    let mut sel = ctx
        .select("What would you like to know?", "", &MAGIC_OPTS)
        .await?;
    while sel != 5 {
        match sel {
            1 => ctx.say_t(131, "You should have heard about it from the steward, right?$R;$R'Newborn Magic' is a new kind of magic that doesn't$R;rely on elemental forces like fire or water!$R;$PUnlike 'Elemental Magic',$R;it draws energy from a phenomenon called$R;the 'Distortion of Dimensions'.$R;$RDetailed information about the$R;'Distortion of Dimensions' is still scarce.$R;$PMany people still have questions...$R;But about 'That World' where Titania and Dominion$R;once lived together...$R;$RIf we knew the way to reach 'That World',$R;research on 'Newborn Magic'$R;could expand on a much grander scale!$R;", MAGIC)?,
            2 => ctx.say_t(131, "'Newborn Magic' is not bound by elements.$R;You should have heard this from the steward, right?$R;$RWhat does that actually mean?$R;Let me explain it for you.$R;$PElements have relationships of strength and weakness.$R;$RFire is stronger than water but weaker than wind,$R;wind is stronger than fire but weaker than earth.$R;$PIn places where the power of fire is strong,$R;fire magic becomes very powerful.$R;But water magic's power drops close to zero.$R;$PSo if you only have water magic,$R;fighting in a place strong with fire becomes very difficult.$R;$POf course, the same applies to other elements.$R;$PFor users of 'Elemental Magic',$R;their abilities change depending on the location.$R;$RAnd since monsters also have elements,$R;you need to calculate the strength relationships well!$R;$PSounds complicated, doesn't it?$R;$RBut with 'Newborn Magic', none of that matters.$R;No matter where you are or what monster you face,$R;the effect of the magic stays the same.$R;$PI think 'Newborn Magic' is more convenient this way,$R;but everyone has their own preferences.$R;", MAGIC)?,
            3 => ctx.say_t(131, "Let me tell you about a few representative spells!$R;$PThe attack spell 'Magic Arrow'.$R;$P'Mage's Afterimage' which deceives enemies with illusions.$R;$PSpells that protect the body from$R;blizzards and burning sparks,$R;'Warm Air Current' and 'Fire Resistance Shield'.$R;$P'Magic Shield' which boosts defense.$R;$P'Poison Curse' which poisons monsters.$R;$PAnd there are many more besides these!$R;", MAGIC)?,
            4 => ctx.say_t(131, "'Newborn Magic' was discovered only recently,$R;so its history is rather short.$R;$PTo distinguish it from 'Elemental Magic',$R;it was named in the sense of 'newly born magic'.$R;", MAGIC)?,
            _ => {}
        }
        sel = ctx
            .select("What would you like to know?", "", &MAGIC_OPTS)
            .await?;
    }
    ctx.say_t(131, "Come back anytime!$R;", MAGIC)
}

// ---- Lower Town: idle townsfolk ------------------------------------------------------------------------------------

/// Senior Sorcerer (18000043), Lower Town (map 10024000): no dialog.
pub const MAGIC_STRIKER_SENIOR: EventDef = event_def(
    18000043,
    "Script.M10024000.S18000043",
    EventKind::Npc,
    nothing,
);

/// Master (11000406), Lower Town (map 10024000): no dialog.
pub const MASTER: EventDef = event_def(
    11000406,
    "Script.M10024000.S11000406",
    EventKind::Npc,
    nothing,
);

/// Senior Merchant (18000046), Lower Town (map 10024000): no dialog.
pub const MERCHANT_SENIOR: EventDef = event_def(
    18000046,
    "Script.M10024000.S18000046",
    EventKind::Npc,
    nothing,
);

/// Senior Miner (18000044), Lower Town (map 10024000): no dialog.
pub const MINER_SENIOR: EventDef = event_def(
    18000044,
    "Script.M10024000.S18000044",
    EventKind::Npc,
    nothing,
);

// ---- Lower Town: open-air shop clerks (11000009, 11000008) ---------------------------------------------------------

/// Head gear that the clerks notice during Halloween.
const HALLOWEEN_HATS: [u32; 14] = [
    50025800, 50024350, 50024351, 50024352, 50024353, 50024354, 50024355, 50024356, 50024357,
    50024358, 50022500, 50022600, 50022700, 50022800,
];

/// North Open-Air Shop Clerk (11000009), Lower Town (map 10024000): shop 9.
pub const NORTH_SHOP_CLERK: EventDef = event_def(
    11000009,
    "Script.M10024000.S11000009",
    EventKind::Npc,
    north_shop_clerk,
);

fn north_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(open_air_shop(
        ctx,
        9,
        "Why are you dressed up as a ghost?$R;",
        "North Open-Air Shop Clerk",
    ))
}

/// South Open-Air Shop Clerk (11000008), Lower Town (map 10024000): shop 7.
pub const SOUTH_SHOP_CLERK: EventDef = event_def(
    11000008,
    "Script.M10024000.S11000008",
    EventKind::Npc,
    south_shop_clerk,
);

fn south_shop_clerk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(open_air_shop(
        ctx,
        7,
        "Wow! What a beautiful outfit!!$R;",
        "South Open-Air Shop Clerk",
    ))
}

/// The open-air shop talk: the Halloween remark (the event period is switched off), then buy or sell.
async fn open_air_shop(ctx: &mut ScriptCtx, shop: u32, costume: &str, title: &str) -> ScriptResult {
    let halloween = ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Halloween_00::EventActive, false);
        pc.c_mask.test_flag(Halloween_00::EventActive)
    })?;
    if halloween
        && ctx.pc_mut(|pc| {
            pc.inventory
                .equipment(EquipSlot::Head)
                .is_some_and(|i| HALLOWEEN_HATS.contains(&i.id))
        })?
    {
        ctx.say_t(131, costume, title)?;
    }
    match ctx
        .select(
            "Come take a look! What would you like to do?",
            "",
            &["Buy something", "Sell something", "Nothing"],
        )
        .await?
    {
        1 => ctx.open_shop_buy(shop).await?,
        2 => ctx.open_shop_sell(shop).await?,
        _ => {}
    }
    ctx.say_t(131, "Come back again next time!!$R;", title)
}

// ---- Lower Town: Open-Air Warehouse Merchant (13000118) ------------------------------------------------------------

/// Open-Air Warehouse Merchant (13000118), Lower Town (map 10024000): the Acropolis warehouse.
pub const OPEN_STORAGE_MERCHANT: EventDef = event_def(
    13000118,
    "Script.M10024000.S13000118",
    EventKind::Npc,
    open_storage_merchant,
);

fn open_storage_merchant(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx
            .select(
                "Welcome to the open-air warehouse. What would you like to do?",
                "",
                &["Use warehouse", "Nothing"],
            )
            .await?
            == 1
        {
            ctx.open_ware_house(WarehousePlace::Acropolis).await?;
        }
        Ok(())
    })
}

// ---- Lower Town: Platinum and Silver (11001171, 11001172) ----------------------------------------------------------

/// Platinum (11001171), Lower Town (map 10024000): no dialog.
pub const PLATINUM: EventDef = event_def(
    11001171,
    "Script.M10024000.S11001171",
    EventKind::Npc,
    nothing,
);

/// Senior Shaman (18000042), Lower Town (map 10024000): no dialog.
pub const PRIEST_SENIOR: EventDef = event_def(
    18000042,
    "Script.M10024000.S18000042",
    EventKind::Npc,
    nothing,
);

// ---- Lower Town: Recycle Device (11003346) -------------------------------------------------------------------------

const SECRET_PLACE_MAP: u32 = 31301001;
const ECO_MEDAL: u32 = 10128800;
const POINTS_PER_ECO_MEDAL: i64 = 2000;
const GOLD_PER_ECO_MEDAL: i64 = 250000;
const RECYCLE_POINTS: &str = "PC_Recycle_P";

/// Recycle Device (11003346), Lower Town (map 10024000): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip to the Secret Place.
pub const RECYCLE_DEVICE: EventDef = event_def(
    11003346,
    "Script.M10024000.S11003346",
    EventKind::Npc,
    recycle_device,
);

fn recycle_device(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let percent = ctx.sint("Recycle_Percent")?;
        let (pc_count, map) = ctx.pc_mut(|pc| (pc.c_int[RECYCLE_POINTS], pc.map_id))?;
        let in_secret_place = matches!(map, 31301001..=31301003);
        let travel = if in_secret_place {
            "Leave the Secret Place"
        } else {
            "Go to the Secret Place"
        };
        ctx.say_npc_t(0, 65535, &format!("This is the \"Recycle Device\".$R;It converts unwanted items into \"Energy\"$R;and fills up the World Gauge.$R;$RWhen the gauge becomes full,$R;the \"Tinies\" will deliver rewards$R;to adventurers all around the world.$R;$PCurrent Gauge: {percent}%$R;Your Contribution: {pc_count}$R;"), " ")?;
        let opts = [
            "Recycle Items",
            "Exchange [ECO Medal]",
            "Exchange [Gold]",
            "View Gauge",
            travel,
            "About Recycle Item",
            "None",
        ];
        match ctx.select("What would you like to do?", "", &opts).await? {
            1 => ctx.open_recycle_delivery(),
            2 => exchange_eco_medal(ctx).await,
            3 => exchange_gold(ctx).await,
            4 => ctx.open_recycle(),
            5 if in_secret_place => lumeris_scripts::bases::recycle_return(ctx),
            5 => {
                ctx.pc_mut(|pc| {
                    pc.c_int["Recycle_RetMap"] = pc.map_id as i32;
                    pc.c_int["Recycle_RetX"] = i32::from(pc.x);
                    pc.c_int["Recycle_RetY"] = i32::from(pc.y);
                })?;
                ctx.warp(SECRET_PLACE_MAP, 33, 60)
            }
            6 => ctx.say_npc_t(0, 65535, "[About the Recycle System]$R;$RBring unwanted items here to convert$R;them into Recycle Points and fill the$R;World Gauge.$R;$RPoints can be exchanged for ECO Medals,$R;and ECO Medals can also be bought with Gold.$R;When the World Gauge is full,$R;everyone receives a world-wide bonus.$R;", " "),
            _ => Ok(()),
        }
    })
}

/// Reads the medal count from the bank number box (input type 2). `None` ends the talk: an empty reply silently,
/// anything else after the invalid amount message.
async fn medal_count(
    ctx: &mut ScriptCtx,
) -> Result<Option<u16>, lumeris_map_core::script::ScriptError> {
    let input = ctx.input_box("How many ECO Medals?", 2).await?;
    if input.is_empty() {
        return Ok(None);
    }
    // security: the count must fit one give, so the price always matches the medals handed out
    match input
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|&m| m != 0)
        .and_then(|m| u16::try_from(m).ok())
    {
        Some(m) => Ok(Some(m)),
        None => {
            ctx.say_npc_t(0, 65535, "Invalid amount.$R;", " ")?;
            Ok(None)
        }
    }
}

/// Buys ECO Medals with recycle points.
async fn exchange_eco_medal(ctx: &mut ScriptCtx) -> ScriptResult {
    let points = ctx.pc_mut(|pc| pc.c_int[RECYCLE_POINTS])?;
    ctx.say_npc_t(0, 65535, &format!("Exchange Recycle Points for ECO Medals.$R;$R{POINTS_PER_ECO_MEDAL} Points = 1 ECO Medal$R;Your Points: {points}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * POINTS_PER_ECO_MEDAL;
    // security: the points are read and taken in one step after the input box, so they cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.c_int[RECYCLE_POINTS];
        if i64::from(have) < cost {
            return Err(have);
        }
        pc.c_int[RECYCLE_POINTS] = have - cost as i32;
        Ok(pc.c_int[RECYCLE_POINTS])
    })?;
    match paid {
        Err(have) => ctx.say_npc_t(
            0,
            65535,
            &format!("Not enough Recycle Points.$R;$RNeed: {cost}$R;Have: {have}$R;"),
            " ",
        ),
        Ok(left) => {
            // gift: paid with the recycle points taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(0, 65535, &format!("Exchanged {cost} Points$R;for {medals} ECO Medal(s).$R;$RRemaining Points: {left}$R;"), " ")
        }
    }
}

/// Buys ECO Medals with gold.
async fn exchange_gold(ctx: &mut ScriptCtx) -> ScriptResult {
    let gold = ctx.pc_mut(|pc| pc.gold())?;
    ctx.say_npc_t(0, 65535, &format!("Buy ECO Medals with Gold.$R;$R{GOLD_PER_ECO_MEDAL} Gold = 1 ECO Medal$R;Your Gold: {gold}$R;"), " ")?;
    let Some(medals) = medal_count(ctx).await? else {
        return Ok(());
    };
    let cost = i64::from(medals) * GOLD_PER_ECO_MEDAL;
    // security: the gold is read and taken in one step after the input box, so it cannot be spent twice
    let paid = ctx.pc_mut(|pc| {
        let have = pc.gold();
        if have < cost {
            return Err(have);
        }
        pc.set_gold(have - cost);
        Ok(pc.gold())
    })?;
    match paid {
        Err(have) => ctx.say_npc_t(
            0,
            65535,
            &format!("Not enough Gold.$R;$RNeed: {cost}$R;Have: {have}$R;"),
            " ",
        ),
        Ok(left) => {
            // gift: paid with the gold taken in the step above
            ctx.give_item(ECO_MEDAL, medals, 0, 0)?;
            ctx.say_npc_t(
                0,
                65535,
                &format!(
                    "Spent {cost} Gold$R;for {medals} ECO Medal(s).$R;$RRemaining Gold: {left}$R;"
                ),
                " ",
            )
        }
    }
}

// ---- Lower Town: Salamander (18001860) -----------------------------------------------------------------------------

const SALAMANDER: &str = "Salamander";

/// Salamander (18001860), Lower Town (map 10024000): the tutorial errand to find Bau and its hair ornament reward.
pub const SALAMANDER_ALMA: EventDef = event_def(
    18001860,
    "Script.M10024000.S18001860",
    EventKind::Npc,
    salamander_alma,
);

fn salamander_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step8Done),
                pc.c_int[SUB_STEP],
            )
        })?;
        if done {
            return ctx.say_t(
                131,
                "Hello again!$R;$RYou did a great job exploring$R;the cave!$R;",
                SALAMANDER,
            );
        }
        if sub >= 2 {
            ctx.say_t(131, "You found the injured Bau?$R;$RThank goodness!$R;$PHere, take this as a reward!$R;", SALAMANDER)?;
            // gift: once per character, guarded by Step8Done set in the same step
            ctx.give_item(10063706, 1, 0, 0)?;
            ctx.say_npc_t(0, 0, "Received Salamander's Hair Ornament!$R;", " ")?;
            ctx.say_t(
                131,
                "Now go report to Teacher Amis$R;at the Sky Garden!$R;",
                SALAMANDER,
            )?;
            ctx.pc_mut(|pc| {
                pc.c_mask.set_flag(TutorialStep::Step8Done, true);
                pc.c_int[SUB_STEP] = 0;
            })?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(
            131,
            "Hello there!$R;$RI'm Salamander.$R;$PTeacher Amis sent you?$R;$RI need your help!$R;",
            SALAMANDER,
        )?;
        ctx.say_t(131, "My friend Bau went exploring$R;in the Continental Cave and$R;hasn't come back.$R;$RCan you go find her?$R;", SALAMANDER)?;
        ctx.say_t(131, "The cave is dangerous, so$R;be careful!$R;$PLook for Bau on the first floor$R;of the cave.$R;", SALAMANDER)?;
        if ctx
            .select(
                "Accept the request?",
                "",
                &["I'll find her!", "I need to prepare first"],
            )
            .await?
            == 1
        {
            ctx.say_t(131, "Thank you!$R;$RThe Continental Cave is south$R;of Akronia Coast.$R;$PBe careful of the monsters!$R;", SALAMANDER)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            ctx.navigate(0, 0)
        } else {
            ctx.say_t(
                131,
                "No problem!$R;$RCome back when you're ready!$R;",
                SALAMANDER,
            )
        }
    })
}

// ---- Lower Town: Sayla (11000078) ----------------------------------------------------------------------------------

const SAYLA: &str = "Sayla";
const SAYLA_OPTS: [&str; 6] = [
    "About 'Healing Magic'",
    "What are the benefits of becoming a Priest?",
    "About 'Elements'",
    "Where can 'Elements' be found?",
    "What kinds of magic are there?",
    "No thanks",
];

/// Sayla (11000078), Lower Town (map 10024000): explains Healing Magic to a PC on the Priest job change.
pub const SEIRA: EventDef = event_def(
    11000078,
    "Script.M10024000.S11000078",
    EventKind::Npc,
    seira,
);

fn seira(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic07::ChosePriest))? {
            return priest_lesson(ctx).await;
        }
        ctx.say_t(131, "...(deep in thought)$R;", SAYLA)
    })
}

async fn priest_lesson(ctx: &mut ScriptCtx) -> ScriptResult {
    let (heard, name) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic07::HeardHealingMagicFromPhil),
            pc.name.clone(),
        )
    })?;
    if !heard {
        ctx.say_t(131, &format!("{name}, that's you, right?$R;$RI heard from the 'White Sanctuary Priest',$R;you want to learn more about 'Healing Magic',$R;is that right?$R;"), SAYLA)?;
        match ctx
            .select(
                "Do you want to learn about 'Healing Magic'?",
                "",
                &["I'd like to know", "Not really..."],
            )
            .await?
        {
            1 => ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_flag(JobBasic07::HeardHealingMagicFromPhil, true)
            })?,
            2 => return Ok(()),
            _ => {}
        }
    } else {
        ctx.say_t(131, "Still something you don't understand?$R;", SAYLA)?;
    }
    ctx.say_t(131, "Let me explain about 'Healing Magic'!$R;", SAYLA)?;
    let mut sel = ctx
        .select("What would you like to know?", "", &SAYLA_OPTS)
        .await?;
    while sel != 6 {
        match sel {
            1 => ctx.say_t(131, "Although it's broadly called 'Healing Magic',$R;its formal name is actually 'Elemental Magic'.$R;$P'Elemental Magic' is magic that draws upon$R;the power of one of the spirits, like Fire, Water, Light, or Dark.$R;$PIn 'Healing Magic',$R;we use the power of the 'Light' spirit.$R;$P'Light Element' magic includes many spells with$R;healing effects, such as 'Recovery'.$R;That's why it's commonly called 'Healing Magic'.$R;", SAYLA)?,
            2 => ctx.say_t(131, "Only we 'Priests'$R;can use 'Healing Magic'.$R;$PTo heal the wounds of players in other classes,$R;more strength is required.$R;$PIf you find meaning in healing others$R;$Rand are kind and warmhearted, why not become a Priest?$R;$PThe happiness of those who adventure with you$R;$Ris the happiness of a Priest.$R;", SAYLA)?,
            3 => ctx.say_t(131, "There are six elements in total: 'Fire/Water/Wind/Earth/Dark'$R;and the 'Light' that we use.$R;$PThere are also strength relationships between elements.$R;An old saying goes...$R;$P'Light' devours 'Dark',$R;'Dark' devours 'Everything'.$R;$P'Everything' in turn devours 'Light'.$R;$PThe 'Everything' mentioned here refers to$R;the four elements: Fire, Water, Wind, and Earth.$R;$PThe four elements have their own strength relationships,$R;but they don't relate to the 'Light Element',$R;so I'll skip that explanation.$R;", SAYLA)?,
            4 => ctx.say_t(131, "$PElements mostly manifest in different regions.$R;$ROccasionally also in monsters, weapons, or armor.$R;$PIn hot regions,$R;the 'Fire' element is strong.$R;$RIn cold regions,$R;the 'Water' element is strong.$R;$PIn windy areas,$R;the 'Wind' element is strong.$R;$RIn lush green areas,$R;the 'Earth' element is strong.$R;$PThe place where the power of light is strongest$R;is around the Spirit of Light.$R;Other places, I don't really know.$R;$PIt would be wonderful to find such a place!!$R;", SAYLA)?,
            5 => ctx.say_t(131, "Let me tell you about a few representative spells!$R;$PFirst, 'Recovery' which heals HP!$R;$PThe 'Light Element' attack spell 'Holy Light Orb'!$R;$PThe 'Cure Series' which restores status,$R;and the 'Resist Series' which boosts resistance!$R;$PAlso 'Resurrection' which restores$R;a dying body to its original form.$R;", SAYLA)?,
            _ => {}
        }
        sel = ctx
            .select("What would you like to know?", "", &SAYLA_OPTS)
            .await?;
    }
    ctx.say_t(131, "Come back next time!$R;", SAYLA)
}

// ---- Lower Town: Shabotan (18001601) -------------------------------------------------------------------------------

const SHABOTAN: &str = "Shabotan";

/// Shabotan (18001601), Lower Town (map 10024000): the tutorial introduction to jobs.
pub const SHABOTAN_ALMA: EventDef = event_def(
    18001601,
    "Script.M10024000.S18001601",
    EventKind::Npc,
    shabotan_alma,
);

fn shabotan_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step3Done),
                pc.c_int[SUB_STEP],
            )
        })?;
        if done {
            return ctx.say_t(
                131,
                "How's your job treating you?$R;$RI hope you're enjoying it!$R;",
                SHABOTAN,
            );
        }
        // security: the job talk starts only after step two, so the Quest Counter cannot be reached by skipping a
        // lesson
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(TutorialStep::Step2Done))? {
            return ctx.say_t(131, "Jobs are a big deal!$R;$RTeacher Amis will send you$R;to me when it's time.$R;", SHABOTAN);
        }
        if sub >= 2 {
            ctx.say_t(131, "Now go back to Teacher Amis's$R;airship and talk to the$R;Quest Counter there!$R;", SHABOTAN)?;
            return ctx.navigate(0, 0);
        }
        ctx.say_t(
            131,
            "Hello there!$R;$RI'm Shabotan.$R;$PTeacher Amis sent you to learn$R;about jobs?$R;",
            SHABOTAN,
        )?;
        ctx.say_t(131, "Jobs are very important in ECO!$R;$PEach job has different skills$R;and abilities.$R;$PChoosing the right job can make$R;your adventure much easier!$R;", SHABOTAN)?;
        ctx.say_t(131, "Here are the available jobs:$R;$P- Swordsman (melee fighter)$R;$P- Knight (tank/defender)$R;$P- Thief (fast attacker)$R;$P- Archer (ranged fighter)$R;$P- Spell Caster (magic user)$R;$P- Tamer (pet master)$R;", SHABOTAN)?;
        ctx.say_t(131, "Visit the Guild Palace in Uptown$R;to talk to the Guild Masters.$R;$PThey'll help you choose$R;and change your job!$R;", SHABOTAN)?;
        if ctx
            .select("Understood?", "", &["Got it!", "Can you explain again?"])
            .await?
            == 1
        {
            ctx.say_t(
                131,
                "Great!$R;$PWhen you're ready to choose,$R;visit the Guild Palace.$R;$PNow go talk to the Quest Counter$R;on Teacher Amis's airship!$R;",
                SHABOTAN,
            )?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            ctx.navigate(0, 0)
        } else {
            ctx.say_t(
                131,
                "No problem!$R;$RJust talk to me again$R;whenever you're ready!$R;",
                SHABOTAN,
            )
        }
    })
}

// ---- Lower Town: Rokey (18001777) ---------------------------------------------------------------------------------

const ROKEY: &str = "Rokey";

/// Rokey (18001777), Lower Town (map 10024000): tutorial step four in front of the Soul Storage; explains borrowing
/// a soul on the first talk and finishes the step on the next.
pub const ROKEY_ALMA: EventDef = event_def(18001777, "Script.M10024000.S18001777", EventKind::Npc, rokey_alma);

fn rokey_alma(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (prev, done, sub) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(TutorialStep::Step3Done),
                pc.c_mask.test_flag(TutorialStep::Step4Done),
                pc.c_int[SUB_STEP],
            )
        })?;
        if done {
            return ctx.say_t(131, "Having friends around$R;makes everything more fun!$R;", ROKEY);
        }
        // security: the step advances only after step three, so a lesson cannot be skipped
        if !prev {
            return ctx.say_t(131, "This is the Soul Storage!$R;", ROKEY);
        }
        if sub < 2 {
            ctx.say_t(131, "Hi! I'm Rokey!$R;$RTeacher Amis sent you?$R;$PThis is the Soul Storage.$R;", ROKEY)?;
            ctx.say_t(131, "Inside, you can borrow the soul$R;of another adventurer$R;and fight alongside it!$R;$PCompanions make hard fights$R;much easier.$R;", ROKEY)?;
            ctx.pc_mut(|pc| pc.c_int[SUB_STEP] = 2)?;
            return ctx.say_t(131, "Take a look inside, then$R;talk to me again!$R;", ROKEY);
        }
        ctx.say_t(131, "See? Friends are great!$R;$PGo report to Teacher Amis!$R;", ROKEY)?;
        ctx.pc_mut(|pc| {
            pc.c_mask.set_flag(TutorialStep::Step4Done, true);
            pc.c_int[SUB_STEP] = 0;
        })?;
        ctx.navigate(0, 0)
    })
}

// ---- Lower Town: Sherry (11000077) ---------------------------------------------------------------------------------

const SHERRY: &str = "Sherry";
const SHERRY_OPTS: [&str; 5] = [
    "About 'Elemental Magic'",
    "What kinds of elements are there?",
    "I want to know about Light and Dark elements!",
    "What kinds of magic are there?",
    "No thanks",
];

/// Sherry (11000077), Lower Town (map 10024000): shows the Wedding Bouquet, or explains Elemental Magic to a PC on
/// the Elementalist job change.
pub const SHELLY: EventDef = event_def(
    11000077,
    "Script.M10024000.S11000077",
    EventKind::Npc,
    shelly,
);

fn shelly(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(JobBasic_06::ChoseElementalist))? {
            return elementalist_lesson(ctx).await;
        }
        ctx.show_effect_on(11000077, 9923)?;
        ctx.say_t(131, "Hehehe, did I startle you?$R;", SHERRY)?;
        ctx.say_t(131, "This is called a 'Wedding Bouquet'.$R;Pretty, isn't it?$R;$RWith 'Flowers' and 'Scissors',$Ryou can craft one through 'Item Refining'.", SHERRY)
    })
}

async fn elementalist_lesson(ctx: &mut ScriptCtx) -> ScriptResult {
    let (heard, name) = ctx.pc_mut(|pc| {
        (
            pc.c_mask.test_flag(JobBasic_06::HeardElementMagicLesson),
            pc.name.clone(),
        )
    })?;
    if !heard {
        ctx.say_t(131, &format!("{name}?$R;$RI heard from the steward,$R;you want to learn 'Elemental Magic', is that right?$R;"), SHERRY)?;
        match ctx
            .select(
                "Do you want to learn about 'Elemental Magic'?",
                "",
                &["I'd like to know", "Not really..."],
            )
            .await?
        {
            1 => ctx.pc_mut(|pc| {
                pc.c_mask
                    .set_flag(JobBasic_06::HeardElementMagicLesson, true)
            })?,
            2 => return Ok(()),
            _ => {}
        }
    } else {
        ctx.say_t(131, "Back again?$R;", SHERRY)?;
    }
    ctx.say_t(131, "Let me introduce 'Elemental Magic' to you!$R;", SHERRY)?;
    let mut sel = ctx
        .select("What would you like to know?", "", &SHERRY_OPTS)
        .await?;
    while sel != 5 {
        match sel {
            1 => ctx.say_t(131, "You should have heard from the steward, right?$R;$R'Elementalists' draw upon the powers of$R;the four spirits: Fire, Water, Wind, and Earth.$R;$PThis magic has been passed down since ancient times,$R;and has been the subject of study ever since.$R;$RSo by now, much has been discovered about it.$R;$PFitting all of it into your head$R;is a bit difficult.$R;$RBut all of this knowledge is important,$R;so you mustn't forget it!$R;$PUp until now,$R;research has revealed strength relationships among the elements.$R;$PFire is stronger than water but weaker than wind.$R;Wind is stronger than fire but weaker than earth.$R;Earth is stronger than wind but weaker than water.$R;Water is stronger than earth but weaker than fire.$R;$PThe strength relationships connect like a chain,$R;forming a perfect balance.$R;$PWe 'Elementalists' train constantly,$R;and once we gain the ability to see through that balance at a glance,$R;we naturally become stronger than others.$R;", SHERRY)?,
            2 => ctx.say_t(131, "Elements can be observed throughout the land too.$R;$PIn hot regions, the power of fire is strong.$R;In cold regions, the power of water is strong.$R;$RIn windy areas, the power of wind is strong.$R;In forests, the power of earth is strong.$R;$PBesides that, monsters sometimes have elements too.$R;$PMonsters strong with fire$R;tend to appear in places strong with fire.$R;$PBut it's not always the case,$R;so just take it as a guideline!$R;", SHERRY)?,
            3 => ctx.say_t(131, "'Light' devours 'Dark',$R;'Dark' devours 'Everything',$R;and 'Everything' in turn devours 'Light'.$R;$RThis describes the power relationship between Light, Dark,$R;and the four elements.$R;$PFundamentally,$R;all elements are the same.$R;$PThey just operate in different ways.$R;$RIn that case, isn't it better to be an$R;'Elementalist' who can wield multiple elements?$R;", SHERRY)?,
            4 => ctx.say_t(131, "Let me tell you about a few representative spells!$R;$PThe fire attack spell 'Fireball'.$R;$PThe water attack spell 'Ice Arrow'.$R;$PThe wind attack spell 'Lightning Strike'.$R;$PThe earth attack spell 'Earthquake'.$R;$PThe 'Weapon Series' spells which$R;infuse weapons with elemental power.$R;$P'Element Survey' which lets you check the surrounding elements.$R;$PBesides these,$R;there are many other different spells!$R;", SHERRY)?,
            _ => {}
        }
        sel = ctx
            .select("What would you like to know?", "", &SHERRY_OPTS)
            .await?;
    }
    ctx.say_t(131, "Come back again!$R;", SHERRY)
}

/// Silver (11001172), Lower Town (map 10024000): no dialog.
pub const SILVER: EventDef = event_def(
    11001172,
    "Script.M10024000.S11001172",
    EventKind::Npc,
    nothing,
);

/// Strange Dye Shop Lady (13000216), Lower Town (map 10024000): no dialog.
pub const STRANGE_DYE_SHOP_AUNTIE: EventDef = event_def(
    13000216,
    "Script.M10024000.S13000216",
    EventKind::Npc,
    nothing,
);

// ---- Lower Town: Street Boy (11000049) -----------------------------------------------------------------------------

const BOY: &str = "Street Boy";
const SECRET_CANDY: u32 = 10001080;
const TORN_PAGE: u32 = 10019900;
const BRONZE_BADGE: u32 = 10009500;

/// Street Boy (11000049), Lower Town (map 10024000): trades 10 Torn Magic Book pages for a Bronze Badge, and a
/// Halloween gift for the Secret Candy.
pub const STREET_BOY: EventDef = event_def(
    11000049,
    "Script.M10024000.S11000049",
    EventKind::Npc,
    street_boy,
);

fn street_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(SECRET_CANDY)? > 0 {
            street_boy_halloween(ctx).await?;
        }
        magic_book_pages(ctx).await
    })
}

/// The magic book page quest: the first talk, then 10 pages for a Bronze Badge.
async fn magic_book_pages(ctx: &mut ScriptCtx) -> ScriptResult {
    let (talked, gender) =
        ctx.pc_mut(|pc| (pc.c_mask.test_flag(Badge01::TalkedToStreetBoy), pc.gender))?;
    if !talked {
        return first_talk_with_boy(ctx, gender).await;
    }
    if ctx.count_item(TORN_PAGE)? < 10 {
        return ctx.say_t(131, "10 'Torn Magic Book' pages$R;equal one page of the magic book.$R;$R...Hehe,$R;if you could collect 10 at a time and bring them to me,$R;that would be wonderful...$R;", BOY);
    }
    if !ctx.check_inventory(BRONZE_BADGE, 1)? {
        return ctx.say_t(131, "Wow, it's actually 'Torn Magic Book' pages!$R;$ROh wow, it's real!$R;$PI'll thank you properly,$R;please come back after lightening your inventory!$R;", BOY);
    }
    if gender == PcGender::Male {
        ctx.say_t(131, "Big brother, thank you so much!$R;$RWith 10 'Torn Magic Book' pages$R;I completed one page of the magic book.$R;$PAs thanks, here's a gift for you!$R;$RIt's just like a shining star, isn't it!!$R;$PI still have plenty,$R;so I'll give this to you, big brother.$R;", BOY)?;
    } else {
        ctx.say_t(131, "Big sister, thank you so much!$R;$RWith 10 'Torn Magic Book' pages$R;I completed one page of the magic book.$R;$PAs thanks, here's a gift for you!$R;$RIt's just like a shining star, isn't it!!$R;$PI still have plenty,$R;so I'll give this to you, big sister.$R;", BOY)?;
    }
    // security: the pages and the badge change hands in one step
    if !ctx.exchange(&[(TORN_PAGE, 10)], &[(BRONZE_BADGE, 1)])? {
        return Ok(());
    }
    ctx.say_npc_t(0, 0, "Obtained 'Bronze Badge'!$R;", " ")
}

async fn first_talk_with_boy(ctx: &mut ScriptCtx, gender: PcGender) -> ScriptResult {
    let (sib, sib_cap) = if gender == PcGender::Male {
        ("brother", "Big brother")
    } else {
        ("sister", "Big sister")
    };
    ctx.say_t(131, &format!("Hello, big {sib}!$R;$PYou're an adventurer who hunts monsters, right?$R;$PI have a small problem,$R;$Rplease help me out, big {sib}!!$R;"), BOY)?;
    match ctx
        .select(
            "Please, help me out!!",
            "",
            &["Okay okay... got it", "I hate kids"],
        )
        .await?
    {
        1 => {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Badge01::TalkedToStreetBoy, true))?;
            ctx.say_t(131, &format!("Thank you, big {sib}!$R;$PYou see, I accidentally lost something.$R;$RIt's a 'Magic Book' with thousands of pages,$R;an important item my teacher entrusted to me.$R;$PWhen I came to this world,$R;due to some special circumstances,$R;all the pages got scattered...$R;$RIf my teacher finds out,$R;I'm definitely going to be punished severely.$R;$P{sib_cap}, I'm counting on you!$R;$RPlease help me find the 'Torn Magic Book' pages!$R;"), BOY)
        }
        2 => ctx.say_t(131, "...Sob.$R;", BOY),
        _ => Ok(()),
    }
}

/// Halloween: the boy takes a Secret Candy and gives one gift of the PC's choice.
async fn street_boy_halloween(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        131,
        "There's no such thing as ghosts!$R;If they don't exist, they don't exist!$R;",
        BOY,
    )?;
    match ctx
        .select(
            "What do you do?",
            "",
            &["Talk normally", "Give 'Secret Candy'"],
        )
        .await?
    {
        1 => magic_book_pages(ctx).await,
        2 => {
            ctx.say_t(131, "This, for me?$R;Yay, thank you!$R;$RA mysterious candy that$R;protects me from ghosts, how wonderful!$R;", BOY)?;
            // security: the candy is taken after the menu and must still be there, so a dropped candy ends the talk
            // before any gift
            ctx.take_item(SECRET_CANDY, 1)?;
            ctx.say_t(131, "I'll give you something nice as thanks!$R;", BOY)?;
            let opts = [
                "Pumpkin Head",
                "Pumpkin Pattern Knee Socks (Female)",
                "Pumpkin Flower Bed",
            ];
            match ctx.select("Which gift would you like?", "", &opts).await? {
                1 => {
                    ctx.give_item(50024357, 1, 0, 0)?;
                    ctx.say_t(131, "As thanks, I give you my handmade 'Pumpkin Head'!$R;$RIf you wear this on your head,$R;monsters like ghosts won't dare bother you!$R;$P...probably...$R;", BOY)
                }
                2 => {
                    ctx.give_item(50011250, 1, 0, 0)?;
                    ctx.say_t(
                        131,
                        "As thanks, I give you 'Pumpkin Pattern Knee Socks (Female)'!$R;",
                        BOY,
                    )
                }
                3 => {
                    ctx.give_item(31160200, 1, 0, 0)?;
                    ctx.say_t(131, "As thanks, I give you 'Pumpkin Flower Bed'!$R;", BOY)
                }
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

// ---- Lower Town: idle townsfolk ------------------------------------------------------------------------------------

/// Suspicious Dye Shop Lady (13000215), Lower Town (map 10024000): no dialog.
pub const SUSPICIOUS_DYE_SHOP_AUNTIE: EventDef = event_def(
    13000215,
    "Script.M10024000.S13000215",
    EventKind::Npc,
    nothing,
);

/// Swordsman Senior (18000036), Lower Town (map 10024000): no dialog.
pub const SWORDSMAN_SENIOR: EventDef = event_def(
    18000036,
    "Script.M10024000.S18000036",
    EventKind::Npc,
    nothing,
);

// ---- Lower Town: Tavern's Madonna (11000106) -----------------------------------------------------------------------

/// Tavern's Madonna (11000106), Lower Town (map 10024000): a greeting and the transport quest texts.
pub const TAVERN_MADONNA: EventDef = EventDef {
    texts: QuestTexts {
        transport_source: "You'll help me carry this?$R;It's really urgent! Please!;",
        transport_dest: "I don't know how long I've been waiting!$R;Thanks for your hard work;",
        transport_complete_src: "So you brought the package over!$R;Thank you so much!$R;Please pick up your reward at the Quest Service Desk;",
        transport_complete_dest: "Thanks for your hard work;",
        ..QuestTexts::DEFAULT
    },
    ..event_def(
        11000106,
        "Script.M10024000.S11000106",
        EventKind::Npc,
        tavern_madonna,
    )
};

fn tavern_madonna(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Welcome!$R;$RPlease rest well.$R", "Tavern's Madonna") })
}

pub static EVENTS: &[EventDef] = &[
    MAGIC_NPC,
    MAGIC_STRIKER_SENIOR,
    MASTER,
    MERCHANT_SENIOR,
    MINER_SENIOR,
    NORTH_SHOP_CLERK,
    OPEN_STORAGE_MERCHANT,
    PLATINUM,
    PRIEST_SENIOR,
    RECYCLE_DEVICE,
    ROKEY_ALMA,
    SALAMANDER_ALMA,
    SEIRA,
    SHABOTAN_ALMA,
    SHELLY,
    SILVER,
    SOUTH_SHOP_CLERK,
    STRANGE_DYE_SHOP_AUNTIE,
    STREET_BOY,
    SUSPICIOUS_DYE_SHOP_AUNTIE,
    SWORDSMAN_SENIOR,
    TAVERN_MADONNA,
];
