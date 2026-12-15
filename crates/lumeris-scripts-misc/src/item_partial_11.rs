//! Item events, partial group 11: Tutorial Book 2, the Surprise Box (Lv 15), Earth Treatment: Large, Tattered
//! Blueprint 1, the Mysterious Match, the nekomata Jonbera Boxes and the Sand Shovel (Event).
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace, pos_x16to8, pos_y16to8};
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

use crate::item_partial_10::{EARTH_PERIOD_MS, start_earth_treatment};
use crate::item_research_19::{FEMALE_SETS, MALE_SETS, RENTAL_MINUTES};

fn used_item(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)
}

// ---- Tutorial Book 2 ----------------------------------------------------------------------------------------------

const PLAY_GUIDE_TITLE: &str = "Beginner Play Guide";

/// Tutorial Book 2 (90000066), item 10020106 (Beginner Play Guide card): shows beginner tips; not used up.
pub const S90000066: EventDef = event_def(90000066, "Script.ItemSpecific.S90000066", EventKind::Item, play_guide);

/// guess: the whole card text.
fn play_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "Double-click an item in your bag to use it.$RPotions restore HP, MP and SP.",
            PLAY_GUIDE_TITLE,
        )?;
        ctx.say_t(
            0,
            "Defeat monsters to gain experience.$RWhen you level up, raise your stats$Rand learn new skills.",
            PLAY_GUIDE_TITLE,
        )?;
        ctx.say_t(0, "You may throw this card away$Ronce you have read it.", PLAY_GUIDE_TITLE)
    })
}

// ---- Surprise Box (Lv 15) -----------------------------------------------------------------------------------------

const SURPRISE_BOX_LV15: u32 = 10049098;
const SURPRISE_BOX_LV20: u32 = 10049099;
const SURPRISE_BOX_LV15_POTIONS: [(u32, u16); 3] = [
    (10000103, 150), // Heal Potion (one source; maybe 50)
    (10000102, 50),  // Magic Potion
    (10000108, 50),  // Stamina Potion
];

/// Surprise Box (Lv 15) (90000722), item 10049098: opens at base level 15 and gives Heal Potion x150, Magic Potion
/// x50, Stamina Potion x50, the 30-day rental costume set of the race's own group (Emil 1, Titania 2, Dominion 3)
/// and Surprise Box (Lv 20). DEM and raceless characters have no listed group and get no costume.
pub const S90000722: EventDef =
    event_def(90000722, "Script.ItemSpecific.S90000722", EventKind::Item, surprise_box_lv15);

fn surprise_box_lv15(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (level, race, gender) = ctx.pc_mut(|pc| (pc.level(), pc.race, pc.gender))?;
        if level < 15 {
            return ctx.say_t(0, "This box opens at base level 15.", "");
        }
        let mut give = SURPRISE_BOX_LV15_POTIONS.to_vec();
        give.push((SURPRISE_BOX_LV20, 1));
        // security: the box, potions and next box change hands in one step, so a missing box or a full bag gives
        // nothing
        if !ctx.exchange(&[(SURPRISE_BOX_LV15, 1)], &give)? {
            return Ok(());
        }
        let group = match race {
            PcRace::Emil => Some(0),
            PcRace::Titania => Some(1),
            PcRace::Dominion => Some(2),
            PcRace::Dem | PcRace::None => None,
        };
        if let Some(g) = group {
            let sets = if gender == PcGender::Female { &FEMALE_SETS } else { &MALE_SETS };
            // security: the box is already taken above; rentals cannot go through `exchange`, and an item that does
            // not fit the bag goes to the warehouse
            for &id in sets[g] {
                ctx.give_item(id, 1, 0, RENTAL_MINUTES)?;
            }
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

// ---- Earth Treatment: Large ---------------------------------------------------------------------------------------

const EARTH_LARGE: u32 = 10060102;
/// guess: the recovery value 50 of the item row read as minutes (as for the Medium one, whose value is 25).
const EARTH_LARGE_TICKS: i64 = 50 * 60 * 1000 / EARTH_PERIOD_MS as i64;

/// Earth Treatment: Large (90000088), item 10060102: 5 HP every 10 seconds for a while, nothing at full HP. Using
/// another Earth Treatment restarts the count. The test castle item that shares the event id does nothing.
pub const S90000088: EventDef = event_def(90000088, "Script.ItemSpecific.S90000088", EventKind::Item, earth_large);

fn earth_large(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if used_item(ctx)? != EARTH_LARGE {
            return Ok(());
        }
        // security: the item is taken before the effect, and the take fails without one
        ctx.take_item(EARTH_LARGE, 1)?;
        start_earth_treatment(ctx, EARTH_LARGE_TICKS)
    })
}

// ---- Tattered Blueprint 1 -----------------------------------------------------------------------------------------

/// Tattered Blueprint 1 (90000706), item 10131300: looking at it only hints at its use (Dan in Far East builds the
/// Country-style Ring House from it); not used up. guess: the whole text.
pub const S90000706: EventDef = event_def(90000706, "Script.ItemSpecific.S90000706", EventKind::Item, blueprint);

fn blueprint(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(0, "A blueprint that looks ready to tear apart.$RIt seems to show a small country-style house.", "")?;
        ctx.say_t(0, "Someone who knows building$Rmight be able to make use of it.", "")
    })
}

// ---- Mysterious Match ---------------------------------------------------------------------------------------------

const MATCH: u32 = 20050056;
/// Uses since the last match broke.
const MATCH_USES: &str = "Item_MysteriousMatch_Uses";
/// guess: a match breaks on its 10th use (the item row's value 10).
const MATCH_LIFE: i32 = 10;

/// Mysterious Match (90000146), item 20050056: something different happens in each season, and the match breaks
/// after it has been used a number of times. guess: the season texts, months 3-5 / 6-8 / 9-11 / 12-2 of server time,
/// and the use count is kept per character rather than per match.
pub const S90000146: EventDef = event_def(90000146, "Script.ItemSpecific.S90000146", EventKind::Item, mysterious_match);

fn mysterious_match(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(MATCH)? == 0 {
            return Ok(());
        }
        let month: u32 = now().format("%m").to_string().parse().unwrap_or(1);
        let text = match month {
            3..=5 => "You strike the match.$RCherry petals dance up from the little flame.",
            6..=8 => "You strike the match.$RThe flame bursts into tiny fireworks.",
            9..=11 => "You strike the match.$RThe flame glows red like autumn leaves.",
            _ => "You strike the match.$RSnowflakes melt in the warm little flame.",
        };
        ctx.say_t(0, text, "")?;
        let uses = ctx.pc_mut(|pc| {
            pc.c_int[MATCH_USES] += 1;
            pc.c_int[MATCH_USES]
        })?;
        if uses >= MATCH_LIFE {
            ctx.pc_mut(|pc| pc.c_int[MATCH_USES] = 0)?;
            ctx.take_item(MATCH, 1)?;
            ctx.say_t(0, "The match burned out and broke.", "")?;
        }
        Ok(())
    })
}

// ---- Jonbera Box for <Nekomata> ------------------------------------------------------------------------------------

const JONBERA_BOX_FIRST: u32 = 20050659;
const JONBERA_BOX_LAST: u32 = 20050730;
const JONBERA_HEART_FIRST: u32 = 20050731;

/// The 10 hearts (Type A to J) of the same nekomata and colour as `box_id`.
fn jonbera_hearts(box_id: u32) -> [(u32, u16); 10] {
    let first = JONBERA_HEART_FIRST + (box_id - JONBERA_BOX_FIRST) * 10;
    std::array::from_fn(|k| (first + k as u32, 1))
}

/// Jonbera Box for <Nekomata> (<colour>) (90000833), items 20050659-20050730 (12 nekomata x 6 colours): gives the
/// complete set of 10 Jonbera Hearts of that nekomata in the box's colour.
pub const S90000833: EventDef = event_def(90000833, "Script.ItemSpecific.S90000833", EventKind::Item, jonbera_box);

fn jonbera_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let id = used_item(ctx)?;
        if !(JONBERA_BOX_FIRST..=JONBERA_BOX_LAST).contains(&id) {
            return Ok(());
        }
        // security: the box and the hearts change hands in one step, so a missing box or a full bag gives nothing
        ctx.exchange(&[(id, 1)], &jonbera_hearts(id))?;
        Ok(())
    })
}

// ---- Sand Shovel (Event) ------------------------------------------------------------------------------------------

const SHOVEL: u32 = 60041380;
const OLD_MAP: u32 = 10024950;
/// Step Desert.
const DESERT_MAP: u32 = 10042000;
/// Once per character each.
const SATSUKI_BOTTOM_GOT: &str = "Item_SandShovel_SatsukiBottom";
const SATSUKI_TOP_GOT: &str = "Item_SandShovel_SatsukiTop";
const ONEPIECE_GOT: &str = "Item_SandShovel_Onepiece";
/// guess: how close to a known spot counts as digging there (cells).
const SPOT_RANGE: u8 = 2;
/// guess: the radius of the stamina, magic and heal areas (cells).
const AREA_RANGE: u8 = 10;
/// guess: the kashiwa mochi chance at its spot, in percent (the 2007 event notes said about 20-25 %).
const MOCHI_RATE: i32 = 20;

/// (item, min count, max count, weight). guess: every weight; counts are the published ranges.
type Find = (u32, u16, u16, i32);

const COMMON_POOL: [Find; 14] = [
    (10006300, 1, 5, 12), // Meat
    (10006400, 1, 5, 10), // Organic Meat
    (10006600, 1, 5, 12), // Bone
    (10006652, 1, 2, 8),  // Solid Bone
    (10019804, 1, 2, 8),  // Durable Thread
    (10020200, 1, 1, 8),  // Bawoo Leather Piece
    (10015250, 1, 1, 4),  // Caviar
    (10019900, 1, 1, 6),  // Torn Magic Book
    (10009500, 1, 1, 6),  // Copper Medal
    (10009600, 1, 1, 3),  // Silver Medal
    (10002100, 1, 1, 4),  // Golem Goblet
    (10034600, 1, 1, 6),  // Heartful Beans
    (50042010, 1, 1, 2),  // Silver Framed Glasses
    (31131801, 1, 1, 2),  // Yellow Tea Set
];

const STAMINA_POOL: [Find; 7] = [
    (10034108, 1, 3, 20), // Stamina Supplement
    (10000108, 1, 4, 20), // Stamina Potion
    (10000508, 1, 5, 15), // High Stamina Potion
    (10000600, 1, 1, 5),  // Condensed SP Potion
    (10034405, 1, 1, 15), // Green Vegetable Stick
    (10034401, 1, 1, 15), // Red Vegetable Stick
    (10000107, 1, 1, 10), // Power Drink
];

const MAGIC_POOL: [Find; 7] = [
    (10034102, 1, 3, 20), // Magic Supplement
    (10000102, 1, 4, 20), // Magic Potion
    (10000501, 1, 5, 15), // High Magic Potion
    (10000602, 1, 1, 5),  // Condensed MP Potion
    (10034402, 1, 1, 15), // Purple Vegetable Stick
    (10034404, 1, 1, 15), // Sky Blue Vegetable Stick
    (10000101, 1, 1, 10), // Magic Drink
];

const HEAL_POOL: [Find; 7] = [
    (10034103, 1, 3, 20), // Healing Supplement
    (10000103, 1, 4, 20), // Heal Potion
    (10000503, 1, 5, 15), // High Heal Potion
    (10000603, 1, 1, 5),  // Highest Heal Potion
    (10034403, 1, 1, 15), // Teal Green Vegetable Stick
    (10034407, 1, 1, 15), // Recovery Veggie Stick
    (10000105, 1, 1, 10), // Energy Drink
];

/// (x, y, pool) of the three areas.
const AREAS: [(u8, u8, &[Find]); 3] = [(150, 138, &STAMINA_POOL), (135, 91, &MAGIC_POOL), (100, 117, &HEAL_POOL)];
const KNEE_SOCKS_EX: u32 = 50011209;
/// guess: in an area, 3 in 1000 digs give the socks, then half the rest the area pool and half the common pool.
const SOCKS_PER_MILLE: i32 = 3;

const SATSUKI_BOTTOM: (u8, u8, u32) = (83, 231, 50202400);
const SATSUKI_TOP: (u8, u8, u32) = (99, 207, 60003100);
const ONEPIECE: (u8, u8, u32) = (96, 60, 60123300);
const MOCHI: (u8, u8, u32) = (99, 142, 31132901);

/// Sand Shovel (Event) (90000075), item 60041380: digs once in Step Desert and is used up. Fixed spots give the
/// Satsuki Armor bottom and top (once per character each), the Old Map spot gives the Cyprinus Onepiece (once per
/// character, with the Old Map (Event) in the bag) and the kashiwa mochi spot sometimes gives the mochi. The stamina,
/// magic and heal areas mix their own pool with the common one and rarely give the Striped Knee-High Socks EX;
/// elsewhere the common pool. Equipment comes unidentified. With 100 items in the bag the shovel cannot be used; when
/// the find does not fit, the find is lost with the shovel. Limit: the borrowed shovel of the Golden Bone quest is
/// not told apart (the quest NPCs have no script yet); upgrade with those NPCs.
pub const S90000075: EventDef = event_def(90000075, "Script.ItemSpecific.S90000075", EventKind::Item, sand_shovel);

fn near(x: u8, y: u8, sx: u8, sy: u8, r: u8) -> bool {
    x.abs_diff(sx) <= r && y.abs_diff(sy) <= r
}

fn roll_find(ctx: &mut ScriptCtx, pool: &[Find]) -> Result<(u32, u16), ScriptError> {
    let total: i32 = pool.iter().map(|f| f.3).sum();
    let mut roll = ctx.random(0, total - 1)?;
    let f = pool.iter().find(|f| {
        roll -= f.3;
        roll < 0
    });
    let &(id, lo, hi, _) = f.unwrap_or(&pool[pool.len() - 1]);
    Ok((id, ctx.random(i32::from(lo), i32::from(hi))? as u16))
}

/// What a dig at (x, y) finds, with the once-per-character flag it sets.
fn dig_result(ctx: &mut ScriptCtx, x: u8, y: u8) -> Result<(u32, u16, Option<&'static str>), ScriptError> {
    let (bottom, top, dress) =
        ctx.pc_mut(|pc| (pc.c_int[SATSUKI_BOTTOM_GOT], pc.c_int[SATSUKI_TOP_GOT], pc.c_int[ONEPIECE_GOT]))?;
    if bottom == 0 && near(x, y, SATSUKI_BOTTOM.0, SATSUKI_BOTTOM.1, SPOT_RANGE) {
        return Ok((SATSUKI_BOTTOM.2, 1, Some(SATSUKI_BOTTOM_GOT)));
    }
    if top == 0 && near(x, y, SATSUKI_TOP.0, SATSUKI_TOP.1, SPOT_RANGE) {
        return Ok((SATSUKI_TOP.2, 1, Some(SATSUKI_TOP_GOT)));
    }
    if dress == 0 && near(x, y, ONEPIECE.0, ONEPIECE.1, SPOT_RANGE) && ctx.count_item(OLD_MAP)? > 0 {
        return Ok((ONEPIECE.2, 1, Some(ONEPIECE_GOT)));
    }
    if near(x, y, MOCHI.0, MOCHI.1, SPOT_RANGE) && ctx.random(0, 99)? < MOCHI_RATE {
        return Ok((MOCHI.2, 1, None));
    }
    let area = AREAS.iter().find(|a| near(x, y, a.0, a.1, AREA_RANGE)).map(|a| a.2);
    let pool = match area {
        Some(_) if ctx.random(0, 999)? < SOCKS_PER_MILLE => return Ok((KNEE_SOCKS_EX, 1, None)),
        Some(p) if ctx.random(0, 1)? == 0 => p,
        _ => &COMMON_POOL[..],
    };
    let (id, n) = roll_find(ctx, pool)?;
    Ok((id, n, None))
}

fn sand_shovel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pos = ctx.with(|w, h| {
            let p = w.pc(h.pc).ok()?;
            let info = w.maps.get(&p.map_id)?.info;
            let full = p.inventory.get_container(lumeris_db::item::ContainerType::Body).len() >= 100;
            Some((p.map_id, pos_x16to8(p.x, info.width), pos_y16to8(p.y, info.height), full))
        })?;
        let Some((map, x, y, full)) = pos else { return Ok(()) };
        if map != DESERT_MAP {
            // guess: the text
            return ctx.say_t(0, "The ground here is too hard to dig.", "");
        }
        if full {
            // guess: the text
            return ctx.say_t(0, "You are carrying too many items to dig.", "");
        }
        if ctx.count_item(SHOVEL)? == 0 {
            return Ok(());
        }
        let (id, n, flag) = dig_result(ctx, x, y)?;
        let fits = ctx.check_inventory(id, i32::from(n))?;
        // security: the shovel is taken before anything is given; take_item fails without taking when it is gone
        ctx.take_item(SHOVEL, 1)?;
        if !fits {
            // the 2007 text named the Phantom Over-Knee Socks, later ones the Forbidden Over-Knee Socks; guess: the
            // exact wording, and that the shovel is used up on such a dig
            return ctx.say_t(0, "You dug up the Forbidden Over-Knee Socks!$R...but your bag is full.", "");
        }
        if let Some(f) = flag {
            ctx.pc_mut(|pc| pc.c_int[f] = 1)?;
        }
        let db = &lumeris_db::gd().items.items;
        // guess: only equipment comes unidentified; potions, food and materials come identified
        let mut it = db.new_item(id, id / 10_000_000 < 5);
        if it.stackable(db) {
            it.stack = n;
        }
        ctx.give_item_obj(it)
    })
}

pub static EVENTS: &[EventDef] = &[S90000066, S90000722, S90000088, S90000706, S90000146, S90000833, S90000075];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jonbera_box_maps_to_its_ten_hearts() {
        assert_eq!(jonbera_hearts(20050659)[0].0, 20050731);
        assert_eq!(jonbera_hearts(20050659)[9].0, 20050740);
        assert_eq!(jonbera_hearts(20050730)[0].0, 20051441);
        assert_eq!(jonbera_hearts(20050730)[9].0, 20051450);
    }
}
