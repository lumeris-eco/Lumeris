//! Item-use events: timed boost items, monster search and stamp book, the monster surprise box, the partner name
//! plate, net cafe and stat-stone boxes, partner exchange and trail items, quest point items and skill card boxes.

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::map::MapFlags;
use lumeris_map_core::events::EventType;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};
use lumeris_map_core::timed::boost::{CAST_SPEED, stat_window};
use lumeris_map_core::timed::{DropBoost, ExpBoost};
use lumeris_map_core::world::World;
use lumeris_map_core::{ActorKey, partner::now};
use lumeris_scripts::{base_event, bases};

// ---- Timed boost items ------------------------------------------------------------------------------------------

const EXP_BUSY: &str = "An [EXP Boost] effect is already active. You can't use another until it ends.";
const JOB_BUSY: &str = "A [Job EXP Boost] effect is already active. You can't use another until it ends.";
const DROP_BUSY: &str = "A [DROP UP] effect is already active. You can't use another until it ends.";
const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// A boost cannot stack with a running one of the same kind; the check runs before the take, so a refused use keeps
/// the item.
async fn exp_boost(ctx: &mut ScriptCtx, item: u32, rate: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| ExpBoost::base_active(pc, now()))? {
        return ctx.say_t(0, EXP_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    ctx.give_exp_boost(item, rate, minutes)
}

async fn job_exp_boost(ctx: &mut ScriptCtx, item: u32, rate: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| ExpBoost::job_active(pc, now()))? {
        return ctx.say_t(0, JOB_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    ctx.give_job_exp_boost(item, rate, minutes)
}

async fn drop_boost(ctx: &mut ScriptCtx, item: u32, rate: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| DropBoost::is_active(pc, now()))? {
        return ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                lumeris_map_core::pc::info::send_announce(w, sid, DROP_BUSY);
            }
        });
    }
    ctx.take_item(item, 1)?;
    ctx.give_drop_boost(item, rate, minutes)
}

/// Max HP, MP and SP boosts each run in their own window (`stat_window`); the deltas come from the item row.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, minutes)
}

async fn ep_double(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.give_ep_double_boost(item, minutes)
}

/// EXP Voucher (90000045), item 10055700: EXP +100% for 30 minutes.
pub const EXP_VOUCHER: EventDef = base_event!(
    90000045,
    "Script.ItemSpecific.S90000045",
    Npc,
    exp_boost(10055700, 100, 30)
);
/// EXP Voucher (1 Hour) (90000046), item 10055701: EXP +100% for 60 minutes.
pub const EXP_VOUCHER_1H: EventDef = base_event!(
    90000046,
    "Script.ItemSpecific.S90000046",
    Npc,
    exp_boost(10055701, 100, 60)
);
/// EXP Voucher 2 Hours (90000047), item 10055702: EXP +100% for 120 minutes.
pub const EXP_VOUCHER_2H: EventDef = base_event!(
    90000047,
    "Script.ItemSpecific.S90000047",
    Npc,
    exp_boost(10055702, 100, 120)
);
/// EXP Voucher Debug (90000048), item 10055703: EXP +100% for 10 minutes.
pub const EXP_VOUCHER_DEBUG: EventDef = base_event!(
    90000048,
    "Script.ItemSpecific.S90000048",
    Npc,
    exp_boost(10055703, 100, 10)
);
/// EXP Point 1.5x (90000149), item 10064900: EXP +50% for 60 minutes.
pub const EXP_POINT_15X: EventDef = base_event!(
    90000149,
    "Script.ItemSpecific.S90000149",
    Npc,
    exp_boost(10064900, 50, 60)
);
/// Item Drop Rate 2x (90000155), item 10065000: drop rate +100% for 60 minutes.
pub const DROP_RATE_2X: EventDef = base_event!(
    90000155,
    "Script.ItemSpecific.S90000155",
    Npc,
    drop_boost(10065000, 100, 60)
);
/// Experience 300 (90000375), item 10086800: base and job EXP +300% for 60 minutes.
pub const EXPERIENCE_300: EventDef = base_event!(
    90000375,
    "Script.ItemSpecific.S90000375",
    Npc,
    exp_boost(10086800, 300, 60)
);
/// Job Experience 300 (90000377), item 10086900: job EXP +300% for 60 minutes.
pub const JOB_EXPERIENCE_300: EventDef = base_event!(
    90000377,
    "Script.ItemSpecific.S90000377",
    Npc,
    job_exp_boost(10086900, 300, 60)
);
/// Super Item Drop Plus (90000378), item 10087000: drop rate +300% for 60 minutes.
pub const SUPER_DROP_PLUS: EventDef = base_event!(
    90000378,
    "Script.ItemSpecific.S90000378",
    Npc,
    drop_boost(10087000, 300, 60)
);
/// EXP Boost Item (3x) (90000204), item 29015200: EXP +200% for 60 minutes.
pub const EXP_BOOST_3X: EventDef = base_event!(
    90000204,
    "Script.ItemSpecific.S90000204",
    Npc,
    exp_boost(29015200, 200, 60)
);
/// EXP Boost Item (4x) (90000205), item 29015300: EXP +300% for 60 minutes.
pub const EXP_BOOST_4X: EventDef = base_event!(
    90000205,
    "Script.ItemSpecific.S90000205",
    Npc,
    exp_boost(29015300, 300, 60)
);

/// Experience 50 (LV30 and below) (90000635), item 16000109: EXP +50% for 60 minutes, for PCs up to level 30 that
/// have not been reborn.
pub const EXPERIENCE_50_LOW_LEVEL: EventDef = event_def(
    90000635,
    "Script.ItemSpecific.S90000635",
    EventKind::Npc,
    experience_50_low_level,
);

fn experience_50_low_level(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.rebirth() || pc.level() > 30)? {
            return ctx.say_t(
                0,
                "This item can only be used by non-reincarnated$Radventurers LV30 and below.",
                "",
            );
        }
        exp_boost(ctx, 16000109, 50, 60).await
    })
}

/// Stamina Boost (Medium) (90000134), item 29001800: max HP +150 for 30 minutes.
pub const STAMINA_BOOST_M: EventDef =
    base_event!(90000134, "Script.ItemSpecific.S90000134", Npc, stat_boost(29001800, 30));
/// Stamina Boost (Large) (90000135), item 29001801: max HP +250 for 30 minutes.
pub const STAMINA_BOOST_L: EventDef =
    base_event!(90000135, "Script.ItemSpecific.S90000135", Npc, stat_boost(29001801, 30));
/// Magic Power Boost (Medium) (90000136), item 29001900: max MP +100 for 30 minutes.
pub const MAGIC_POWER_BOOST_M: EventDef =
    base_event!(90000136, "Script.ItemSpecific.S90000136", Npc, stat_boost(29001900, 30));
/// Magic Power Boost (Large) (90000137), item 29001901: max MP +200 for 30 minutes.
pub const MAGIC_POWER_BOOST_L: EventDef =
    base_event!(90000137, "Script.ItemSpecific.S90000137", Npc, stat_boost(29001901, 30));
/// Energy Boost (Medium) (90000138), item 29002000: max SP +100 for 30 minutes.
pub const ENERGY_BOOST_M: EventDef =
    base_event!(90000138, "Script.ItemSpecific.S90000138", Npc, stat_boost(29002000, 30));
/// Energy Boost (Large) (90000139), item 29002001: max SP +200 for 30 minutes.
pub const ENERGY_BOOST_L: EventDef =
    base_event!(90000139, "Script.ItemSpecific.S90000139", Npc, stat_boost(29002001, 30));
/// Physical Enhancement (90000162), item 10064100: max HP +150 for 60 minutes.
pub const PHYSICAL_ENHANCEMENT: EventDef =
    base_event!(90000162, "Script.ItemSpecific.S90000162", Npc, stat_boost(10064100, 60));
/// Magic Enhancement (90000163), item 10064110: max MP +100 for 60 minutes.
pub const MAGIC_ENHANCEMENT: EventDef =
    base_event!(90000163, "Script.ItemSpecific.S90000163", Npc, stat_boost(10064110, 60));
/// Stamina Enhancement (90000164), item 10064120: max SP +100 for 60 minutes.
pub const STAMINA_ENHANCEMENT: EventDef =
    base_event!(90000164, "Script.ItemSpecific.S90000164", Npc, stat_boost(10064120, 60));

/// ~Overflowing Energy (90000769), item 16002402: SP regenerates outside safe zones for 30 minutes.
pub const OVERFLOWING_ENERGY_PLUS: EventDef = event_def(
    90000769,
    "Script.ItemSpecific.S90000769",
    EventKind::Npc,
    overflowing_energy_plus,
);

fn overflowing_energy_plus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.take_item(16002402, 1)?;
        // resource 2 is SP
        ctx.give_field_regen(16002402, 2, 30)
    })
}

/// EP Doubler (30 day) (90000290), item 16006300: max EP x2 for 30 days.
pub const EP_DOUBLER_30D: EventDef = base_event!(
    90000290,
    "Script.ItemSpecific.S90000290",
    Npc,
    ep_double(16006300, 30 * 24 * 60)
);
/// EP Double Up! (1H) (90000441), item 16006301: max EP x2 for 60 minutes.
pub const EP_DOUBLE_UP_1H: EventDef =
    base_event!(90000441, "Script.ItemSpecific.S90000441", Npc, ep_double(16006301, 60));

/// Dignity Proof 30-Minute Ticket (90000187), item 29009800: EXP +100% for 30 minutes.
pub const DIGNITY_PROOF_30M: EventDef = base_event!(
    90000187,
    "Script.ItemSpecific.S90000187",
    Npc,
    exp_boost(29009800, 100, 30)
);
/// Dignity Proof 1-Hour Ticket (90000188), item 29009900: EXP +100% for 60 minutes.
pub const DIGNITY_PROOF_1H: EventDef = base_event!(
    90000188,
    "Script.ItemSpecific.S90000188",
    Npc,
    exp_boost(29009900, 100, 60)
);
/// Dignity Proof 2-Hour Ticket (90000189), item 29010000: EXP +100% for 120 minutes.
pub const DIGNITY_PROOF_2H: EventDef = base_event!(
    90000189,
    "Script.ItemSpecific.S90000189",
    Npc,
    exp_boost(29010000, 100, 120)
);
/// Dignity Proof EX (3 Days) (90000297), item 29016000: EXP +100% for 3 days.
pub const DIGNITY_PROOF_EX_3D: EventDef = base_event!(
    90000297,
    "Script.ItemSpecific.S90000297",
    Npc,
    exp_boost(29016000, 100, 3 * 24 * 60)
);
/// Dignity Proof EX (7 Days) (90000298), item 29016100: EXP +100% for 7 days.
pub const DIGNITY_PROOF_EX_7D: EventDef = base_event!(
    90000298,
    "Script.ItemSpecific.S90000298",
    Npc,
    exp_boost(29016100, 100, 7 * 24 * 60)
);
/// Dignity Proof EX (30 Days) (90000299), item 29016200: EXP +100% for 30 days.
pub const DIGNITY_PROOF_EX_30D: EventDef = base_event!(
    90000299,
    "Script.ItemSpecific.S90000299",
    Npc,
    exp_boost(29016200, 100, 30 * 24 * 60)
);
/// Dignity Proof EX (90 Days) (90000300), item 29016300: EXP +100% for 90 days.
pub const DIGNITY_PROOF_EX_90D: EventDef = base_event!(
    90000300,
    "Script.ItemSpecific.S90000300",
    Npc,
    exp_boost(29016300, 100, 90 * 24 * 60)
);

/// Casting Potion (90000190), item 29010300: cast speed +10% for 60 minutes.
pub const CASTING_POTION: EventDef = event_def(
    90000190,
    "Script.ItemSpecific.S90000190",
    EventKind::Npc,
    casting_potion,
);

fn casting_potion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| CAST_SPEED.is_active(pc, now()))? {
            return ctx.say_t(
                0,
                "A cast-speed effect is already active.$RYou can't use another until it ends.",
                "",
            );
        }
        ctx.take_item(29010300, 1)?;
        ctx.give_cast_speed_boost(29010300, 10, 60)
    })
}

// ---- Monster search ---------------------------------------------------------------------------------------------

async fn mob_search(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.open_mob_search()
}

/// Monster Search (90000483), item 16016300: opens the monster search window of the current map.
pub const MONSTER_SEARCH: EventDef = base_event!(90000483, "Script.ItemSpecific.S90000483", Npc, mob_search(16016300));
/// Boss Monster Search (90000484), item 16016350: opens the monster search window for the boss search.
pub const BOSS_MONSTER_SEARCH: EventDef =
    base_event!(90000484, "Script.ItemSpecific.S90000484", Npc, mob_search(16016350));

// ---- Monster Stamp Collection Book ------------------------------------------------------------------------------

/// UI kind of the stamp window.
const UI_STAMP: u32 = 20;

/// Monster Stamp Collection Book (10029387): opens the stamp window.
pub const MONSTER_STAMP_BOOK: EventDef = event_def(
    10029387,
    "Script.M魔物印章收集冊.S10029387",
    EventKind::Npc,
    monster_stamp_book,
);

fn monster_stamp_book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.show_ui(UI_STAMP) })
}

// ---- Monster Surprise Box ---------------------------------------------------------------------------------------

const SURPRISE_BOX: u32 = 10087300;

/// Bosses with a non-zero HP and an English name.
const SURPRISE_BOSSES: [u32; 9] = [
    14110004, 14120000, 14140000, 14170000, 14170501, 14310006, 10340302, 10341500, 10680004,
];

/// Monster Surprise Box (90000389), item 10087300: outside towns and no-spawn zones, summons one random boss at the
/// PC's cell.
pub const MONSTER_SURPRISE_BOX: EventDef =
    event_def(90000389, "Script.S90000389", EventKind::Item, monster_surprise_box);

fn monster_surprise_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some((map, x, y, blocked)) = ctx.with(|w, h| {
            let p = w.pc(h.pc).ok()?;
            let info = w.maps.get(&p.map_id)?.info;
            let (x, y) = (pos_x16to8(p.x, info.width), pos_y16to8(p.y, info.height));
            Some((p.map_id, x, y, info.is_in_no_spawn_zone(x, y)))
        })?
        else {
            return Ok(());
        };
        if ctx.check_map_flag(map, MapFlags::HEALING)? || blocked {
            return ctx.say_t(
                131,
                "This item cannot be used$Rinside towns or safe zones.",
                "Monster Surprise Box",
            );
        }
        if ctx.count_item(SURPRISE_BOX)? <= 0 {
            return Ok(());
        }
        ctx.take_item(SURPRISE_BOX, 1)?;
        let i = ctx.random(0, SURPRISE_BOSSES.len() as i32 - 1)?;
        let boss = SURPRISE_BOSSES[usize::try_from(i).unwrap_or(0).min(SURPRISE_BOSSES.len() - 1)];
        ctx.show_effect(5019)?;
        ctx.wait(1000)?;
        // a failed spawn ends the event quietly
        let Some(&k) = ctx.spawn_mob(map, x, y, boss, 1, None).unwrap_or_default().first() else {
            return Ok(());
        };
        ctx.with(|w, _| {
            let Some(dead) = w.resolve(k).map(|a| a.actor.max_hp == 0 || a.actor.hp == 0) else {
                return;
            };
            if dead {
                // a mob with no HP would stand there dead
                lumeris_map_core::world::actors::delete_actor(w, k);
            } else {
                // the appear packet has only the mob id; this update sends the name to nearby clients
                lumeris_map_core::world::broadcast::broadcast(w, EventType::CharInfoUpdate, None, k, true);
            }
        })
    })
}

// ---- Name Plate -------------------------------------------------------------------------------------------------

const NAME_PLATE: u32 = 10037400;

/// Blank Name Plate (90000023), item 10037400: renames the summoned partner.
pub const PARTNER_NAME_PLATE: EventDef =
    event_def(90000023, "Script.PartnerNamePlate", EventKind::Item, partner_name_plate);

/// The PC's summoned partner, if it is still on the map.
fn summoned_partner(w: &mut World, pc: ActorKey) -> Option<ActorKey> {
    let k = w.pc(pc).ok()?.partner?;
    w.resolve(k)?.actor.as_partner().map(|_| k)
}

/// Trims, drops control characters and keeps at most 16 characters; `None` when nothing is left.
fn sanitize_name(s: &str) -> Option<String> {
    let clean: String = s.replace('\0', "").trim().chars().filter(|c| !c.is_control()).collect();
    let clean = clean.trim();
    (!clean.is_empty()).then(|| clean.chars().take(16).collect())
}

fn partner_name_plate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.sid().is_none() {
            return Ok(());
        }
        if ctx.with(|w, h| summoned_partner(w, h.pc))?.is_none() {
            return ctx.system_text("Summon your partner first before using the Name Plate.");
        }
        // input type 4: the pet-rename box
        let input = ctx.input_box("Enter your partner's new name:", 4).await?;
        let Some(name) = sanitize_name(&input) else {
            return ctx.system_text("Invalid name. Partner was not renamed.");
        };
        // security: the partner is looked up again after the input wait, since it can be recalled meanwhile
        let Some(k) = ctx.with(|w, h| summoned_partner(w, h.pc))? else {
            return Ok(());
        };
        // security: the plate is taken before the rename and the take fails without one, so dropping it during the
        // input wait gives no free rename
        ctx.take_item(NAME_PLATE, 1)?;
        let shown = name.clone();
        ctx.with(move |w, _| {
            if let Some(p) = w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()) {
                p.name = name;
            }
        })?;
        ctx.save_partner()?;
        ctx.with(move |w, _| lumeris_map_core::world::visibility::on_actor_visibility_change(w, k))?;
        ctx.system_text(&format!("Your partner is now named \"{shown}\"."))
    })
}

// ---- Net Cafe Treasure Box --------------------------------------------------------------------------------------

const BLANK_IRIS: u32 = 10067300;
const BLANK_IRIS_UC: u32 = 10067302;
const BLANK_IRIS_R: u32 = 10067303;
const BLANK_IRIS_SR: u32 = 10067304;
const BLANK_IRIS_NC: u32 = 10067330;
const WORM: u32 = 10120300;
const FLY: u32 = 10120400;
/// Worn Coin, exchanged at the Coin Collector (11001081).
const OLD_COIN: u32 = 10009551;
const GOLDEN_BOOST: u32 = 10049501;
const GOLDEN_BOOST_LIGHT: u32 = 10049552;
const GOLDEN_BOOST_DARK: u32 = 10049553;
const GOLDEN_BOOST_REINCARNATION: u32 = 10089501;

const NC_BOX1: u32 = 10022151;
const NC_SP_BOX1: u32 = 10022152;
const NC_SP_BOX2: u32 = 10022153;
const NC_SP_BOX3: u32 = 10022154;
const NC_SP_BOX4: u32 = 10022155;
const NC_LUCKY_BOX1: u32 = 10022156;

/// Net Cafe Treasure Box (90000800): opens the first Net Cafe box the PC holds, one per use.
pub const NET_CAFE_TREASURE_BOX: EventDef =
    event_def(90000800, "Script.S90000800", EventKind::Npc, net_cafe_treasure_box);

fn net_cafe_treasure_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let mut held = None;
        for b in [NC_BOX1, NC_SP_BOX1, NC_SP_BOX2, NC_SP_BOX3, NC_SP_BOX4, NC_LUCKY_BOX1] {
            if ctx.count_item(b)? > 0 {
                held = Some(b);
                break;
            }
        }
        let Some(b) = held else { return Ok(()) };
        let rewards = match b {
            NC_BOX1 => vec![nc_box1(ctx)?],
            NC_SP_BOX1 => vec![nc_sp_box(ctx, 1)?],
            NC_SP_BOX2 => vec![nc_sp_box(ctx, 2)?],
            NC_SP_BOX3 => vec![nc_sp_box(ctx, 3)?],
            NC_SP_BOX4 => nc_sp_box4(ctx)?,
            _ => vec![(BLANK_IRIS_NC, 1)],
        };
        // security: box and rewards change hands in one step; a full bag keeps the box
        ctx.exchange(&[(b, 1)], &rewards)?;
        Ok(())
    })
}

/// Box1: a 0..=100 roll over bait and blank iris cards.
fn nc_box1(ctx: &mut ScriptCtx) -> Result<(u32, u16), ScriptError> {
    let roll = ctx.random(0, 100)?;
    let id = if roll < 22 {
        FLY
    } else if roll < 44 {
        WORM
    } else if roll < 64 {
        BLANK_IRIS
    } else if roll < 74 {
        BLANK_IRIS_UC
    } else if roll < 96 {
        BLANK_IRIS
    } else if roll < 99 {
        BLANK_IRIS_R
    } else if ctx.random(0, 2)? == 0 {
        BLANK_IRIS_NC
    } else {
        BLANK_IRIS_SR
    };
    Ok((id, 1))
}

/// SP Box 1/2/3: the golden booster chance grows with the tier (20/30/40); a higher tier gives more Old Coins.
fn nc_sp_box(ctx: &mut ScriptCtx, tier: u16) -> Result<(u32, u16), ScriptError> {
    let roll = ctx.random(0, 100)?;
    let golden = 10 + i32::from(tier) * 10;
    Ok(if roll < golden {
        let id = match ctx.random(0, 3)? {
            0 => GOLDEN_BOOST,
            1 => GOLDEN_BOOST_LIGHT,
            _ => GOLDEN_BOOST_DARK,
        };
        (id, 1)
    } else if roll < golden + 25 {
        (BLANK_IRIS_NC, 1)
    } else {
        (OLD_COIN, tier)
    })
}

/// SP Box 4: blank iris NC cards, sometimes a golden boost reincarnation stone too.
fn nc_sp_box4(ctx: &mut ScriptCtx) -> Result<Vec<(u32, u16)>, ScriptError> {
    let n = 1 + ctx.random(0, 3)?;
    let mut out = vec![(BLANK_IRIS_NC, n as u16)];
    if ctx.random(0, 100)? < 30 {
        out.push((GOLDEN_BOOST_REINCARNATION, 1));
    }
    Ok(out)
}

// ---- Overflowing Box --------------------------------------------------------------------------------------------

const OVERFLOWING_BOX_ITEM: u32 = 20050544;

/// Overflowing BOX (90000717), item 20050544: trades the box for five of one chosen Surging 3-pack.
pub const OVERFLOWING_BOX: EventDef = event_def(
    90000717,
    "Script.ItemSpecific.S90000717_OverflowingBox",
    EventKind::Npc,
    overflowing_box,
);

fn overflowing_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(OVERFLOWING_BOX_ITEM)? <= 0 {
            return Ok(());
        }
        let choice = ctx
            .select_cancel(
                "みなぎるBOX",
                "Choose one to receive",
                true,
                &[
                    "Surging Magic Power (3-pack) x5",
                    "Surging Vitality (3-pack) x5",
                    "Surging Spirit (3-pack) x5",
                ],
            )
            .await?;
        let reward = match choice {
            1 => 16002301,
            2 => 16002201,
            3 => 16002401,
            _ => return Ok(()),
        };
        // security: the box is checked again after the menu, and box and reward change hands in one step
        ctx.exchange(&[(OVERFLOWING_BOX_ITEM, 1)], &[(reward, 5)])?;
        Ok(())
    })
}

// ---- Partner exchange items -------------------------------------------------------------------------------------

/// Ride partners, the common tier of the ticket.
const RIDE_POOL: [u32; 8] = [
    10090100, 10090900, 10091600, 10091400, 10126600, 10074750, 10117900, 10119600,
];

/// Heart partners, the rare tier of the ticket.
const HEART_POOL: [u32; 12] = [
    10123900, 10093700, 10126500, 10124000, 10119700, 10118000, 10093300, 10091700, 10091000, 10090000, 10121000,
    10124200,
];

const FUN_PARTNER_POOL: [u32; 31] = [
    10063060, 10063500, 10136800, 10059500, 10084000, 10063100, 10089300, 10058403, 10062900, 10082200, 10087900,
    10086600, 10130200, 10063550, 10058400, 10058401, 10058000, 10058050, 10057800, 10140900, 10078000, 10080400,
    10071100, 10086500, 10088900, 10065600, 10065650, 10058700, 10132600, 10071000, 10071001,
];

/// Partner Exchange Ticket (90002030), item 16002802: one random partner, 20% from the Heart tier.
pub const PARTNER_EXCHANGE_TICKET: EventDef = base_event!(
    90002030,
    "Script.ItemSpecific.S90002030_PartnerExchangeTicket",
    Npc,
    bases::weighted_partner(16002802, &RIDE_POOL, &HEART_POOL, 20)
);
/// Fun Partner BOX (90002031), item 20050599: one random ride partner.
pub const FUN_PARTNER_BOX: EventDef = base_event!(
    90002031,
    "Script.ItemSpecific.S90002031_FunPartnerBox",
    Npc,
    bases::random_partner(20050599, &FUN_PARTNER_POOL)
);

// ---- Partner de Trail -------------------------------------------------------------------------------------------

async fn partner_trail(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.give_partner_trail(item, minutes)
}

/// Partner de Trail (90000401), items 16015000 and 16015003: partner kills give EXP and drops for 60 minutes.
pub const PARTNER_TRAIL_60M: EventDef = event_def(
    90000401,
    "Script.ItemSpecific.S90000401",
    EventKind::Npc,
    partner_trail_60m,
);

fn partner_trail_60m(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = if ctx.count_item(16015000)? > 0 {
            16015000
        } else if ctx.count_item(16015003)? > 0 {
            16015003
        } else {
            16015000
        };
        partner_trail(ctx, item, 60).await
    })
}

/// Partner de Trail (90000400), item 16015001: partner kills give EXP and drops for 30 days.
pub const PARTNER_TRAIL_30D: EventDef = base_event!(
    90000400,
    "Script.ItemSpecific.S90000400",
    Npc,
    partner_trail(16015001, 30 * 24 * 60)
);
/// Partner de Trail (90000788), item 16015002: partner kills give EXP and drops for 3 days, as its client name says.
pub const PARTNER_TRAIL_3D: EventDef = base_event!(
    90000788,
    "Script.ItemSpecific.S90000788",
    Npc,
    partner_trail(16015002, 3 * 24 * 60)
);
/// Partner de Trail (90000824), item 16015004: partner kills give EXP and drops for 10 minutes.
pub const PARTNER_TRAIL_10M: EventDef = base_event!(
    90000824,
    "Script.ItemSpecific.S90000824",
    Npc,
    partner_trail(16015004, 10)
);

// ---- Potent Stone boxes -----------------------------------------------------------------------------------------

/// Base stone per colour (red, blue, yellow, green, black, white); +1, EX and EX SP are fixed offsets.
const STONE_COLOUR_BASE: [u32; 6] = [10088100, 10088200, 10088300, 10088400, 10088500, 10088600];

const EX_SP_STONES: [u32; 6] = [10088151, 10088251, 10088351, 10088451, 10088551, 10088651];

fn pick(ctx: &mut ScriptCtx, pool: &[u32]) -> Result<u32, ScriptError> {
    let i = ctx.random(0, pool.len() as i32 - 1)?;
    Ok(pool[usize::try_from(i).unwrap_or(0).min(pool.len() - 1)])
}

/// Trades `box_item` for `reward`, then plays the sound and shows the line; a full bag keeps the box silently.
fn open_stone_box(ctx: &mut ScriptCtx, box_item: u32, reward: u32, msg: &str, title: &str) -> ScriptResult {
    // security: box and stone change hands in one step
    if !ctx.exchange(&[(box_item, 1)], &[(reward, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(0, msg, title)
}

/// Potent Stone BOX (90000411), item 16015100: one random Potent Stone; tiers base 50%, +1 30%, EX 15%, EX SP 5%.
pub const POTENT_STONE_BOX: EventDef = event_def(
    90000411,
    "Script.ItemSpecific.S90000411_PotentStoneBox",
    EventKind::Npc,
    potent_stone_box,
);

fn potent_stone_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const BOX: u32 = 16015100;
        if ctx.count_item(BOX)? <= 0 {
            return Ok(());
        }
        let colour = pick(ctx, &STONE_COLOUR_BASE)?;
        let t = ctx.random(0, 99)?;
        let offset = if t < 50 {
            0
        } else if t < 80 {
            1
        } else if t < 95 {
            50
        } else {
            51
        };
        open_stone_box(
            ctx,
            BOX,
            colour + offset,
            "A Potent Stone appeared!",
            "Potent Stone BOX",
        )
    })
}

/// EX Potent Stone SP BOX (90000714), item 20050541: one random EX Potent Stone SP.
pub const EX_POTENT_STONE_SP_BOX: EventDef = event_def(
    90000714,
    "Script.ItemSpecific.S90000714_EXPotentStoneSPBox",
    EventKind::Npc,
    ex_potent_stone_sp_box,
);

fn ex_potent_stone_sp_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const BOX: u32 = 20050541;
        if ctx.count_item(BOX)? <= 0 {
            return Ok(());
        }
        let reward = pick(ctx, &EX_SP_STONES)?;
        open_stone_box(
            ctx,
            BOX,
            reward,
            "An EX Potent Stone SP appeared!",
            "EX Potent Stone SP BOX",
        )
    })
}

// ---- Quest point items ------------------------------------------------------------------------------------------

/// Takes `item`, then adds `points` quest points.
fn add_quest_points(ctx: &mut ScriptCtx, item: u32, points: u16) -> ScriptResult {
    // security: the item is taken before the points are added, and the take fails without one
    ctx.take_item(item, 1)?;
    // security: the count stops at 65535 instead of wrapping to 0
    ctx.pc_mut(|pc| pc.set_quest_remaining(pc.quest_remaining().saturating_add(points)))
}

/// Quest Point Addition Pack (90000168), item 10066300: adds 3 quest points and sends the new count.
pub const QUEST_POINT_PACK: EventDef = event_def(90000168, "Script.S90000168", EventKind::Npc, quest_point_pack);

fn quest_point_pack(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        add_quest_points(ctx, 10066300, 3)?;
        ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                lumeris_map_core::quest::quest::send_quest_points(w, sid);
            }
        })
    })
}

/// Quest Point Plus (90000207), items 16000000 and its ~/◎ variants 16000003, 16000004: adds 3 quest points and
/// sends the new count. It is refused while 3 more would pass the maximum (official growth item page: 13 and 14 of
/// 15 cannot use it), so the item is never spent for nothing.
pub const QUEST_POINTS: EventDef = event_def(90000207, "Script.S90000207", EventKind::Npc, quest_points);

fn quest_points(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const ITEMS: [u32; 3] = [16000000, 16000003, 16000004];
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let item = if ITEMS.contains(&used) { used } else { ITEMS[0] };
        let max = lumeris_map_core::config::cfg().quest_points_max;
        if i32::from(ctx.pc_mut(|pc| pc.quest_remaining())?) + 3 > max {
            return ctx.say_t(0, &format!("Cannot be used while remaining quest attempts are {} or more.", max - 2), "");
        }
        add_quest_points(ctx, item, 3)?;
        ctx.with(|w, h| {
            if let Some(sid) = h.sid {
                lumeris_map_core::quest::quest::send_quest_points(w, sid);
            }
        })
    })
}

// ---- Skill Card boxes -------------------------------------------------------------------------------------------

/// Skill Card BOX: Pine (90000229), item 16004400: 10 random skill scrolls.
pub const SKILL_CARD_BOX_PINE: EventDef = base_event!(
    90000229,
    "Script.ItemSpecific.S90000229",
    Npc,
    bases::skill_card_box(16004400, 10)
);
/// Skill Card BOX: Plum (90000238), item 16004401: 5 random skill scrolls.
pub const SKILL_CARD_BOX_PLUM: EventDef = base_event!(
    90000238,
    "Script.ItemSpecific.S90000238",
    Npc,
    bases::skill_card_box(16004401, 5)
);

pub static EVENTS: &[EventDef] = &[
    EXP_VOUCHER,
    EXP_VOUCHER_1H,
    EXP_VOUCHER_2H,
    EXP_VOUCHER_DEBUG,
    EXP_POINT_15X,
    DROP_RATE_2X,
    EXPERIENCE_300,
    JOB_EXPERIENCE_300,
    SUPER_DROP_PLUS,
    EXP_BOOST_3X,
    EXP_BOOST_4X,
    EXPERIENCE_50_LOW_LEVEL,
    STAMINA_BOOST_M,
    STAMINA_BOOST_L,
    MAGIC_POWER_BOOST_M,
    MAGIC_POWER_BOOST_L,
    ENERGY_BOOST_M,
    ENERGY_BOOST_L,
    PHYSICAL_ENHANCEMENT,
    MAGIC_ENHANCEMENT,
    STAMINA_ENHANCEMENT,
    OVERFLOWING_ENERGY_PLUS,
    EP_DOUBLER_30D,
    EP_DOUBLE_UP_1H,
    DIGNITY_PROOF_30M,
    DIGNITY_PROOF_1H,
    DIGNITY_PROOF_2H,
    DIGNITY_PROOF_EX_3D,
    DIGNITY_PROOF_EX_7D,
    DIGNITY_PROOF_EX_30D,
    DIGNITY_PROOF_EX_90D,
    CASTING_POTION,
    MONSTER_SEARCH,
    BOSS_MONSTER_SEARCH,
    MONSTER_STAMP_BOOK,
    MONSTER_SURPRISE_BOX,
    PARTNER_NAME_PLATE,
    NET_CAFE_TREASURE_BOX,
    OVERFLOWING_BOX,
    PARTNER_EXCHANGE_TICKET,
    FUN_PARTNER_BOX,
    PARTNER_TRAIL_60M,
    PARTNER_TRAIL_30D,
    PARTNER_TRAIL_3D,
    PARTNER_TRAIL_10M,
    POTENT_STONE_BOX,
    EX_POTENT_STONE_SP_BOX,
    QUEST_POINT_PACK,
    QUEST_POINTS,
    SKILL_CARD_BOX_PINE,
    SKILL_CARD_BOX_PLUM,
];
