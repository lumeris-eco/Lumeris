//! El Ciel (Lower Level) and Titania Beach NPCs: the tavern owner, the resurrection warrior, the recycle devices
//! and the residents who only end the dialog.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

/// An NPC that only ends the dialog.
fn nothing(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async { Ok(()) })
}

// ---- Shared: Recycle Device ------------------------------------------------------------------------------------------

const SECRET_PLACE_MAP: u32 = 31301001;
const ECO_MEDAL: u32 = 10128800;
const POINTS_PER_ECO_MEDAL: i64 = 2000;
const GOLD_PER_ECO_MEDAL: i64 = 250000;
const RECYCLE_POINTS: &str = "PC_Recycle_P";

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
async fn medal_count(ctx: &mut ScriptCtx) -> Result<Option<u16>, ScriptError> {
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

// ---- El Ciel (Lower Level) (11024000) ---------------------------------------------------------------------------------

/// Medicine-Selling Taitania Merchant (11002287), El Ciel Lower Level (map 11024000): ends the dialog.
pub const MEDICINE_MERCHANT: EventDef = event_def(
    11002287,
    "Script.M11024000.S11002287",
    EventKind::Npc,
    nothing,
);

/// Pop Wanting to Undress (11002296), El Ciel Lower Level (map 11024000): ends the dialog.
pub const POP_WANTING_TO_UNDRESS: EventDef = event_def(
    11002296,
    "Script.M11024000.S11002296",
    EventKind::Npc,
    nothing,
);

/// Recycle Device (11003345), El Ciel Lower Level (map 11024000): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip to the Secret Place.
pub const EL_CIEL_RECYCLE_DEVICE: EventDef = event_def(
    11003345,
    "Script.M11024000.S11003345",
    EventKind::Npc,
    recycle_device,
);

// ---- El Ciel (Lower Level): Resurrection Warrior (11002412) ----------------------------------------------------------

const WARP_KEY_POINTS: &str = "WarpKeyPoints";
const WARRIOR: &str = "Resurrection Warrior";
const EL_CIEL_LOWER: u32 = 11024000;

/// The Warp Key E destinations stored as `map:x:y` entries joined by `;`, one per map.
fn warp_points(raw: &str) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for e in raw.split(';') {
        let f: Vec<&str> = e.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse::<u32>(), f[1].parse::<u8>(), f[2].parse::<u8>())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Adds `map` as a Warp Key E destination unless that map is already registered.
fn register_warp_point(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_points(&pc.c_str[WARP_KEY_POINTS]);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list
        .iter()
        .map(|(m, x, y)| format!("{m}:{x}:{y}"))
        .collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

/// The warrior's spot, drawn once per server run: x in 118..=120, y in 219..=221.
static WARRIOR_SPOT: OnceLock<(u8, u8)> = OnceLock::new();

fn warrior_spot(ctx: &mut ScriptCtx) -> Result<(u8, u8), ScriptError> {
    if let Some(&p) = WARRIOR_SPOT.get() {
        return Ok(p);
    }
    let p = (ctx.random(118, 120)? as u8, ctx.random(219, 221)? as u8);
    Ok(*WARRIOR_SPOT.get_or_init(|| p))
}

/// Resurrection Warrior (11002412), El Ciel Lower Level (map 11024000): save point and Warp Key E point.
pub const RESURRECTION_WARRIOR: EventDef = event_def(
    11002412,
    "Script.M10023100.S11002412",
    EventKind::Npc,
    resurrection_warrior,
);

fn resurrection_warrior(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let map = EL_CIEL_LOWER;
        let (x, y) = warrior_spot(ctx)?;
        let save_map = ctx.pc_mut(|pc| pc.save_map)?;
        let old_save = ctx.get_map_name(save_map)?;
        let new_save = ctx.get_map_name(map)?;
        if old_save.is_empty() {
            ctx.set_home_point(map, x, y)?;
            ctx.pc_mut(|pc| register_warp_point(pc, map, x, y))?;
            return ctx.say_t(
                131,
                &format!("Save point set to$R;'{new_save}'!$R;"),
                WARRIOR,
            );
        }
        let (saved_here, warp_registered) = ctx.pc_mut(|pc| {
            (
                pc.save_map == map,
                warp_points(&pc.c_str[WARP_KEY_POINTS])
                    .iter()
                    .any(|p| p.0 == map),
            )
        })?;
        let op_save = if saved_here {
            "Already saved here".to_owned()
        } else {
            format!("Save here ('{new_save}')")
        };
        let op_warp = if warp_registered {
            "Already a Warp Key E point"
        } else {
            "Register as Warp Key E point"
        };
        ctx.say_t(
            131,
            &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"),
            WARRIOR,
        )?;
        match ctx
            .select(
                &format!("What to do at '{new_save}'?"),
                "",
                &[op_save.as_str(), op_warp, "Nothing"],
            )
            .await?
        {
            1 if !saved_here => {
                ctx.set_home_point(map, x, y)?;
                ctx.say_t(
                    131,
                    &format!("Save point set to$R;'{new_save}'!$R;"),
                    WARRIOR,
                )
            }
            2 if !warp_registered => {
                ctx.pc_mut(|pc| register_warp_point(pc, map, x, y))?;
                ctx.say_t(
                    131,
                    "Registered!$R;You can now warp here with Warp Key E.",
                    WARRIOR,
                )
            }
            _ => Ok(()),
        }
    })
}

// ---- El Ciel (Lower Level) (11024000) ------------------------------------------------------------------------------
/// Secondhand Shop Clerk (11002283), El Ciel Lower Level (map 11024000): ends the dialog.
pub const SECONDHAND_SHOP_CLERK: EventDef = event_def(
    11002283,
    "Script.M11024000.S11002283",
    EventKind::Npc,
    nothing,
);

/// Tailor Shop Clerk (11002292), El Ciel Lower Level (map 11024000): ends the dialog.
pub const TAILOR_SHOP_CLERK: EventDef = event_def(
    11002292,
    "Script.M11024000.S11002292",
    EventKind::Npc,
    nothing,
);

/// Taitania Merchant (11002416), El Ciel Lower Level (map 11024000): ends the dialog.
pub const TAITANIA_MERCHANT: EventDef = event_def(
    11002416,
    "Script.M11024000.S11002416",
    EventKind::Npc,
    nothing,
);

const TAVERN_OWNER_ID: u32 = 11002288;
const TAVERN_OWNER_TITLE: &str = "Tavern Owner";

/// Tavern Owner (11002288), El Ciel Lower Level (map 11024000): shop and quest counter.
pub const TAVERN_OWNER: EventDef = event_def(
    TAVERN_OWNER_ID,
    "Script.M11024000.S11002288",
    EventKind::Npc,
    tavern_owner,
);

fn tavern_owner(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx
            .select(
                "Care for a drink?",
                "",
                &["Buy", "Sell", "Quest counter", "Nothing"],
            )
            .await?
        {
            1 => ctx.open_shop_buy(4).await,
            2 => ctx.open_shop_sell(4).await,
            3 => {
                ctx.say_npc_t(TAVERN_OWNER_ID, 131, "......$R;", TAVERN_OWNER_TITLE)?;
                ctx.say_npc_t(
                    TAVERN_OWNER_ID,
                    131,
                    "Recently$R;near that vanished town$R;the courtyard that mysteriously appeared$R;is now showing space distortion phenomena...$R;",
                    TAVERN_OWNER_TITLE,
                )?;
                ctx.say_npc_t(
                    TAVERN_OWNER_ID,
                    131,
                    "I should fulfill my duty and try to stop you$R;but as before, we are also$R;issuing quests related to that area$R;Of course, this means going there might$R;not lead you to what you're looking for$R;So whether to go is up to you$R;",
                    TAVERN_OWNER_TITLE,
                )?;
                ctx.handle_quest(80).await
            }
            _ => Ok(()),
        }
    })
}
/// Timid Boy (11002306), El Ciel Lower Level (map 11024000): ends the dialog.
pub const TIMID_BOY: EventDef = event_def(
    11002306,
    "Script.M11024000.S11002306",
    EventKind::Npc,
    nothing,
);

/// Tower-Gazing Man (11002301), El Ciel Lower Level (map 11024000): ends the dialog.
pub const TOWER_GAZING_MAN: EventDef = event_def(
    11002301,
    "Script.M11024000.S11002301",
    EventKind::Npc,
    nothing,
);

/// Troubled-Future Boy (11002307), El Ciel Lower Level (map 11024000): the Main Story scene for the PC's progress,
/// else ends the dialog.
pub const TROUBLED_FUTURE_BOY: EventDef = event_def(
    11002307,
    "Script.M11024000.S11002307",
    EventKind::Npc,
    troubled_future_boy,
);

fn troubled_future_boy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        lumeris_scripts_quests::main_story::hook(ctx).await?;
        Ok(())
    })
}

/// Unnoticed Brother (11002304), El Ciel Lower Level (map 11024000): ends the dialog.
pub const UNNOTICED_BROTHER: EventDef = event_def(
    11002304,
    "Script.M11024000.S11002304",
    EventKind::Npc,
    nothing,
);

/// Weapon Shop Clerk (11002290), El Ciel Lower Level (map 11024000): ends the dialog.
pub const WEAPON_SHOP_CLERK: EventDef = event_def(
    11002290,
    "Script.M11024000.S11002290",
    EventKind::Npc,
    nothing,
);

/// Wind-Feeling Man (11002299), El Ciel Lower Level (map 11024000): ends the dialog.
pub const WIND_FEELING_MAN: EventDef = event_def(
    11002299,
    "Script.M11024000.S11002299",
    EventKind::Npc,
    nothing,
);

// ---- Titania Beach (11027000) -----------------------------------------------------------------------------------------

/// Expectant Man (11001841), Titania Beach (map 11027000): ends the dialog.
pub const EXPECTANT_MAN: EventDef = event_def(
    11001841,
    "Script.M11027000.S11001841",
    EventKind::Npc,
    nothing,
);

/// Female Adventurer (11001778), Titania Beach (map 11027000): ends the dialog.
pub const FEMALE_ADVENTURER: EventDef = event_def(
    11001778,
    "Script.M11027000.S11001778",
    EventKind::Npc,
    nothing,
);

/// Gardener (11001755), Titania Beach (map 11027000): ends the dialog.
pub const GARDENER_1: EventDef = event_def(
    11001755,
    "Script.M11027000.S11001755",
    EventKind::Npc,
    nothing,
);

/// Gardener (11001756), Titania Beach (map 11027000): ends the dialog.
pub const GARDENER_2: EventDef = event_def(
    11001756,
    "Script.M11027000.S11001756",
    EventKind::Npc,
    nothing,
);

/// Gatekeeper (11001751), Titania Beach (map 11027000): ends the dialog.
pub const GATEKEEPER_1: EventDef = event_def(
    11001751,
    "Script.M11027000.S11001751",
    EventKind::Npc,
    nothing,
);

/// Gatekeeper (11001752), Titania Beach (map 11027000): ends the dialog.
pub const GATEKEEPER_2: EventDef = event_def(
    11001752,
    "Script.M11027000.S11001752",
    EventKind::Npc,
    nothing,
);

/// Guard (11001843), Titania Beach (map 11027000): ends the dialog.
pub const GUARD: EventDef = event_def(
    11001843,
    "Script.M11027000.S11001843",
    EventKind::Npc,
    nothing,
);

/// Hashel (11001833), Titania Beach (map 11027000): the Main Story scene for the PC's progress, else ends the dialog.
pub const HASHEL: EventDef = event_def(
    11001833,
    "Script.M11027000.S11001833",
    EventKind::Npc,
    hashel,
);

fn hashel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        lumeris_scripts_quests::main_story::hook(ctx).await?;
        Ok(())
    })
}

/// Recycle Device (11003343), Titania Beach (map 11027000): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip to the Secret Place.
pub const BEACH_RECYCLE_DEVICE: EventDef = event_def(
    11003343,
    "Script.M11027000.S11003343",
    EventKind::Npc,
    recycle_device,
);

/// Showering Girl (11001840), Titania Beach (map 11027000): ends the dialog.
pub const SHOWERING_GIRL: EventDef = event_def(
    11001840,
    "Script.M11027000.S11001840",
    EventKind::Npc,
    nothing,
);

/// Sunbathing Girl (11001839), Titania Beach (map 11027000): ends the dialog.
pub const SUNBATHING_GIRL: EventDef = event_def(
    11001839,
    "Script.M11027000.S11001839",
    EventKind::Npc,
    nothing,
);

pub static EVENTS: &[EventDef] = &[
    MEDICINE_MERCHANT,
    POP_WANTING_TO_UNDRESS,
    EL_CIEL_RECYCLE_DEVICE,
    RESURRECTION_WARRIOR,
    SECONDHAND_SHOP_CLERK,
    TAILOR_SHOP_CLERK,
    TAITANIA_MERCHANT,
    TAVERN_OWNER,
    TIMID_BOY,
    TOWER_GAZING_MAN,
    TROUBLED_FUTURE_BOY,
    UNNOTICED_BROTHER,
    WEAPON_SHOP_CLERK,
    WIND_FEELING_MAN,
    EXPECTANT_MAN,
    FEMALE_ADVENTURER,
    GARDENER_1,
    GARDENER_2,
    GATEKEEPER_1,
    GATEKEEPER_2,
    GUARD,
    HASHEL,
    BEACH_RECYCLE_DEVICE,
    SHOWERING_GIRL,
    SUNBATHING_GIRL,
];
