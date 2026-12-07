//! Item-use events: hair dyes, the headgear box, the Helper Box, partner trust items, drop and job EXP boosters,
//! the Loyal Customer Warehouse Ticket, the mall set boxes and the Marsha Hotline.

use futures::future::BoxFuture;
use lumeris_db::global::Race;
use lumeris_db::item::WarehousePlace;
use lumeris_map_core::combat::partner_exp::apply_partner_reliability_exp;
use lumeris_map_core::item::window::ware::send_ware_items;
use lumeris_map_core::partner::now;
use lumeris_map_core::pc::info::send_announce;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::boost::{DropBoost, ExpBoost};
use lumeris_scripts::base_event;
use lumeris_scripts::flags::Beginner02;

// ---- Hair dyes ---------------------------------------------------------------------------------------------------

const HAIR_DYE: &str = "Script.头发颜色";

/// Takes the dye, then sets the hair colour.
async fn dye(ctx: &mut ScriptCtx, item: u32, color: u8) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.set_hair_color(color)
}

/// Hair Color - Cherry Red (11000416), item use: dyes the hair cherry red.
pub const HAIR_CHERRY_RED: EventDef = base_event!(11000416, HAIR_DYE, Item, dye(10031301, 1));
/// Hair Color - Purple (11000417), item use: dyes the hair purple.
pub const HAIR_PURPLE: EventDef = base_event!(11000417, HAIR_DYE, Item, dye(10031302, 2));
/// Hair Color - Blue (11000418), item use: dyes the hair blue.
pub const HAIR_BLUE: EventDef = base_event!(11000418, HAIR_DYE, Item, dye(10031303, 3));
/// Hair Color - Ice Blue (11000419), item use: dyes the hair ice blue.
pub const HAIR_ICE_BLUE: EventDef = base_event!(11000419, HAIR_DYE, Item, dye(10031304, 4));
/// Hair Color - Green (11000420), item use: dyes the hair green.
pub const HAIR_GREEN: EventDef = base_event!(11000420, HAIR_DYE, Item, dye(10031305, 5));
/// Hair Color - Teal (11000421), item use: dyes the hair teal.
pub const HAIR_TEAL: EventDef = base_event!(11000421, HAIR_DYE, Item, dye(10031306, 6));
/// Hair Color - Yellow (11000422), item use: dyes the hair yellow.
pub const HAIR_YELLOW: EventDef = base_event!(11000422, HAIR_DYE, Item, dye(10031307, 7));
/// Hair Color - Orange (11000423), item use: dyes the hair orange.
pub const HAIR_ORANGE: EventDef = base_event!(11000423, HAIR_DYE, Item, dye(10031308, 8));
/// Hair Color - Pure Black (11000424), item use: dyes the hair pure black.
pub const HAIR_PURE_BLACK: EventDef = base_event!(11000424, HAIR_DYE, Item, dye(10031309, 9));
/// Hair Color - Grey Black (11000425), item use: dyes the hair grey black.
pub const HAIR_GREY_BLACK: EventDef = base_event!(11000425, HAIR_DYE, Item, dye(10031310, 10));
/// Hair Color - Shiny (11000426), item use: dyes the hair shiny.
pub const HAIR_SHINY: EventDef = base_event!(11000426, HAIR_DYE, Item, dye(10031311, 11));
/// Hair Color - Silver (11000427), item use: dyes the hair silver.
pub const HAIR_SILVER: EventDef = base_event!(11000427, HAIR_DYE, Item, dye(10031312, 12));
/// Hair Color - Emil Light (11000439), item use: dyes the hair Emil light.
pub const HAIR_EMIL_LIGHT: EventDef = base_event!(11000439, HAIR_DYE, Item, dye(10031313, 50));
/// Hair Color - Emil Medium (11000440), item use: dyes the hair Emil medium.
pub const HAIR_EMIL_MEDIUM: EventDef = base_event!(11000440, HAIR_DYE, Item, dye(10031314, 51));
/// Hair Color - Emil Dark (11000441), item use: dyes the hair Emil dark.
pub const HAIR_EMIL_DARK: EventDef = base_event!(11000441, HAIR_DYE, Item, dye(10031315, 52));
/// Hair Color - Tania Light (11000442), item use: dyes the hair Tania light.
pub const HAIR_TANIA_LIGHT: EventDef = base_event!(11000442, HAIR_DYE, Item, dye(10031316, 60));
/// Hair Color - Tania Medium (11000443), item use: dyes the hair Tania medium.
pub const HAIR_TANIA_MEDIUM: EventDef = base_event!(11000443, HAIR_DYE, Item, dye(10031317, 61));
/// Hair Color - Tania Dark (11000444), item use: dyes the hair Tania dark.
pub const HAIR_TANIA_DARK: EventDef = base_event!(11000444, HAIR_DYE, Item, dye(10031318, 62));
/// Hair Color - Dominion Light (11000445), item use: dyes the hair Dominion light.
pub const HAIR_DOMINION_LIGHT: EventDef = base_event!(11000445, HAIR_DYE, Item, dye(10031319, 70));
/// Hair Color - Dominion Light Medium (11000446), item use: dyes the hair Dominion light medium.
pub const HAIR_DOMINION_MEDIUM: EventDef = base_event!(11000446, HAIR_DYE, Item, dye(10031320, 71));
/// Hair Color - Dominion Light Dark (11000447), item use: dyes the hair Dominion light dark.
pub const HAIR_DOMINION_DARK: EventDef = base_event!(11000447, HAIR_DYE, Item, dye(10031321, 72));
/// Hair Color - Autumn (90000052), item use: dyes the hair autumn.
pub const HAIR_AUTUMN: EventDef = base_event!(90000052, HAIR_DYE, Item, dye(10031322, 18));
/// Hair Color - Winter (90000053), item use: dyes the hair winter.
pub const HAIR_WINTER: EventDef = base_event!(90000053, HAIR_DYE, Item, dye(10031323, 19));
/// Hair Color - Spring (90000054), item use: dyes the hair spring.
pub const HAIR_SPRING: EventDef = base_event!(90000054, HAIR_DYE, Item, dye(10031326, 20));
/// Hair Color - Summer (90000055), item use: dyes the hair summer.
pub const HAIR_SUMMER: EventDef = base_event!(90000055, HAIR_DYE, Item, dye(10031325, 21));
/// Hair Color - Pale Gold (90000330), item use: dyes the hair pale gold.
pub const HAIR_PALE_GOLD: EventDef = base_event!(90000330, HAIR_DYE, Item, dye(10031327, 22));
/// Hair Color - Ceramic White (90000331), item use: dyes the hair ceramic white.
pub const HAIR_CERAMIC_WHITE: EventDef = base_event!(90000331, HAIR_DYE, Item, dye(10031328, 80));
/// Hair Color - Dark Blue (90000332), item use: dyes the hair dark blue.
pub const HAIR_DARK_BLUE: EventDef = base_event!(90000332, HAIR_DYE, Item, dye(10031329, 81));
/// Hair Color - Light Violet (90000333), item use: dyes the hair light violet.
pub const HAIR_LIGHT_VIOLET: EventDef = base_event!(90000333, HAIR_DYE, Item, dye(10031330, 82));
/// Hair Color - Metallic Pink (90000342), item use: dyes the hair metallic pink.
pub const HAIR_METALLIC_PINK: EventDef = base_event!(90000342, HAIR_DYE, Item, dye(10031331, 23));
/// Hair Color - Moss Green (90000392), item use: dyes the hair moss green.
pub const HAIR_MOSS_GREEN: EventDef = base_event!(90000392, HAIR_DYE, Item, dye(10031332, 24));
/// Hair Color - Emerald Green (90000393), item use: dyes the hair emerald green.
pub const HAIR_EMERALD_GREEN: EventDef = base_event!(90000393, HAIR_DYE, Item, dye(10031333, 26));
/// Hair Color - Violet (90000420), item use: dyes the hair violet.
pub const HAIR_VIOLET: EventDef = base_event!(90000420, HAIR_DYE, Item, dye(10031364, 25));
/// Hair Color - Ash Brown (90000421), item use: dyes the hair ash brown.
pub const HAIR_ASH_BROWN: EventDef = base_event!(90000421, HAIR_DYE, Item, dye(10031365, 27));
/// Hair Color - Lily White (90000422), item use: dyes the hair lily white.
pub const HAIR_LILY_WHITE: EventDef = base_event!(90000422, HAIR_DYE, Item, dye(10031366, 28));

// ---- Headgear box ------------------------------------------------------------------------------------------------

const HEADGEAR_TICKET: u32 = 21050110;
const HEADGEAR_GROUPS: [&str; 7] = [
    "head1", "head2", "head3", "head4", "head5", "head6", "head7",
];

/// Headgear box (1110), item use: trades a ticket for one draw of the chosen hair accessory group.
pub const HEADGEAR_BOX: EventDef = event_def(1110, "Script.S1110", EventKind::Npc, headgear_box);

fn headgear_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let choice = ctx
            .select(
                "Which type of hair accessory to draw?",
                "",
                &[
                    "Cute Hairpin",
                    "Afro Wig and Head Kitty",
                    "Nice Headband",
                    "Student Accessories",
                    "Sengoku Warlord Hat",
                    "Nice Headscarf",
                    "Samurai Ribbon",
                ],
            )
            .await?;
        let Some(group) = usize::from(choice)
            .checked_sub(1)
            .and_then(|i| HEADGEAR_GROUPS.get(i))
        else {
            return Ok(());
        };
        if ctx.count_item(HEADGEAR_TICKET)? > 0 {
            // security: the ticket is taken before the draw, so a failed take gives nothing
            ctx.take_item(HEADGEAR_TICKET, 1)?;
            ctx.give_random_treasure(group)?;
        }
        Ok(())
    })
}

// ---- Helper Box --------------------------------------------------------------------------------------------------

const HELPER_BOX_ITEM: u32 = 20050542;

/// Helper Box (90000715), item use: one choice of a move speed boost, a drop boost or full durability repair.
pub const HELPER_BOX: EventDef = event_def(
    90000715,
    "Script.ItemSpecific.S90000715_HelperBox",
    EventKind::Npc,
    helper_box,
);

fn helper_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(HELPER_BOX_ITEM)? <= 0 {
            return Ok(());
        }
        let choice = ctx
            .select_cancel(
                "おたすけBOX",
                "Choose one:",
                true,
                &[
                    "Move faster",
                    "Greatly increase item drops",
                    "Restore max durability to MAX",
                ],
            )
            .await?;
        // security: the box is taken after the menu and the take fails without it, so dropping it during the menu
        // gives nothing
        match choice {
            1 => {
                ctx.take_item(HELPER_BOX_ITEM, 1)?;
                ctx.give_speed_boost(HELPER_BOX_ITEM, 100, 60)
            }
            2 => {
                ctx.take_item(HELPER_BOX_ITEM, 1)?;
                ctx.give_drop_boost(HELPER_BOX_ITEM, 100, 60)
            }
            3 => {
                // security: the box is checked again before the repair, so a box dropped during the menu repairs
                // nothing
                if ctx.count_item(HELPER_BOX_ITEM)? <= 0 {
                    return Ok(());
                }
                if ctx.restore_all_durability()? > 0 {
                    ctx.take_item(HELPER_BOX_ITEM, 1)
                } else {
                    ctx.say_t(
                        131,
                        "持久度が満タンの装備しかありません。",
                        "Your equipment is already at full durability.",
                    )
                }
            }
            _ => Ok(()),
        }
    })
}

// ---- Increase Trust ----------------------------------------------------------------------------------------------

/// Adds `amount` trust to the summoned partner for one `item`.
async fn increase_trust(ctx: &mut ScriptCtx, item: u32, amount: u32) -> ScriptResult {
    let name = ctx.with(|w, h| {
        let k = w.pc(h.pc).ok()?.partner?;
        w.resolve(k)?.actor.as_partner().map(|p| p.name.clone())
    })?;
    let Some(name) = name else {
        return ctx.say_t(0, "Summon your partner before using this item.", "");
    };
    ctx.take_item(item, 1)?;
    ctx.with(|w, h| apply_partner_reliability_exp(w, h.pc, amount, false, Race::NONE))?;
    ctx.say_t(0, &format!("Partner {name} gained trust."), "")
}

/// Increase Trust (Small) (90000817), item use: adds 10 partner trust.
pub const TRUST_SMALL: EventDef = base_event!(
    90000817,
    "Script.ItemSpecific.S90000817",
    Npc,
    increase_trust(68500202, 10)
);
/// Increase Trust (Medium) (90000818), item use: adds 20 partner trust.
pub const TRUST_MEDIUM: EventDef = base_event!(
    90000818,
    "Script.ItemSpecific.S90000818",
    Npc,
    increase_trust(68500203, 20)
);
/// Increase Trust (Large) (90000819), item use: adds 50 partner trust.
pub const TRUST_LARGE: EventDef = base_event!(
    90000819,
    "Script.ItemSpecific.S90000819",
    Npc,
    increase_trust(68500204, 50)
);
/// Increase Trust (Extra Large) (90000820), item use: adds 100 partner trust.
pub const TRUST_EXTRA_LARGE: EventDef = base_event!(
    90000820,
    "Script.ItemSpecific.S90000820",
    Npc,
    increase_trust(68500205, 100)
);

// ---- Item Drop Booster -------------------------------------------------------------------------------------------

const DROP_BUSY: &str =
    "A [DROP UP] effect is already active. You can't use another until it ends.";

/// Starts a +`rate`% drop boost for `minutes` from `item`, or `alt` when `item` is not held. A running drop boost
/// rejects the use before anything is taken.
async fn drop_boost(
    ctx: &mut ScriptCtx,
    item: u32,
    alt: u32,
    rate: u32,
    minutes: u32,
) -> ScriptResult {
    if ctx.pc_mut(|pc| DropBoost::is_active(pc, now()))? {
        return ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                send_announce(w, sid, DROP_BUSY);
            }
        });
    }
    let item = if ctx.count_item(item)? > 0 { item } else { alt };
    ctx.take_item(item, 1)?;
    ctx.give_drop_boost(item, rate, minutes)
}

/// Item Drop Booster, 60 min (90000209), item use: doubles item drops for an hour.
pub const DROP_BOOST_60M: EventDef = base_event!(
    90000209,
    "Script.ItemSpecific.S90000209",
    Npc,
    drop_boost(16000200, 16000204, 100, 60)
);
/// Item Drop Booster, 30 days (90000211), item use: doubles item drops for 30 days.
pub const DROP_BOOST_30D: EventDef = base_event!(
    90000211,
    "Script.ItemSpecific.S90000211",
    Npc,
    drop_boost(16000202, 16000202, 100, 30 * 24 * 60)
);
/// Item Drop Booster (Beginner), 60 min (90000407), item use: doubles item drops for an hour.
pub const DROP_BOOST_BEGINNER: EventDef = base_event!(
    90000407,
    "Script.ItemSpecific.S90000407",
    Npc,
    drop_boost(16000203, 16000203, 100, 60)
);
/// Item Drop Booster (10 min) (90000823), item use: doubles item drops for 10 minutes.
pub const DROP_BOOST_10M: EventDef = base_event!(
    90000823,
    "Script.ItemSpecific.S90000823",
    Npc,
    drop_boost(16000206, 16000206, 100, 10)
);

// ---- Job EXP Boost -----------------------------------------------------------------------------------------------

const JOB_EXP_BUSY: &str =
    "A [Job EXP Boost] effect is already active. You can't use another until it ends.";

/// Starts a +`rate`% job EXP boost for `minutes` from `item`, or `alt` when `item` is not held. A running job EXP
/// boost rejects the use before anything is taken; `high` items need a reborn PC or level 100.
async fn job_exp_boost(
    ctx: &mut ScriptCtx,
    item: u32,
    alt: u32,
    rate: u32,
    minutes: u32,
    high: bool,
) -> ScriptResult {
    let (reborn, level, busy) =
        ctx.pc_mut(|pc| (pc.rebirth(), pc.level(), ExpBoost::job_active(pc, now())))?;
    if high && !reborn && level < 100 {
        return ctx.say_t(
            0,
            "This item can only be used by reincarnated$Rcharacters or non-reincarnated characters LV100+.",
            "",
        );
    }
    if busy {
        return ctx.say_t(0, JOB_EXP_BUSY, "");
    }
    let item = if ctx.count_item(item)? > 0 { item } else { alt };
    ctx.take_item(item, 1)?;
    ctx.give_job_exp_boost(item, rate, minutes)
}

/// Job EXP Boost 50, 60 min (90000222), item use: +50% job EXP for an hour.
pub const JOB_EXP_50_60M: EventDef = base_event!(
    90000222,
    "Script.ItemSpecific.S90000222",
    Npc,
    job_exp_boost(16001000, 16001009, 50, 60, false)
);
/// Job EXP Boost 50, 30 days (90000224), item use: +50% job EXP for 30 days.
pub const JOB_EXP_50_30D: EventDef = base_event!(
    90000224,
    "Script.ItemSpecific.S90000224",
    Npc,
    job_exp_boost(16001002, 16001002, 50, 30 * 24 * 60, false)
);
/// Job EXP Boost 100, 60 min (90000376), item use: +100% job EXP for an hour.
pub const JOB_EXP_100_60M: EventDef = base_event!(
    90000376,
    "Script.ItemSpecific.S90000376",
    Npc,
    job_exp_boost(16001003, 16001011, 100, 60, false)
);
/// High Job EXP Boost 150, 60 min (90000447), item use: +150% job EXP for an hour, for reborn or level 100 PCs.
pub const JOB_EXP_H150_60M: EventDef = base_event!(
    90000447,
    "Script.ItemSpecific.S90000447",
    Npc,
    job_exp_boost(16001006, 16001013, 150, 60, true)
);
/// Job EXP Boost 50 (Beginner), 60 min (90000408), item use: +50% job EXP for an hour.
pub const JOB_EXP_BEGINNER: EventDef = base_event!(
    90000408,
    "Script.ItemSpecific.S90000408",
    Npc,
    job_exp_boost(16001005, 16001005, 50, 60, false)
);
/// Job EXP Booster 50 (10 min) (90000802), item use: +50% job EXP for 10 minutes.
pub const JOB_EXP_50_10M: EventDef = base_event!(
    90000802,
    "Script.ItemSpecific.S90000802",
    Npc,
    job_exp_boost(16001015, 16001015, 50, 10, false)
);

// ---- Loyal Customer Warehouse Ticket ------------------------------------------------------------------------------

const WAREHOUSE_TICKET: u32 = 16021900;

/// Loyal Customer Warehouse Ticket (90000666), item use: unlocks the next EX Storage page for the account. The
/// account row is written with the next character save.
pub const WAREHOUSE_TICKET_EVENT: EventDef = event_def(
    90000666,
    "Script.ItemSpecific.S90000666",
    EventKind::Npc,
    warehouse_ticket,
);

fn warehouse_ticket(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let ex = ctx.with(|w, h| {
            let sid = h.sid?;
            w.session(sid).ok()?.account.as_ref().map(|a| a.ex_storage)
        })?;
        let Some(ex) = ex else { return Ok(()) };
        if ex >= 2 {
            return ctx.say_t(131, "EX Storage is already fully unlocked.$R;", "Warehouse");
        }
        ctx.take_item(WAREHOUSE_TICKET, 1)?;
        let ex = ctx.with(|w, h| {
            let sid = h.sid?;
            let s = w.session_mut(sid).ok()?;
            let a = s.account.as_mut()?;
            a.ex_storage += 1;
            let ex = a.ex_storage;
            // an open storage window is refreshed so the new page lights up
            if let Some((_, place)) = s.item_window.warehouse
                && place != WarehousePlace::Current
            {
                send_ware_items(w, sid, place);
            }
            Some(ex)
        })?;
        if ex == Some(1) {
            ctx.say_t(131, "EX Storage 1 has been unlocked!$R;", "Warehouse")
        } else {
            ctx.say_t(131, "EX Storage 2 has been unlocked!$R;", "Warehouse")
        }
    })
}

// ---- Mall set boxes ----------------------------------------------------------------------------------------------

const MALL_BOX: &str = "Script.商场箱子";

/// Trades the box for its contents in one step; a full bag keeps the box.
async fn mall_box(
    ctx: &mut ScriptCtx,
    box_item: u32,
    gives: &'static [(u32, u16)],
) -> ScriptResult {
    // security: box and contents change hands in one step, so an event started without the box gives nothing
    ctx.exchange(&[(box_item, 1)], gives)?;
    Ok(())
}

const DETECTIVE: [(u32, u16); 5] = [
    (50020651, 1),
    (60114300, 1),
    (50069200, 1),
    (31136900, 1),
    (60084500, 1),
];
const MIDSUMMER_LADY: [(u32, u16); 3] = [(50101050, 1), (60105810, 1), (50018402, 1)];
const CRETACEOUS_BEAUTY: [(u32, u16); 4] =
    [(50041053, 1), (60106550, 1), (50010458, 1), (50017250, 1)];
const PRECOCIOUS_ASSISTANT: [(u32, u16); 4] =
    [(50020652, 1), (60113500, 1), (50044400, 1), (10061350, 1)];
const MIDSUMMER_ENERGETIC: [(u32, u16); 4] =
    [(50101050, 1), (60106001, 1), (50015555, 1), (50067205, 1)];
const DOGGY_MALE: [(u32, u16); 4] = [(50026950, 1), (50002764, 1), (50010156, 1), (50064451, 1)];
const DOGGY_FEMALE: [(u32, u16); 4] = [(50026950, 1), (50001464, 1), (50010156, 1), (50064451, 1)];
const ADVENTURER_FEMALE: [(u32, u16); 5] = [
    (50106500, 1),
    (60114600, 1),
    (50201500, 1),
    (50069400, 1),
    (50076900, 1),
];
const ADVENTURER_MALE: [(u32, u16); 5] = [
    (50106500, 1),
    (60114700, 1),
    (50201600, 1),
    (50069400, 1),
    (50076900, 1),
];
const PILOT: [(u32, u16); 3] = [(50106600, 1), (60114800, 1), (50069500, 1)];
const HORSE_RIDING: [(u32, u16); 4] = [(50106700, 1), (60114900, 1), (60115000, 1), (50069600, 1)];
const ECO_CAN_PACK: [(u32, u16); 1] = [(10048701, 20)];
const ECO_CAN_SODA: [(u32, u16); 1] = [(10048702, 20)];
const TARTAN_FIRST: [(u32, u16); 5] = [
    (60106400, 1),
    (50039900, 1),
    (50067300, 1),
    (50075000, 1),
    (60042800, 1),
];
const TARTAN_CONTINUED: [(u32, u16); 5] = [
    (60106401, 1),
    (50040000, 1),
    (50067400, 1),
    (50075000, 1),
    (50055000, 1),
];
const EVA_REI: [(u32, u16); 5] = [
    (60100800, 1),
    (50028100, 1),
    (60100900, 1),
    (50053500, 1),
    (60082300, 1),
];
const EVA_ASUKA: [(u32, u16); 4] = [(60100500, 1), (60100700, 1), (60101100, 1), (60082400, 1)];
const GHOST_IN_THE_SHELL: [(u32, u16); 5] = [
    (10059000, 1),
    (50043100, 1),
    (60106900, 1),
    (60107000, 1),
    (10020771, 1),
];

/// Detective Set (90000166), item use: opens the set box.
pub const DETECTIVE_SET: EventDef =
    base_event!(90000166, MALL_BOX, Item, mall_box(10066315, &DETECTIVE));
/// Midsummer Lady Set (90000179), item use: opens the set box.
pub const MIDSUMMER_LADY_SET: EventDef = base_event!(
    90000179,
    MALL_BOX,
    Item,
    mall_box(10066311, &MIDSUMMER_LADY)
);
/// Cretaceous Beauty Set (90000180), item use: opens the set box.
pub const CRETACEOUS_BEAUTY_SET: EventDef = base_event!(
    90000180,
    MALL_BOX,
    Item,
    mall_box(10066312, &CRETACEOUS_BEAUTY)
);
/// Precocious Assistant Set (90000167), item use: opens the set box.
pub const PRECOCIOUS_ASSISTANT_SET: EventDef = base_event!(
    90000167,
    MALL_BOX,
    Item,
    mall_box(10066316, &PRECOCIOUS_ASSISTANT)
);
/// Midsummer Energetic Set (90000178), item use: opens the set box.
pub const MIDSUMMER_ENERGETIC_SET: EventDef = base_event!(
    90000178,
    MALL_BOX,
    Item,
    mall_box(10066310, &MIDSUMMER_ENERGETIC)
);
/// Doggy Set Male (90000181), item use: opens the set box.
pub const DOGGY_MALE_SET: EventDef =
    base_event!(90000181, MALL_BOX, Item, mall_box(10066313, &DOGGY_MALE));
/// Doggy Set Female (90000182), item use: opens the set box.
pub const DOGGY_FEMALE_SET: EventDef =
    base_event!(90000182, MALL_BOX, Item, mall_box(10066314, &DOGGY_FEMALE));
/// Adventurer Set Female (90000197), item use: opens the set box.
pub const ADVENTURER_FEMALE_SET: EventDef = base_event!(
    90000197,
    MALL_BOX,
    Item,
    mall_box(10066317, &ADVENTURER_FEMALE)
);
/// Adventurer Set Male (90000198), item use: opens the set box.
pub const ADVENTURER_MALE_SET: EventDef = base_event!(
    90000198,
    MALL_BOX,
    Item,
    mall_box(10066318, &ADVENTURER_MALE)
);
/// Pilot Set (90000199), item use: opens the set box.
pub const PILOT_SET: EventDef = base_event!(90000199, MALL_BOX, Item, mall_box(10066319, &PILOT));
/// Horse Riding Set (90000200), item use: opens the set box.
pub const HORSE_RIDING_SET: EventDef =
    base_event!(90000200, MALL_BOX, Item, mall_box(10066320, &HORSE_RIDING));
/// Adult Recovery ECO Can Pack (90000175), item use: opens the pack of 20 cans.
pub const ECO_CAN_PACK_BOX: EventDef =
    base_event!(90000175, MALL_BOX, Item, mall_box(10066307, &ECO_CAN_PACK));
/// Adult Recovery ECO Can (Soda) (90000176), item use: opens the pack of 20 cans.
pub const ECO_CAN_SODA_BOX: EventDef =
    base_event!(90000176, MALL_BOX, Item, mall_box(10066308, &ECO_CAN_SODA));
/// Dressed-Up Tartan Check First 60 DAYS Set Ver.1 (1050), item use: opens the set box.
pub const TARTAN_FIRST_SET: EventDef =
    base_event!(1050, MALL_BOX, Item, mall_box(21050050, &TARTAN_FIRST));
/// Dressed-Up Tartan Check Continued 30 DAYS Set Ver.1 (1051), item use: opens the set box.
pub const TARTAN_CONTINUED_SET: EventDef =
    base_event!(1051, MALL_BOX, Item, mall_box(21050051, &TARTAN_CONTINUED));
/// Neon Genesis Evangelion version Rei (1054), item use: opens the set box.
pub const EVA_REI_SET: EventDef = base_event!(1054, MALL_BOX, Item, mall_box(21050054, &EVA_REI));
/// Neon Genesis Evangelion version Asuka (1055), item use: opens the set box.
pub const EVA_ASUKA_SET: EventDef =
    base_event!(1055, MALL_BOX, Item, mall_box(21050055, &EVA_ASUKA));
/// Ghost in the Shell S.A.C. collaboration package (1056), item use: opens the set box.
pub const GHOST_IN_THE_SHELL_SET: EventDef = base_event!(
    1056,
    MALL_BOX,
    Item,
    mall_box(21050056, &GHOST_IN_THE_SHELL)
);

// ---- Marsha Hotline ----------------------------------------------------------------------------------------------

const MENU: [&str; 3] = [
    "Marsha Hotline (Talk to Marsha)",
    "Multi-Channel (Use Communication Function)",
    "End Communication",
];

/// Marsha Hotline (18000193), item use: talks to Marsha; the first call flies the PC to Acropolis City.
pub const MARSHA_HOTLINE: EventDef = event_def(
    18000193,
    "Script.瑪莎热线.S18000193",
    EventKind::Npc,
    marsha_hotline,
);

fn marsha_hotline(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner02::UsedMarshaHotline))? {
            return first_hotline(ctx).await;
        }
        let mut choice = ctx.select("What would you like to do?", "", &MENU).await?;
        while choice != 3 {
            match choice {
                1 => {
                    let name = ctx.pc_mut(|pc| pc.name.clone())?;
                    ctx.say_npc_t(
                        0,
                        0,
                        &format!(
                            "Hello~?$R;This is$R;'Marsha's Adventurer Help$R; Hotline'!$R;{name}! Hello!$R;\
                             $PAh, you're still on that island.$R;When you arrived on the island,$R;\
                             wasn't there someone nearby?$R;If there was someone,$R;try talking to them first!$R;\
                             $PAnyway, talk to people$R;and gather information!$R;That's the first step$R;\
                             as an adventurer.$R;$PIf you still can't figure it out,$R;try checking the$R;\
                             Beginner Bulletin Board$R;in the Multi-Channel that connects$R;\
                             adventurers around the world.$R;$PIf there's no information,$R;post your own$R;\
                             question on the$R;Beginner Bulletin Board!$R;$PSurely some experienced$R;\
                             adventurer$R;will help you out.$R;"
                        ),
                        "Marsha",
                    )?;
                }
                2 => return communication(ctx).await,
                _ => {}
            }
            choice = ctx.select("What would you like to do?", "", &MENU).await?;
        }
        Ok(())
    })
}

/// The first call: Marsha explains the hotline and flies the PC to Acropolis City.
async fn first_hotline(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx.select("What would you like to do?", "", &MENU).await? {
        1 => {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner02::UsedMarshaHotline, true))?;
            ctx.say_npc_t(
                0,
                0,
                "Hello~?$R;This is,$R;'Marsha's Adventurer$R; Help Hotline'!$R;$PHehe.$R;\
                 Yes, that's how to use it.$R;Once you get off the airship,$R;first try using the$R;\
                 Marsha Hotline!$R;$PIf you lose your$R;Marsha Hotline,$R;there's a Beginner Guide$R;\
                 at the movable bridge of Acropolis,$R;go ask him for help.$R;$PHe'll give you a replacement$R;\
                 Marsha Hotline$R;since I asked him to!$R;$PAlso, one more thing.$R;Take this too!$R;",
                "Marsha",
            )?;
            ctx.say_npc_t(
                0,
                0,
                "Now then,$R;let's head to Acropolis City$R;at full speed!$R;Be careful not to$R;\
                 get thrown off!$R;",
                "Marsha",
            )?;
            ctx.warp(10071000, 245, 82)
        }
        2 => communication(ctx).await,
        _ => Ok(()),
    }
}

/// The communication menu: one explanation per function.
async fn communication(ctx: &mut ScriptCtx) -> ScriptResult {
    let choice = ctx
        .select(
            "Please select the function you'd like to use.",
            "",
            &[
                "Help Display    (Help when in trouble)",
                "Beginner Bulletin Board   (Ask questions here)",
                "Party Recruitment (Look for companions)",
                "Item Recruitment   (Trade treasures)",
                "Chat Room   (Fun talking square)",
                "Mail        (Send letters)",
                "End Communication",
            ],
        )
        .await?;
    let text = match choice {
        1 => {
            "Hello~?$R;This is the Help Display!$R;$PIf you're in trouble,$R;try talking to the Guide Robots$R;\
             around the city.$R;$PThey'll point you in$R;the right direction!$R;"
        }
        2 => {
            "Hello~?$R;This is the Beginner Bulletin Board!$R;$PYou can ask questions here$R;\
             and other adventurers$R;will help you out.$R;$PCheck the bulletin boards$R;in the city for more info!$R;"
        }
        3 => {
            "Hello~?$R;This is Party Recruitment!$R;$PLooking for companions?$R;\
             $PTry visiting the Party Recruitment$R;Plaza in Acropolis City!$R;$PThere are many adventurers$R;\
             looking for party members there.$R;"
        }
        4 => {
            "Hello~?$R;This is Item Recruitment!$R;$PWant to trade items?$R;$PCheck the shops in Downtown$R;\
             or visit the Auction House!$R;"
        }
        5 => {
            "Hello~?$R;This is the Chat Room!$R;$PWant to chat with other adventurers?$R;$PTry the Cafe in Downtown!$R;\
             $PIt's a great place to$R;meet new friends!$R;"
        }
        6 => {
            "Hello~?$R;This is the Mail system!$R;$PYou can send letters to$R;other adventurers.$R;\
             $PCheck the Mail Box$R;in the city!$R;"
        }
        _ => return Ok(()),
    };
    ctx.say_npc_t(0, 0, text, "Marsha")
}

pub static EVENTS: &[EventDef] = &[
    HAIR_CHERRY_RED,
    HAIR_PURPLE,
    HAIR_BLUE,
    HAIR_ICE_BLUE,
    HAIR_GREEN,
    HAIR_TEAL,
    HAIR_YELLOW,
    HAIR_ORANGE,
    HAIR_PURE_BLACK,
    HAIR_GREY_BLACK,
    HAIR_SHINY,
    HAIR_SILVER,
    HAIR_EMIL_LIGHT,
    HAIR_EMIL_MEDIUM,
    HAIR_EMIL_DARK,
    HAIR_TANIA_LIGHT,
    HAIR_TANIA_MEDIUM,
    HAIR_TANIA_DARK,
    HAIR_DOMINION_LIGHT,
    HAIR_DOMINION_MEDIUM,
    HAIR_DOMINION_DARK,
    HAIR_AUTUMN,
    HAIR_WINTER,
    HAIR_SPRING,
    HAIR_SUMMER,
    HAIR_PALE_GOLD,
    HAIR_CERAMIC_WHITE,
    HAIR_DARK_BLUE,
    HAIR_LIGHT_VIOLET,
    HAIR_METALLIC_PINK,
    HAIR_MOSS_GREEN,
    HAIR_EMERALD_GREEN,
    HAIR_VIOLET,
    HAIR_ASH_BROWN,
    HAIR_LILY_WHITE,
    HEADGEAR_BOX,
    HELPER_BOX,
    TRUST_SMALL,
    TRUST_MEDIUM,
    TRUST_LARGE,
    TRUST_EXTRA_LARGE,
    DROP_BOOST_60M,
    DROP_BOOST_30D,
    DROP_BOOST_BEGINNER,
    DROP_BOOST_10M,
    JOB_EXP_50_60M,
    JOB_EXP_50_30D,
    JOB_EXP_100_60M,
    JOB_EXP_H150_60M,
    JOB_EXP_BEGINNER,
    JOB_EXP_50_10M,
    WAREHOUSE_TICKET_EVENT,
    DETECTIVE_SET,
    MIDSUMMER_LADY_SET,
    CRETACEOUS_BEAUTY_SET,
    PRECOCIOUS_ASSISTANT_SET,
    MIDSUMMER_ENERGETIC_SET,
    DOGGY_MALE_SET,
    DOGGY_FEMALE_SET,
    ADVENTURER_FEMALE_SET,
    ADVENTURER_MALE_SET,
    PILOT_SET,
    HORSE_RIDING_SET,
    ECO_CAN_PACK_BOX,
    ECO_CAN_SODA_BOX,
    TARTAN_FIRST_SET,
    TARTAN_CONTINUED_SET,
    EVA_REI_SET,
    EVA_ASUKA_SET,
    GHOST_IN_THE_SHELL_SET,
    MARSHA_HOTLINE,
];
