//! Item events, partial group 05: the Emil female Halloween sweet half (Shinigami contract), the Remia Hint Card,
//! the Richmen Voucher (30 min), the Worn Out Map of the Nekomata (Black) event, the Abyss Box, the Proximity Chip
//! BOX and the PARTNER BOX.
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcJob, PcRace, pos_x16to8, pos_y16to8};
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::DropBoost;
use lumeris_scripts::flags::Knights;
use lumeris_scripts::{base_event, bases};

// ---- Halloween sweet halves: the Shinigami contract ---------------------------------------------------------------

/// One race and gender's half of a Halloween sweet.
pub struct SweetHalf {
    pub race: PcRace,
    pub gender: PcGender,
    /// The other gender's half of the same race.
    pub other: u32,
    /// The joined sweet of the race.
    pub joined: u32,
}

/// Per-character keys of the three once-only rewards (guess: the Bahamut 2014 guide says the 'all three owned' check
/// is a per-character flag; the key names are ours).
const GEAR: [(u32, &str); 3] = [
    (50039650, "Halloween_Contract_Ribbon"),
    (50051750, "Halloween_Contract_Choker"),
    (60104660, "Halloween_Contract_Overall"),
];
/// The losing rewards, no limit: Fountain Firecracker, Firecracker.
const FIREWORKS: [u32; 2] = [10048552, 10048200];
/// Gold demands in order.
const DEMANDS: [i64; 5] = [100, 500, 1_000, 10_000, 100_000];
/// guess: percent chance the contract closes right after each demand is paid; the sources only say 'by luck' at
/// 100G and 500G, and nothing about the chain after 1,000G, so it rises and always closes at 100,000G.
const CLOSE_AFTER_PAY: [i32; 5] = [20, 30, 50, 80, 100];
/// guess: percent chance the contract closes after the first item; the second item always closes it ('1 or 2 items').
const CLOSE_AFTER_ITEM: i32 = 60;
/// Items the Shinigami may ask for, with its hint (the hints for meat, milk, soda, orange and grape are from the
/// Bahamut 2014 guide; guess: the marshmallow, cotton candy and apple hints are ours).
const WANTED: [(u32, &str); 8] = [
    (10009300, "Something soft and white... sweet like a cloud you can squeeze."),
    (10019603, "Something fluffy that melts on the tongue... sold at festivals."),
    (10006300, "Meat. I want meat."),
    (10002200, "White water."),
    (10001805, "Water. The kind that fizzes."),
    (10002800, "A red fruit. Round, and crunchy."),
    (10003300, "A sour fruit."),
    (10002900, "A fruit with lots of little grains."),
];
const SHINIGAMI: &str = "Shinigami";

/// Rewards the character can still get: the gear not yet received, then the fireworks.
fn reward_pool(owned: [bool; 3]) -> Vec<u32> {
    GEAR.iter().zip(owned).filter(|(_, o)| !o).map(|(g, _)| g.0).chain(FIREWORKS).collect()
}

fn gear_owned(ctx: &mut ScriptCtx) -> Result<[bool; 3], lumeris_map_core::script::ScriptError> {
    ctx.pc_mut(|pc| GEAR.map(|g| pc.c_int[g.1] != 0))
}

/// Eating a half (the food itself is used up by the item use). A character of another race or gender only eats it.
/// With all three rewards received and the other gender's half held, the halves join into the race's sweet.
/// Otherwise, with fame 11 or more, the Shinigami may come and ask for a contract.
pub async fn eat_sweet_half(ctx: &mut ScriptCtx, half: &SweetHalf) -> ScriptResult {
    let (race, gender, fame) = ctx.pc_mut(|pc| (pc.race, pc.gender, pc.fame()))?;
    if race != half.race || gender != half.gender {
        return Ok(());
    }
    if gear_owned(ctx)?.iter().all(|&o| o) && ctx.count_item(half.other)? > 0 {
        // security: the other half and the joined sweet change hands in one step
        if ctx.exchange(&[(half.other, 1)], &[(half.joined, 1)])? {
            ctx.say_t(0, "The two broken pieces fit together...$RThey became one!", "")?;
        }
        return Ok(());
    }
    if fame < 11 {
        return Ok(());
    }
    // guess: 1/2 appear (Bahamut 2014); of the other half, laughter only half of the time, nothing otherwise
    let r = ctx.random(0, 99)?;
    if r >= 75 {
        return Ok(());
    }
    if r >= 50 {
        return ctx.say_t(0, "Heh heh heh heh...$R$R...A laugh echoes from somewhere.", "");
    }
    shinigami_contract(ctx).await
}

/// guess: all dialogue wording; only the choice path and the lines 「その程度もダメなのか…」, 「少し高いか？」 and
/// 「やっぱり契約」 are known.
async fn shinigami_contract(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(0, "Heh heh heh...$RYou there... you ate it, didn't you?", "???")?;
    if ctx.select("A voice is calling.", "", &["Look for the voice", "Ignore it"]).await? != 1 {
        return Ok(());
    }
    ctx.say_t(0, "Over here... over here...", "???")?;
    if !matches!(ctx.select("Who are you?", "", &["Ask its name", "Who's there?!", "Run away"]).await?, 1 | 2) {
        return Ok(());
    }
    ctx.say_t(0, "I am a Shinigami.$RThat sweet you ate was broken,$Rjust like my old contract.", SHINIGAMI)?;
    if ctx.select("A Shinigami?", "", &["Ask what that means", "Leave"]).await? != 1 {
        return Ok(());
    }
    ctx.say_t(0, "On this night I may make one contract.$RGive me what I ask,$Rand I will give you something nice.", SHINIGAMI)?;
    if ctx.select("A contract?", "", &["Ask what it wants", "Leave"]).await? != 1 {
        return Ok(());
    }
    ctx.say_t(0, "Nothing much. Only a little offering.$RWell? Will you make a contract with me?", SHINIGAMI)?;
    if ctx.select("Make a contract?", "", &["Accept", "Refuse"]).await? != 1 {
        return Ok(());
    }
    let mut step = 0;
    loop {
        let price = DEMANDS[step];
        ctx.say_t(0, &format!("First... give me {price} Gold."), SHINIGAMI)?;
        let pay = ctx.select(&format!("Pay {price} Gold?"), "", &["Pay", "Refuse"]).await? == 1;
        if pay {
            if !reward_fits(ctx)? {
                return ctx.say_t(0, FULL_HANDS, SHINIGAMI);
            }
            // security: the gold is checked and taken in one step
            let paid = ctx.pc_mut(|pc| {
                let ok = pc.gold() >= price;
                if ok {
                    pc.set_gold(pc.gold() - price);
                }
                ok
            })?;
            if !paid {
                return ctx.say_t(0, "You don't even have that much?$RHmph. The contract is off.", SHINIGAMI);
            }
            if ctx.random(0, 99)? < CLOSE_AFTER_PAY[step] {
                return contract_reward(ctx).await;
            }
            step += 1;
            continue;
        }
        if step < 2 {
            // guess: refusing 100G ends it the same way as refusing 500G
            return ctx.say_t(0, "Not even that much...?", SHINIGAMI);
        }
        ctx.say_t(0, "A little too much, is it?$RThen bring me something instead.", SHINIGAMI)?;
        match item_requests(ctx).await? {
            Some(true) => return contract_reward(ctx).await,
            Some(false) => step = 0,
            None => return Ok(()),
        }
    }
}

const FULL_HANDS: &str = "Your hands are full...$RCome back when you can carry my gift.";

/// security: room for the reward is checked right before each payment (no await until the reward is given), so
/// nothing is paid for a reward that cannot be carried; the overall is the heaviest and bulkiest reward.
/// guess: the sources do not say what a full bag does.
fn reward_fits(ctx: &mut ScriptCtx) -> Result<bool, lumeris_map_core::script::ScriptError> {
    ctx.check_inventory(GEAR[2].0, 1)
}

/// Up to two item requests. `Some(true)` closes the contract, `Some(false)` restarts the demands from 100G
/// (「やっぱり契約」), `None` ends it.
async fn item_requests(ctx: &mut ScriptCtx) -> Result<Option<bool>, lumeris_map_core::script::ScriptError> {
    for n in 0..2 {
        let (item, hint) = WANTED[ctx.random(0, WANTED.len() as i32 - 1)? as usize];
        if n > 0 {
            ctx.say_t(0, "Good, good... but I want one more thing.", SHINIGAMI)?;
        }
        ctx.say_t(0, hint, SHINIGAMI)?;
        if ctx.select("Give it?", "", &["Give it", "Refuse"]).await? != 1 {
            ctx.say_t(0, "Then what will you do?", SHINIGAMI)?;
            let again = ctx.select("The contract...", "", &["Make the contract after all", "Leave"]).await? == 1;
            return Ok(again.then_some(false));
        }
        if !reward_fits(ctx)? {
            ctx.say_t(0, FULL_HANDS, SHINIGAMI)?;
            return Ok(None);
        }
        // security: the item is taken only if held; a missing item ends the contract
        if !ctx.exchange(&[(item, 1)], &[])? {
            ctx.say_t(0, "You don't have it?$RThen there is no contract.", SHINIGAMI)?;
            return Ok(None);
        }
        if n == 1 || ctx.random(0, 99)? < CLOSE_AFTER_ITEM {
            return Ok(Some(true));
        }
    }
    Ok(Some(true))
}

/// guess: equal weights over the gear not yet received and the two fireworks.
async fn contract_reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let pool = reward_pool(gear_owned(ctx)?);
    let item = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    ctx.say_t(0, "Heh heh... The contract is sealed.$RTake this.", SHINIGAMI)?;
    if !ctx.exchange(&[], &[(item, 1)])? {
        return ctx.say_t(0, "Your inventory is full.", "");
    }
    if let Some(&(_, key)) = GEAR.iter().find(|g| g.0 == item) {
        ctx.pc_mut(|pc| pc.c_int[key] = 1)?;
    }
    ctx.play_sound(2040, false, 100, 50)
}

const EMIL_FEMALE_HALF: SweetHalf =
    SweetHalf { race: PcRace::Emil, gender: PcGender::Female, other: 10009201, joined: 10009203 };

/// Missing Chocolate (90000115), item 10009202: the Emil female half.
pub const MISSING_CHOCOLATE: EventDef =
    event_def(90000115, "Script.ItemSpecific.S90000115", EventKind::Item, missing_chocolate);

fn missing_chocolate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { eat_sweet_half(ctx, &EMIL_FEMALE_HALF).await })
}

// ---- Remia Hint Card ----------------------------------------------------------------------------------------------

/// Remia Hint Card (90000032), item 10021100: shows the hint of the first unfinished step of a fixed list (the card
/// is used up by the item use). Only two hints are known; guess: the order (pass before job change, since the job
/// masters are in Uptown), the title and the fallback line.
pub const REMIA_HINT_CARD: EventDef =
    event_def(90000032, "Script.ItemSpecific.S90000032", EventKind::Item, remia_hint_card);

fn remia_hint_card(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (pass, novice) = ctx.pc_mut(|pc| (pc.c_mask.test_flag(Knights::GotUptownPass), pc.job == PcJob::NOVICE))?;
        // the forged pass (10042801) also opens the Uptown gates
        let msg = if !pass && ctx.count_item(10042801)? == 0 {
            "Go and meet the Chairman in Downtown."
        } else if novice {
            "Change your job."
        } else {
            "The card shows nothing.$RYour next step is for you to decide."
        };
        ctx.say_t(0, msg, "Remia Hint Card")
    })
}

// ---- Richmen Voucher (30 min) -------------------------------------------------------------------------------------

const RICHMEN_30: u32 = 10059701;

/// Richmen Voucher (30 min) (90000079), item 10059701: drop rate boost for 30 minutes (guess: 2x, read from '30分間
/// ITEMを2種類drop' and the EXP 2x voucher of the same family). A running drop boost refuses it and keeps the item.
pub const RICHMEN_VOUCHER_30: EventDef =
    event_def(90000079, "Script.ItemSpecific.S90000079", EventKind::Item, richmen_voucher_30);

fn richmen_voucher_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| DropBoost::is_active(pc, now()))? {
            return ctx.say_t(0, "A [DROP UP] effect is already active. You can't use another until it ends.", "");
        }
        ctx.take_item(RICHMEN_30, 1)?;
        ctx.give_drop_boost(RICHMEN_30, 100, 30)
    })
}

// ---- Worn Out Map (Event) -----------------------------------------------------------------------------------------

/// Set once the map was used beside Miu; her Nekomata (Black) step reads it.
pub const WORN_MAP_USED_AT_MIU: &str = "Item_WornMap_UsedAtMiu";
/// Miu (11002013) in West Fort.
const MIU: (u32, u8, u8) = (12021000, 144, 68);
/// guess: how close counts as 'beside Miu' (cells).
const MIU_RANGE: u8 = 5;

/// Worn Out Map (Event) (90000283), item 10075900: the map of the Nekomata (Black) event (kept after use). Text from
/// the event log. Used beside Miu it marks the step that lets her talk; it must be used there again even if used
/// before. Limit: the map image window that opens in the game is not shown (no script call for it); upgrade when
/// one exists.
pub const WORN_OUT_MAP: EventDef = event_def(90000283, "Script.ItemSpecific.S90000283", EventKind::Item, worn_out_map);

fn worn_out_map(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let near = ctx.with(|w, h| {
            let p = w.pc(h.pc).ok()?;
            let info = w.maps.get(&p.map_id)?.info;
            let (x, y) = (pos_x16to8(p.x, info.width), pos_y16to8(p.y, info.height));
            Some(p.map_id == MIU.0 && x.abs_diff(MIU.1) <= MIU_RANGE && y.abs_diff(MIU.2) <= MIU_RANGE)
        })?;
        ctx.say_t(0, "(The map opens.)", "")?;
        if near != Some(true) {
            return ctx.say_t(0, "The map has something like a mark on it.", "");
        }
        ctx.say_t(0, "The mark on the map is around here,$Rbut nothing in particular stands out.", "")?;
        ctx.say_t(0, "......Hmm.$RLet's ask the girl standing over there!$RMaybe she knows something?", "Catty (Momo)")?;
        ctx.pc_mut(|pc| pc.c_int[WORN_MAP_USED_AT_MIU] = 1)
    })
}

// ---- Abyss Box ----------------------------------------------------------------------------------------------------

const ABYSS_BOX: u32 = 10152000;
/// (item, weight). The lineup is the published 奈落箱 table; guess: one item per box, weight 8 for each miss and 2 for
/// each rare (88 / 12 in 100).
const ABYSS_BOX_ITEMS: [(u32, i32); 17] = [
    (10149700, 8), // Abyss Manju
    (10151500, 8), // Abyss Multi-Heal Potion
    (10151600, 8), // Abyss Heal Potion
    (10151700, 8), // Abyss Resurrection Potion
    (10151800, 8), // Abyss Magic Potion
    (10151900, 8), // Abyss Stamina Potion
    (10150700, 8), // Fickle Merchant Priority Ticket
    (10151200, 8), // Abyss Jewel (Small)
    (10151300, 8), // Abyss Jewel (Medium)
    (10151400, 8), // Abyss Jewel (Large)
    (10151100, 8), // Abyss Matter Crystal (1000)
    (50055402, 2), // [True] Demon Dog Collar
    (61060007, 2), // [True] Wise Talisman
    (50055102, 2), // [True] Fairy Cloak
    (10150500, 2), // Dagon's Water
    (10150600, 2), // Nyarlathotep Fragment
    (10150400, 2), // Cthugha's Fire Stone
];

/// Abyss Box (90000732), item 10152000: one random item of the lineup.
pub const ABYSS_BOX_EVENT: EventDef = event_def(90000732, "Script.ItemSpecific.S90000732", EventKind::Item, abyss_box);

fn abyss_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let total: i32 = ABYSS_BOX_ITEMS.iter().map(|i| i.1).sum();
        let mut r = ctx.random(0, total - 1)?;
        let item = ABYSS_BOX_ITEMS.iter().find(|i| {
            r -= i.1;
            r < 0
        });
        let item = item.map_or(ABYSS_BOX_ITEMS[0].0, |i| i.0);
        // security: box and item change hands in one step, so a full bag keeps the box
        if ctx.exchange(&[(ABYSS_BOX, 1)], &[(item, 1)])? {
            ctx.play_sound(2040, false, 100, 50)?;
        }
        Ok(())
    })
}

// ---- Proximity Chip BOX -------------------------------------------------------------------------------------------

const PROXIMITY_CHIP_BOX: u32 = 20050536;
/// guess: the sources only say the tutorial chip boxes hold a limitation chip and 10 of each two-cell vertical status
/// chip (B1-1 is the two-cell vertical shape in demic_chip_model.csv); for the melee box we pick the Rank-1 fighter
/// limitation chip and STR and VIT.
const PROXIMITY_CHIPS: [(u32, u16); 3] = [
    (85900100, 1),  // ■LI-[FA-1-1]
    (85100400, 10), // ■ST-[STR-B1-1]
    (85160400, 10), // ■ST-[VIT-B1-1]
];

/// Proximity Chip BOX (90000686), item 20050536: the melee chip set of the DEM tutorial.
pub const PROXIMITY_CHIP_BOX_EVENT: EventDef =
    event_def(90000686, "Script.ItemSpecific.S90000686", EventKind::Item, proximity_chip_box);

fn proximity_chip_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: box and chips change hands in one step, so a full bag keeps the box
        if ctx.exchange(&[(PROXIMITY_CHIP_BOX, 1)], &PROXIMITY_CHIPS)? {
            ctx.play_sound(2040, false, 100, 50)?;
        }
        Ok(())
    })
}

// ---- PARTNER BOX --------------------------------------------------------------------------------------------------

/// guess: no source lists the pool; partners of the same era as the box: Roque Bird, Carrot Mandragora, Turnip
/// Mandragora, Gatling Cannon, Bawoo Bawoo, White Wolf (equal weights).
const PARTNER_BOX_POOL: [u32; 6] = [10018310, 10019202, 10019203, 10018900, 10006650, 10035602];

/// PARTNER BOX (90000202), item 29010100: one random partner.
pub const PARTNER_BOX: EventDef = base_event!(
    90000202,
    "Script.ItemSpecific.S90000202",
    Item,
    bases::random_partner(29010100, &PARTNER_BOX_POOL)
);

pub static EVENTS: &[EventDef] = &[
    MISSING_CHOCOLATE,
    REMIA_HINT_CARD,
    RICHMEN_VOUCHER_30,
    WORN_OUT_MAP,
    ABYSS_BOX_EVENT,
    PROXIMITY_CHIP_BOX_EVENT,
    PARTNER_BOX,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reward_pool_drops_owned_gear_and_keeps_fireworks() {
        assert_eq!(reward_pool([false; 3]), vec![50039650, 50051750, 60104660, 10048552, 10048200]);
        assert_eq!(reward_pool([true, false, true]), vec![50051750, 10048552, 10048200]);
        assert_eq!(reward_pool([true; 3]), FIREWORKS.to_vec());
    }

    #[test]
    fn abyss_weights_sum_to_100() {
        assert_eq!(ABYSS_BOX_ITEMS.iter().map(|i| i.1).sum::<i32>(), 100);
    }
}
