//! Item events, partial group 07: the Dominion female Halloween biscuit, Life Protection: Medium, the Steins Box,
//! the DEM Part BOX, the Magic Chip BOX and the Thai Fighter Box.
//!
//! Sources: see the item source notes.

use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::combat::additions::{self, concrete::blood_leech};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::base_event;

/// A uniform pick from `pool` (never empty).
fn pick<T: Copy>(ctx: &mut ScriptCtx, pool: &[T]) -> Result<T, ScriptError> {
    let i = ctx.random(0, pool.len() as i32 - 1)?;
    Ok(pool[usize::try_from(i).unwrap_or(0).min(pool.len() - 1)])
}

// ---- Halloween: the Shinigami contract (Dominion female half) -----------------------------------------------------

const MISSED_BISCUIT: u32 = 10009401;
const DOMINION_BISCUIT: u32 = 10009403;
/// Bit mask of the once-per-character contract gear already received.
const GEAR_KEY: &str = "Halloween_ShinigamiGear";
/// Halloween Ribbon, Halloween Choker, Mini Overall (Halloween) and their bits.
const GEAR: [(u32, i32); 3] = [(50039650, 1), (50051750, 2), (60104660, 4)];
const ALL_GEAR: i32 = 7;
/// Firecracker and Fountain Firecracker: no limit.
const FIREWORKS: [u32; 2] = [10048200, 10048552];
const DEMANDS: [i64; 5] = [100, 500, 1000, 10000, 100000];
// guess: the chance (%) that paying each demand closes the contract; the last demand always closes it
const CLOSE_PCT: [i32; 5] = [10, 20, 30, 50, 100];
// guess: the chance (%) that a handed-over item closes the contract
const ITEM_CLOSE_PCT: i32 = 50;
// guess: after this many "contract after all" restarts the Shinigami gives up and pays out
const GIVE_UP_AFTER: u32 = 3;
/// The items the Shinigami asks for, named only by a hint.
const WANTS: [(u32, &str); 8] = [
    // guess: the marshmallow, cotton candy and apple hints
    (10009300, "something soft, white and sweet"),
    (10019603, "a sweet that is fluffy like a cloud"),
    (10006300, "meat"),
    (10002200, "white water"),
    (10001805, "water"),
    (10002800, "a red fruit"),
    (10003300, "a sour fruit"),
    (10002900, "a fruit with lots of little grains"),
];
const VOICE: &str = "???";
const SHINIGAMI: &str = "Shinigami";

/// Missing Biscuit (90000119), item 10009402: the eaten half (its food effect already applied) of a Dominion
/// female starts the Shinigami contract; once the ribbon, choker and overall are all received, it joins with the
/// other half into the Dominion Biscuit.
pub const S90000119: EventDef = base_event!(
    90000119,
    "Script.ItemSpecific.S90000119",
    Item,
    missing_biscuit()
);

async fn missing_biscuit(ctx: &mut ScriptCtx) -> ScriptResult {
    let (fits, fame, owned) = ctx.pc_mut(|pc| {
        (
            pc.race == PcRace::Dominion && pc.gender == PcGender::Female,
            pc.fame(),
            pc.c_int[GEAR_KEY],
        )
    })?;
    if !fits {
        return Ok(());
    }
    if owned & ALL_GEAR == ALL_GEAR && ctx.count_item(MISSED_BISCUIT)? > 0 {
        // guess: the eaten half is already used up, so the join trades the other half for the whole biscuit
        // security: half and biscuit change hands in one step
        if ctx.exchange(&[(MISSED_BISCUIT, 1)], &[(DOMINION_BISCUIT, 1)])? {
            return ctx.say_t(0, "The two halves of the biscuit$R;became one!$R;", "");
        }
        return Ok(());
    }
    if fame < 11 {
        return Ok(());
    }
    // guess: 1 in 2 (one player's estimate); otherwise only the laughter is heard
    if ctx.random(0, 1)? == 0 {
        return ctx.say_t(0, "Heh heh heh heh......$R;", VOICE);
    }
    if !contract_intro(ctx).await? {
        return ctx.say_t(0, "Heh heh......$R;How boring.$R;", VOICE);
    }
    if let Some(paid) = demands(ctx).await? {
        contract_reward(ctx, paid)?;
    }
    Ok(())
}

/// The choice chain before the demands: look for the voice, ask its name, ask for an explanation, ask what it
/// wants, agree. guess: all lines; only the choice order is known.
async fn contract_intro(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.say_t(
        0,
        "Heh heh heh......$R;You there, who ate the sweets......$R;",
        VOICE,
    )?;
    if ctx
        .select("A voice...?", "", &["Look for the voice", "Ignore it"])
        .await?
        != 1
    {
        return Ok(false);
    }
    ctx.say_t(
        0,
        "Over here, over here.$R;$R;......Heh heh, did I scare you?$R;",
        SHINIGAMI,
    )?;
    // either question goes on
    ctx.select("Who is it?", "", &["Who are you?", "What are you?"])
        .await?;
    ctx.say_t(
        0,
        "I am a Shinigami.$R;The smell of those sweets$R;drew me here.$R;",
        SHINIGAMI,
    )?;
    if ctx
        .select(
            "A Shinigami...?",
            "",
            &["Ask for an explanation", "Walk away"],
        )
        .await?
        != 1
    {
        return Ok(false);
    }
    ctx.say_t(0, "Make a contract with me,$R;and I will give you something nice.$R;$PBut a contract needs$R;a little offering......$R;", SHINIGAMI)?;
    if ctx
        .select("An offering...?", "", &["What do you want?", "Walk away"])
        .await?
        != 1
    {
        return Ok(false);
    }
    ctx.say_t(
        0,
        "Nothing much.$R;Just give me what I ask for.$R;",
        SHINIGAMI,
    )?;
    Ok(ctx
        .select("Make the contract?", "", &["Agree", "Refuse"])
        .await?
        == 1)
}

/// Takes `cost` gold; false (nothing taken) when the PC holds less.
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

/// The demand chain 100G, 500G, 1,000G, 10,000G, 100,000G; the gold paid once the contract is closed.
async fn demands(ctx: &mut ScriptCtx) -> Result<Option<i64>, ScriptError> {
    let mut step = 0;
    let mut restarts = 0;
    let mut paid = 0;
    loop {
        let gold = DEMANDS[step];
        let ask = if step == 0 { "Then first" } else { "Next" };
        ctx.say_t(0, &format!("{ask}, give me$R;{gold} gold.$R;"), SHINIGAMI)?;
        if ctx
            .select(&format!("Pay {gold} gold?"), "", &["Pay", "Refuse"])
            .await?
            == 1
        {
            // security: the gold is checked and taken in one step
            if !pay_gold(ctx, gold)? {
                // guess: paying without the gold ends the contract
                ctx.say_t(
                    0,
                    "You don't even have that?$R;Then there is no contract.$R;",
                    SHINIGAMI,
                )?;
                return Ok(None);
            }
            paid += gold;
            if ctx.random(1, 100)? <= CLOSE_PCT[step] {
                return Ok(Some(paid));
            }
            step += 1;
            continue;
        }
        // known for 500G; guess: refusing 100G ends it the same way
        if step < 2 {
            ctx.say_t(0, "Not even that much......?$R;", SHINIGAMI)?;
            return Ok(None);
        }
        ctx.say_t(
            0,
            "A little too expensive?$R;Then bring me something instead.$R;",
            SHINIGAMI,
        )?;
        while let Some(closed) = item_demand(ctx).await? {
            if closed {
                return Ok(Some(paid));
            }
        }
        if ctx
            .select(
                "Refused......",
                "",
                &["Make the contract after all", "Give up"],
            )
            .await?
            != 1
        {
            ctx.say_t(0, "Heh heh......$R;Too bad.$R;", SHINIGAMI)?;
            return Ok(None);
        }
        restarts += 1;
        if restarts >= GIVE_UP_AFTER {
            ctx.say_t(0, "......Oh, forget it.$R;Take this and go.$R;", SHINIGAMI)?;
            return Ok(Some(paid));
        }
        step = 0;
    }
}

/// One item demand: `None` when refused (or the item is not held), else whether it closed the contract.
async fn item_demand(ctx: &mut ScriptCtx) -> Result<Option<bool>, ScriptError> {
    let (item, hint) = pick(ctx, &WANTS)?;
    ctx.say_t(0, &format!("I want {hint}.$R;"), SHINIGAMI)?;
    if ctx
        .select("Hand it over?", "", &["Hand it over", "Refuse"])
        .await?
        != 1
    {
        return Ok(None);
    }
    // security: the take fails without the item, and then nothing counts as delivered
    if !ctx.exchange(&[(item, 1)], &[])? {
        ctx.say_t(0, "You don't have it......?$R;", SHINIGAMI)?;
        return Ok(None);
    }
    Ok(Some(ctx.random(1, 100)? <= ITEM_CLOSE_PCT))
}

/// One random reward: a contract gear piece not yet received by this character, or fireworks. With a full bag the
/// gold `paid` is given back and the gear stays unreceived.
fn contract_reward(ctx: &mut ScriptCtx, paid: i64) -> ScriptResult {
    let owned = ctx.pc_mut(|pc| pc.c_int[GEAR_KEY])?;
    let mut pool: Vec<(u32, i32)> = GEAR
        .iter()
        .copied()
        .filter(|&(_, bit)| owned & bit == 0)
        .collect();
    pool.extend(FIREWORKS.map(|id| (id, 0)));
    // guess: every remaining reward is equally likely
    let (item, bit) = pick(ctx, &pool)?;
    ctx.say_t(
        0,
        "Heh heh heh......$R;The contract is sealed.$R;Take this.$R;",
        SHINIGAMI,
    )?;
    // security: the reward goes in only when it fits the bag, and only then is the gear marked as received
    if !ctx.exchange(&[], &[(item, 1)])? {
        // Limit: delivered demand items are not given back, only the gold; give them back too if this matters
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + paid))?;
        return ctx.say_t(
            0,
            "Your bag is full.$R;The Shinigami gives your gold back.$R;",
            "",
        );
    }
    ctx.pc_mut(|pc| pc.c_int[GEAR_KEY] |= bit)?;
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Life Protection: Medium ----------------------------------------------------------------------------------------

const LIFE_PROTECTION_MEDIUM: u32 = 10060000;
// guess: 30 minutes; the item names no duration. The drain follows the BloodLeech addition's own rules (a hit
// chance and a cap of a share of max HP); the item text names only the 25 %
const LIFE_PROTECTION_MS: i32 = 30 * 60 * 1000;

/// Life Protection: Medium (90000084), item 10060000: 25% of the damage dealt turns into HP.
pub const S90000084: EventDef = base_event!(
    90000084,
    "Script.ItemSpecific.S90000084",
    Item,
    life_protection()
);

async fn life_protection(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the item is taken before the effect, and the take fails without one
    ctx.take_item(LIFE_PROTECTION_MEDIUM, 1)?;
    ctx.with(|w, h| additions::apply(w, h.pc, blood_leech(None, LIFE_PROTECTION_MS, 0.25)))
}

// ---- Steins Box (Event) ---------------------------------------------------------------------------------------------

const STEINS_BOX: u32 = 10075909;
/// West Fort, Sky Tower Island and Hell Desert (day): one of Najito's hearts each. guess: Hell Desert (night)
/// 12020001, named by one player blog only, does not count.
const HEART_MAPS: [u32; 3] = [12021000, 12058000, 12020000];
/// Bit mask of the maps whose heart is caught.
const CAUGHT_KEY: &str = "Neko_Kuro_SteinsBox";
const BOX_VOICE: &str = "Steins Box";
const STEIN_VOICE: &str = "Stein's Voice";

/// Steins Box (Event) (90000281), item 10075909: held up on the three heart maps it catches Najito's heart, one per
/// map; the third catch fills it. guess: no catch effect is shown (its id is unknown).
pub const S90000281: EventDef = base_event!(
    90000281,
    "Script.ItemSpecific.S90000281",
    Item,
    steins_box()
);

async fn steins_box(ctx: &mut ScriptCtx) -> ScriptResult {
    if ctx.count_item(STEINS_BOX)? <= 0 {
        return Ok(());
    }
    let (name, map, caught) =
        ctx.pc_mut(|pc| (pc.name.clone(), pc.map_id, pc.c_int[CAUGHT_KEY]))?;
    ctx.say_t(
        0,
        &format!("{name} held the$R;'Steins Box (Event)'$R;high up into the sky!$R;"),
        "",
    )?;
    if (caught & 7).count_ones() >= 3 {
        ctx.say_t(
            0,
            "The 'Steins Box' is overflowing$R;with Najito's heart.$R;",
            "",
        )?;
        ctx.say_t(0, "(......Mm, nice and full......)$R;", STEIN_VOICE)?;
        return ctx.say_t(0, "......Annoying.$R;", "Nekomata (Akane)");
    }
    let Some(bit) = HEART_MAPS.iter().position(|&m| m == map).map(|i| 1 << i) else {
        return ctx.say_t(
            0,
            "......But nothing happened!$R;Najito's heart does not seem$R;to be in this land.$R;",
            "",
        );
    };
    if caught & bit != 0 {
        return ctx.say_t(
            0,
            "......But nothing happened!$R;Najito's heart is no longer$R;in this land.$R;",
            "",
        );
    }
    let caught = caught | bit;
    ctx.pc_mut(|pc| pc.c_int[CAUGHT_KEY] = caught)?;
    ctx.say_t(
        0,
        "Something seems to have been$R;sucked into the 'Steins Box'.$R;",
        "",
    )?;
    match (caught & 7).count_ones() {
        1 => ctx.say_t(
            0,
            "(......This is not enough......)$R;(Gather more of Najito's heart!)$R;",
            BOX_VOICE,
        ),
        2 => ctx.say_t(
            0,
            "(......Still not nearly enough......)$R;(Gather more of Najito's heart!)$R;",
            BOX_VOICE,
        ),
        _ => {
            ctx.say_t(0, "At that moment, an alarm that seemed$R;fitted to the 'Steins Box'$R;began to ring loudly!$R;", "")?;
            ctx.say_t(0, "(Congratulations! Mission complete!)$R;(The Steins Box is full of$R;Najito's heart!)$R;$P(By the way, after my message$R;of blessing, this box will$R;automatically explode......)$R;", STEIN_VOICE)?;
            ctx.say_t(0, "......Eh!$R;", "Nekomata (Momo)")?;
            ctx.say_t(0, "(......not.)$R;", STEIN_VOICE)?;
            ctx.say_t(
                0,
                "......$R;......Let's hurry and go$R;to Najito.$R;",
                "Nekomata (Yamabuki)",
            )
        }
    }
}

// ---- DEM Part BOX ---------------------------------------------------------------------------------------------------

const DEM_PART_BOX: u32 = 16009600;
// guess: the pool is the head, body and leg of the six earliest extra-item DEM sets by item id (Eroica, Mechanica,
// Credo, Velochires, Foilich, Elhaven), each equally likely
const DEM_PARTS: [u32; 18] = [
    81000200, 81100200, 81200200, 81000300, 81100300, 81200300, 81000400, 81100400, 81200400,
    81000800, 81100800, 81200800, 81001000, 81101000, 81201000, 81001100, 81101100, 81201100,
];

/// DEM Part BOX (90000304), item 16009600: trades the box for one random extra-item DEM customize part.
pub const S90000304: EventDef = base_event!(
    90000304,
    "Script.ItemSpecific.S90000304",
    Item,
    random_box(DEM_PART_BOX, &DEM_PARTS)
);

/// Trades `box_item` for one random item of `pool`.
async fn random_box(ctx: &mut ScriptCtx, box_item: u32, pool: &'static [u32]) -> ScriptResult {
    let item = pick(ctx, pool)?;
    // security: box and item change hands in one step; no box or a full bag changes nothing
    if !ctx.exchange(&[(box_item, 1)], &[(item, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Magic Chip BOX -------------------------------------------------------------------------------------------------

const MAGIC_CHIP_BOX: u32 = 20050538;
// guess: the spell-user limitation chip LI-[SA-1-1] and 10 each of the two-cell MAG and DEX B1 chips; no other chips
const MAGIC_CHIPS: [(u32, u16); 3] = [(85910100, 1), (85200400, 10), (85120400, 10)];

/// Magic Chip BOX (90000688), item 20050538: the DEM tutorial box for a magic build.
pub const S90000688: EventDef = base_event!(
    90000688,
    "Script.ItemSpecific.S90000688",
    Item,
    magic_chip_box()
);

async fn magic_chip_box(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: box and chips change hands in one step; no box or a full bag changes nothing
    if !ctx.exchange(&[(MAGIC_CHIP_BOX, 1)], &MAGIC_CHIPS)? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

// ---- Fighter Box (Thai) ---------------------------------------------------------------------------------------------

const FIGHTER_BOX: u32 = 29007103;
// guess: the Thai fighter gear of the same item range (King Naresuan Fighter Samurai helms and armor, Tie Fighter
// pants, skirt and shoes), each equally likely
const FIGHTER_ITEMS: [u32; 6] = [29000800, 29000900, 29001100, 29004600, 29004700, 29004800];

/// Fighter Box (90000153), item 29007103: one random rare item for a fighter.
pub const S90000153: EventDef = base_event!(
    90000153,
    "Script.ItemSpecific.S90000153",
    Item,
    random_box(FIGHTER_BOX, &FIGHTER_ITEMS)
);

pub static EVENTS: &[EventDef] = &[
    S90000119, S90000084, S90000281, S90000304, S90000688, S90000153,
];
