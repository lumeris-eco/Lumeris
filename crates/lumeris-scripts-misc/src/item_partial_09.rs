//! Item events, partial group 09: the Emil Chocolate quiz, the Novice Box, Earth Treatment: Small, the Acro rice
//! balls, the Big Thank You / Rougetsu boxes and the Silver Tiger Ticket.
//!
//! Sources: see the item source notes.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::additions::concrete::{default_buff_period, test_flag};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::partner::now;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_map_core::timed::boost::stat_window;
use lumeris_map_core::world::World;
use lumeris_scripts::base_event;

const BAG_FULL: &str = "Your bag is too full.";

/// Picks one `(id, count)` from an `(id, count, weight)` table; weights are positive.
fn pick_weighted(ctx: &mut ScriptCtx, pool: &[(u32, u16, i32)]) -> Result<(u32, u16), ScriptError> {
    let total: i32 = pool.iter().map(|e| e.2).sum();
    let mut r = ctx.random(0, total - 1)?;
    for &(id, n, w) in pool {
        if r < w {
            return Ok((id, n));
        }
        r -= w;
    }
    let last = pool[pool.len() - 1];
    Ok((last.0, last.1))
}

/// Trades one `box_item` for one entry of `pool`; a full bag keeps the box.
async fn weighted_box(ctx: &mut ScriptCtx, box_item: u32, pool: &[(u32, u16, i32)]) -> ScriptResult {
    let give = pick_weighted(ctx, pool)?;
    // security: box and content change hands in one step; no box or a full bag changes nothing
    if !ctx.exchange(&[(box_item, 1)], &[give])? {
        return ctx.say_t(0, BAG_FULL, "");
    }
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Emil Chocolate -------------------------------------------------------------------------------------------------

/// Emil Chocolate (90000120), item 10009203 (the Emil joined sweet): the same Shinigami quiz and prizes as the
/// Titania Candy (90000121); the per-character and per-account prize limits are shared.
pub const S90000120: EventDef =
    base_event!(90000120, "Script.ItemSpecific.S90000120", Item, crate::item_partial_08::shinigami_quiz());

// ---- Novice Box -----------------------------------------------------------------------------------------------------

const NOVICE_BOX: u32 = 10049051;
/// The 60DAYS pack lineup, one of 8 at random.
const NOVICE_POOL: [(u32, u16, i32); 8] = [
    // guess: the secret slot is the plain Rabbit Ears (the later BOX2 gives other Rabbit Ears colours), and it is
    // a third as likely as the others
    (50031300, 1, 1), // Rabbit Ears
    (10020706, 1, 3), // Celebrity Written Recommendation
    (50030800, 1, 3), // Frilled Headband
    (10022150, 1, 3), // Replica Treasure Chest
    (50040300, 1, 3), // Face Goggle
    (50030700, 1, 3), // Headband
    (50040700, 1, 3), // Cowboy Mask
    (50030200, 1, 3), // Large Hair Ribbon
];

/// Novice Box (90000028), item 10049051: one random item of the 60DAYS pack lineup.
/// guess: the weights (none were published) and one of each item.
pub const S90000028: EventDef =
    base_event!(90000028, "Script.ItemSpecific.S90000028", Item, weighted_box(NOVICE_BOX, &NOVICE_POOL));

// ---- Earth Treatment: Small -----------------------------------------------------------------------------------------

const EARTH_TREATMENT_S: u32 = 10060100;
const EARTH_HEAL: u32 = 5;
const EARTH_PERIOD_MS: i32 = 10_000;
// guess: item.csv column 69, the recovery-power column (10 / 25 / 50 for small / medium / large), is read as the
// duration in minutes; no source gives the duration
const EARTH_MINUTES: i32 = 10;

/// One tick: +5 HP, nothing at full HP or under `NoRegen`.
fn earth_tick(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if test_flag(w, a, BuffFlag::NoRegen) {
        return;
    }
    let Ok(x) = w.actor_mut(a) else { return };
    if x.hp >= x.max_hp {
        return;
    }
    x.hp = x.hp.saturating_add(EARTH_HEAL).min(x.max_hp);
    lumeris_map_core::combat::skill::hpmpsp(w, a);
}

async fn earth_treatment(ctx: &mut ScriptCtx) -> ScriptResult {
    // the test garden part 90000086 shares this event id and does nothing
    if ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)? != EARTH_TREATMENT_S {
        return Ok(());
    }
    // security: the item is taken before the effect, and the take fails without one
    ctx.take_item(EARTH_TREATMENT_S, 1)?;
    ctx.with(|w, h| {
        let mut b = default_buff_period(None, "EarthTreatment", EARTH_MINUTES * 60_000, EARTH_PERIOD_MS);
        b.beh.push(Box::new(FnBehavior { update: Some(earth_tick), ..Default::default() }));
        additions::apply(w, h.pc, b);
    })
}

/// Earth Treatment: Small (90000086), item 10060100: 5 HP every 10 seconds for 10 minutes.
/// Limit: a plain addition, so it ends on logout; a timed window like the stat boosts if it must survive a relog.
pub const S90000086: EventDef = base_event!(90000086, "Script.ItemSpecific.S90000086", Item, earth_treatment());

// ---- Acro rice balls ------------------------------------------------------------------------------------------------

const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";
// guess: 30 minutes, the same as the stat books; no source gives the duration
const RICE_BALL_MINUTES: u32 = 30;

/// One boost per stat window at a time; the deltas (STR +1 or MAG +1) come from the item row.
async fn rice_ball(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, RICE_BALL_MINUTES)
}

/// Acro Hikari Rice Ball (90000463), item 10098751: STR +1 for 30 minutes.
pub const S90000463: EventDef = base_event!(90000463, "Script.ItemSpecific.S90000463", Item, rice_ball(10098751));
/// Acro Nishiki Rice Ball (90000464), item 10098752: MAG +1 for 30 minutes.
pub const S90000464: EventDef = base_event!(90000464, "Script.ItemSpecific.S90000464", Item, rice_ball(10098752));

// ---- Big Thank You Box / Rougetsu's Whim Box ------------------------------------------------------------------------

const BIG_THANKS_BOX: u32 = 20050580;
const ROUGETSU_BOX: u32 = 20050653;

/// (item, count, weight): the counts one player got from 53 boxes.
/// guess: weight 1 for the three Boost familiars, named only in the official text; one of each item.
const BIG_THANKS_POOL: [(u32, u16, i32); 18] = [
    (10009111, 1, 7), // Heartful Candy
    (10067320, 1, 6), // Blank Iris Card 10
    (10067303, 1, 4), // Blank Iris Card R
    (10067304, 1, 5), // Blank Iris Card SR
    (10135300, 1, 8), // Otherworld Gold Coin
    (10050854, 1, 2), // Worm Dragon Egg
    (10089100, 1, 1), // King's Book page: fire
    (10089101, 1, 1), // water
    (10089103, 1, 2), // earth
    (10089102, 1, 1), // wind
    (10089105, 1, 3), // light
    (10089104, 1, 1), // dark
    (10037600, 1, 6), // Jewel Gold
    (10142300, 1, 1), // Kakkaran
    (10080701, 1, 5), // Victory Ball
    (10049500, 1, 1), // Back Demon: Boost
    (10049550, 1, 1), // Back Demon: Boost (Light)
    (10049551, 1, 1), // Back Demon: Boost (Dark)
];

/// (item, count, weight): the counts one player got from 94 boxes.
/// guess: weight 1 for the items of the lineup not seen in that sample; one of each item.
const ROUGETSU_POOL: [(u32, u16, i32); 19] = [
    (10089100, 1, 4),  // King's Book page: fire
    (10089103, 1, 3),  // earth
    (10089102, 1, 8),  // wind
    (10089105, 1, 5),  // light
    (10089104, 1, 6),  // dark
    (10102500, 1, 27), // Large Material
    (10021000, 1, 7),  // Arsenal Pass Card
    (10067304, 1, 9),  // Blank Iris Card SR
    (10135300, 1, 19), // Otherworld Gold Coin
    (10009111, 1, 5),  // Heartful Candy
    (10142300, 1, 1),  // Kakkaran
    (10089101, 1, 1),  // King's Book page: water
    (10049500, 1, 1),  // Back Demon: Boost
    (10049550, 1, 1),  // Back Demon: Boost (Light)
    (10049551, 1, 1),  // Back Demon: Boost (Dark)
    (10057600, 1, 1),  // Back Demon: Boost Papa
    (10057650, 1, 1),  // Back Demon: Boost Papa (Light)
    (10031152, 1, 1),  // Golden Purple Dragon Mane
    (10146700, 1, 1),  // Rosetta Stone
];

/// Big Thank You Box and Rougetsu's Whim Box (90000794), items 20050580 and 20050653: one random item.
pub const S90000794: EventDef = base_event!(90000794, "Script.ItemSpecific.S90000794", Item, thanks_box());

async fn thanks_box(ctx: &mut ScriptCtx) -> ScriptResult {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    match used {
        BIG_THANKS_BOX => weighted_box(ctx, used, &BIG_THANKS_POOL).await,
        ROUGETSU_BOX => weighted_box(ctx, used, &ROUGETSU_POOL).await,
        _ => Ok(()),
    }
}

// ---- Silver Tiger Ticket --------------------------------------------------------------------------------------------

const SILVER_TIGER_TICKET: u32 = 29016400;
// guess: 5000 to 15000 gold, each amount equally likely (centred on the sell price of 10000)
const TIGER_GOLD: (i32, i32) = (5_000, 15_000);

async fn silver_tiger_ticket(ctx: &mut ScriptCtx) -> ScriptResult {
    let gold = i64::from(ctx.random(TIGER_GOLD.0, TIGER_GOLD.1)?);
    // security: the ticket is taken before the gold is added; take_item fails when it is not held
    ctx.take_item(SILVER_TIGER_TICKET, 1)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + gold))
}

/// Silver Tiger Ticket (90000308), item 29016400: a random amount of gold; used up.
pub const S90000308: EventDef =
    base_event!(90000308, "Script.ItemSpecific.S90000308", Item, silver_tiger_ticket());

pub static EVENTS: &[EventDef] = &[S90000120, S90000028, S90000086, S90000463, S90000464, S90000794, S90000308];
