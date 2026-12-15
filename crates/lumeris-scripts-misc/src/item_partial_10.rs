//! Item events, partial group 10: the Dominion Biscuit quiz, Kyubey's Gift Box, Earth Treatment: Medium, the five
//! fishing treasure chests, the Daily BOX 1-3 and the Golden Tiger Ticket.
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::buff::BuffFlag;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::timers::{TimerData, TimerKey};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

const BAG_FULL: &str = "Your bag is too full.";

/// One box entry: item, count range (inclusive) and weight.
type Entry = (u32, u16, u16, u32);

/// The entry at roll `r` (0 <= r < total weight); the last entry past the end.
fn pick(pool: &[Entry], mut r: u32) -> Entry {
    for &e in pool {
        if r < e.3 {
            return e;
        }
        r -= e.3;
    }
    pool[pool.len() - 1]
}

/// Draws one entry and its count, then trades one `box_item` for it; a full bag keeps the box.
fn open_box(ctx: &mut ScriptCtx, box_item: u32, pool: &[Entry]) -> ScriptResult {
    let total: u32 = pool.iter().map(|e| e.3).sum();
    let r = ctx.random(0, total as i32 - 1)?;
    let (id, lo, hi, _) = pick(pool, r.max(0) as u32);
    let n = ctx
        .random(i32::from(lo), i32::from(hi))?
        .clamp(1, i32::from(u16::MAX)) as u16;
    // security: box and content change hands in one step; no box or a full bag changes nothing
    if !ctx.exchange(&[(box_item, 1)], &[(id, n)])? {
        return ctx.say_t(0, BAG_FULL, "");
    }
    ctx.play_sound(2040, false, 100, 50)
}

fn used_item(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)
}

// ---- Dominion Biscuit ---------------------------------------------------------------------------------------------

/// Dominion Biscuit (90000122), item 10009403, the Dominion joined sweet: the same Shinigami quiz, prizes and
/// once-per-character rule as the Titania Candy (90000121). The biscuit is food and is already eaten.
pub const S90000122: EventDef = event_def(
    90000122,
    "Script.ItemSpecific.S90000122",
    EventKind::Item,
    dominion_biscuit,
);

fn dominion_biscuit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(crate::item_partial_08::shinigami_quiz(ctx))
}

// ---- Kyubey's Gift Box --------------------------------------------------------------------------------------------

const KYUBEY_BOX: u32 = 10049065;
/// guess: all weights and the single count; the blogs only say consumables and the male bottom came most often, the
/// skirt rarely and the top last.
const KYUBEY_POOL: [Entry; 5] = [
    (10000106, 1, 1, 35), // Multi Condition Drink
    (10000604, 1, 1, 30), // Resurrection Potion
    (50220300, 1, 1, 20), // Mitakihara uniform bottom (M)
    (50220400, 1, 1, 10), // Mitakihara uniform bottom (F)
    (60006500, 1, 1, 5),  // Mitakihara uniform top
];

/// Kyubey's Gift Box (90000498), item 10049065: one of the five prizes of the 2011 collaboration event.
pub const S90000498: EventDef = event_def(
    90000498,
    "Script.ItemSpecific.S90000498",
    EventKind::Item,
    kyubey_box,
);

fn kyubey_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { open_box(ctx, KYUBEY_BOX, &KYUBEY_POOL) })
}

// ---- Earth Treatment: Medium --------------------------------------------------------------------------------------

const EARTH_MEDIUM: u32 = 10060101;
const EARTH_TIMER: &str = "EarthTreatment";
const EARTH_HP: u32 = 5;
pub(crate) const EARTH_PERIOD_MS: i32 = 10_000;
/// guess: the recovery value 25 of the item row read as minutes, so 150 ticks of 5 HP.
const EARTH_TICKS: i64 = 25 * 60 * 1000 / EARTH_PERIOD_MS as i64;

/// Earth Treatment: Medium (90000087), item 10060101: 5 HP every 10 seconds for a while, nothing at full HP. Using
/// another one restarts the count. The test garden item that shares the event id does nothing.
pub const S90000087: EventDef = event_def(
    90000087,
    "Script.ItemSpecific.S90000087",
    EventKind::Item,
    earth_treatment,
);

fn earth_treatment(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if used_item(ctx)? != EARTH_MEDIUM {
            return Ok(());
        }
        // security: the item is taken before the effect, and the take fails without one
        ctx.take_item(EARTH_MEDIUM, 1)?;
        start_earth_treatment(ctx, EARTH_TICKS)
    })
}

/// Starts (or restarts) the 5 HP every 10 seconds regeneration for `ticks` ticks; shared by every Earth Treatment.
pub(crate) fn start_earth_treatment(ctx: &mut ScriptCtx, ticks: i64) -> ScriptResult {
    // a background timer owned by the PC: it does not block dialogs and stops at logout
    let key = ctx.add_timer(EARTH_TIMER, EARTH_PERIOD_MS, EARTH_PERIOD_MS, true, false, true, earth_tick)?;
    ctx.timer_mut(&key, |t| t.custom = vec![TimerData::Int(ticks)])?;
    ctx.activate_timer(&key)
}

fn earth_tick(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let left = ctx.timer_mut(&key, |t| match t.custom.first_mut() {
            Some(TimerData::Int(n)) => {
                *n -= 1;
                *n
            }
            _ => 0,
        })?;
        ctx.with(|w, h| {
            let Ok(p) = w.pc_mut(h.pc) else { return };
            let b = &mut p.base;
            // dead, full or regen-blocked: this tick heals nothing
            if b.hp == 0 || b.hp >= b.max_hp || b.buff.test(BuffFlag::NoRegen) {
                return;
            }
            b.hp = (b.hp + EARTH_HP).min(b.max_hp);
            lumeris_map_core::combat::skill::hpmpsp(w, h.pc);
        })?;
        if left.unwrap_or(0) <= 0 {
            ctx.delete_timer(EARTH_TIMER)?;
        }
        Ok(())
    })
}

// ---- Fishing treasure chests --------------------------------------------------------------------------------------

const CHEST_FRESH: u32 = 10104700;
const CHEST_SEA: u32 = 10104701;
const CHEST_MUD: u32 = 10104702;
const CHEST_SP: u32 = 10104703;
const CHEST_LIGHT: u32 = 10104704;

// guess: every weight of the freshwater, seawater, muddy and SP chests (no source gives odds; only that chest-only
// equipment and the blueprint are very rare). Counts are the published ranges.
/// Shared by the freshwater, seawater and muddy chests.
const CHEST_COMMON: [Entry; 30] = [
    (10032800, 1, 30, 80), // Jerico
    (10045400, 1, 10, 70), // Salt
    (10007500, 1, 30, 80), // Kitin
    (10034000, 1, 10, 60), // Canned Cinnamon
    (10000103, 1, 10, 80), // Heal Potion
    (10000102, 1, 10, 80), // Magic Potion
    (10000108, 1, 10, 80), // Stamina Potion
    (90000043, 1, 1, 20),  // enhanced crystals: Life ...
    (90000046, 1, 1, 20),
    (90000044, 1, 1, 20),
    (90000045, 1, 1, 20),
    (90000047, 1, 1, 20),
    (90000048, 1, 1, 20),
    (90000050, 1, 1, 20),
    (90000049, 1, 1, 20),
    (90000051, 1, 1, 20),
    (90000052, 1, 1, 20),  // ... Darkness
    (10073000, 1, 1, 40),  // Mind Crystal
    (10073100, 1, 1, 20),  // Big Mind Crystal
    (10040002, 1, 1, 30),  // Orihalcon Rod
    (10011800, 1, 1, 20),  // Diamond
    (10076200, 1, 10, 20), // Demslight Fragment
    (10104800, 1, 3, 30),  // Fishing Rod Making Kit
    (10131300, 1, 1, 2),   // Tattered Blueprint 1
    (31065100, 1, 1, 10),  // furniture: Stucco Wall ...
    (31150200, 1, 1, 10),
    (31150100, 1, 1, 10),
    (31150000, 1, 1, 10),
    (31150300, 1, 1, 10), // ... Fashionable Surfboard
    (60155600, 1, 1, 3),  // Angler's Clothes
];
const ANGLER_BOTTOM: Entry = (50239800, 1, 1, 3);
/// True Mind Crystal: in the freshwater and seawater lists, not the muddy one.
const TRUE_MIND: Entry = (10073200, 1, 1, 10);

const FRESH_ONLY: [Entry; 8] = [
    ANGLER_BOTTOM,
    TRUE_MIND,
    (10127200, 1, 1, 10), // Sewing Machine Parts 1
    (10127500, 1, 1, 10), // Weaving Machine Parts 1
    (10130700, 1, 1, 10), // 6-Stage Chest of Drawers 1
    (10131100, 1, 5, 30), // RH Wood
    (50079500, 1, 1, 3),  // Fish Basket
    (50053417, 1, 1, 3),  // Nobori (natural monument)
];
const SEA_ONLY: [Entry; 8] = [
    ANGLER_BOTTOM,
    TRUE_MIND,
    (10127300, 1, 1, 10), // Sewing Machine Parts 2
    (10127600, 1, 1, 10), // Weaving Machine Parts 2
    (10130800, 1, 1, 10), // 6-Stage Chest of Drawers 2
    (10131000, 1, 5, 30), // RH Metal
    (50116500, 1, 1, 3),  // Octopus on the Head
    (50116600, 1, 1, 3),  // Squid on the Head
];
const MUD_ONLY: [Entry; 7] = [
    ANGLER_BOTTOM,
    (10127400, 1, 1, 10), // Sewing Machine Parts 3
    (10127700, 1, 1, 10), // Weaving Machine Parts 3
    (10130900, 1, 1, 10), // 6-Stage Chest of Drawers 3
    (10131200, 1, 5, 30), // RH Stone
    (50053419, 1, 1, 3),  // Nobori (endangered species)
    (50053418, 1, 1, 3),  // Nobori (extermination of harmful fish)
];

const SP_POOL: [Entry; 40] = [
    (10045400, 1, 10, 60), // Salt
    (10034000, 1, 28, 60), // Canned Cinnamon
    (10000103, 1, 10, 70), // Heal Potion
    (10000102, 1, 10, 70), // Magic Potion
    (10000108, 1, 10, 70), // Stamina Potion
    (10104800, 1, 3, 30),  // Fishing Rod Making Kit
    (90000043, 1, 1, 20),  // enhanced crystals
    (90000046, 1, 1, 20),
    (90000044, 1, 1, 20),
    (90000045, 1, 1, 20),
    (90000047, 1, 1, 20),
    (90000048, 1, 1, 20),
    (90000050, 1, 1, 20),
    (90000049, 1, 1, 20),
    (90000051, 1, 1, 20),
    (90000052, 1, 1, 20),
    (10073100, 1, 1, 20),  // Big Mind Crystal
    (10073200, 1, 1, 10),  // True Mind Crystal
    (10040002, 1, 1, 40),  // Orihalcon Rod
    (10011800, 1, 1, 30),  // Diamond
    (10076200, 1, 28, 30), // Demslight Fragment
    (10103400, 1, 1, 40),  // Neri Bait
    // guess: the untradeable variants of the three boosters
    (16002203, 1, 1, 10), // Overflowing Physical
    (16002303, 1, 1, 10), // Overflowing Magical
    (16000304, 1, 1, 10), // Warp Key E
    (60083300, 1, 1, 3),  // Lightning Speed Stick
    (50100500, 1, 1, 3),  // Rainbow Hair Ornaments
    (50100550, 1, 1, 3),  // Rainbow Hair Ornaments: Silver
    (50040050, 1, 1, 3),  // Dumpty Mask
    (50058000, 1, 1, 3),  // Lunar Piece Brooch
    (50057000, 1, 1, 3),  // Amulet of Bravery
    (50118200, 1, 1, 3),  // Bitten Bread Roll
    (50118100, 1, 1, 3),  // Bitten Taiyaki
    (10132700, 1, 1, 2),  // Local Tiny partners ...
    (10132701, 1, 1, 2),
    (10132702, 1, 1, 2),
    (10132703, 1, 1, 2),
    (10132704, 1, 1, 2),
    (10132705, 1, 1, 2), // ... Kyushu and Okinawa
    (10132706, 1, 1, 2), // 7th Anniversary Tiny
];

/// Light chest: weights are the per-mille counts of 1000 openings (June 2015).
const LIGHT_POOL: [Entry; 38] = [
    (10000703, 1, 10, 80), // Military Mobile Heal Potion
    (10000711, 1, 10, 89), // Military Mobile Magic Potion
    (10000708, 1, 10, 85), // Military Mobile Stamina Potion
    (90000044, 1, 1, 24),  // Strength
    (90000045, 1, 1, 24),  // Magic
    (90000043, 1, 1, 21),  // Life
    (90000046, 1, 1, 17),  // Critical
    (90000047, 1, 1, 24),  // Fire
    (90000048, 1, 1, 23),  // Water
    (90000050, 1, 1, 22),  // Earth
    (90000049, 1, 1, 23),  // Wind
    (90000051, 1, 1, 25),  // Light
    (90000052, 1, 1, 25),  // Darkness
    (10073100, 1, 1, 25),  // Big Mind Crystal
    (10073200, 1, 1, 22),  // True Mind Crystal
    (10040002, 1, 1, 50),  // Orihalcon Rod
    (10011800, 1, 1, 38),  // Diamond
    (10076200, 1, 28, 21), // Demslight Fragment
    (10094300, 1, 3, 65),  // High Material
    (10102500, 1, 1, 35),  // Large Material
    // guess: the ~9% snack packs read as the seven EX Snack packs
    (16020300, 1, 1, 13),
    (16020400, 1, 1, 13),
    (16020500, 1, 1, 13),
    (16020600, 1, 1, 13),
    (16020700, 1, 1, 13),
    (16020800, 1, 1, 13),
    (16020900, 1, 1, 12),
    (16016500, 1, 1, 18), // Enchanting Luxury Fishing Rod
    (16015900, 1, 1, 22), // Pirate Sonar (1H)
    (16016101, 1, 1, 25), // Fly Box
    (16016100, 1, 1, 20), // Worm Box
    (16016102, 1, 1, 26), // Rare Box
    (16002200, 1, 1, 11), // Overflowing Physical
    (16002300, 1, 1, 14), // Overflowing Magical
    (16002400, 1, 1, 9),  // Overflowing Energy
    (16000300, 1, 1, 9),  // Warp Key E
    // guess: the monthly slot (~1.7%) fixed to the two rods seen in some months
    (16016600, 1, 1, 9), // Sharp Luxury Fishing Rod
    (16016700, 1, 1, 8), // Ebisu Luxury Fishing Rod
];

/// Fishing Treasure Chest (Freshwater 90000466, Seawater 90000467, Muddywater 90000468, SP 90000525, Light
/// 90000670), items 10104700-10104704: opened by use, each gives one random item from its own list.
pub const S90000466: EventDef = event_def(
    90000466,
    "Script.ItemSpecific.S90000466",
    EventKind::Item,
    fishing_chest,
);
pub const S90000467: EventDef = event_def(
    90000467,
    "Script.ItemSpecific.S90000467",
    EventKind::Item,
    fishing_chest,
);
pub const S90000468: EventDef = event_def(
    90000468,
    "Script.ItemSpecific.S90000468",
    EventKind::Item,
    fishing_chest,
);
pub const S90000525: EventDef = event_def(
    90000525,
    "Script.ItemSpecific.S90000525",
    EventKind::Item,
    fishing_chest,
);
pub const S90000670: EventDef = event_def(
    90000670,
    "Script.ItemSpecific.S90000670",
    EventKind::Item,
    fishing_chest,
);

fn fishing_chest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let chest = used_item(ctx)?;
        let pool: Vec<Entry> = match chest {
            CHEST_FRESH => [&CHEST_COMMON[..], &FRESH_ONLY].concat(),
            CHEST_SEA => [&CHEST_COMMON[..], &SEA_ONLY].concat(),
            CHEST_MUD => [&CHEST_COMMON[..], &MUD_ONLY].concat(),
            CHEST_SP => SP_POOL.to_vec(),
            CHEST_LIGHT => LIGHT_POOL.to_vec(),
            _ => return Ok(()),
        };
        open_box(ctx, chest, &pool)
    })
}

// ---- Daily BOX ----------------------------------------------------------------------------------------------------

// Observed contents (beginner and advanced dungeons merged, items of the rare list only there). guess: the category
// odds below and an even draw inside a category; no source gives rates. Names the source lists that match no single
// item row are left out.
const BOX1_EQUIP: &[(u32, u16)] = &[
    (60040001, 1),
    (60041101, 1),
    (60040552, 1),
    (60040201, 1),
    (60041901, 1),
    (60040301, 1),
    (60040401, 1),
    (60042001, 1),
    (60041301, 1),
    (61030062, 1),
    (61030001, 1),
    (60022301, 1),
    (60011501, 1),
    (60011201, 1),
    (60010412, 1),
    (60010552, 1),
    (60010101, 1),
    (60022901, 1),
    (60022201, 1),
    (60011401, 1),
    (60060401, 1),
    (60060201, 1),
    (60060501, 1),
    (60060001, 1),
    (60050301, 1),
    (60060101, 1),
    (60051151, 1),
    (60051651, 1),
    (60060301, 1),
    (60010001, 1),
    (60021801, 1),
    (60010201, 1),
    (60011601, 1),
    (60090301, 1),
    (60090001, 1),
    (60090101, 1),
    (60090201, 1),
    (60090401, 1),
    (60090801, 1),
    (61040002, 1),
    (60070101, 1),
    (60070501, 1),
    (60070301, 1),
    (60070001, 1),
    (60091101, 1),
    (60091160, 1),
    (60091201, 1),
    (60091801, 1),
    (60092001, 1),
    (60030151, 1),
    (60030001, 1),
    (60030401, 1),
    (50070601, 1),
    (50070901, 1),
    (50070801, 1),
    (50070652, 1),
    (60119905, 1),
    (60119902, 1),
    (60050101, 1),
    (60050752, 1),
    (60091851, 1),
    (60023401, 1),
    (60060801, 1),
    (60022401, 1),
    (60091001, 1),
    (60030101, 1),
    (60031101, 1),
    (60021602, 1),
    (50030710, 1),
    (50040701, 1),
];
const BOX1_FURNITURE: &[(u32, u16)] = &[
    (31156630, 1),
    (31156621, 1),
    (31156620, 1),
    (31156671, 1),
    (31156661, 1),
    (31156660, 1),
    (31156662, 1),
    (31156652, 1),
    (31156650, 1),
    (31156640, 1),
    (31156632, 1),
    (31156415, 1),
];
const BOX1_CONSUMABLE: &[(u32, u16)] = &[
    (10000500, 1),
    (10000600, 1),
    (10000610, 1),
    (10000609, 1),
    (10000602, 1),
    (20050012, 1),
    (68001340, 1),
];
const BOX1_OTHER: &[(u32, u16)] = &[
    (16001406, 1),
    (10067301, 2),
    (10067301, 3),
    (10067320, 1),
    (10067304, 1),
    (10067302, 1),
];
const BOX1_RARE: &[(u32, u16)] = &[
    (31175609, 1),
    (10057607, 1),
    (31156600, 1),
    (31156601, 1),
    (31156602, 1),
];
const BOX2_EQUIP: &[(u32, u16)] = &[
    (50040901, 1),
    (50050401, 1),
    (50050301, 1),
    (50050351, 1),
    (50053301, 1),
    (50030016, 1),
    (50037414, 1),
    (50050106, 1),
    (50041901, 1),
    (50042101, 1),
    (50040810, 1),
    (50040801, 1),
    (50042001, 1),
    (50041301, 1),
    (50022901, 1),
    (50025301, 1),
    (50051701, 1),
    (50035609, 1),
    (50035612, 1),
    (50035627, 1),
    (50035618, 1),
    (50035624, 1),
    (50035621, 1),
    (50036002, 1),
    (50030713, 1),
    (50030801, 1),
    (50040701, 1),
    (50020701, 1),
    (50030601, 1),
    (50030655, 1),
    (50035901, 1),
    (50030301, 1),
    (50021752, 1),
    (50051101, 1),
    (50052010, 1),
    (50052111, 1),
    (50020401, 1),
    (50025201, 1),
    (50051901, 1),
    (50020801, 1),
    (50021601, 1),
    (50040601, 1),
    (50031406, 1),
    (50030110, 1),
    (50030652, 1),
    (50102001, 1),
    (50035615, 1),
    (50030401, 1),
    (50040101, 1),
];
const BOX2_FURNITURE: &[(u32, u16)] = &[
    (31156400, 1),
    (31156401, 1),
    (31156406, 1),
    (31156404, 1),
    (31156409, 1),
    (31156411, 1),
    (31156412, 1),
    (31156413, 1),
    (31066200, 1),
    (31066340, 1),
    (31066350, 1),
    (31156405, 1),
    (31156408, 1),
    (31156410, 1),
    (31156403, 1),
    (31066360, 1),
];
const BOX2_CONSUMABLE: &[(u32, u16)] = &[
    (10034600, 1),
    (10000610, 1),
    (10000600, 1),
    (10000609, 1),
    (10000602, 1),
    (20050011, 1),
    (20050012, 1),
    (10048600, 1),
    (68001361, 1),
    (68001280, 1),
    (68001320, 1),
    (68001300, 1),
    (68001301, 1),
    (68001340, 1),
    (68001400, 1),
    (10037950, 1),
    (10000500, 1),
    (68001360, 1),
    (68001401, 1),
    (68001380, 1),
];
const BOX2_OTHER: &[(u32, u16)] = &[
    (10052102, 1),
    (10048952, 1),
    (10018312, 1),
    (10049500, 1),
    (10021000, 1),
    (10048005, 1),
    (10054100, 1),
    (10019803, 1),
    (10050350, 1),
    (90000044, 1),
];
const BOX2_RARE: &[(u32, u16)] = &[
    (30004300, 1),
    (30040047, 1),
    (68400025, 1),
    (68400045, 1),
    (68400065, 1),
];
const BOX3_EQUIP: &[(u32, u16)] = &[
    (50005652, 1),
    (50000401, 1),
    (50000307, 1),
    (60006101, 1),
    (60006151, 1),
    (60005801, 1),
    (60005701, 1),
    (60000401, 1),
    (50003301, 1),
    (50003307, 1),
    (50003304, 1),
    (50001707, 1),
    (50001704, 1),
    (50001101, 1),
    (50000501, 1),
    (50002705, 1),
    (50001002, 1),
    (60000201, 1),
    (60000501, 1),
    (60000101, 1),
    (50010107, 1),
    (50010501, 1),
    (50010201, 1),
    (50010301, 1),
    (50010104, 1),
    (50060101, 1),
    (50060201, 1),
    (50061504, 1),
    (50062201, 1),
    (50060001, 1),
    (50010701, 1),
    (50070001, 1),
    (50070201, 1),
    (50071964, 1),
    (50071961, 1),
    (50078402, 1),
    (50070501, 1),
    (50072101, 1),
    (60005901, 1),
    (50001901, 1),
    (50010101, 1),
    (50005655, 1),
    (50001701, 1),
    (50000201, 1),
    (60000301, 1),
    (50013000, 1),
    (50060601, 1),
    (50060405, 1),
    (50062301, 1),
    (50071958, 1),
];
const BOX3_FURNITURE: &[(u32, u16)] = &[
    (31083201, 1),
    (31083202, 1),
    (31083200, 1),
    (31157121, 1),
    (31157122, 1),
    (31157101, 1),
    (31157103, 1),
    (31157111, 1),
    (31157112, 1),
    (31156901, 1),
    (31156902, 1),
    (31157000, 1),
    (31156200, 1),
    (31156900, 1),
    (31105700, 1),
    (31157120, 1),
    (31157110, 1),
    (31157113, 1),
    (31083203, 1),
    (31105500, 1),
];
const BOX3_CONSUMABLE: &[(u32, u16)] = &[
    (10000500, 1),
    (10000600, 1),
    (10000610, 1),
    (10000609, 1),
    (10000602, 1),
];
const BOX3_OTHER: &[(u32, u16)] = &[
    (10022000, 1),
    (10022052, 1),
    (10013000, 1),
    (10019200, 1),
    (10019300, 1),
    (10021800, 1),
    (10019412, 1),
    (10021700, 1),
    (10011500, 1),
    (90000044, 1),
    (90000045, 1),
    (90000054, 1),
    (90000053, 1),
    (90000055, 1),
    (90000043, 1),
];
const BOX3_RARE: &[(u32, u16)] = &[
    (30060000, 1),
    (10017700, 1),
    (31156800, 1),
    (31156700, 1),
    (10143300, 1),
];

/// guess: odds of equipment, furniture, consumables, other and the rare list.
const DAILY_CATEGORY_WEIGHTS: [i32; 5] = [40, 20, 20, 15, 5];
/// One box item and its five category lists (item, count).
type DailyBox = (u32, [&'static [(u32, u16)]; 5]);
const DAILY_BOXES: [DailyBox; 3] = [
    (
        20050656,
        [
            BOX1_EQUIP,
            BOX1_FURNITURE,
            BOX1_CONSUMABLE,
            BOX1_OTHER,
            BOX1_RARE,
        ],
    ),
    (
        20050657,
        [
            BOX2_EQUIP,
            BOX2_FURNITURE,
            BOX2_CONSUMABLE,
            BOX2_OTHER,
            BOX2_RARE,
        ],
    ),
    (
        20050658,
        [
            BOX3_EQUIP,
            BOX3_FURNITURE,
            BOX3_CONSUMABLE,
            BOX3_OTHER,
            BOX3_RARE,
        ],
    ),
];

/// Daily BOX 1/2/3 (90000826), items 20050656-20050658, from the EXP, trust and gold daily dungeons: one random
/// item from that dungeon's list.
pub const S90000826: EventDef = event_def(
    90000826,
    "Script.ItemSpecific.S90000826",
    EventKind::Item,
    daily_box,
);

fn daily_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = used_item(ctx)?;
        let Some(&(box_item, cats)) = DAILY_BOXES.iter().find(|b| b.0 == used) else {
            return Ok(());
        };
        let mut r = ctx.random(0, DAILY_CATEGORY_WEIGHTS.iter().sum::<i32>() - 1)?;
        let mut cat = cats[cats.len() - 1];
        for (i, &w) in DAILY_CATEGORY_WEIGHTS.iter().enumerate() {
            if r < w {
                cat = cats[i];
                break;
            }
            r -= w;
        }
        let pool: Vec<Entry> = cat.iter().map(|&(id, n)| (id, n, n, 1)).collect();
        open_box(ctx, box_item, &pool)
    })
}

// ---- Golden Tiger Ticket ------------------------------------------------------------------------------------------

const GOLDEN_TIGER: u32 = 29016500;
/// guess: an even draw around the sell price (100000); no source gives the range.
const GOLDEN_TIGER_GOLD: (i32, i32) = (50_000, 150_000);

/// Golden Tiger Ticket (90000309), item 29016500, of the Chinese New Year 2010 event: a random amount of gold.
pub const S90000309: EventDef = event_def(
    90000309,
    "Script.ItemSpecific.S90000309",
    EventKind::Item,
    golden_tiger,
);

fn golden_tiger(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let gold = ctx.random(GOLDEN_TIGER_GOLD.0, GOLDEN_TIGER_GOLD.1)?;
        // security: the ticket is taken first, and the take fails without one
        ctx.take_item(GOLDEN_TIGER, 1)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + i64::from(gold)))?;
        // guess: the message
        ctx.say_t(0, &format!("You got {gold} gold!"), "")
    })
}

pub static EVENTS: &[EventDef] = &[
    S90000122, S90000498, S90000087, S90000466, S90000467, S90000468, S90000525, S90000670,
    S90000826, S90000309,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_walks_the_weights() {
        let pool: [Entry; 3] = [(1, 1, 1, 2), (2, 1, 1, 3), (3, 1, 1, 1)];
        assert_eq!(pick(&pool, 0).0, 1);
        assert_eq!(pick(&pool, 1).0, 1);
        assert_eq!(pick(&pool, 2).0, 2);
        assert_eq!(pick(&pool, 4).0, 2);
        assert_eq!(pick(&pool, 5).0, 3);
    }

    #[test]
    fn pools_are_well_formed() {
        let all: [&[Entry]; 7] = [
            &KYUBEY_POOL,
            &CHEST_COMMON,
            &FRESH_ONLY,
            &SEA_ONLY,
            &MUD_ONLY,
            &SP_POOL,
            &LIGHT_POOL,
        ];
        for e in all.iter().flat_map(|p| p.iter()) {
            assert!(e.3 > 0 && e.1 >= 1 && e.1 <= e.2, "{e:?}");
        }
        for (_, cats) in DAILY_BOXES {
            assert!(cats.iter().all(|c| !c.is_empty()));
        }
    }
}
