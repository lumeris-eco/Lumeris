//! Flying garden helm and rope, and item events: the Aquatic Life Encyclopedia, the Beginner Box, the Black Grail,
//! the Nekomata outfits and the DEM status chip boxes.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorEventType};
use lumeris_db::econ::garden::FGardenSlot;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{FGarden, Knights, Neko_09};
use lumeris_scripts::{base_event, bases};

// ---- Flying garden: Helm (12001110) ------------------------------------------------------------------------------

const HELM_NPC: u32 = 12001111;
const MORGAN_CHARCOAL: u32 = 10016700;
const IRON_PLATE: u32 = 10038616;
/// A garden with this sail flies without fuel.
const FREE_SAIL: u32 = 30060000;
/// Gardener (Gardening) skill: doubles the fuel tank.
const GARDENER_SKILL: u32 = 2089;
const FUEL_PER_FLIGHT: u32 = 5;
// input box kinds
const INPUT_BANK: i32 = 2;
const INPUT_PET_RENAME: i32 = 4;
const UI_FG_EQUIP: u32 = 21;

/// The six fixed destinations: course line, map and tile.
const DESTINATIONS: [(&str, u32, u8, u8); 6] = [
    ("Setting course for Acropolis!!$R;", 10023000, 182, 170),
    ("Setting course for East Cape!!$R;", 10018100, 217, 94),
    ("Setting course for Battleship Island!!$R;", 10035000, 100, 206),
    ("Setting course for South Cape!!$R;", 10046000, 210, 198),
    ("Setting course for North Cape!!$R;", 10001000, 103, 37),
    ("Setting course for Tonka!!$R;", 10062000, 193, 43),
];

/// Flying Garden Helm (12001110), flying garden (map 70000000): take-off, refuelling, modification, disembarking,
/// sign and storage.
pub const HELM: EventDef = event_def(12001110, "Script.飛空庭輪舵", EventKind::Npc, helm);

fn helm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let me = ctx.pc();
        let owner = ctx.fgarden_owner()?;
        if owner != Some(me) {
            match ctx.select("What would you like to do?", "", &["Disembark from the Flying Garden", "Do Nothing"]).await? {
                1 => disembark(ctx),
                _ => Ok(()),
            }
        } else if sail(ctx)? != 0 {
            let opts = [
                "Take Off",
                "Refuel Morgan Charcoal",
                "Modify the Flying Garden",
                "Disembark from the Flying Garden",
                "Set Entry Restrictions",
                "Put Up a Sign",
                "Open Storage",
                "Do Nothing",
            ];
            match ctx.select("What would you like to do?", "", &opts).await? {
                1 => take_off_menu(ctx).await,
                2 => refuel(ctx).await,
                3 => modify(ctx),
                4 => disembark(ctx),
                6 => put_up_sign(ctx, me).await,
                7 => ctx.open_fgarden_warehouse(),
                _ => Ok(()),
            }
        } else {
            let opts = [
                "Modify the Flying Garden",
                "Disembark from the Flying Garden",
                "Set Entry Restrictions",
                "Put Up a Sign",
                "Open Storage",
                "Do Nothing",
            ];
            match ctx.select("What would you like to do?", "", &opts).await? {
                1 => modify(ctx),
                2 => disembark(ctx),
                4 => put_up_sign(ctx, me).await,
                5 => ctx.open_fgarden_warehouse(),
                _ => Ok(()),
            }
        }
    })
}

/// The sail item of the PC's garden (0 = none).
fn sail(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    ctx.pc_mut(|pc| pc.fgarden.as_ref().map_or(0, |g| g.equipments[FGardenSlot::FlyingSail as usize]))
}

/// The flight burns no fuel: the garden has the free sail, or the PC's No Morg Fuel window runs.
fn free_flight(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    Ok(sail(ctx)? == FREE_SAIL || ctx.is_no_fuel_active()?)
}

fn fuel(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    ctx.pc_mut(|pc| pc.fgarden.as_ref().map_or(0, |g| g.fuel))
}

fn refusal(ctx: &mut ScriptCtx, msg: &str) -> ScriptResult {
    ctx.play_sound(2041, false, 100, 50)?;
    ctx.say_npc_t(0, 131, msg, " ")
}

async fn take_off_menu(ctx: &mut ScriptCtx) -> ScriptResult {
    if fuel(ctx)? < FUEL_PER_FLIGHT && !free_flight(ctx)? {
        return refusal(ctx, "Insufficient Morgan Charcoal...$R;");
    }
    let knights = ctx.pc_mut(|pc| pc.c_mask.clone())?;
    if !knights.test_flag(Knights::JoinedOrder) {
        let opts = [
            "Acropolis",
            "East Cape",
            "Battleship Island",
            "South Cape",
            "North Cape",
            "Tonka City",
            "Do Nothing",
        ];
        let r = ctx.select("Where would you like to go?", "", &opts).await?;
        if let Some(&(msg, map, x, y)) = usize::from(r).checked_sub(1).and_then(|i| DESTINATIONS.get(i)) {
            fly(ctx, msg, map, x, y)?;
        }
        return Ok(());
    }
    let (army, msg, map, x, y) = if knights.test_flag(Knights::JoinedEastArmy) {
        ("Moo Moo Plains", "Setting course for Moo Moo Plains!!$R;", 10056000, 40, 70)
    } else if knights.test_flag(Knights::JoinedWestArmy) {
        ("Mogo City", "Setting course for Mogo City!!$R;", 10060000, 228, 185)
    } else if knights.test_flag(Knights::JoinedSouthArmy) {
        ("Iansaus City", "Setting course for Iansaus City!!$R;", 10063100, 119, 50)
    } else {
        ("Norson City", "Setting course for Norson City!!$R;", 10050000, 74, 143)
    };
    let opts = [
        "Acropolis",
        "East Cape",
        "Battleship Island",
        "South Cape",
        "North Cape",
        "Tonka City",
        army,
        "Do Nothing",
    ];
    match ctx.select("Where would you like to go?", "", &opts).await? {
        7 => fly(ctx, msg, map, x, y),
        r => match usize::from(r).checked_sub(1).and_then(|i| DESTINATIONS.get(i)) {
            Some(&(msg, map, x, y)) => fly(ctx, msg, map, x, y),
            None => Ok(()),
        },
    }
}

/// Announces the course, flies the garden to tile `(x, y)` of `map` and burns the fuel unless the flight is free.
fn fly(ctx: &mut ScriptCtx, msg: &str, map: u32, x: u8, y: u8) -> ScriptResult {
    // security: the owner and the fuel are checked again after the destination menu, so a PC that left its garden
    // meanwhile neither flies nor pays, and a No Morg Fuel window that ran out meanwhile does not count
    let free = free_flight(ctx)?;
    if ctx.fgarden_owner()? != Some(ctx.pc()) || (!free && fuel(ctx)? < FUEL_PER_FLIGHT) {
        return Ok(());
    }
    ctx.play_sound(2426, false, 100, 50)?;
    ctx.say_npc_t(0, 131, msg, " ")?;
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.fg_take_off(map, x, y)?;
    if !free {
        ctx.pc_mut(|pc| {
            if let Some(g) = pc.fgarden.as_mut() {
                g.fuel = g.fuel.saturating_sub(FUEL_PER_FLIGHT);
            }
        })?;
    }
    Ok(())
}

async fn refuel(ctx: &mut ScriptCtx) -> ScriptResult {
    // the tank holds 50 charcoal, 100 with the Gardener skill
    let cap: u32 = if ctx.pc_mut(|pc| pc.skills.contains_key(&GARDENER_SKILL))? { 100 } else { 50 };
    let title = format!("Current Morgan Charcoal: {} / {cap} pcs", fuel(ctx)?);
    if ctx.select(&title, "", &["Refuel Morgan Charcoal", "Do Nothing"]).await? != 1 {
        return Ok(());
    }
    if fuel(ctx)? >= cap {
        return refusal(ctx, "The tank is already full...$R;");
    }
    let text = ctx.input_box("How many to refuel?", INPUT_BANK).await?;
    let count = match text.trim().parse::<u16>() {
        Ok(n) if n != 0 => n,
        _ => return Ok(()),
    };
    if ctx.count_item(MORGAN_CHARCOAL)? < i32::from(count) {
        return refusal(ctx, "Insufficient Morgan Charcoal in inventory...$R;");
    }
    let space = cap.saturating_sub(fuel(ctx)?);
    let accepted = u32::from(count).min(space) as u16;
    // security: the charcoal is taken before the fuel is added, and the take fails without it
    ctx.take_item(MORGAN_CHARCOAL, accepted)?;
    ctx.pc_mut(|pc| {
        if let Some(g) = pc.fgarden.as_mut() {
            g.fuel += u32::from(accepted);
        }
    })?;
    if accepted < count {
        ctx.say_npc(0, 131, &format!("Refueled {accepted} Morgan Charcoal (tank full at {cap})"))
    } else {
        ctx.say_npc(0, 131, &format!("Refueled {accepted} Morgan Charcoal"))
    }
}

/// Charges the modification fee, then opens the garden equipment window.
fn modify(ctx: &mut ScriptCtx) -> ScriptResult {
    if !modify_fee(ctx)? {
        return Ok(());
    }
    ctx.show_ui(UI_FG_EQUIP)
}

/// The garden must be registered at the Tonka Town Hall; the first modification costs 30 Iron Plates and 10,000
/// gold, every later one 5,000 gold. True when paid.
fn modify_fee(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let (registered, done, gold) =
        ctx.pc_mut(|pc| (pc.a_mask.test_flag(FGarden::GardenRegistered), pc.a_mask.test_flag(FGarden::RemodelDone), pc.gold()))?;
    if !registered {
        refusal(ctx, "You must register the Flying Garden at the Tonka Town Hall first...$R;")?;
        return Ok(false);
    }
    if !done {
        if ctx.count_item(IRON_PLATE)? < 30 || gold < 10000 {
            refusal(ctx, "The first modification requires 30 Iron Plates and 10,000 Gold...$R;")?;
            return Ok(false);
        }
        ctx.take_item(IRON_PLATE, 30)?;
        ctx.pc_mut(|pc| {
            pc.set_gold(pc.gold() - 10000);
            pc.a_mask.set_flag(FGarden::RemodelDone, true);
        })?;
        ctx.play_sound(2060, false, 100, 50)?;
        ctx.say_npc_t(0, 131, "Paid 30 Iron Plates and 10,000 Gold for the modification.$R;", " ")?;
        return Ok(true);
    }
    if gold < 5000 {
        refusal(ctx, "Further modifications cost 5,000 Gold...$R;")?;
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() - 5000))?;
    ctx.play_sound(2060, false, 100, 50)?;
    Ok(true)
}

fn disembark(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.npc_motion(HELM_NPC, 612)?;
    ctx.wait(500)?;
    ctx.play_sound(2231, false, 100, 50)?;
    ctx.wait(2000)?;
    ctx.exit_fgarden()
}

async fn put_up_sign(ctx: &mut ScriptCtx, owner: ActorKey) -> ScriptResult {
    let input = ctx.input_box("Please enter the sign content", INPUT_PET_RENAME).await?;
    if input.is_empty() {
        return Ok(());
    }
    ctx.set_rope_title(owner, &input)
}

// ---- Flying garden: Rope (0xF0000100) ----------------------------------------------------------------------------

/// Hit count of each placed rope; counts of stowed ropes are dropped on the next hit of any rope.
static ROPE_HITS: LazyLock<Mutex<HashMap<ActorKey, u32>>> = LazyLock::new(Default::default);

/// Flying Garden Rope (0xF0000100), a placed garden rope (any map): boarding; its caster also stows it, sets the
/// sign and switches gardens. Each placed rope runs a clone of this event with its own hit count.
pub const ROPE: EventDef = event_def(0xF0000100, "Script.飛空庭繩子", EventKind::Npc, rope);

/// The rope actor running this event: (rope, caster's PC if online, caster's name).
fn find_rope(ctx: &mut ScriptCtx) -> Result<Option<(ActorKey, Option<ActorKey>, String)>, ScriptError> {
    ctx.with(|w, h| {
        let (rope, caster) = w.actors.values().find_map(|a| match &a.actor {
            Actor::Event(e) if e.event_id == h.event_id && e.event_type == ActorEventType::Rope => Some((a.rt.key, e.caster)),
            _ => None,
        })?;
        let owner = w.pc_by_char.get(&caster).copied();
        let name = owner.and_then(|k| w.pc(k).ok()).map(|p| p.name.clone()).unwrap_or_default();
        Some((rope, owner, name))
    })
}

fn rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some((rope, owner, name)) = find_rope(ctx)? else { return Ok(()) };
        let hits = {
            let mut m = ROPE_HITS.lock().unwrap_or_else(|e| e.into_inner());
            *m.entry(rope).or_default()
        };
        let title = format!("{name}'s Flying Garden Hit : {hits}");
        let me = ctx.pc();
        if owner == Some(me) {
            let opts = [
                "Board the Flying Garden",
                "Stow the Rope",
                "Set Entry Restrictions",
                "Put Up a Sign",
                "Switch Garden",
                "Do Nothing",
            ];
            let r = ctx.select(&title, "", &opts).await?;
            // security: the rope is looked up again after the menu; a rope stowed meanwhile does nothing
            let Some((_, Some(owner), _)) = find_rope(ctx)?.filter(|f| f.0 == rope) else { return Ok(()) };
            match r {
                1 => ctx.enter_fgarden(owner)?,
                2 => {
                    ctx.return_rope()?;
                    ctx.say_npc_t(0, 0, "Stowed the rope.$R;", "")?;
                }
                4 => {
                    let input = ctx.input_box("Please enter the sign content", INPUT_PET_RENAME).await?;
                    if !input.is_empty() {
                        ctx.set_rope_title(owner, &input)?;
                    }
                }
                5 => {
                    let (gardens, active) = ctx.pc_mut(|pc| (pc.garden_count(), pc.active_garden_no))?;
                    if gardens < 2 {
                        ctx.say_npc_t(0, 0, "You only own one Flying Garden.$R;", "")?;
                    } else {
                        let target = if active == 1 { 2 } else { 1 };
                        ctx.switch_active_garden(target)?;
                        let msg = format!("Switched to Flying Garden #{target}. Use the key again to summon it.$R;");
                        ctx.say_npc_t(0, 0, &msg, "")?;
                    }
                }
                _ => {}
            }
        } else {
            let r = ctx.select(&title, "", &["Board the Flying Garden", "Do Nothing"]).await?;
            // security: the rope is looked up again after the menu; a rope stowed meanwhile does nothing
            let Some((_, Some(owner), _)) = find_rope(ctx)?.filter(|f| f.0 == rope) else { return Ok(()) };
            if r == 1 {
                ctx.enter_fgarden(owner)?;
            }
        }
        let live = ctx.with(|w, _| {
            let m = ROPE_HITS.lock().unwrap_or_else(|e| e.into_inner());
            m.keys().copied().filter(|&k| w.resolve(k).is_some()).collect::<Vec<_>>()
        })?;
        let mut m = ROPE_HITS.lock().unwrap_or_else(|e| e.into_inner());
        m.retain(|k, _| live.contains(k));
        if live.contains(&rope) {
            *m.entry(rope).or_default() += 1;
        }
        Ok(())
    })
}

// ---- Items: Aquatic Life Encyclopedia (90000465) -----------------------------------------------------------------

/// Aquatic Life Encyclopedia (90000465), item use: opens the fish book window.
pub const AQUATIC_LIFE_ENCYCLOPEDIA: EventDef = event_def(
    90000465,
    "Script.ItemSpecific.S90000465_AquaticLifeEncyclopedia",
    EventKind::Npc,
    aquatic_life_encyclopedia,
);

fn aquatic_life_encyclopedia(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_fish_book() })
}

// ---- Items: Beginner Box (90000074) ------------------------------------------------------------------------------

const BEGINNER_BOX_ITEM: u32 = 10020114;

/// Beginner Box (90000074), item use: trades the box for the beginner set, 3,000 gold, potions and the Acropolis pass.
pub const BEGINNER_BOX: EventDef = event_def(90000074, "Script.M初心者箱子.S90000074", EventKind::Npc, beginner_box);

fn beginner_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Although I cannot give you strength...$R", "Girl's voice")?;
        ctx.say_t(0, "But this is a small token I leave for you...$R", "Girl's voice")?;
        ctx.say_t(0, "Hope... it can be of some help to you...$R", "Girl's voice")?;
        // security: the take fails without the box, so an event started without it gives nothing
        ctx.take_item(BEGINNER_BOX_ITEM, 1)?;
        for id in [50073500, 60108900, 50020200, 50020100, 50054100, 60032300] {
            ctx.give_item(id, 1, 0, 0)?;
        }
        ctx.wait(1000)?;
        ctx.play_sound(2040, false, 100, 50)?;
        ctx.say_t(0, "Received the Beginner Set", "")?;
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + 3000))?;
        ctx.give_item(10000103, 100, 0, 0)?;
        ctx.give_item(10000102, 100, 0, 0)?;
        ctx.give_item(10000108, 100, 0, 0)?;
        ctx.give_item(10042801, 1, 0, 0)?;
        ctx.say_t(0, "These should be of some use at the start.....", "Girl's voice")?;
        ctx.say_t(0, "Good luck...", "Girl's voice")?;
        ctx.say_t(0, "The voice faded away", "")
    })
}

// ---- Items: Black Grail (90000159) -------------------------------------------------------------------------------

const GRAIL_FULL: &str = "The chalice is overflowing with soul water.$R;$RIt seems no more soul water$R;can be stored in it.$R;";
const SOUL_WATER_POURED: &str = "Soul water has been poured into the chalice!$R;";

/// Black Grail (90000159), item use: raised at the four Nekomata soul places, it collects one soul shard each.
pub const BLACK_GRAIL: EventDef = event_def(90000159, "Script.黒の聖杯.S90000159", EventKind::Npc, black_grail);

fn shards_full(m: &lumeris_db::actor::MaskVars) -> bool {
    [Neko_09::GotSoulShard1, Neko_09::GotSoulShard2, Neko_09::GotSoulShard3, Neko_09::GotSoulShard4]
        .into_iter()
        .all(|f| m.test_flag(f))
}

fn black_grail(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (mask, name) = ctx.pc_mut(|pc| (pc.c_mask.clone(), pc.name.clone()))?;
        if !mask.test_flag(Neko_09::GotDarkGrail) {
            return Ok(());
        }
        ctx.say_npc_t(0, 0, &format!("{name} $R;raised the chalice high to the sky!$R;"), "")?;
        ctx.show_effect(5019)?;
        ctx.wait(2970)?;
        if shards_full(&mask) {
            ctx.say_npc_t(0, 0, SOUL_WATER_POURED, "")?;
            return ctx.say_npc_t(0, 0, GRAIL_FULL, "");
        }
        let (map, map1, map2) =
            ctx.pc_mut(|pc| (pc.map_id, pc.c_int["NEKO_09_MAPs_01"], pc.c_int["NEKO_09_MAPs_02"]))?;
        let shard = if map == 12058000 && !mask.test_flag(Neko_09::GotSoulShard1) {
            Some(Neko_09::GotSoulShard1)
        } else if map == 10023000 && !mask.test_flag(Neko_09::GotSoulShard2) {
            Some(Neko_09::GotSoulShard2)
        } else if i64::from(map) == i64::from(map1) && !mask.test_flag(Neko_09::GotSoulShard3) {
            Some(Neko_09::GotSoulShard3)
        } else if i64::from(map) == i64::from(map2) && !mask.test_flag(Neko_09::GotSoulShard4) {
            Some(Neko_09::GotSoulShard4)
        } else {
            None
        };
        match shard {
            Some(f) => {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(f, true))?;
                soul_shard(ctx)
            }
            None => ctx.say_npc_t(
                0,
                0,
                "...However, nothing happened!$R;$RIt seems there are no$R;Nekomata souls in this place.$R;",
                "",
            ),
        }
    })
}

/// The pour effect after a new shard, then whether the grail is full.
fn soul_shard(ctx: &mut ScriptCtx) -> ScriptResult {
    let mask = ctx.pc_mut(|pc| pc.c_mask.clone())?;
    ctx.show_effect(4145)?;
    ctx.wait(1485)?;
    ctx.wait(990)?;
    ctx.wait(330)?;
    ctx.say_npc_t(0, 0, SOUL_WATER_POURED, "")?;
    if shards_full(&mask) {
        ctx.say_npc_t(0, 0, GRAIL_FULL, "")
    } else {
        ctx.say_npc_t(0, 0, "It seems more soul water can still be added to the chalice.$R;Let's search other locations!$R;", "")
    }
}

// ---- Items: Nekomata outfits -------------------------------------------------------------------------------------

/// Dresses the worn Nekomata `pet` item in outfit picture `pict`, then takes the outfit item `outfit`.
async fn nekomata_outfit(ctx: &mut ScriptCtx, pet: u32, pict: u32, outfit: u32) -> ScriptResult {
    // security: the outfit is checked before the pet changes, so an event started without it changes nothing
    if ctx.count_item(outfit)? <= 0 {
        return Ok(());
    }
    if pet_show(ctx, pet, pict)? {
        ctx.take_item(outfit, 1)?;
    }
    Ok(())
}

fn pet_show(ctx: &mut ScriptCtx, pet: u32, pict: u32) -> Result<bool, ScriptError> {
    let worn = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Pet).map(|i| (i.id, i.pict_id)))?;
    match worn {
        None => ctx.say(131, "No cat spirit equipped$R;")?,
        Some((id, _)) if id != pet => ctx.say(131, "This cat spirit cannot equip that item$R;")?,
        Some((_, p)) if p != 0 => ctx.say(131, "This cat spirit already has an item equipped$R;")?,
        Some((id, _)) => {
            let name = lumeris_db::gd().items.items.base(id).name.clone();
            ctx.pet_show_replace(pict)?;
            ctx.say_npc_t(0, 0, &format!("{name} has been equipped successfully."), "")?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Nekomata (Apricot) Sailor Outfit (90000339), item use: dresses the Apricot Nekomata.
pub const NEKO_APRICOT_SAILOR: EventDef = base_event!(90000339, "Script.ネコマタ用", Item, nekomata_outfit(10017908, 10260056, 20050130));
/// Nekomata (Black) Knight Outfit (90000343), item use: dresses the Black Nekomata.
pub const NEKO_BLACK_KNIGHT: EventDef = base_event!(90000343, "Script.ネコマタ用", Item, nekomata_outfit(10017914, 14370001, 20050131));
/// Nekomata (Walnut, Wakana) Swimsuit (90000357), item use: dresses the Walnut Nekomata.
pub const NEKO_WALNUT_SWIMSUIT: EventDef = base_event!(90000357, "Script.ネコマタ用", Item, nekomata_outfit(10017912, 14240001, 20050134));
/// Nekomata (Blue) Feathered Robe (90000362), item use: dresses the Indigo Nekomata.
pub const NEKO_BLUE_FEATHERED_ROBE: EventDef = base_event!(90000362, "Script.ネコマタ用", Item, nekomata_outfit(10017903, 10260057, 20050136));
/// Nekomata (Peach) Kitty-Lover Outfit (90000367), item use: dresses the Peach Nekomata.
pub const NEKO_PEACH_KITTY_LOVER: EventDef = base_event!(90000367, "Script.ネコマタ用", Item, nekomata_outfit(10017900, 10260058, 20050138));
/// Nekomata (Green) Country Outfit (90000390), item use: dresses the New Green Nekomata.
pub const NEKO_GREEN_COUNTRY: EventDef = base_event!(90000390, "Script.ネコマタ用", Item, nekomata_outfit(10017918, 10260059, 20050141));
/// Nekomata (White) Top Model Outfit (90000391), item use: dresses the White Nekomata.
pub const NEKO_WHITE_TOP_MODEL: EventDef = base_event!(90000391, "Script.ネコマタ用", Item, nekomata_outfit(10017923, 10260060, 20050142));
/// Nekomata (Mountain Yellow) Japanese Outfit (90000403), item use: dresses the Mountain Yellow Nekomata.
pub const NEKO_YELLOW_JAPANESE: EventDef = base_event!(90000403, "Script.ネコマタ用", Item, nekomata_outfit(10017905, 10260061, 20050143));
/// Nekomata (Madder Red) Halloween Outfit (90000404), item use: dresses the Madder Red Nekomata.
pub const NEKO_RED_HALLOWEEN: EventDef = base_event!(90000404, "Script.ネコマタ用", Item, nekomata_outfit(10017907, 10260062, 20050144));
/// Nekomata (Sky) Phantom Thief Outfit (90000410), item use: dresses the Sky Nekomata.
pub const NEKO_SKY_PHANTOM_THIEF: EventDef = base_event!(90000410, "Script.ネコマタ用", Item, nekomata_outfit(10017910, 10260063, 20050145));
/// Nekomata (Violet) Dressed-Up One-Piece (90000418), item use: dresses the Violet Nekomata.
pub const NEKO_VIOLET_ONE_PIECE: EventDef = base_event!(90000418, "Script.ネコマタ用", Item, nekomata_outfit(10017906, 10260064, 20050146));
/// Nekomata (Peach) Outing Hoodie (90000424), item use: dresses the Peach Nekomata.
pub const NEKO_PEACH_HOODIE: EventDef = base_event!(90000424, "Script.ネコマタ用", Item, nekomata_outfit(10017900, 10260065, 20050147));
/// Nekomata (Madder Red) China Dress (90000436), item use: dresses the Madder Red Nekomata.
pub const NEKO_RED_CHINA_DRESS: EventDef = base_event!(90000436, "Script.ネコマタ用", Item, nekomata_outfit(10017907, 10260066, 20050150));
/// Nekomata (Indigo) Black Sailor Outfit (90000443), item use: dresses the Indigo Nekomata.
pub const NEKO_INDIGO_BLACK_SAILOR: EventDef = base_event!(90000443, "Script.ネコマタ用", Item, nekomata_outfit(10017903, 10260054, 20050151));
/// Nekomata (Apricot) Elven Jacket (90000448), item use: dresses the Apricot Nekomata.
pub const NEKO_APRICOT_ELVEN_JACKET: EventDef = base_event!(90000448, "Script.ネコマタ用", Item, nekomata_outfit(10017908, 10260067, 20050152));
/// Nekomata (Sky) Rippling Wave One-Piece (90000475), item use: dresses the Sky Nekomata.
pub const NEKO_SKY_RIPPLING_WAVE: EventDef = base_event!(90000475, "Script.ネコマタ用", Item, nekomata_outfit(10017910, 10260069, 20050154));
/// Nekomata (Green) Battle Uniform (90000482), item use: dresses the Green Nekomata.
pub const NEKO_GREEN_BATTLE_UNIFORM: EventDef = base_event!(90000482, "Script.ネコマタ用", Item, nekomata_outfit(10017902, 10260070, 20050156));
/// Nekomata (Violet) Kimono One-Piece (90000499), item use: dresses the Violet Nekomata.
pub const NEKO_VIOLET_KIMONO: EventDef = base_event!(90000499, "Script.ネコマタ用", Item, nekomata_outfit(10017906, 10260071, 20050158));
/// Nekomata (Walnut, Wakana) Pumpkin Cloak (90000511), item use: dresses the Walnut Nekomata.
pub const NEKO_WALNUT_PUMPKIN: EventDef = base_event!(90000511, "Script.ネコマタ用", Item, nekomata_outfit(10017912, 10260073, 20050166));
/// Nekomata (Black) Pumpkin Cloak (90000512), item use: dresses the Black Nekomata.
pub const NEKO_BLACK_PUMPKIN: EventDef = base_event!(90000512, "Script.ネコマタ用", Item, nekomata_outfit(10017914, 10260074, 20050167));
/// Nekomata (White) Pumpkin Cloak (90000513), item use: dresses the White Nekomata.
pub const NEKO_WHITE_PUMPKIN: EventDef = base_event!(90000513, "Script.ネコマタ用", Item, nekomata_outfit(10017923, 10260075, 20050168));
/// Nekomata (Mountain Yellow) Boyish Outfit (90000524), item use: dresses the Mountain Yellow Nekomata.
pub const NEKO_YELLOW_BOYISH: EventDef = base_event!(90000524, "Script.ネコマタ用", Item, nekomata_outfit(10017905, 10260084, 20050178));
/// Nekomata (Indigo) Ribbon One-Piece (90000528), item use: dresses the Indigo Nekomata.
pub const NEKO_INDIGO_RIBBON: EventDef = base_event!(90000528, "Script.ネコマタ用", Item, nekomata_outfit(10017903, 10260085, 20050179));
/// Nekomata (Peach) Maid Outfit (90000542), item use: dresses the Peach Nekomata.
pub const NEKO_PEACH_MAID: EventDef = base_event!(90000542, "Script.ネコマタ用", Item, nekomata_outfit(10017900, 10260086, 20050191));
/// Nekomata (Black) Ball Dress (90000425), item use: dresses the Black Nekomata.
pub const NEKO_BLACK_BALL_DRESS: EventDef = base_event!(90000425, "Script.ネコマタ用", Item, nekomata_outfit(10017914, 14370003, 20050534));
/// Nekomata (Walnut, Wakana) Taisho Hakama (90000432), item use: dresses the Walnut Nekomata.
pub const NEKO_WALNUT_HAKAMA: EventDef = base_event!(90000432, "Script.ネコマタ用", Item, nekomata_outfit(10017912, 14240003, 20050535));
/// Nekomata Heart (Peach) (90000584), item use: the Peach Nekomata doll form.
pub const NEKO_HEART_PEACH: EventDef = base_event!(90000584, "Script.ネコマタ用", Item, nekomata_outfit(10017900, 10260087, 20050198));
/// Nekomata Heart (Green) (90000586), item use: the Green Nekomata doll form.
pub const NEKO_HEART_GREEN: EventDef = base_event!(90000586, "Script.ネコマタ用", Item, nekomata_outfit(10017902, 10260088, 20050199));
/// Nekomata Heart (Sky) (90000591), item use: the Sky Nekomata doll form.
pub const NEKO_HEART_SKY: EventDef = base_event!(90000591, "Script.ネコマタ用", Item, nekomata_outfit(10017910, 10260094, 20050205));

// ---- Items: DEM status chip boxes (90002017-90002022) ------------------------------------------------------------

const STR_POOL: [u32; 68] = bases::stat_pool(85100000);
const DEX_POOL: [u32; 68] = bases::stat_pool(85120000);
const INT_POOL: [u32; 68] = bases::stat_pool(85140000);
const VIT_POOL: [u32; 68] = bases::stat_pool(85160000);
const AGI_POOL: [u32; 68] = bases::stat_pool(85180000);
const MAG_POOL: [u32; 68] = bases::stat_pool(85200000);

/// STR chip box (90002017), item use: a DEM PC trades the box for a random STR chip.
pub const STR_BOX: EventDef = base_event!(90002017, "Script.ItemSpecific.S90002017_STRBox", Npc, bases::open_chip_box(16011000, &STR_POOL));
/// DEX chip box (90002018), item use: a DEM PC trades the box for a random DEX chip.
pub const DEX_BOX: EventDef = base_event!(90002018, "Script.ItemSpecific.S90002018_DEXBox", Npc, bases::open_chip_box(16011100, &DEX_POOL));
/// INT chip box (90002019), item use: a DEM PC trades the box for a random INT chip.
pub const INT_BOX: EventDef = base_event!(90002019, "Script.ItemSpecific.S90002019_INTBox", Npc, bases::open_chip_box(16011200, &INT_POOL));
/// VIT chip box (90002020), item use: a DEM PC trades the box for a random VIT chip.
pub const VIT_BOX: EventDef = base_event!(90002020, "Script.ItemSpecific.S90002020_VITBox", Npc, bases::open_chip_box(16011300, &VIT_POOL));
/// AGI chip box (90002021), item use: a DEM PC trades the box for a random AGI chip.
pub const AGI_BOX: EventDef = base_event!(90002021, "Script.ItemSpecific.S90002021_AGIBox", Npc, bases::open_chip_box(16011400, &AGI_POOL));
/// MAG chip box (90002022), item use: a DEM PC trades the box for a random MAG chip.
pub const MAG_BOX: EventDef = base_event!(90002022, "Script.ItemSpecific.S90002022_MAGBox", Npc, bases::open_chip_box(16011500, &MAG_POOL));

pub static EVENTS: &[EventDef] = &[
    HELM,
    ROPE,
    AQUATIC_LIFE_ENCYCLOPEDIA,
    BEGINNER_BOX,
    BLACK_GRAIL,
    NEKO_APRICOT_SAILOR,
    NEKO_BLACK_KNIGHT,
    NEKO_WALNUT_SWIMSUIT,
    NEKO_BLUE_FEATHERED_ROBE,
    NEKO_PEACH_KITTY_LOVER,
    NEKO_GREEN_COUNTRY,
    NEKO_WHITE_TOP_MODEL,
    NEKO_YELLOW_JAPANESE,
    NEKO_RED_HALLOWEEN,
    NEKO_SKY_PHANTOM_THIEF,
    NEKO_VIOLET_ONE_PIECE,
    NEKO_PEACH_HOODIE,
    NEKO_RED_CHINA_DRESS,
    NEKO_INDIGO_BLACK_SAILOR,
    NEKO_APRICOT_ELVEN_JACKET,
    NEKO_SKY_RIPPLING_WAVE,
    NEKO_GREEN_BATTLE_UNIFORM,
    NEKO_VIOLET_KIMONO,
    NEKO_WALNUT_PUMPKIN,
    NEKO_BLACK_PUMPKIN,
    NEKO_WHITE_PUMPKIN,
    NEKO_YELLOW_BOYISH,
    NEKO_INDIGO_RIBBON,
    NEKO_PEACH_MAID,
    NEKO_BLACK_BALL_DRESS,
    NEKO_WALNUT_HAKAMA,
    NEKO_HEART_PEACH,
    NEKO_HEART_GREEN,
    NEKO_HEART_SKY,
    STR_BOX,
    DEX_BOX,
    INT_BOX,
    VIT_BOX,
    AGI_BOX,
    MAG_BOX,
];
