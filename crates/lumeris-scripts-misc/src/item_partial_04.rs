//! Item events, partial group 04: the Emil male half of the Halloween broken sweets (Shinigami contract), Pio's
//! sketchbook guide arrow, the Richmen voucher, the Partner Protect boxes, the Fake Easter Egg lost item, the Alma
//! mask and furniture set boxes, and the Laisee red packet.
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_db::item::types::ContainerType;
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};
use lumeris_map_core::timed::DropBoost;

/// Picks an index by weight; `roll` is in `0..sum(weights)`.
fn pick(weights: &[u32], mut roll: u32) -> usize {
    for (i, &w) in weights.iter().enumerate() {
        if roll < w {
            return i;
        }
        roll -= w;
    }
    weights.len() - 1
}

async fn roll_weighted(ctx: &mut ScriptCtx, weights: &[u32]) -> Result<usize, lumeris_map_core::script::ScriptError> {
    let sum: u32 = weights.iter().sum();
    let r = ctx.random(0, sum as i32 - 1)?;
    Ok(pick(weights, r as u32))
}

/// `true` with `pct` percent.
fn chance(ctx: &mut ScriptCtx, pct: i32) -> Result<bool, lumeris_map_core::script::ScriptError> {
    Ok(ctx.random(0, 99)? < pct)
}

fn used_item(ctx: &mut ScriptCtx) -> Result<u32, lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)
}

// ---- Halloween broken sweets: Emil male half ---------------------------------------------------------------------

const EMIL_FEMALE_HALF: u32 = 10009202;
const EMIL_CHOCOLATE: u32 = 10009203;
const SHINIGAMI: &str = "Shinigami";
/// Marshmallow, Cotton Candy, Meat, Milk, Soda, Apple, Orange, Grape, with the hint the Shinigami gives.
/// guess: the hint texts (only fragments are known), like every dialogue text of this event.
const DEMAND_ITEMS: [(u32, &str); 8] = [
    (10009300, "something soft and fluffy, white as a cloud"),
    (10019603, "a sweet cloud on a stick"),
    (10006300, "meat... yes, a nice piece of meat"),
    (10002200, "white water"),
    (10001805, "water that fizzes"),
    (10002800, "a red fruit"),
    (10003300, "a sour fruit"),
    (10002900, "a fruit with lots of little grains"),
];
/// Halloween Ribbon, Halloween Choker, Mini Overall (Halloween): each once per character.
/// guess: the per-character tracking uses these flags.
const GEAR: [(u32, &str); 3] = [
    (50039650, "HalloweenContractRibbon"),
    (50051750, "HalloweenContractChoker"),
    (60104660, "HalloweenContractOverall"),
];
/// Firecracker and Fountain Firecracker: the losing results, no limit.
const FIRECRACKERS: [u32; 2] = [10048200, 10048552];
/// The gold demands in order.
const GOLD_STEPS: [i64; 5] = [100, 500, 1000, 10000, 100000];
/// guess: percent chance that paying the step closes the contract (only "by luck" at 100G/500G is known).
const CLOSE_AFTER_GOLD: [i32; 5] = [10, 20, 30, 60, 100];
/// guess: percent chance that a delivered item closes the contract ("quite often").
const CLOSE_AFTER_ITEM: i32 = 60;
/// guess: an item demand chain ends with a contract after this many delivered items.
const MAX_ITEM_DEMANDS: u32 = 3;

enum Outcome {
    Closed,
    Ended,
    Restart,
}

/// Missed Chocolate (90000114), item 10009201: eaten by an Emil male with fame 11 or more, it either joins with a
/// held Missing Chocolate into an Emil Chocolate (once all three contract gear items were received) or calls the
/// Shinigami at random for a contract. The food effect itself is applied by the item.
pub const S90000114: EventDef =
    event_def(90000114, "Script.ItemSpecific.S90000114", EventKind::Item, missed_chocolate);

fn missed_chocolate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (race, gender, fame) = ctx.pc_mut(|pc| (pc.race, pc.gender, pc.fame()))?;
        if race != PcRace::Emil || gender != PcGender::Male || fame < 11 {
            return Ok(());
        }
        let all_gear = ctx.pc_mut(|pc| GEAR.iter().all(|g| pc.c_int[g.1] != 0))?;
        // guess: the eaten half is already used up, so joining takes only the other half from the bag
        if all_gear && ctx.count_item(EMIL_FEMALE_HALF)? > 0 {
            if ctx.exchange(&[(EMIL_FEMALE_HALF, 1)], &[(EMIL_CHOCOLATE, 1)])? {
                return ctx.say_t(0, "The broken chocolates became one!", "");
            }
            return Ok(());
        }
        // guess: half the uses only bring laughter (one player estimate of the appear chance)
        if !chance(ctx, 50)? {
            return ctx.say_t(0, "...Hehehe... Hehehehe...", "");
        }
        ctx.say_t(0, "...Hey. You there.$RYou can hear me, can't you?", "")?;
        if ctx.select("A voice...?", "", &["Look for the voice", "Ignore it"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(0, "I am a Shinigami.$RI was sealed inside that sweet you just ate.", SHINIGAMI)?;
        if ctx.select("Shinigami", "", &["What do you mean?", "Never mind"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(
            0,
            "Make a contract with me, and I'll give you$Rsomething nice in return.$RAll I ask is a small offering.",
            SHINIGAMI,
        )?;
        if ctx.select("Make a contract?", "", &["Agree", "Refuse"]).await? != 1 {
            return ctx.say_t(0, "Hmph. Your loss.", SHINIGAMI);
        }
        let mut paid = 0;
        loop {
            match contract(ctx, &mut paid).await? {
                Outcome::Closed => return reward(ctx, paid).await,
                Outcome::Ended => return Ok(()),
                Outcome::Restart => {}
            }
        }
    })
}

/// One run of the demand chain from 100G.
async fn contract(ctx: &mut ScriptCtx, paid_total: &mut i64) -> Result<Outcome, lumeris_map_core::script::ScriptError> {
    for (i, &g) in GOLD_STEPS.iter().enumerate() {
        ctx.say_t(0, &format!("Then... give me {g} gold."), SHINIGAMI)?;
        if ctx.select(&format!("Pay {g}G?"), "", &["Pay", "Refuse"]).await? == 1 {
            // security: the gold is checked and taken in one step
            let paid = ctx.pc_mut(|pc| {
                let ok = pc.gold() >= g;
                if ok {
                    pc.set_gold(pc.gold() - g);
                }
                ok
            })?;
            if !paid {
                // guess: not having the gold ends the contract
                ctx.say_t(0, "You don't even have that much?$RHow disappointing.", SHINIGAMI)?;
                return Ok(Outcome::Ended);
            }
            *paid_total += g;
            if chance(ctx, CLOSE_AFTER_GOLD[i])? {
                return Ok(Outcome::Closed);
            }
            continue;
        }
        if i < 2 {
            ctx.say_t(0, "Not even that much...?", SHINIGAMI)?;
            return Ok(Outcome::Ended);
        }
        return item_demands(ctx).await;
    }
    Ok(Outcome::Closed)
}

/// After a refused gold demand from 1,000G on: one or more item demands.
async fn item_demands(ctx: &mut ScriptCtx) -> Result<Outcome, lumeris_map_core::script::ScriptError> {
    ctx.say_t(0, "A little too expensive?$RThen I'll take something else instead.", SHINIGAMI)?;
    for n in 1..=MAX_ITEM_DEMANDS {
        let (item, hint) = DEMAND_ITEMS[ctx.random(0, DEMAND_ITEMS.len() as i32 - 1)? as usize];
        ctx.say_t(0, &format!("Bring me... {hint}."), SHINIGAMI)?;
        let give = ctx.select("Hand it over?", "", &["Hand it over", "Refuse"]).await? == 1;
        if give && ctx.count_item(item)? > 0 {
            ctx.take_item(item, 1)?;
            if n == MAX_ITEM_DEMANDS || chance(ctx, CLOSE_AFTER_ITEM)? {
                return Ok(Outcome::Closed);
            }
            ctx.say_t(0, "Not bad. But I want more.", SHINIGAMI)?;
            continue;
        }
        if give {
            ctx.say_t(0, "You don't have it? Hmph.", SHINIGAMI)?;
        }
        return match ctx.select("What now?", "", &["Make the contract after all", "Leave"]).await? {
            1 => Ok(Outcome::Restart),
            _ => Ok(Outcome::Ended),
        };
    }
    Ok(Outcome::Closed)
}

/// The contract reward: a gear item not yet received or a firecracker. With a full bag the gold paid is given back.
async fn reward(ctx: &mut ScriptCtx, paid: i64) -> ScriptResult {
    let mut pool: Vec<(u32, Option<&str>)> = Vec::new();
    for (id, flag) in GEAR {
        if ctx.pc_mut(|pc| pc.c_int[flag] == 0)? {
            pool.push((id, Some(flag)));
        }
    }
    pool.extend(FIRECRACKERS.iter().map(|&id| (id, None)));
    // guess: every remaining entry has the same weight
    let (item, flag) = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    ctx.say_t(0, "The contract is sealed.$RTake this.", SHINIGAMI)?;
    if !ctx.exchange(&[], &[(item, 1)])? {
        // Limit: delivered demand items are not given back, only the gold, give them back too if this matters
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + paid))?;
        return ctx.say_t(0, "Your bag is full. The Shinigami gives your gold back.", "");
    }
    if let Some(flag) = flag {
        ctx.pc_mut(|pc| pc.c_int[flag] = 1)?;
    }
    Ok(())
}

// ---- Pio's sketchbook -------------------------------------------------------------------------------------------

/// The six sketch points: map and cell.
const SKETCH_POINTS: [(u32, u8, u8); 6] = [
    (20023000, 152, 147), // Malchut Dock
    (10023000, 149, 174), // Uptown
    (10024000, 177, 87),  // Downtown
    (10065000, 22, 58),   // Northern Promenade
    (10057000, 225, 157), // Fareast City
    (10060000, 138, 117), // Morg City
];

/// Pio Sketchbook (90000051), item 10020763: on a map with a sketch point, shows the guide arrow toward it; on any
/// other map, says there is none. The book is kept.
pub const S90000051: EventDef =
    event_def(90000051, "Script.ItemSpecific.S90000051", EventKind::Item, sketchbook);

fn sketchbook(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let map = ctx.pc_mut(|pc| pc.map_id)?;
        match SKETCH_POINTS.iter().find(|p| p.0 == map) {
            Some(&(_, x, y)) => ctx.navigate(x, y),
            // guess: the exact text of this message is not known
            None => ctx.say_t(0, "There is no sketch spot on this map.", ""),
        }
    })
}

// ---- Richmen voucher --------------------------------------------------------------------------------------------

const RICHMEN_VOUCHER: u32 = 10059700;

/// Richmen Voucher 10 Minutes (90000078), item 10059700: item drop rate +100% for 10 minutes.
pub const S90000078: EventDef =
    event_def(90000078, "Script.ItemSpecific.S90000078", EventKind::Item, richmen_voucher);

fn richmen_voucher(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| DropBoost::is_active(pc, now()))? {
            return ctx.say_t(0, "A [DROP UP] effect is already active. You can't use another until it ends.", "");
        }
        // security: the voucher is taken before the boost starts, and the take fails without one
        ctx.take_item(RICHMEN_VOUCHER, 1)?;
        // guess: '2 kinds of ITEM drop' read as drop rate 2x, like the EXP 2x vouchers of the same family
        ctx.give_drop_boost(RICHMEN_VOUCHER, 100, 10)
    })
}

// ---- Partner Protect boxes --------------------------------------------------------------------------------------

const PP_BOX_1: u32 = 10074000;
/// Contents of the ☆1 to ☆7 boxes as (item, count); one entry per box opened.
const PP_CONTENTS: [&[(u32, u16)]; 7] = [
    &[
        (10034401, 1),
        (10034402, 1),
        (10034403, 1),
        (10034404, 1),
        (10034405, 1),
        (10034407, 1),
        (68500167, 5),
        (68500168, 5),
        (68500169, 5),
        (68500166, 10),
        (68500100, 5),
    ],
    &[
        (10160500, 1),
        (68500170, 5),
        (68500171, 5),
        (68500172, 5),
        (68500100, 3),
        (68500112, 3),
        (68301080, 1),
        (68301082, 1),
        (68301081, 1),
        (68301083, 1),
        (68301084, 1),
        (68301091, 1),
    ],
    &[
        (68500170, 5),
        (68500171, 5),
        (68500172, 5),
        (68500112, 3),
        (68301084, 1),
        (68301082, 1),
        (68301083, 1),
        (68301091, 1),
        (68400100, 1),
        (68400180, 1),
        (68301081, 1),
    ],
    &[
        (68500170, 5),
        (68500171, 5),
        (68500172, 5),
        (68500112, 3),
        (68500124, 2),
        (68301080, 1),
        (68301081, 1),
        (68301082, 1),
        (68301083, 1),
        (68301084, 1),
        (68301091, 1),
        (68400080, 1),
        (68400100, 1),
        (68400120, 1),
        (68400140, 1),
        (68400160, 1),
        (68400180, 1),
        (68400200, 1),
        (68400220, 1),
        (68400240, 1),
        (68400260, 1),
        (68400280, 1),
    ],
    &[
        (10160501, 1),
        (68500173, 3),
        (68500174, 3),
        (68500175, 3),
        (68500133, 2),
        // guess: the source's 'おやつB1～SS10(信1.3)20分' read as the luxury snack, the only 20-minute snack for B1 to SS
        (68500142, 1),
        (68301084, 1),
        (68400101, 1),
        (68400181, 1),
        (68400221, 1),
    ],
    &[
        (10160502, 1),
        (68500173, 3),
        (68500174, 3),
        (68500175, 3),
        (68500176, 1),
        (68500178, 1),
        // guess: the source's 'おやつA1～SSS10(信1.3)30分' read as the luxury snack, the only 30-minute snack from rank A up
        (68500151, 1),
        (68400101, 1),
        (68400261, 1),
        (68400281, 1),
        (68400161, 1),
    ],
    &[
        (10160503, 1),
        (68500176, 1),
        (68500177, 1),
        (68500178, 1),
        (68500173, 5),
        (68500174, 5),
        (68500175, 5),
        (68500142, 1),
        (68500151, 1),
        (68500160, 1),
        (68301085, 1),
        (68301086, 1),
        (68301087, 1),
        (68301088, 1),
        (68301089, 1),
        (68400081, 1),
        (68400101, 1),
        (68400121, 1),
        (68400141, 1),
        (68400161, 1),
        (68400181, 1),
        (68400201, 1),
        (68400221, 1),
        (68400241, 1),
        (68400261, 1),
        (68400281, 1),
    ],
];

/// Partner Protect Box ☆1-☆7 (90000760), items 10074000-10074006: trades the box for one random entry of its
/// star's list.
pub const S90000760: EventDef =
    event_def(90000760, "Script.ItemSpecific.S90000760", EventKind::Item, partner_protect_box);

fn partner_protect_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = used_item(ctx)?;
        let Some(list) = used.checked_sub(PP_BOX_1).and_then(|i| PP_CONTENTS.get(i as usize)) else {
            return Ok(());
        };
        // guess: no odds are known, every entry has the same chance
        let entry = list[ctx.random(0, list.len() as i32 - 1)? as usize];
        // security: the box is taken and the entry given in one step; no box or a full bag gives nothing
        ctx.exchange(&[(used, 1)], &[entry])?;
        Ok(())
    })
}

// ---- Fake Easter Egg lost item ----------------------------------------------------------------------------------

/// Booster Reincarnated Stone, Flying Umbrella (Pink), Flying Carpet (Sakura), Illumination Device: Flower,
/// Overknee: Sakura, Sunny Lunch Basket (Green), Jewel Gold.
const EASTER_ITEMS: [u32; 7] = [10089500, 10058401, 10058050, 31161901, 50011152, 31112001, 10037600];
/// guess: no rates are known; the stone is rare (players called it about one per event), Jewel Gold the common miss.
const EASTER_WEIGHTS: [u32; 7] = [1, 5, 5, 10, 15, 14, 50];

/// Fake Easter Egg Lost Item (90000757), items 10154100-10154106: trades the item for one of seven prizes.
pub const S90000757: EventDef =
    event_def(90000757, "Script.ItemSpecific.S90000757", EventKind::Item, easter_lost_item);

fn easter_lost_item(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = used_item(ctx)?;
        if !(10154100..=10154106).contains(&used) {
            return Ok(());
        }
        // guess: all seven variants share one table; Jewel Gold comes as one piece
        let prize = EASTER_ITEMS[roll_weighted(ctx, &EASTER_WEIGHTS).await?];
        // security: the item is taken and the prize given in one step; no item or a full bag gives nothing
        ctx.exchange(&[(used, 1)], &[(prize, 1)])?;
        Ok(())
    })
}

// ---- Alma mask and furniture set boxes --------------------------------------------------------------------------

/// Opens into every item of its set, by box: Alma Mask Box (the 13 masks of the 2012 Alma), Alma Mask Box (2013)
/// (the 12 masks of the 2013 Alma), Mitama Tapestry BOX (the 12 Mitama tapestries), Divine Demon Stained Glass Box
/// (the 13 shinma stained glasses).
const SET_BOXES: [(u32, u32, u32); 4] = [
    (20050522, 50125600, 50125612),
    (20050561, 50125613, 50125624),
    (20050581, 31065900, 31065911),
    (20051479, 31179100, 31179112),
];

/// Alma Mask Box, Alma Mask Box (2013), Mitama Tapestry BOX, Divine Demon Stained Glass Box (90000675): trades
/// the box for the whole set it holds.
pub const S90000675: EventDef = event_def(90000675, "Script.ItemSpecific.S90000675", EventKind::Item, set_box);

fn set_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = used_item(ctx)?;
        let Some(&(_, first, last)) = SET_BOXES.iter().find(|b| b.0 == used) else {
            return Ok(());
        };
        // guess: 'packed with masks' read as the whole set, not one pick
        let give: Vec<(u32, u16)> = (first..=last).map(|id| (id, 1)).collect();
        // exchange only checks the 100-entry bag limit before adding, so the whole set must fit under it
        let entries = ctx.get_item_count(ContainerType::Body)? as usize;
        // security: the box is taken and the set given in one step; no box or a full bag gives nothing
        if entries.saturating_sub(1) + give.len() > 100 || !ctx.exchange(&[(used, 1)], &give)? {
            return ctx.say_t(0, "Your bag is too full to open the box.", "");
        }
        Ok(())
    })
}

// ---- Laisee -----------------------------------------------------------------------------------------------------

const LAISEE: u32 = 29003300;
/// EX Event Ticket. guess: the 'ECO event ticket' of the red packet.
const EVENT_TICKET: u32 = 10048008;
/// guess: odds of event ticket x3, 10000-20000G, 1000-10000G, 10-1000G (players reported only gold, mostly small).
const LAISEE_WEIGHTS: [u32; 4] = [10, 5, 25, 60];

/// Laisee (90000144), item 29003300: opens into one random reward: three event tickets or an amount of gold.
pub const S90000144: EventDef = event_def(90000144, "Script.ItemSpecific.S90000144", EventKind::Item, laisee);

fn laisee(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let gold = match roll_weighted(ctx, &LAISEE_WEIGHTS).await? {
            0 => {
                // security: the packet is taken and the tickets given in one step
                ctx.exchange(&[(LAISEE, 1)], &[(EVENT_TICKET, 3)])?;
                return Ok(());
            }
            // guess: the gold ranges come from a regional red-packet event, not confirmed for this item
            1 => ctx.random(10000, 20000)?,
            2 => ctx.random(1000, 10000)?,
            _ => ctx.random(10, 1000)?,
        };
        // security: the packet is taken first, and the take fails without one
        ctx.take_item(LAISEE, 1)?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + i64::from(gold)))?;
        ctx.say_t(0, &format!("Inside the red packet: {gold} gold!"), "")
    })
}

pub static EVENTS: &[EventDef] = &[S90000114, S90000051, S90000078, S90000760, S90000757, S90000675, S90000144];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_follows_weights() {
        assert_eq!(pick(&EASTER_WEIGHTS, 0), 0);
        assert_eq!(pick(&EASTER_WEIGHTS, 1), 1);
        assert_eq!(pick(&EASTER_WEIGHTS, 99), 6);
        assert_eq!(pick(&LAISEE_WEIGHTS, 14), 1);
        assert_eq!(EASTER_WEIGHTS.iter().sum::<u32>(), 100);
        assert_eq!(LAISEE_WEIGHTS.iter().sum::<u32>(), 100);
    }
}
