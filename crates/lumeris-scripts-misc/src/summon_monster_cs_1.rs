//! Item events: the Summon Monster scrolls, the crystal, surprise item and surprise recovery boxes, the tent, the
//! capacity, trust and veggie boosts and the utility consumables; and the DEM researchers, the death revival prompt and
//! the furniture events.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorEventType};
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{PcRace, pos_x16to8, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_map_core::timed::boost::{CAPACITY, CAST_SPEED, TRUST, VEGGIE, Window, stat_window};
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::instance::{
    InstanceCreator, create_map_instance, delete_map_instance,
};
use lumeris_scripts::{base_event, bases};

fn pick(ctx: &mut ScriptCtx, pool: &[u32]) -> Result<u32, ScriptError> {
    let i = ctx.random(0, pool.len() as i32 - 1)?;
    Ok(pool[usize::try_from(i).unwrap_or(0).min(pool.len() - 1)])
}

fn is_active(ctx: &mut ScriptCtx, w: Window) -> Result<bool, ScriptError> {
    let now = now();
    ctx.pc_mut(|pc| w.is_active(pc, now))
}

fn is_dem(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.race == PcRace::Dem)
}

// ---- Items: Summon Monster (90000140, 90000141, 90000142) --------------------------------------------------------

/// Lv5-30 field monsters.
const SUMMON_S_POOL: [u32; 10] = [
    10820101, 10830003, 10050000, 10570000, 10410201, 10070000, 10000800, 10140904, 10401000,
    10070900,
];
/// Lv35-65 field monsters.
const SUMMON_M_POOL: [u32; 10] = [
    10310001, 10510001, 10681500, 10340303, 10030100, 10251000, 10030500, 10970907, 10370004,
    10060601,
];
/// Lv75-110 field monsters.
const SUMMON_L_POOL: [u32; 10] = [
    10440300, 10005100, 10431001, 10020201, 10000008, 10060202, 10330007, 10030910, 10270002,
    10062000,
];

/// Summon Monster (S) (90000140), item use (any map): spawns one random Lv5-30 monster at the user.
pub const SUMMON_MONSTER_S: EventDef = base_event!(
    90000140,
    "Script.ItemSpecific.S90000140",
    Item,
    bases::summon_monster(29002100, &SUMMON_S_POOL)
);
/// Summon Monster (M) (90000141), item use (any map): spawns one random Lv35-65 monster at the user.
pub const SUMMON_MONSTER_M: EventDef = base_event!(
    90000141,
    "Script.ItemSpecific.S90000141",
    Item,
    bases::summon_monster(29002101, &SUMMON_M_POOL)
);
/// Summon Monster (L) (90000142), item use (any map): spawns one random Lv75-110 monster at the user.
pub const SUMMON_MONSTER_L: EventDef = base_event!(
    90000142,
    "Script.ItemSpecific.S90000142",
    Item,
    bases::summon_monster(29002102, &SUMMON_L_POOL)
);

// ---- Items: Super Enhanced Crystal Box (90000294) ----------------------------------------------------------------

const CRYSTAL_BOX: u32 = 16005700;
/// Critical, Life, Strength and Magic crystals.
const CRYSTALS: [u32; 4] = [16004500, 16004600, 16004700, 16004800];

/// Super Enhanced Crystal Box (90000294), item use (any map): trades the box for one chosen super crystal.
pub const SUPER_ENHANCED_CRYSTAL_BOX: EventDef = event_def(
    90000294,
    "Script.ItemSpecific.S90000294",
    EventKind::Npc,
    super_enhanced_crystal_box,
);

fn super_enhanced_crystal_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(CRYSTAL_BOX)? <= 0 {
            return Ok(());
        }
        let choice = ctx
            .select(
                "Choose a Super Enhanced Crystal:",
                "Super Enhanced Crystal Box",
                &[
                    "Super Critical Crystal",
                    "Super Life Crystal",
                    "Super Strength Crystal",
                    "Super Magic Crystal",
                    "Cancel",
                ],
            )
            .await?;
        let Some(&crystal) = usize::from(choice)
            .checked_sub(1)
            .and_then(|i| CRYSTALS.get(i))
        else {
            return Ok(());
        };
        // security: the box is taken and the crystal given in one step after the menu; a box dropped meanwhile or a
        // full bag gives nothing
        ctx.exchange(&[(CRYSTAL_BOX, 1)], &[(crystal, 1)])?;
        Ok(())
    })
}

// ---- Items: Surprise Item BOX (90002023) -------------------------------------------------------------------------

const SURPRISE_ITEM_BOX: u32 = 16014200;
/// First prize, 3 %: the surprise effects.
const FIRST_SUPER_RARE: [u32; 3] = [61084500, 61084501, 61084502];
/// First prize, 10 %: earring and socks.
const FIRST_RAREST: [u32; 2] = [50128400, 50011261];
/// First prize, 22 %: tiara, heart, ribbon, hair band.
const FIRST_RARER: [u32; 4] = [50036001, 50051201, 50052050, 50031501];
/// First prize, 65 %: the other surprise gear, the kotatsu and the partner exchange ticket.
const FIRST_COMMON: [u32; 10] = [
    50050501, 50025453, 50050201, 50030751, 50071957, 50128200, 50128100, 50128300, 10169900,
    16002802,
];
/// Prizes of every category.
const COMMON_PRIZES: [u32; 8] = [
    16000302, 10066300, 16002100, 16004301, 16005400, 20050544, 20050545, 20050133,
];
const CATEGORY_EQUIPMENT: [u32; 3] = [16001300, 10118200, 20050540];
const CATEGORY_IRIS: [u32; 3] = [10087100, 16001500, 10088151];
const CATEGORY_UTILITY: [u32; 2] = [10087300, 20050542];

/// Surprise Item BOX (90002023), item use (any map): trades the box for a random prize of the chosen category.
pub const SURPRISE_ITEM_BOX_EVENT: EventDef = event_def(
    90002023,
    "Script.ItemSpecific.S90002023_SurpriseItemBox",
    EventKind::Npc,
    surprise_item_box,
);

/// A first prize: the tier first (3 / 10 / 22 / 65 %), then an item of the tier.
fn roll_first_prize(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    let t = ctx.random(0, 99)?;
    let tier: &[u32] = if t < 3 {
        &FIRST_SUPER_RARE
    } else if t < 13 {
        &FIRST_RAREST
    } else if t < 35 {
        &FIRST_RARER
    } else {
        &FIRST_COMMON
    };
    pick(ctx, tier)
}

fn surprise_item_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(SURPRISE_ITEM_BOX)? <= 0 {
            return Ok(());
        }
        let cat = ctx
            .select(
                "Surprise Item BOX",
                "Choose a category",
                &[
                    "Equipment Enhancement",
                    "Iris / Latent Enhancement",
                    "Utility Items",
                ],
            )
            .await?;
        let category: &[u32] = match cat {
            1 => &CATEGORY_EQUIPMENT,
            2 => &CATEGORY_IRIS,
            3 => &CATEGORY_UTILITY,
            _ => return Ok(()),
        };
        // 5 % first prize, 35 % category prize, 60 % common prize
        let roll = ctx.random(0, 99)?;
        let reward = if roll < 5 {
            roll_first_prize(ctx)?
        } else if roll < 40 {
            pick(ctx, category)?
        } else {
            pick(ctx, &COMMON_PRIZES)?
        };
        // security: the box is taken and the prize given in one step after the menu; a box dropped meanwhile or a full
        // bag gives nothing
        ctx.exchange(&[(SURPRISE_ITEM_BOX, 1)], &[(reward, 1)])?;
        Ok(())
    })
}

// ---- Items: Surprise Recovery BOX (90000718) ---------------------------------------------------------------------

const SURPRISE_RECOVERY_BOX: u32 = 20050545;

/// Surprise Recovery BOX (90000718), item use (any map): trades the box for five HP, MP or SP recoveries.
pub const SURPRISE_RECOVERY_BOX_EVENT: EventDef = event_def(
    90000718,
    "Script.ItemSpecific.S90000718_SurpriseRecoveryBox",
    EventKind::Npc,
    surprise_recovery_box,
);

fn surprise_recovery_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(SURPRISE_RECOVERY_BOX)? <= 0 {
            return Ok(());
        }
        let choice = ctx
            .select_cancel(
                "Surprise Recovery BOX",
                "Choose one to receive",
                true,
                &[
                    "Surprise HP Recovery x5",
                    "Surprise MP Recovery x5",
                    "Surprise SP Recovery x5",
                ],
            )
            .await?;
        let reward = match choice {
            1 => 10087502,
            2 => 10087501,
            3 => 10087500,
            _ => return Ok(()),
        };
        // security: the box is taken and the recoveries given in one step after the menu; a box dropped meanwhile or
        // a full bag gives nothing
        ctx.exchange(&[(SURPRISE_RECOVERY_BOX, 1)], &[(reward, 5)])?;
        Ok(())
    })
}

// ---- Tent (0xF0001233) -------------------------------------------------------------------------------------------

/// Map template of the tent interior.
const TENT_TEMPLATE: u32 = 40000000;
/// A tent map holding this many actors takes no one else.
const TENT_CAPACITY: usize = 5;

/// Hit count of each placed tent; counts of packed tents are dropped on the next hit of any tent.
static TENT_HITS: LazyLock<Mutex<HashMap<ActorKey, u32>>> = LazyLock::new(Default::default);

/// Tent (0xF0001233), a placed tent (any map): entering; its caster also packs it up. Each placed tent runs a clone
/// of this event with its own hit count.
pub const TENT: EventDef = event_def(0xF0001233, "Script.帐篷", EventKind::Npc, tent);

/// The tent actor running this event: (tent, caster's PC if online, caster's name).
fn find_tent(
    ctx: &mut ScriptCtx,
) -> Result<Option<(ActorKey, Option<ActorKey>, String)>, ScriptError> {
    ctx.with(|w, h| {
        let (tent, caster) = w.actors.values().find_map(|a| match &a.actor {
            Actor::Event(e) if e.event_id == h.event_id && e.event_type == ActorEventType::Tent => {
                Some((a.rt.key, e.caster))
            }
            _ => None,
        })?;
        let owner = w.pc_by_char.get(&caster).copied();
        let name = owner
            .and_then(|k| w.pc(k).ok())
            .map(|p| p.name.clone())
            .unwrap_or_default();
        Some((tent, owner, name))
    })
}

fn tent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some((tent, owner, name)) = find_tent(ctx)? else {
            return Ok(());
        };
        let hits = {
            let mut m = TENT_HITS.lock().unwrap_or_else(|e| e.into_inner());
            *m.entry(tent).or_default()
        };
        let title = format!("{name}'s Tent Hit : {hits}");
        let is_caster = owner == Some(ctx.pc());
        let r = if is_caster {
            ctx.select(&title, "", &["Enter Tent", "Pack Up Tent", "Do Nothing"])
                .await?
        } else {
            ctx.select(&title, "", &["Enter Tent", "Do Nothing"])
                .await?
        };
        // security: the tent is looked up again after the menu; a tent packed up meanwhile does nothing
        let Some((_, owner, _)) = find_tent(ctx)?.filter(|t| t.0 == tent) else {
            return Ok(());
        };
        match r {
            1 if !enter_tent(ctx, tent, owner)? => return Ok(()),
            2 if is_caster => pack_up_tent(ctx, tent)?,
            _ => {}
        }
        let live = ctx.with(|w, _| {
            let m = TENT_HITS.lock().unwrap_or_else(|e| e.into_inner());
            m.keys()
                .copied()
                .filter(|&k| w.resolve(k).is_some())
                .collect::<Vec<_>>()
        })?;
        let mut m = TENT_HITS.lock().unwrap_or_else(|e| e.into_inner());
        m.retain(|k, _| live.contains(k));
        if live.contains(&tent) {
            *m.entry(tent).or_default() += 1;
        }
        Ok(())
    })
}

/// Creates the tent map on first entry (the caster is its creator, the exit is the PC's cell) and warps the PC
/// inside; false when the tent is full or its map is missing.
fn enter_tent(
    ctx: &mut ScriptCtx,
    tent: ActorKey,
    owner: Option<ActorKey>,
) -> Result<bool, ScriptError> {
    let map = ctx.with(|w, h| {
        let Ok(Actor::Event(e)) = w.actor_mut(tent) else {
            return None;
        };
        let mut id = e.tent_map_id;
        if id == 0 {
            let p = w.pc(h.pc).ok()?;
            let info = w.maps.get(&p.map_id)?.info;
            let (map, x, y) = (
                p.map_id,
                pos_x16to8(p.x, info.width),
                pos_y16to8(p.y, info.height),
            );
            id = create_map_instance(
                w,
                InstanceCreator::Pc(owner?),
                TENT_TEMPLATE,
                map,
                x,
                y,
                false,
                999,
                false,
            );
            if let Ok(Actor::Event(e)) = w.actor_mut(tent) {
                e.tent_map_id = id;
            }
        }
        w.maps.get(&id).map(|m| (id, m.actors_by_id.len()))
    })?;
    let Some((id, actors)) = map else {
        return Ok(false);
    };
    if actors >= TENT_CAPACITY {
        ctx.say(0, "The tent is full.")?;
        return Ok(false);
    }
    ctx.pc_mut(|pc| {
        pc.battle_status = 0;
        pc.set_speed(200);
    })?;
    ctx.warp(id, 3, 3)?;
    Ok(true)
}

/// Removes the tent, its event clone and its map; only while the PC has a tent out.
fn pack_up_tent(ctx: &mut ScriptCtx, tent: ActorKey) -> ScriptResult {
    ctx.with(|w, h| {
        if !w.pc(h.pc).is_ok_and(|p| p.tent_actor.is_some()) {
            return;
        }
        let map_id = match w.actor_mut(tent) {
            Ok(Actor::Event(e)) => std::mem::take(&mut e.tent_map_id),
            _ => 0,
        };
        delete_actor(w, tent);
        w.script.registry.remove_dynamic(h.event_id);
        delete_map_instance(w, map_id);
        if let Ok(pc) = w.pc_mut(h.pc) {
            pc.tent_actor = None;
        }
        drop_actor(w, tent);
    })
}

// ---- Items: Tiny's Secret Storage Technique (90000225, 90000227, 90000303, 90000379, 90000409) --------------------

const CAPACITY_BUSY: &str =
    "A capacity boost is already active. You can't use another until it ends.";

/// One capacity boost at a time: takes `item` (or `alt` when `item` is missing), then raises weight and capacity by
/// `rate` percent for `minutes`.
async fn tiny_storage(
    ctx: &mut ScriptCtx,
    item: u32,
    alt: u32,
    rate: u32,
    minutes: u32,
) -> ScriptResult {
    if is_active(ctx, CAPACITY)? {
        return ctx.say_t(0, CAPACITY_BUSY, "");
    }
    let item = if alt != 0 && ctx.count_item(item)? <= 0 {
        alt
    } else {
        item
    };
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_capacity_boost(item, rate, minutes)
}

/// Tiny's Secret Storage Technique (90000225), item use (any map): +50 % weight and capacity for 180 minutes.
pub const TINY_STORAGE: EventDef = base_event!(
    90000225,
    "Script.ItemSpecific.S90000225",
    Npc,
    tiny_storage(16001100, 16001108, 50, 180)
);
/// Tiny's Secret Storage Technique (30 Days) (90000227), item use (any map): +50 % weight and capacity for 30 days.
pub const TINY_STORAGE_30_DAYS: EventDef = base_event!(
    90000227,
    "Script.ItemSpecific.S90000227",
    Npc,
    tiny_storage(16001102, 0, 50, 30 * 24 * 60)
);
/// Tiny's Secret Storage Technique 1H (90000303), item use (any map): +50 % weight and capacity for 60 minutes.
pub const TINY_STORAGE_1H: EventDef = base_event!(
    90000303,
    "Script.ItemSpecific.S90000303",
    Npc,
    tiny_storage(16001103, 0, 50, 60)
);
/// Tiny's Super Secret Storage Technique (90000379), item use (any map): +100 % weight and capacity for 180 minutes.
pub const TINY_SUPER_STORAGE: EventDef = base_event!(
    90000379,
    "Script.ItemSpecific.S90000379",
    Npc,
    tiny_storage(16001104, 16001110, 100, 180)
);
/// Tiny's Secret Storage Technique (Beginner) (90000409), item use (any map): +50 % weight and capacity for 180
/// minutes.
pub const TINY_STORAGE_BEGINNER: EventDef = base_event!(
    90000409,
    "Script.ItemSpecific.S90000409",
    Npc,
    tiny_storage(16001106, 0, 50, 180)
);

// ---- Items: Trust Booster (90000772, 90000712) -------------------------------------------------------------------

const TRUST_BUSY: &str =
    "A [PARTNER TRUST UP] effect is already active. You can't use another until it ends.";

/// One partner trust boost at a time: takes `item`, then multiplies partner trust gain by `mult` / 100 for `minutes`.
async fn trust_booster(ctx: &mut ScriptCtx, item: u32, mult: u32, minutes: u32) -> ScriptResult {
    if is_active(ctx, TRUST)? {
        return ctx.say_t(0, TRUST_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_trust_boost(item, mult, minutes)
}

/// Trust Booster (Beginner) (90000772), item use (any map): partner trust x1.5 for 7 days.
pub const TRUST_BOOSTER_BEGINNER: EventDef = base_event!(
    90000772,
    "Script.ItemSpecific.S90000772",
    Npc,
    trust_booster(16019501, 150, 7 * 24 * 60)
);
/// Trust Super Increaseal 1H (90000712), item use (any map): partner trust x10 for 60 minutes.
pub const TRUST_SUPER_1H: EventDef = base_event!(
    90000712,
    "Script.ItemSpecific.S90000712",
    Npc,
    trust_booster(16019601, 1000, 60)
);

// ---- Items: Utility consumables ----------------------------------------------------------------------------------

const DEM_BLOCK: &str = "This item cannot be used by the DEM race.";
const STAT_BUSY: &str =
    "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// Status point reset; refused to DEM.
async fn status_oblivion(ctx: &mut ScriptCtx) -> ScriptResult {
    if is_dem(ctx)? {
        return ctx.say_t(0, DEM_BLOCK, "");
    }
    ctx.reset_status_point()?;
    ctx.say_t(0, "Your status points have been reset.", "")
}

/// Forgets the skills of all three trees; refused to DEM.
async fn skill_oblivion(ctx: &mut ScriptCtx) -> ScriptResult {
    if is_dem(ctx)? {
        return ctx.say_t(0, DEM_BLOCK, "");
    }
    ctx.reset_skill(1)?;
    ctx.reset_skill(2)?;
    ctx.reset_skill(3)?;
    ctx.say_t(0, "All learned skills have been forgotten.", "")
}

/// Takes `item` and adds 3 remaining quest points.
async fn quest_point_plus(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    // security: the item is taken before the quest points are added, and the take fails without it
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.set_quest_remaining(pc.quest_remaining().wrapping_add(3)))?;
    ctx.say_t(0, "Remaining quest count increased by 3.", "")
}

/// One boost per stat window at a time: takes `item`, then starts its stat boost for `minutes`; the deltas come from the item row.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if is_active(ctx, stat_window(item))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, minutes)
}

/// Status Oblivion Drink (7 Hour) (90000301), item use (any map): resets the status points.
pub const STATUS_OBLIVION_7H: EventDef = base_event!(
    90000301,
    "Script.ItemSpecific.S90000301",
    Npc,
    status_oblivion()
);
/// Status Forget Unlimited Drink 1H (90000495), item use (any map): resets the status points.
pub const STATUS_FORGET_1H: EventDef = base_event!(
    90000495,
    "Script.ItemSpecific.S90000495",
    Npc,
    status_oblivion()
);
/// Skill Oblivion Drink (7 Hour) (90000302), item use (any map): forgets all learned skills.
pub const SKILL_OBLIVION_7H: EventDef = base_event!(
    90000302,
    "Script.ItemSpecific.S90000302",
    Npc,
    skill_oblivion()
);
/// Skill Forget Unlimited Drink 1H (90000496), item use (any map): forgets all learned skills.
pub const SKILL_FORGET_1H: EventDef = base_event!(
    90000496,
    "Script.ItemSpecific.S90000496",
    Npc,
    skill_oblivion()
);

/// Skill Point +1 (90000755), item use (any map): trades the item for one first-job skill point; refused to DEM.
pub const SKILL_POINT_PLUS: EventDef = event_def(
    90000755,
    "Script.ItemSpecific.S90000755",
    EventKind::Npc,
    skill_point_plus,
);

fn skill_point_plus(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_dem(ctx)? {
            return ctx.say_t(0, DEM_BLOCK, "");
        }
        ctx.take_item(16015402, 1)?;
        ctx.skill_point_bonus(0, 1)?;
        ctx.say_t(0, "Gained +1 skill point.", "")
    })
}

/// Quest Point Plus (90000082), item use (any map): +3 remaining quest points.
pub const QUEST_POINT_PLUS: EventDef = base_event!(
    90000082,
    "Script.ItemSpecific.S90000082",
    Npc,
    quest_point_plus(10059800)
);
/// Quest Point Plus (90000156), item use (any map): +3 remaining quest points.
pub const QUEST_POINT_PLUS_2: EventDef = base_event!(
    90000156,
    "Script.ItemSpecific.S90000156",
    Npc,
    quest_point_plus(10064800)
);
/// Power Scroll (Decent) (90000472), item use (any map): STR+5 VIT+6 for 15 minutes.
pub const POWER_SCROLL: EventDef = base_event!(
    90000472,
    "Script.ItemSpecific.S90000472",
    Npc,
    stat_boost(10117500, 15)
);
/// Magic Scroll (Decent) (90000473), item use (any map): MAG+6 INT+5 for 15 minutes.
pub const MAGIC_SCROLL: EventDef = base_event!(
    90000473,
    "Script.ItemSpecific.S90000473",
    Npc,
    stat_boost(10117600, 15)
);
/// Speed Scroll (Decent) (90000474), item use (any map): DEX+5 AGI+5 for 15 minutes.
pub const SPEED_SCROLL: EventDef = base_event!(
    90000474,
    "Script.ItemSpecific.S90000474",
    Npc,
    stat_boost(10117700, 15)
);
/// Physical Book: Beginner (90000239), item use (any map): STR+2 VIT+3 for 30 minutes.
pub const PHYSICAL_BOOK_BEGINNER: EventDef = base_event!(
    90000239,
    "Script.ItemSpecific.S90000239",
    Npc,
    stat_boost(16001800, 30)
);
/// Physical Book: Intermediate (90000241), item use (any map): STR+5 VIT+6 for 30 minutes.
pub const PHYSICAL_BOOK_INTERMEDIATE: EventDef = base_event!(
    90000241,
    "Script.ItemSpecific.S90000241",
    Npc,
    stat_boost(16001802, 30)
);
/// Magical Book: Beginner (90000245), item use (any map): MAG+3 INT+2 for 30 minutes.
pub const MAGICAL_BOOK_BEGINNER: EventDef = base_event!(
    90000245,
    "Script.ItemSpecific.S90000245",
    Npc,
    stat_boost(16001900, 30)
);
/// Magical Book: Intermediate (90000247), item use (any map): MAG+6 INT+5 for 30 minutes.
pub const MAGICAL_BOOK_INTERMEDIATE: EventDef = base_event!(
    90000247,
    "Script.ItemSpecific.S90000247",
    Npc,
    stat_boost(16001902, 30)
);
/// Vitality Book: Beginner (90000251), item use (any map): DEX+2 AGI+3 for 30 minutes.
pub const VITALITY_BOOK_BEGINNER: EventDef = base_event!(
    90000251,
    "Script.ItemSpecific.S90000251",
    Npc,
    stat_boost(16002000, 30)
);
/// Vitality Book: Intermediate (90000253), item use (any map): DEX+5 AGI+5 for 30 minutes.
pub const VITALITY_BOOK_INTERMEDIATE: EventDef = base_event!(
    90000253,
    "Script.ItemSpecific.S90000253",
    Npc,
    stat_boost(16002002, 30)
);
/// Status Oblivion Drink (30 Days) (90000213), item use (any map): resets the status points.
pub const STATUS_OBLIVION_30D: EventDef = base_event!(
    90000213,
    "Script.ItemSpecific.S90000213",
    Npc,
    status_oblivion()
);
/// Skill Oblivion Drink (30 Days) (90000214), item use (any map): forgets all learned skills.
pub const SKILL_OBLIVION_30D: EventDef = base_event!(
    90000214,
    "Script.ItemSpecific.S90000214",
    Npc,
    skill_oblivion()
);

/// Fast Mouth Potion (30 Days) (90000230), item use (any map): cast speed +30 % for 30 days.
pub const FAST_MOUTH_POTION: EventDef = event_def(
    90000230,
    "Script.ItemSpecific.S90000230",
    EventKind::Npc,
    fast_mouth_potion,
);

fn fast_mouth_potion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_active(ctx, CAST_SPEED)? {
            return ctx.say_t(
                0,
                "A cast-speed effect is already active.$RYou can't use another until it ends.",
                "",
            );
        }
        // security: the take fails without the item, so the boost is never free
        ctx.take_item(16001202, 1)?;
        ctx.give_cast_speed_boost(16001202, 30, 30 * 24 * 60)
    })
}

/// Quest Point +3 (90000384), item use (any map): +3 remaining quest points, refused at 13 or more.
pub const QUEST_POINT_PLUS_3: EventDef = event_def(
    90000384,
    "Script.ItemSpecific.S90000384",
    EventKind::Npc,
    quest_point_plus_3,
);

fn quest_point_plus_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.quest_remaining())? >= 13 {
            return ctx.say_t(
                0,
                "Cannot be used while remaining quest attempts are 13 or more.",
                "",
            );
        }
        // security: the item is taken before the quest points are added, and the take fails without it
        ctx.take_item(16014500, 1)?;
        ctx.pc_mut(|pc| pc.set_quest_remaining(pc.quest_remaining().wrapping_add(3)))?;
        ctx.say_t(0, "Gained 3 remaining quest attempts.", "")
    })
}

// ---- Items: Super Veggie Stick (90000773) ------------------------------------------------------------------------

/// Super Duper Veggie Stick, ∽Super Vegistick and ◎Super Vegistick, checked in this order.
const VEGGIE_STICKS: [u32; 3] = [16004300, 16004302, 16004303];

/// Super Veggie Stick (90000773), item use (any map): partner EXP +50 % for 60 minutes.
pub const SUPER_VEGGIE_STICK: EventDef = event_def(
    90000773,
    "Script.ItemSpecific.S90000773",
    EventKind::Npc,
    super_veggie_stick,
);

fn super_veggie_stick(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if is_active(ctx, VEGGIE)? {
            return ctx.say_t(
                131,
                "ベジブースト効果が継続中です。",
                "A Veggie Boost effect is already active.",
            );
        }
        let mut item = 0;
        for id in VEGGIE_STICKS {
            if ctx.count_item(id)? > 0 {
                item = id;
                break;
            }
        }
        if item == 0 {
            return ctx.say_t(131, "アイテムが見つかりません。", "Item not found.");
        }
        ctx.take_item(item, 1)?;
        ctx.give_veggie_boost(item, 50, 60)
    })
}

// ---- DEM Researchers (18001118-18001124, 18001175-18001180) -------------------------------------------------------

/// DEM Researcher (18001118), Northern Promenade (map 10065000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001118: EventDef =
    bases::dem_researcher(18001118, "Script.DEMResearchers.S18001118");
/// DEM Researcher (18001119), Iron City Upper (map 10063100): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001119: EventDef =
    bases::dem_researcher(18001119, "Script.DEMResearchers.S18001119");
/// DEM Researcher (18001120), Iron City Lower (map 10066000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001120: EventDef =
    bases::dem_researcher(18001120, "Script.DEMResearchers.S18001120");
/// DEM Researcher (18001121), Far East City (map 10057000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001121: EventDef =
    bases::dem_researcher(18001121, "Script.DEMResearchers.S18001121");
/// DEM Researcher (18001122), Morg City (map 10060000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001122: EventDef =
    bases::dem_researcher(18001122, "Script.DEMResearchers.S18001122");
/// DEM Researcher (18001123), Morg City (map 10060000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001123: EventDef =
    bases::dem_researcher(18001123, "Script.DEMResearchers.S18001123");
/// DEM Researcher (18001124), Maimai Island (map 10059000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001124: EventDef =
    bases::dem_researcher(18001124, "Script.DEMResearchers.S18001124");
/// DEM Researcher (18001175), Tonka Sake Shop (map 30010010): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001175: EventDef =
    bases::dem_researcher(18001175, "Script.DEMResearchers.S18001175");
/// DEM Researcher (18001176), Isto Cape (map 10018100): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001176: EventDef =
    bases::dem_researcher(18001176, "Script.DEMResearchers.S18001176");
/// DEM Researcher (18001177), Southrin Cape (map 10046000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001177: EventDef =
    bases::dem_researcher(18001177, "Script.DEMResearchers.S18001177");
/// DEM Researcher (18001178), Northrin Cape (map 10001000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001178: EventDef =
    bases::dem_researcher(18001178, "Script.DEMResearchers.S18001178");
/// DEM Researcher (18001179), Gunkan Island (map 10035000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001179: EventDef =
    bases::dem_researcher(18001179, "Script.DEMResearchers.S18001179");
/// DEM Researcher (18001180), El Ciel Lower (map 11024000): DEM parts customization and chip shop.
pub const DEM_RESEARCHER_18001180: EventDef =
    bases::dem_researcher(18001180, "Script.DEMResearchers.S18001180");

// ---- Death revival (0xF1000000) ----------------------------------------------------------------------------------

/// Death Revival (0xF1000000), started on death when auto-revive triggers (any map): asks, then revives at the
/// stored revive level.
pub const DEATH_REVIVAL: EventDef =
    event_def(0xF1000000, "Script.死亡复活", EventKind::Npc, death_revival);

fn death_revival(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx
            .select("Resurrect?", "", &["Resurrect", "Don't resurrect"])
            .await?
            != 1
        {
            return Ok(());
        }
        // security: only a dead PC revives, and the stored level is used up, so starting the event again (or while
        // alive) gives no extra revive
        let level = ctx.pc_mut(|pc| {
            if !pc.buff.test(BuffFlag::Dead) {
                return 0;
            }
            std::mem::take(&mut pc.t_int["Revive"]) as u8
        })?;
        ctx.revive(level)
    })
}

// ---- Furniture (31000000, 31080000) ------------------------------------------------------------------------------

/// Blank Furniture (31000000), furniture (any map): does nothing.
pub const BLANK_FURNITURE: EventDef = event_def(
    31000000,
    "Script.S31000000",
    EventKind::Npc,
    blank_furniture,
);

fn blank_furniture(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

/// Furniture (31080000), furniture (any map): "Nothing happened."
pub const FURNITURE: EventDef = event_def(31080000, "Script.S31080000", EventKind::Npc, furniture);

fn furniture(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(0, "Nothing happened.", "") })
}

pub static EVENTS: &[EventDef] = &[
    SUMMON_MONSTER_S,
    SUMMON_MONSTER_M,
    SUMMON_MONSTER_L,
    SUPER_ENHANCED_CRYSTAL_BOX,
    SURPRISE_ITEM_BOX_EVENT,
    SURPRISE_RECOVERY_BOX_EVENT,
    TENT,
    TINY_STORAGE,
    TINY_STORAGE_30_DAYS,
    TINY_STORAGE_1H,
    TINY_SUPER_STORAGE,
    TINY_STORAGE_BEGINNER,
    TRUST_BOOSTER_BEGINNER,
    TRUST_SUPER_1H,
    STATUS_OBLIVION_7H,
    STATUS_FORGET_1H,
    SKILL_OBLIVION_7H,
    SKILL_FORGET_1H,
    SKILL_POINT_PLUS,
    QUEST_POINT_PLUS,
    QUEST_POINT_PLUS_2,
    POWER_SCROLL,
    MAGIC_SCROLL,
    SPEED_SCROLL,
    PHYSICAL_BOOK_BEGINNER,
    PHYSICAL_BOOK_INTERMEDIATE,
    MAGICAL_BOOK_BEGINNER,
    MAGICAL_BOOK_INTERMEDIATE,
    VITALITY_BOOK_BEGINNER,
    VITALITY_BOOK_INTERMEDIATE,
    STATUS_OBLIVION_30D,
    SKILL_OBLIVION_30D,
    FAST_MOUTH_POTION,
    QUEST_POINT_PLUS_3,
    SUPER_VEGGIE_STICK,
    DEM_RESEARCHER_18001118,
    DEM_RESEARCHER_18001119,
    DEM_RESEARCHER_18001120,
    DEM_RESEARCHER_18001121,
    DEM_RESEARCHER_18001122,
    DEM_RESEARCHER_18001123,
    DEM_RESEARCHER_18001124,
    DEM_RESEARCHER_18001175,
    DEM_RESEARCHER_18001176,
    DEM_RESEARCHER_18001177,
    DEM_RESEARCHER_18001178,
    DEM_RESEARCHER_18001179,
    DEM_RESEARCHER_18001180,
    DEATH_REVIVAL,
    BLANK_FURNITURE,
    FURNITURE,
];
