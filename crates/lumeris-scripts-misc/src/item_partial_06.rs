//! Item events, partial group 06: the Dominion male Halloween half, the Old Map, the 1-hour Richmen Voucher,
//! Help Me! Doga!, the Drop Iris Card Box, the Long Distance Chip BOX and the Backpacker Box.
//!
//! Sources: see the item source notes; every filled gap is marked `guess:` below.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_map_core::timed::DropBoost;

const BAG_FULL: &str = "Your bag is too full.";

// ---- Halloween broken sweets (Dominion male half) -----------------------------------------------------------------

const SHINIGAMI: &str = "Shinigami";
/// Per-character bit set of the three Halloween gear rewards already received (bit 0..2 = `HALLOWEEN_GEAR`), the
/// same key and bits as the Dominion female half.
const HALLOWEEN_GEAR_GOT: &str = "Halloween_ShinigamiGear";
const FULL_HANDS: &str = "Your hands are full...$RCome back when you can carry my gift.";
/// Halloween Ribbon, Halloween Choker, Mini Overall (Halloween): once per character each.
const HALLOWEEN_GEAR: [u32; 3] = [50039650, 50051750, 60104660];
/// Fountain Firecracker, Firecracker: the losing rewards, no limit.
const FIREWORKS: [u32; 2] = [10048552, 10048200];
const DEMANDS: [i64; 5] = [100, 500, 1_000, 10_000, 100_000];
/// guess: chance in percent that the contract closes after paying each demand (sources only say "by luck").
const CLOSE_RATE: [i32; 5] = [20, 30, 40, 50, 100];
/// The requested foods with the hint the Shinigami gives instead of the name.
const DEMAND_FOODS: [(u32, &str); 8] = [
    (10009300, "something soft, white and sweet"),
    (10019603, "something fluffy that melts on the tongue"),
    (10006300, "meat"),
    (10002200, "white water"),
    (10001805, "water"),
    (10002800, "a red fruit"),
    (10003300, "a sour fruit"),
    (10002900, "a fruit with lots of little grains"),
];

const DOMINION_BISCUIT_F: u32 = 10009402;
const DOMINION_BISCUIT: u32 = 10009403;

/// Missed Biscuit (90000118), item 10009401 (Dominion male half). The food effect comes from the item row; for a
/// Dominion male the sweet then joins with the female half, or may start the Shinigami contract.
pub const MISSED_BISCUIT_EVENT: EventDef =
    event_def(90000118, "Script.ItemSpecific.S90000118", EventKind::Item, missed_biscuit);

fn missed_biscuit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(halloween_half(ctx, PcRace::Dominion, PcGender::Male, DOMINION_BISCUIT_F, DOMINION_BISCUIT))
}

async fn halloween_half(
    ctx: &mut ScriptCtx,
    race: PcRace,
    gender: PcGender,
    other_half: u32,
    joined: u32,
) -> ScriptResult {
    let (r, g, fame, got) = ctx.pc_mut(|pc| (pc.race, pc.gender, pc.fame(), pc.c_int[HALLOWEEN_GEAR_GOT]))?;
    // guess: another race or gender only eats the sweet (food effect from the item row)
    if r != race || g != gender {
        return Ok(());
    }
    // the eaten half is already used up; the other half joins with it into the whole sweet
    if got & 0b111 == 0b111 && ctx.count_item(other_half)? >= 1 {
        // security: the other half and the whole sweet change hands in one step
        if !ctx.exchange(&[(other_half, 1)], &[(joined, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        return ctx.say_t(0, "The two halves became one.", "");
    }
    if fame < 11 {
        return Ok(());
    }
    // 1/2 appear chance (player estimate); otherwise only a laugh is heard
    if ctx.random(0, 1)? == 0 {
        return ctx.say_t(0, "From somewhere, you hear a faint laugh...", "");
    }
    shinigami_contract(ctx).await
}

/// security: room for the reward is checked right before each payment (no await until the reward is given), so
/// nothing is paid for a reward that cannot be carried; the overall is the heaviest and bulkiest reward.
/// guess: the sources do not say what a full bag does; the contract ends.
fn reward_fits(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.check_inventory(HALLOWEEN_GEAR[2], 1)
}

/// Takes `cost` gold when the PC has it; false when it does not.
fn pay_gold(ctx: &mut ScriptCtx, cost: i64) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        let gold = pc.gold();
        if gold < cost {
            return false;
        }
        pc.set_gold(gold - cost);
        true
    })
}

async fn shinigami_contract(ctx: &mut ScriptCtx) -> ScriptResult {
    // guess: the dialogue is condensed; the sources give only the choice path, not the text
    ctx.say_t(0, "Heh heh heh...$RYou ate my sweets, didn't you?", SHINIGAMI)?;
    ctx.say_t(0, "I am a Shinigami.$RMake a contract with me,$Rand I'll give you something nice.", SHINIGAMI)?;
    if ctx.select("Make a contract?", "", &["Make a contract", "Refuse"]).await? != 1 {
        return ctx.say_t(0, "Heh... a pity.", SHINIGAMI);
    }
    let mut step = 0usize;
    loop {
        let cost = DEMANDS[step];
        ctx.say_t(0, &format!("Then first, pay me {cost} gold."), SHINIGAMI)?;
        if ctx.select(&format!("Pay {cost} gold?"), "", &["Pay", "Refuse"]).await? == 1 {
            if !reward_fits(ctx)? {
                return ctx.say_t(0, FULL_HANDS, SHINIGAMI);
            }
            if !pay_gold(ctx, cost)? {
                // guess: short of gold ends the contract
                return ctx.say_t(0, "You don't even have that much?$RThen we're done here.", SHINIGAMI);
            }
            if step + 1 == DEMANDS.len() || ctx.random(0, 99)? < CLOSE_RATE[step] {
                return halloween_reward(ctx);
            }
            ctx.say_t(0, "Heh heh... that's not enough.", SHINIGAMI)?;
            step += 1;
            continue;
        }
        match cost {
            // guess: refusing the first demand also ends the contract
            100 => return ctx.say_t(0, "Not even that? Begone.", SHINIGAMI),
            500 => return ctx.say_t(0, "Not even that much...?", SHINIGAMI),
            _ => {}
        }
        ctx.say_t(0, "A bit too expensive?$RThen bring me something instead.", SHINIGAMI)?;
        // guess: two delivered items always close the contract, one closes it half of the time
        let mut given = 0;
        loop {
            let pick = ctx.random(0, DEMAND_FOODS.len() as i32 - 1)? as usize;
            let (food, hint) = DEMAND_FOODS[pick.min(DEMAND_FOODS.len() - 1)];
            ctx.say_t(0, &format!("I want {hint}..."), SHINIGAMI)?;
            if ctx.select("Give it?", "", &["Give it", "Refuse"]).await? == 1 {
                if ctx.count_item(food)? < 1 {
                    // guess: the item must already be held; without it the contract ends
                    return ctx.say_t(0, "You don't have it?$RThen we're done here.", SHINIGAMI);
                }
                if !reward_fits(ctx)? {
                    return ctx.say_t(0, FULL_HANDS, SHINIGAMI);
                }
                // security: the take fails without the item, before any reward
                ctx.take_item(food, 1)?;
                given += 1;
                if given >= 2 || ctx.random(0, 1)? == 0 {
                    return halloween_reward(ctx);
                }
                ctx.say_t(0, "Heh heh... one more thing.", SHINIGAMI)?;
                continue;
            }
            ctx.say_t(0, "Hmph. Then what will you do?", SHINIGAMI)?;
            if ctx.select("What will you do?", "", &["Make the contract after all", "Leave"]).await? == 1 {
                step = 0;
                break;
            }
            return ctx.say_t(0, "Heh... a pity.", SHINIGAMI);
        }
    }
}

/// One random reward: a gear item the character has not received yet, or a firecracker.
fn halloween_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let got = ctx.pc_mut(|pc| pc.c_int[HALLOWEEN_GEAR_GOT])?;
    // guess: every remaining gear item and both firecrackers weigh the same
    let mut pool: Vec<(u32, i32)> =
        HALLOWEEN_GEAR.iter().enumerate().filter(|(i, _)| got & (1 << i) == 0).map(|(i, &id)| (id, 1 << i)).collect();
    pool.extend(FIREWORKS.iter().map(|&id| (id, 0)));
    let pick = ctx.random(0, pool.len() as i32 - 1)? as usize;
    let (item, bit) = pool[pick.min(pool.len() - 1)];
    ctx.say_t(0, "The contract is sealed.$RTake it.", SHINIGAMI)?;
    // gift: paid for with the gold or the food taken by the contract above
    ctx.give_item(item, 1, 0, 0)?;
    if bit != 0 {
        ctx.pc_mut(|pc| pc.c_int[HALLOWEEN_GEAR_GOT] = got | bit)?;
    }
    Ok(())
}

// ---- Old Map (Event) ----------------------------------------------------------------------------------------------

/// Old Map (Event) (90000329), item 10024950: the key item of the Children's Day treasure hunt. The dig itself is the
/// Sand Shovel's event; the map only shows where to dig and is kept.
pub const OLD_MAP_EVENT: EventDef = event_def(90000329, "Script.ItemSpecific.S90000329", EventKind::Item, old_map);

fn old_map(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // guess: hint text; the treasure spot is (96,60) in the Steppe Desert
        ctx.say_t(
            0,
            "A worn old map.$RAn X is drawn near the middle$Rof the Steppe Desert.$R$RMaybe something is buried there...",
            "",
        )
    })
}

// ---- Richmen Voucher (1 Hour) -------------------------------------------------------------------------------------

const RICHMEN_1H: u32 = 10059702;
const DROP_BUSY: &str = "A [DROP UP] effect is already active. You can't use another until it ends.";

/// Richmen Voucher (1 Hour) (90000080), item 10059702: item drops x2 for 60 minutes.
pub const RICHMEN_1H_EVENT: EventDef =
    event_def(90000080, "Script.ItemSpecific.S90000080", EventKind::Item, richmen_1h);

fn richmen_1h(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // a running drop boost refuses the use before the take, so the voucher is kept
        if ctx.pc_mut(|pc| DropBoost::is_active(pc, now()))? {
            return ctx.with(|w, h| {
                if let Some(sid) = h.sid {
                    lumeris_map_core::pc::info::send_announce(w, sid, DROP_BUSY);
                }
            });
        }
        ctx.take_item(RICHMEN_1H, 1)?;
        // guess: drop rate +100% (x2), read from the item text
        ctx.give_drop_boost(RICHMEN_1H, 100, 60)
    })
}

// ---- Help Me! Doga! (Event) ---------------------------------------------------------------------------------------

const DOGA: &str = "Doga";
/// Step Canyon (Illusion), the dream map where Doga can step in.
const DOGA_DREAM_MAP: u32 = 50076000;
/// Supplier Doga in marionette.csv (300 s).
const DOGA_MARIONETTE: u32 = 10025057;
const DOGA_USED: &str = "Item_HelpMeDoga_Used";

/// Help Me! Doga! (Event) (90000282), item 10075906: in Step Canyon (Illusion) the player can turn into Doga once,
/// for five minutes; anywhere else nothing happens. The item is kept (the event takes it later).
pub const HELP_ME_DOGA_EVENT: EventDef =
    event_def(90000282, "Script.ItemSpecific.S90000282", EventKind::Item, help_me_doga);

fn help_me_doga(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (map, used) = ctx.pc_mut(|pc| (pc.map_id, pc.c_int[DOGA_USED]))?;
        // guess: being on the dream map stands in for the unknown "use allowed" event state
        if map != DOGA_DREAM_MAP || used != 0 {
            return ctx.say_t(0, "You tried using it, but nothing happened.", "");
        }
        ctx.say_t(0, "I can only help you once,$Rfor five minutes~♪", DOGA)?;
        if ctx.select("Use it?", "", &["Later", "Help Me! Doga!"]).await? != 2 {
            return Ok(());
        }
        ctx.say_t(0, "......Roar!$RMy biceps!!$R$R'Doga the Final'!!$R$RSuper-ecstasyyy~!!", DOGA)?;
        ctx.pc_mut(|pc| pc.c_int[DOGA_USED] = 1)?;
        // guess: the White event's Doga marionette (300 s) is the transform
        ctx.marionette_activate(DOGA_MARIONETTE, false, true)
    })
}

// ---- Drop Iris Card Box -------------------------------------------------------------------------------------------

const DROP_IRIS_BOX: u32 = 10166600;
/// First card of Drop 1st, 2nd and 3rd; each series holds 18 base cards, ids +10 apart.
const DROP_SERIES: [u32; 3] = [70223010, 70293010, 70373010];

/// Card `n` (0..54) of the drop pool.
fn drop_card(n: u32) -> u32 {
    DROP_SERIES[(n / 18) as usize] + (n % 18) * 10
}

/// Drop Iris Card Box (90000806), item 10166600: one random drop iris card.
pub const DROP_IRIS_BOX_EVENT: EventDef =
    event_def(90000806, "Script.ItemSpecific.S90000806", EventKind::Item, drop_iris_box);

fn drop_iris_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // guess: the pool is the 54 base cards of Drop 1st-3rd, all equally likely (Minntsuku drop cards left out)
        let card = drop_card(ctx.random(0, 53)?.clamp(0, 53) as u32);
        // security: box and card change hands in one step; a full bag keeps the box
        if !ctx.exchange(&[(DROP_IRIS_BOX, 1)], &[(card, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        Ok(())
    })
}

// ---- Long Distance Chip BOX ---------------------------------------------------------------------------------------

const LONG_CHIP_BOX: u32 = 20050537;
/// guess: limitation chip LI-[FC-1-1] and 10 each of the B1 status chips DEX, AGI and STR.
const LONG_CHIP_CONTENTS: [(u32, u16); 4] = [(85902100, 1), (85120400, 10), (85180400, 10), (85100400, 10)];

/// Long Distance Chip BOX (90000687), item 20050537: the DEM tutorial's ranged chip set.
pub const LONG_CHIP_BOX_EVENT: EventDef =
    event_def(90000687, "Script.ItemSpecific.S90000687", EventKind::Item, long_chip_box);

fn long_chip_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // chips do not stack: each needs its own slot (the box frees one only when it is the last of its stack)
        let slots: i32 = LONG_CHIP_CONTENTS.iter().map(|&(_, n)| i32::from(n)).sum();
        let freed = i32::from(ctx.count_item(LONG_CHIP_BOX)? == 1);
        if ctx.item_free_slot_count()? < slots - freed {
            return ctx.say_t(0, BAG_FULL, "");
        }
        // security: box and chips change hands in one step; a full bag keeps the box
        if !ctx.exchange(&[(LONG_CHIP_BOX, 1)], &LONG_CHIP_CONTENTS)? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        Ok(())
    })
}

// ---- Backpacker Box -----------------------------------------------------------------------------------------------

const BACKPACKER_BOX: u32 = 29007102;
/// guess: the Thai backpacker gear of the same 2008 item set, all equally likely.
const BACKPACKER_POOL: [u32; 6] = [29001300, 29001305, 29005200, 29005400, 29005300, 29005051];

/// Backpacker Box (90000152), item 29007102: one random rare backpacker item.
pub const BACKPACKER_BOX_EVENT: EventDef =
    event_def(90000152, "Script.ItemSpecific.S90000152", EventKind::Item, backpacker_box);

fn backpacker_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pick = ctx.random(0, BACKPACKER_POOL.len() as i32 - 1)? as usize;
        let item = BACKPACKER_POOL[pick.min(BACKPACKER_POOL.len() - 1)];
        // security: box and item change hands in one step; a full bag keeps the box
        if !ctx.exchange(&[(BACKPACKER_BOX, 1)], &[(item, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    MISSED_BISCUIT_EVENT,
    OLD_MAP_EVENT,
    RICHMEN_1H_EVENT,
    HELP_ME_DOGA_EVENT,
    DROP_IRIS_BOX_EVENT,
    LONG_CHIP_BOX_EVENT,
    BACKPACKER_BOX_EVENT,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_iris_pool_covers_each_series() {
        assert_eq!(drop_card(0), 70223010);
        assert_eq!(drop_card(17), 70223180);
        assert_eq!(drop_card(18), 70293010);
        assert_eq!(drop_card(53), 70373180);
    }
}
