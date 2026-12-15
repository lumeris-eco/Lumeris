//! Map teleport points with their own behaviour: the portals next to them that carry no script of their own, the
//! Guild Palace lifts and doors, the Acropolis prologue, the Cat Spirit quest doors, the Sky Garden routes, the
//! Beginner Schools, the haunted mansion doors, the Sky-Reaching Tower, the West Fort gates, the ruins entries,
//! the Al Shar exits, the theater doors and the Infinite Corridor stairs and exits.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::PcRace;
use lumeris_db::item::EquipSlot;
use lumeris_db::quest::QUEST_STATUS_OPEN;
use lumeris_map_core::partner::now;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::runner::portal_event;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptFn, ScriptResult};
use lumeris_map_core::timed::tasks::secs_of_day;
use lumeris_scripts::flags::{
    AYSD, Beginner01, Crusade_Pluto, Emojie00, FallenTitantia, Job2X_12, Knights, Neko_01, Neko_03, Neko_04,
    Neko_05, Neko_06, Obake, Puppet_Fish, TravelFGarden, Wsj,
};

/// A data-only random portal: warps to a random cell of `(x1, y1)`-`(x2, y2)` on `map`.
const fn portal(id: u32, name: &'static str, map: u32, x1: u8, y1: u8, x2: u8, y2: u8) -> EventDef {
    event_def(
        id,
        name,
        EventKind::RandomPortal {
            map,
            x1,
            y1,
            x2,
            y2,
        },
        portal_event,
    )
}

/// A portal whose script replaces the random warp; it has no target rectangle.
const fn scripted_portal(id: u32, name: &'static str, f: ScriptFn) -> EventDef {
    event_def(
        id,
        name,
        EventKind::RandomPortal {
            map: 0,
            x1: 0,
            y1: 0,
            x2: 0,
            y2: 0,
        },
        f,
    )
}

/// A plain event that only warps.
macro_rules! warp_fn {
    ($name:ident, $map:expr, $x:expr, $y:expr) => {
        fn $name(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
            Box::pin(async move { ctx.warp($map, $x, $y) })
        }
    };
}

fn gm_level(ctx: &mut ScriptCtx) -> Result<u8, ScriptError> {
    ctx.with(|w, h| {
        h.sid
            .and_then(|s| w.session(s).ok())
            .and_then(|s| s.account.as_ref())
            .map_or(0, |a| a.gm_level)
    })
}

/// The PC knows skill 706 (as a learned or reserved skill).
fn has_skill_706(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| pc.skills2.contains_key(&706) || pc.skills_reserve.contains_key(&706))
}

/// The local hour of the day, 0-23.
fn local_hour() -> i64 {
    now().and_utc().timestamp().rem_euclid(86_400) / 3600
}

/// A random cell in `x1..=x2` x `y1..=y2`, both bounds inclusive.
fn random_cell(
    ctx: &mut ScriptCtx,
    x1: i32,
    x2: i32,
    y1: i32,
    y2: i32,
) -> Result<(u8, u8), ScriptError> {
    let x = ctx.random(x1, x2)? as u8;
    let y = ctx.random(y1, y2)? as u8;
    Ok((x, y))
}

/// The bouquet errand of the trader job change sends the 4th floor of the Guild Palace to its event copy.
fn bouquet_errand(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    ctx.pc_mut(|pc| {
        pc.c_mask.test_flag(Job2X_12::CollectingBouquet)
            && !pc.c_mask.test_flag(Job2X_12::GaveBouquet)
    })
}

// ---- Upper City South Bridge / South Army HQ (10000026, 10000027) ------------------------------------------------

/// Portal (10000026), Upper City South Bridge (map 10023300): leads to Lower City.
pub const SOUTH_BRIDGE_TO_LOWER_CITY: EventDef =
    portal(10000026, "Script.P10000026", 10024000, 140, 208, 143, 209);

/// Portal (10000027), South Army HQ Entrance (map 30032000): leads to the Commander Room, or to its event copies
/// during the Akaneko and Sumireko quests.
pub const SOUTH_ARMY_COMMANDER_ROOM: EventDef = event_def(
    10000027,
    "Script.P10000027",
    EventKind::Npc,
    south_army_commander_room,
);

fn south_army_commander_room(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (akaneko, sumireko) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            (
                a.test_flag(Neko_05::AkanekoQuestStarted)
                    && c.test_flag(Neko_05::AskedDowntownAuntAboutMarsha)
                    && !c.test_flag(Neko_05::LearnedMemorySource),
                a.test_flag(Neko_03::SumirekoQuestStarted)
                    && !a.test_flag(Neko_03::SumirekoQuestDone)
                    && c.test_flag(Neko_03::LeftWithRiro)
                    && !c.test_flag(Neko_03::GotSumireko),
            )
        })?;
        if akaneko {
            return ctx.warp(30102002, 5, 15);
        }
        if sumireko {
            return ctx.warp(30102001, 5, 15);
        }
        ctx.warp(30102000, 5, 14)
    })
}

// ---- Acropolis prologue (10000116, 10000117, 10000118) -----------------------------------------------------------

/// Portal (10000116): leads to the Acropolis City Command Room (map 50030000).
pub const COMMAND_ROOM: EventDef = portal(10000116, "Script.P10000116", 50030000, 10, 10, 10, 10);

/// Portal (10000117), Acropolis City Command Room (map 50030000): plays the main cannon order once, then moves the
/// PC to a fresh copy of the City Walkway.
pub const COMMAND_ROOM_EXIT: EventDef = event_def(
    10000117,
    "Script.P10000117",
    EventKind::Npc,
    command_room_exit,
);

fn command_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::CommanderFiredMainCannon))? {
            return commander_fires_main_cannon(ctx);
        }
        let new_map = ctx.create_map_instance_basic(50031000, 10023100, 250, 132, false)?;
        ctx.load_spawn_file(new_map, "DB/Spawns/50031000.xml")?;
        ctx.warp(new_map as u32, 7, 38)?;
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        ctx.delete_map_instance(old)?;
        ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = new_map)
    })
}

fn commander_fires_main_cannon(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_mask
            .set_flag(Beginner01::CommanderFiredMainCannon, true)
    })?;
    ctx.say_npc_t(
        0,
        65535,
        "Port side!$R;What are you doing! The barrage is too thin!$R;",
        "Commander",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Enemy mecha fortress, approaching urgently!$R;$RAttack output reduced by 30%!$R;Can no longer resist!$R;",
        "Operator",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Enemy has landed in the right Upper City area!$R;Looks like the defense line has been broken!$R;",
        "Operator",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Reserve troops, assemble!!$R:No matter what...$R;The enemy must not be allowed into the central area.$R;$P...Okay, disengage mobile mode!$R;$RGather all the city's energy,$R;fire the most powerful main cannon!$R;Target: enemy mecha fortress 'Maimai'.$R;",
        "Commander",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Co...Commander...if...$R;$R...if we lose power,$R;what about Acropolis...$R;",
        "Operator",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "This can't last much longer anyway,$R;$Rthis time we fight them to the death!$R;Wipe out those bastards in one go!$R;",
        "Commander",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Un...Understood!$R;Initiating main cannon firing sequence!$R;",
        "Operator",
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "...!!What...!!$R;$RWhat are those civilians doing here?$R;$PMartial law has been declared!$R;Have them evacuate immediately!$R;",
        "Commander",
    )
}

/// Portal (10000118), Acropolis City Walkway (map 50031000): shows Acropolis sinking once, then leads to the
/// Aclonia Continental Ruins and removes the walkway copy.
pub const CITY_WALKWAY_EXIT: EventDef = event_def(
    10000118,
    "Script.P10000118",
    EventKind::Npc,
    city_walkway_exit,
);

fn city_walkway_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::LeftAcropolis))? {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::LeftAcropolis, true))?;
            ctx.say_npc_t(0, 65535, "Acropolis...$R;is sinking$R;", " ")?;
            ctx.play_sound(2437, false, 100, 50)?;
            ctx.wait(990)?;
            ctx.show_effect_at(2, 5, 5303)?;
            ctx.wait(1980)?;
            ctx.show_effect_at(12, 3, 5303)?;
            ctx.wait(990)?;
            ctx.show_effect_at(10, 7, 5303)?;
            ctx.wait(330)?;
            ctx.show_effect_at(5, 6, 5303)?;
            ctx.wait(330)?;
            ctx.show_effect_at(7, 7, 5304)?;
            ctx.show_effect_at(2, 5, 9605)?;
            ctx.wait(5940)?;
        }
        let (x, y) = random_cell(ctx, 98, 102, 19, 23)?;
        ctx.warp(50032000, x, y)?;
        let old = ctx.pc_mut(|pc| pc.c_int["Beginner_Map"])?;
        ctx.delete_map_instance(old)?;
        // security: the deleted id is cleared, so a later reuse of that id is never taken for this PC's instance
        ctx.pc_mut(|pc| pc.c_int["Beginner_Map"] = 0)
    })
}

// ---- Guild Palace lifts (10000163..10000168) ----------------------------------------------------------------------

/// Portal (10000163), Aclonia Northern Plains (map 10014000): leads to the Upper City North Bridge.
pub const NORTHERN_PLAINS_TO_NORTH_BRIDGE: EventDef =
    portal(10000163, "Script.P10000163", 10023400, 126, 2, 129, 3);

const COURTYARD: u32 = 30110000;
const FLOOR_2: u32 = 30111000;
const FLOOR_3: u32 = 30112000;
const FLOOR_4: u32 = 30113000;
const FLOOR_5: u32 = 30114000;

/// The Guild Palace floors with their lift labels.
const FLOORS: [(u32, &str); 5] = [
    (COURTYARD, "Building Courtyard"),
    (FLOOR_2, "2nd Floor"),
    (FLOOR_3, "3rd Floor"),
    (FLOOR_4, "4th Floor"),
    (FLOOR_5, "5th Floor"),
];

/// The Guild Palace lift on floor `here`: every other floor, without the 5th for an Emil without a marionette.
async fn guild_palace_lift(ctx: &mut ScriptCtx, here: u32) -> ScriptResult {
    let emil = ctx.pc_mut(|pc| pc.race == PcRace::Emil && pc.marionette.is_none())?;
    let floors: Vec<(u32, &str)> = FLOORS
        .iter()
        .copied()
        .filter(|&(m, _)| m != here && !(emil && here != FLOOR_5 && m == FLOOR_5))
        .collect();
    let mut options: Vec<&str> = floors.iter().map(|f| f.1).collect();
    options.push("Cancel");
    let pick = ctx.select("Where do you want to go?", "", &options).await? as usize;
    let Some(&(map, _)) = pick.checked_sub(1).and_then(|i| floors.get(i)) else {
        return Ok(());
    };
    let (x, y) = random_cell(ctx, 12, 14, 14, 16)?;
    if map == FLOOR_4 && bouquet_errand(ctx)? {
        return ctx.warp(30113001, x, y);
    }
    ctx.warp(map, x, y)
}

/// Lift (10000164), Guild Palace Courtyard (map 30110000): goes to the upper floors.
pub const LIFT_COURTYARD: EventDef =
    event_def(10000164, "Script.P10000164", EventKind::Npc, lift_courtyard);
/// Lift (10000165), Guild Palace 2F (map 30111000): goes to the other floors.
pub const LIFT_2F: EventDef = event_def(10000165, "Script.P10000165", EventKind::Npc, lift_2f);
/// Lift (10000166), Guild Palace 3F (map 30112000): goes to the other floors.
pub const LIFT_3F: EventDef = event_def(10000166, "Script.P10000166", EventKind::Npc, lift_3f);
/// Lift (10000167), Guild Palace 4F (map 30113000): goes to the other floors.
pub const LIFT_4F: EventDef = event_def(10000167, "Script.P10000167", EventKind::Npc, lift_4f);
/// Lift (10000168), Guild Palace 5F (map 30114000): goes to the other floors.
pub const LIFT_5F: EventDef = event_def(10000168, "Script.P10000168", EventKind::Npc, lift_5f);

fn lift_courtyard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_palace_lift(ctx, COURTYARD))
}

fn lift_2f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_palace_lift(ctx, FLOOR_2))
}

fn lift_3f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_palace_lift(ctx, FLOOR_3))
}

fn lift_4f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_palace_lift(ctx, FLOOR_4))
}

fn lift_5f(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(guild_palace_lift(ctx, FLOOR_5))
}

// ---- Ruirus Snowfield: Frozen Tunnel (10000182) -------------------------------------------------------------------

const DIMENSIONAL_STABILIZER: u32 = 10014651;
/// Private Dungeon Maker items (item.csv); the first one held is used.
pub const PRIVATE_DUNGEON_MAKERS: [u32; 3] = [20050133, 20050597, 20051476];

/// Portal (10000182), Ruirus Snowfield (map 10002000): leads to Frozen Tunnel B1F, or with a Dimensional Stabilizer
/// to map 50146000, or with a Private Dungeon Maker to a private copy of it.
pub const FROZEN_TUNNEL: EventDef = scripted_portal(10000182, "Script.P10000182", frozen_tunnel);

fn frozen_tunnel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(dimension_entry(ctx, (50146000, 11, 67), (20010000, 63, 12)))
}

/// Portal (10000691), Ion City Lower (map 10066000): leads to Southern Dungeon B1F, or with a Dimensional Stabilizer
/// to map 50149000, or with a Private Dungeon Maker to a private copy of it.
pub const SOUTHERN_DUNGEON_WEST: EventDef =
    scripted_portal(10000691, "Script.P10000691", southern_dungeon_west);

/// Portal (10000693), Ion City Lower (map 10066000): leads to Southern Dungeon B1F, or with a Dimensional Stabilizer
/// to map 50149000, or with a Private Dungeon Maker to a private copy of it.
pub const SOUTHERN_DUNGEON_EAST: EventDef =
    scripted_portal(10000693, "Script.P10000693", southern_dungeon_east);

fn southern_dungeon_west(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(dimension_entry(ctx, (50149000, 126, 53), (20020000, 101, 249)))
}

fn southern_dungeon_east(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(dimension_entry(ctx, (50149000, 126, 53), (20020000, 154, 249)))
}

/// The first Private Dungeon Maker the PC holds.
fn held_maker(ctx: &mut ScriptCtx) -> Result<Option<u32>, ScriptError> {
    for id in PRIVATE_DUNGEON_MAKERS {
        if ctx.count_item(id)? >= 1 {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

#[derive(Clone, Copy)]
enum DimensionPick {
    Stabilizer,
    Private,
    Plain,
}

/// Dimension dungeon entry: a Dimensional Stabilizer leads to the shared PD- map `rift`, a Private Dungeon Maker to
/// the private copy of it for the PC and its party (one maker per person, also to join a party member's copy, see
/// http://manchi.extrem.ne.jp/ecohp/econline.gungho.jp/gamedata/facility/dimensiondungeon.html); without either, or
/// on "Don't use", the PC goes to the plain dungeon cell `plain`.
async fn dimension_entry(ctx: &mut ScriptCtx, rift: (u32, u8, u8), plain: (u32, u8, u8)) -> ScriptResult {
    let stabilizer = ctx.count_item(DIMENSIONAL_STABILIZER)? >= 1;
    let maker = held_maker(ctx)?.is_some();
    let opts: Vec<(&str, DimensionPick)> = match (stabilizer, maker) {
        (false, false) => return ctx.warp(plain.0, plain.1, plain.2),
        (true, false) => {
            ctx.say_npc(0, 0, "Use the Dimensional Stabilizer?$R;")?;
            vec![("Use", DimensionPick::Stabilizer), ("Don't use", DimensionPick::Plain)]
        }
        _ => {
            // guess: the prompt and option wording when a Private Dungeon Maker is held
            ctx.say_npc(0, 0, "A dimensional fault leads deeper.$R;Use an item to enter it?$R;")?;
            let mut v = Vec::new();
            if stabilizer {
                v.push(("Dimensional Stabilizer", DimensionPick::Stabilizer));
            }
            v.push(("Private Dungeon Maker", DimensionPick::Private));
            v.push(("Don't use", DimensionPick::Plain));
            v
        }
    };
    let labels: Vec<&str> = opts.iter().map(|o| o.0).collect();
    let r = ctx.select("Use it?", "", &labels).await?;
    let Some(&(_, pick)) = usize::from(r).checked_sub(1).and_then(|i| opts.get(i)) else {
        return Ok(());
    };
    match pick {
        DimensionPick::Stabilizer => {
            // security: the stabilizer can leave the bag while the menu is open; without it the dialog ends
            if ctx.count_item(DIMENSIONAL_STABILIZER)? < 1 {
                return Ok(());
            }
            ctx.take_item(DIMENSIONAL_STABILIZER, 1)?;
            ctx.warp(rift.0, rift.1, rift.2)
        }
        DimensionPick::Private => {
            // security: the maker is checked again after the menu, and only taken once the copy exists
            let Some(item) = held_maker(ctx)? else { return Ok(()) };
            // guess: a collapsing private dungeon puts its players at the plain dungeon entrance
            let map = ctx.private_dungeon(rift.0, plain.0, plain.1, plain.2)?;
            if map == 0 {
                return Ok(());
            }
            ctx.take_item(item, 1)?;
            ctx.warp(map, rift.1, rift.2)
        }
        DimensionPick::Plain => ctx.warp(plain.0, plain.1, plain.2),
    }
}

// ---- Guild Palace 4F/5F doors (10000214..10000235) -----------------------------------------------------------------

/// Portal (10000214), Guild Palace 4F (map 30113000): leads to the Adventurer's Guild.
pub const TO_ADVENTURERS_GUILD: EventDef =
    portal(10000214, "Script.P10000214", 30050000, 3, 6, 3, 6);

/// Door (10000215), Guild Palace 4F (map 30113000): leads to the Merchant Guild, or to its event copy during the
/// Yamabuki quest.
pub const TO_MERCHANT_GUILD: EventDef = event_def(
    10000215,
    "Script.P10000215",
    EventKind::Npc,
    to_merchant_guild,
);

fn to_merchant_guild(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let event = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            a.test_flag(Neko_04::QuestStarted)
                && !a.test_flag(Neko_04::QuestDone)
                && (c.test_flag(Neko_04::ToldOfAttack)
                    || c.test_flag(Neko_04::HandedMerchantDelivery))
                && !c.test_flag(Neko_04::AskedAboutCulprit)
        })?;
        if event {
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko04_01_Map", 50002000, 30113000, 13, 1)?;
            return ctx.warp(map as u32, 3, 5);
        }
        ctx.warp(30051000, 3, 6)
    })
}

/// Portal (10000218), Guild Palace 5F (map 30114000): leads to the Minority Interest Representative Room.
pub const TO_MINORITY_ROOM: EventDef = portal(10000218, "Script.P10000218", 30054000, 3, 6, 3, 6);

/// Door (10000219), Guild Palace 5F (map 30114000): leads to the hidden room; during the Yamabuki quest a barrier
/// blocks it until the Crystal Resonator opens an event copy.
pub const TO_HIDDEN_ROOM: EventDef =
    event_def(10000219, "Script.P10000219", EventKind::Npc, to_hidden_room);

const CRYSTAL_RESONATOR: u32 = 10014350;

fn to_hidden_room(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (resonate, wall) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let running = a.test_flag(Neko_04::QuestStarted) && !a.test_flag(Neko_04::QuestDone);
            (
                running
                    && c.test_flag(Neko_04::ToldAboutCheckpoint)
                    && c.test_flag(Neko_04::MakingResonator)
                    && !c.test_flag(Neko_04::RetrievedUnknownPart),
                running
                    && c.test_flag(Neko_04::ToldChildNotSeen)
                    && !c.test_flag(Neko_04::ToldAboutCheckpoint),
            )
        })?;
        if resonate {
            if ctx.possessioned_count()? != 0 {
                ctx.wait(333)?;
                ctx.show_effect_on(0, 9571)?;
                ctx.wait(1000)?;
                return ctx.say_npc(
                    0,
                    131,
                    "!?$RBumped into an invisible wall,$Rcan't get in$R;$RAh, that's right,$RI heard the possessed cannot pass through.$R;",
                );
            }
            // security: the resonator must be in the bag; without it the script stops before the event copy
            ctx.take_item(CRYSTAL_RESONATOR, 1)?;
            ctx.wait(333)?;
            ctx.show_effect_on(0, 4023)?;
            ctx.wait(1000)?;
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko04_02_Map", 50003000, 30114000, 13, 1)?;
            return ctx.warp(map as u32, 3, 5);
        }
        if wall {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::HitInvisibleWall, true))?;
            ctx.wait(333)?;
            ctx.show_effect_at(13, 0, 9571)?;
            ctx.wait(1000)?;
            ctx.say_npc(0, 131, "$RThere's an invisible wall, can't get in$R;")?;
            ctx.say_npc_t(
                0,
                131,
                "Whoa, that startled me.$ROh? What's this? Can't enter?$R;This room is a bit strange$R;",
                "\"Cat Spirit (Peach)\"",
            )?;
            return ctx.say_npc_t(
                0,
                131,
                "This is a 'gate'$R;$RI've seen it a few times when traveling with merchants$R;$PThat merchant used something obtained from the Antique Shop$Rand passed easily,$Rhow on earth did they do it?$R;",
                "\"Cat Spirit (Yellow)\"",
            );
        }
        ctx.warp(30055000, 3, 6)
    })
}

/// Portal (10000227), Farmer Guild (map 30047000): leads to Guild Palace 3F.
pub const FARMER_GUILD_EXIT: EventDef =
    portal(10000227, "Script.P10000227", 30112000, 13, 1, 13, 1);

/// Guild Palace 4F, or its event copy during the bouquet errand.
fn to_palace_4f(ctx: &mut ScriptCtx, x: u8, y: u8) -> ScriptResult {
    if bouquet_errand(ctx)? {
        return ctx.warp(30113001, x, y);
    }
    ctx.warp(30113000, x, y)
}

/// Portal (10000228), Alchemist Guild (map 30048000): leads to Guild Palace 4F.
pub const ALCHEMIST_GUILD_EXIT: EventDef = event_def(
    10000228,
    "Script.S10000228",
    EventKind::Npc,
    alchemist_guild_exit,
);
/// Portal (10000229), Puppeteer Guild (map 30049000): leads to Guild Palace 4F.
pub const PUPPETEER_GUILD_EXIT: EventDef = event_def(
    10000229,
    "Script.S10000229",
    EventKind::Npc,
    puppeteer_guild_exit,
);
/// Portal (10000230), Adventurer's Guild (map 30050000): leads to Guild Palace 4F.
pub const ADVENTURERS_GUILD_EXIT: EventDef = event_def(
    10000230,
    "Script.S10000230",
    EventKind::Npc,
    adventurers_guild_exit,
);

fn alchemist_guild_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { to_palace_4f(ctx, 25, 13) })
}

fn puppeteer_guild_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { to_palace_4f(ctx, 1, 13) })
}

fn adventurers_guild_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { to_palace_4f(ctx, 13, 25) })
}

/// Portal (10000231), Merchant Guild (map 30051000): leads to Guild Palace 4F; during the Yamabuki quest the
/// investigator asks the PC to stay.
pub const MERCHANT_GUILD_EXIT: EventDef = event_def(
    10000231,
    "Script.S10000231",
    EventKind::Npc,
    merchant_guild_exit,
);

fn merchant_guild_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let crime_scene = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            a.test_flag(Neko_04::QuestStarted)
                && !a.test_flag(Neko_04::QuestDone)
                && c.test_flag(Neko_04::HandedMerchantDelivery)
                && !c.test_flag(Neko_04::AskedAboutCulprit)
        })?;
        if crime_scene {
            ctx.say_npc(
                11000881,
                131,
                "You see, currently investigating the crime scene$RPlease don't leave until it's over.$R;",
            )?;
            return ctx.warp(30113000, 13, 1);
        }
        to_palace_4f(ctx, 13, 1)
    })
}

const UNKNOWN_WHISKER: u32 = 10035610;

/// Portal (10000232), Tania Interest Representative Room (map 30052000): leads to Guild Palace 5F; an unused
/// unknown whisker drifts away on the way.
pub const TANIA_ROOM_EXIT: EventDef = event_def(
    10000232,
    "Script.P10000232",
    EventKind::Npc,
    tania_room_exit,
);

fn tania_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let lose = ctx.pc_mut(|pc| {
            !pc.a_mask.test_flag(Neko_01::MomokoQuestDone)
                && !pc.c_mask.test_flag(Neko_01::TalkedToMaos)
                && !pc.c_mask.test_flag(Neko_01::TalkedToRemia)
        })?;
        if lose && ctx.count_item(UNKNOWN_WHISKER)? >= 1 {
            ctx.take_item(UNKNOWN_WHISKER, 1)?;
            ctx.say(131, "Meow$R;")?;
            ctx.say(
                131,
                "…??$R;$P'Unknown object's whisker'$Rdrifted away and disappeared?$R;",
            )?;
        }
        ctx.warp(30114000, 25, 13)
    })
}

/// Portal (10000234), Minority Interest Representative Room (map 30054000): leads to Guild Palace 5F.
pub const MINORITY_ROOM_EXIT: EventDef =
    portal(10000234, "Script.P10000234", 30114000, 13, 25, 13, 25);

/// Portal (10000235), hidden room (map 30055000): leads to Guild Palace 5F; marks the unknown part as retrieved.
pub const HIDDEN_ROOM_EXIT: EventDef = event_def(
    10000235,
    "Script.P10000235",
    EventKind::Npc,
    hidden_room_exit,
);

fn hidden_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(Neko_04::QuestStarted)
                && !pc.a_mask.test_flag(Neko_04::QuestDone)
                && pc.c_mask.test_flag(Neko_04::TalkedToChild)
        })?;
        if talked && ctx.count_item(10054000)? >= 1 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_04::RetrievedUnknownPart, true))?;
        }
        ctx.warp(30114000, 13, 1)
    })
}

// ---- Sea Cave and Drifting Water Town (10000308, 10000309) --------------------------------------------------------

/// Portal (10000308), Sea Cave (map 21180000): leads to Drifting Water Town.
pub const SEA_CAVE_EXIT: EventDef =
    portal(10000308, "Script.P10000308", 11053000, 217, 19, 218, 20);

/// Portal (10000309), Drifting Water Town (map 11053000): leads to the warm Sea Cave on even hours, else the cold one.
pub const TO_SEA_CAVE: EventDef =
    event_def(10000309, "Script.P10000309", EventKind::Npc, to_sea_cave);

fn to_sea_cave(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if local_hour() % 2 == 0 {
            ctx.say(131, "It's a warm current now$R;")?;
            return ctx.warp(21180000, 68, 253);
        }
        ctx.say(131, "It's a cold current now$R;")?;
        ctx.warp(21180001, 68, 253)
    })
}

// ---- Flying garden (10000313, 10000315, 10000316) -----------------------------------------------------------------

/// Portal (10000313): leads to the Sky Garden (map 70000000).
pub const TO_SKY_GARDEN: EventDef = portal(10000313, "Script.P10000313", 70000000, 5, 10, 5, 10);

/// Door (10000315), Sky Garden (map 70000000): enters the garden's room.
pub const GARDEN_ROOM_ENTER: EventDef = event_def(
    10000315,
    "Script.P10000315",
    EventKind::Npc,
    garden_room_enter,
);

fn garden_room_enter(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.enter_fg_room() })
}

/// Door (10000316), garden room (map 75000000): leaves the room for the Sky Garden.
pub const GARDEN_ROOM_EXIT: EventDef =
    scripted_portal(10000316, "Script.P10000316", garden_room_exit);

fn garden_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.exit_fg_room() })
}

// ---- Tailor Lady's House, Maos Hometown (10000365, 10000366) ------------------------------------------------------

/// Portal (10000365), Tailor Lady's House (map 30020000): leads to the Upper City.
pub const TAILOR_HOUSE_EXIT: EventDef =
    portal(10000365, "Script.P10000365", 10023000, 84, 98, 87, 99);

/// Passage (10000366), Continental Cave (map 20004000): leads to the merfolk hideout once the PC agreed to help.
pub const MERFOLK_HIDEOUT: EventDef = event_def(
    10000366,
    "Script.P10000366",
    EventKind::Npc,
    merfolk_hideout,
);

fn merfolk_hideout(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Puppet_Fish::AgreedToHelpMaos))?
            && ctx
                .select("Go to the merfolk hideout?", "", &["Sure", "Don't go"])
                .await?
                == 1
        {
            ctx.warp(20004001, 63, 101)?;
        }
        Ok(())
    })
}

// ---- Tent (10000401) -----------------------------------------------------------------------------------------------

/// Tent exit (10000401), Tent (map 40000000): leads to the exit of the PC's map.
pub const TENT_EXIT: EventDef = scripted_portal(10000401, "Script.P10000401", tent_exit);

fn tent_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // a map that is not an instance has no exit: (0, 0, 0)
        let (map, x, y) = ctx.with(|w, h| {
            w.pc(h.pc)
                .ok()
                .and_then(|p| w.maps.get(&p.map_id))
                .and_then(|m| m.inst.as_ref())
                .map_or((0, 0, 0), |i| (i.exit_map, i.exit_x, i.exit_y))
        })?;
        ctx.warp(map, x, y)
    })
}

// ---- Eastern Cape (10000424..10000434) ----------------------------------------------------------------------------

/// Portal (10000424): leads to the Eastern Cape (map 10018001).
pub const TO_EASTERN_CAPE: EventDef =
    portal(10000424, "Script.P10000424", 10018001, 133, 67, 135, 69);

/// Portal (10000425), Aclonia Eastern Plains (map 10025001): ends the personal tutorial and leads to Acropolis.
pub const END_TUTORIAL: EventDef =
    event_def(10000425, "Script.P10000425", EventKind::Npc, end_tutorial);

fn end_tutorial(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx
            .select(
                "End personal tutorial?",
                "",
                &["Go to Acropolis after ending", "Don't end"],
            )
            .await?
            == 1
        {
            let (x, y) = random_cell(ctx, 252, 253, 126, 129)?;
            ctx.warp(10023100, x, y)?;
        }
        Ok(())
    })
}

/// Portal (10000431), Eastern Cape (map 10018100): leads to the Eastern Cape (map 10018000).
pub const EASTERN_CAPE_WEST: EventDef =
    portal(10000431, "Script.P10000431", 10018000, 187, 64, 189, 67);

/// Door (10000432), Eastern Cape (map 10018100): leads to the residence, or to its event copy during the yellow
/// flour errand.
pub const TO_RESIDENCE: EventDef =
    event_def(10000432, "Script.S10000432", EventKind::Npc, to_residence);

fn to_residence(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let errand = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(Job2X_12::CollectingYellowFlour)
                && !pc.c_mask.test_flag(Job2X_12::GaveYellowFlour)
        })?;
        if errand {
            return ctx.warp(30020004, 3, 5);
        }
        ctx.warp(30020001, 3, 5)
    })
}

/// Portal (10000433), residence (map 30020001): leads to the Eastern Cape.
pub const RESIDENCE_EXIT: EventDef =
    portal(10000433, "Script.P10000433", 10018100, 202, 63, 204, 64);

/// Door (10000434), Eastern Cape (map 10018100): leads to the merchant's shop, or to its event copy during the
/// Sumireko quest.
pub const TO_MERCHANT_SHOP: EventDef = event_def(
    10000434,
    "Script.P10000434",
    EventKind::Npc,
    to_merchant_shop,
);

fn to_merchant_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let event = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            a.test_flag(Neko_03::SumirekoQuestStarted)
                && !a.test_flag(Neko_03::SumirekoQuestDone)
                && c.test_flag(Neko_03::TalkedToNoviceTeacher)
                && !c.test_flag(Neko_03::TalkedToMomokoOnAirship)
        })?;
        if event {
            return ctx.warp(30060009, 4, 7);
        }
        ctx.warp(30060000, 4, 7)
    })
}

// ---- Arena, Northern Cape (10000467, 10000468) --------------------------------------------------------------------

/// Portal (10000467): leads to the Arena (map 20080000).
pub const TO_ARENA: EventDef = portal(10000467, "Script.P10000467", 20080000, 23, 10, 27, 10);

/// Border (10000468), Northern Cape (map 10001000): leads to the Northern Highlands after the Norton border check.
pub const NORTH_BORDER: EventDef =
    event_def(10000468, "Script.P10000468", EventKind::Npc, north_border);

fn north_border(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            || has_skill_706(ctx)?
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::NorthBorderCheckDone))?
        {
            return ctx.warp(10049000, 147, 252);
        }
        ctx.say(
            131,
            "You cannot enter$R;$RPlease accept Norton$R;Border guard immigration check$R;",
        )
    })
}

// ---- Aisu Island (10000482, 10000483) -----------------------------------------------------------------------------

/// Portal (10000482), Aisu Island Underground Passage (map 20015000): leads to Aisu Island.
pub const TO_AISU_ISLAND: EventDef =
    portal(10000482, "Script.P10000482", 10051100, 62, 150, 64, 153);

/// Portal (10000483), Aisu Island (map 10051100): leads to the Eternal Northern Polar Region and clears the crystal
/// answer.
pub const TO_POLAR_REGION: EventDef = event_def(
    10000483,
    "Script.S10000483",
    EventKind::Npc,
    to_polar_region,
);

fn to_polar_region(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(AYSD::AnsweredCrystalState, false))?;
        ctx.warp(10051000, 96, 123)
    })
}

// ---- Infinite Corridor, Norton Cafe (10000599, 10000600) ----------------------------------------------------------

/// Portal (10000599): leads to Infinite Corridor B1F (map 20070000).
pub const TO_INFINITE_CORRIDOR: EventDef =
    portal(10000599, "Script.P10000599", 20070000, 22, 83, 25, 85);

/// Door (10000600), Norton Beach Promenade (map 10065000): leads to the Norton Cafe, or to its event copy during the
/// crest paper errand.
pub const TO_NORTON_CAFE: EventDef =
    event_def(10000600, "Script.S10000600", EventKind::Npc, to_norton_cafe);

fn to_norton_cafe(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let errand = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(Job2X_12::CollectingCrestPaper)
                && !pc.c_mask.test_flag(Job2X_12::GaveCrestPaper)
        })?;
        if errand {
            return ctx.warp(30010005, 3, 5);
        }
        ctx.warp(30010001, 3, 5)
    })
}

// ---- Magic Guild HQ (10000623, 10000624) --------------------------------------------------------------------------

/// Portal (10000623), Magic Guild HQ Lobby (map 30163000): leads to the Norton Beach Promenade.
pub const MAGIC_HQ_EXIT: EventDef = portal(10000623, "Script.P10000623", 10065000, 59, 80, 63, 82);

const BARRIER_BREAKING_STONE: u32 = 10013200;

/// Portal (10000624), Magic Guild HQ Lobby (map 30163000): magic jobs pick the Grand Master's Room or the HQ Room,
/// and from level 40 may start the fallen Titania quest; others go to the HQ Room. During the broom quest a barrier
/// needs a Barrier Breaking Stone.
pub const MAGIC_HQ_ROOMS: EventDef =
    event_def(10000624, "Script.S10000624", EventKind::Npc, magic_hq_rooms);

fn magic_hq_rooms(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Wsj::BroomQuest))? {
            if ctx.count_item(BARRIER_BREAKING_STONE)? > 0 {
                ctx.play_sound(3102, false, 100, 50)?;
                ctx.show_effect(5051)?;
                ctx.wait(990)?;
                ctx.play_sound(2235, false, 100, 50)?;
                ctx.say_npc_t(0, 0, "The 'Barrier Breaking Stone' shattered!$R;", "")?;
                // security: the stone is taken before the warp it pays for
                ctx.take_item(BARRIER_BREAKING_STONE, 1)?;
                return ctx.warp(30164000, 9, 16);
            }
            return ctx.say_npc_t(0, 0, "Sealed by a barrier.$R;", "");
        }
        let (level, magic, started) = ctx.pc_mut(|pc| {
            (
                pc.level(),
                (41..80).contains(&pc.job.0),
                pc.c_mask.test_flag(FallenTitantia::QuestStarted),
            )
        })?;
        if level < 40 && magic {
            return two_rooms(ctx).await;
        }
        if level > 39 && magic {
            if !started {
                ctx.say(131, "You can see inside the portal$R;Twisted space!$R;")?;
                match ctx.select("Jump in?", "", &["Cancel", "Jump in."]).await? {
                    1 => two_rooms(ctx).await?,
                    2 => {
                        ctx.pc_mut(|pc| pc.c_mask.set_flag(FallenTitantia::QuestStarted, true))?;
                        ctx.warp(30165001, 2, 6)?;
                    }
                    _ => {}
                }
                return Ok(());
            }
            match ctx
                .select(
                    "Which room to enter?",
                    "",
                    &["Grand Master's Room", "HQ Room", "Secret Room", "Cancel"],
                )
                .await?
            {
                1 => ctx.warp(30164000, 9, 16)?,
                2 => ctx.warp(30165000, 2, 6)?,
                3 => ctx.warp(30165001, 2, 6)?,
                _ => {}
            }
            return Ok(());
        }
        ctx.warp(30165000, 2, 6)
    })
}

async fn two_rooms(ctx: &mut ScriptCtx) -> ScriptResult {
    match ctx
        .select(
            "Which room to enter?",
            "",
            &["Grand Master's Room", "HQ Room", "Cancel"],
        )
        .await?
    {
        1 => ctx.warp(30164000, 9, 16),
        2 => ctx.warp(30165000, 2, 6),
        _ => Ok(()),
    }
}

// ---- Undead Imperial City (10000895..10000923) --------------------------------------------------------------------

/// Portal (10000895), King's Bedroom (map 20112000): leads to the Audience Chamber.
pub const BEDROOM_EXIT: EventDef = portal(10000895, "Script.P10000895", 20111000, 26, 1, 26, 1);

/// Fireplace (10000896), King's Bedroom (map 20112000): a hidden passage to the Undead Imperial City.
pub const FIREPLACE_PASSAGE: EventDef = event_def(
    10000896,
    "Script.P10000896",
    EventKind::Npc,
    fireplace_passage,
);

fn fireplace_passage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let options = ["Take a look", "Don't do dangerous things"];
        if ctx
            .select(
                "Discovered the hidden passage in the fireplace!",
                "",
                &options,
            )
            .await?
            == 1
        {
            ctx.play_sound(2443, false, 100, 50)?;
            ctx.wait(2000)?;
            ctx.warp(10069000, 137, 144)?;
        }
        Ok(())
    })
}

/// Portal (10000922), Chapel 2F (map 20123000): leads to the Undead Imperial City.
pub const CHAPEL_EXIT: EventDef = portal(10000922, "Script.P10000922", 10069000, 143, 82, 144, 83);

const CREST_PAPER: u32 = 10024900;

/// Sealed door (10000923), Chapel 3F (map 20124000): burns a Crest Paper to open the way to Chapel 2F.
pub const SEALED_CHAPEL_DOOR: EventDef = event_def(
    10000923,
    "Script.P10000923",
    EventKind::Npc,
    sealed_chapel_door,
);

fn sealed_chapel_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { crest_paper_door(ctx, "It's sealed$R;", "OTZ$R;", 20123000, 16, 1).await })
}

/// A door sealed with a crest: asks to burn one Crest Paper, then warps to tile `(x, y)` of `map`; a GM passes
/// without one.
async fn crest_paper_door(ctx: &mut ScriptCtx, sealed: &str, otz: &str, map: u32, x: u8, y: u8) -> ScriptResult {
    ctx.say(131, sealed)?;
    if ctx.select("Use 'Crest Paper'?", "", &["Use", "Don't use"]).await? != 1 {
        return Ok(());
    }
    if gm_level(ctx)? >= 100 {
        ctx.say(131, "Why does a GM need 'Crest Paper'!$R;")?;
        ctx.say(131, otz)?;
        return ctx.warp(map, x, y);
    }
    if ctx.count_item(CREST_PAPER)? >= 1 {
        ctx.take_item(CREST_PAPER, 1)?;
        ctx.play_sound(2218, false, 100, 50)?;
        ctx.say(131, "Burned the 'Crest Paper'$R;")?;
        return ctx.warp(map, x, y);
    }
    ctx.say(131, "No 'Crest Paper'$R;")
}

// ---- Undead Imperial City doors (10000838, 10000851, 10000853, 10000877, 10000879) ---------------------------------

/// Gate (10000838), Undead Imperial City (map 10069000): leads into the castle (map 20129000).
pub const UNDEAD_CASTLE_GATE: EventDef = event_def(10000838, "Script.P10000838", EventKind::Npc, undead_castle_gate);
// the reference also rolls a sound with a 1-in-4 check that can never hit, so no sound plays
warp_fn!(undead_castle_gate, 20129000, 8, 43);

/// Door (10000851), Undead Imperial City (map 10069000): the outside door of the King's Bedroom stays shut; a GM
/// passes. Players enter the bedroom from the Audience Chamber.
pub const KINGS_BEDROOM_DOOR: EventDef = event_def(10000851, "Script.P10000851", EventKind::Npc, kings_bedroom_door);

fn kings_bedroom_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            ctx.say(131, "It was changed because it's admin mode$R;")?;
            return ctx.warp(20112000, 9, 15);
        }
        ctx.say(131, "The door is tightly closed$R;")
    })
}

/// Sealed door (10000853), Undead Imperial City (map 10069000): burns a Crest Paper to open the Saint Room.
pub const SAINT_ROOM_DOOR: EventDef = event_def(10000853, "Script.P10000853", EventKind::Npc, saint_room_door);

fn saint_room_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { crest_paper_door(ctx, "It's sealed...$R;", "OTZ!$R;", 20125000, 24, 47).await })
}

/// Sealed door (10000877), Magistrate's Chamber (map 20106000): burns a Crest Paper to open the way down to the
/// Prison.
pub const PRISON_DOOR: EventDef = event_def(10000877, "Script.P10000877", EventKind::Npc, prison_door);

fn prison_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { crest_paper_door(ctx, "It's sealed$R;", "OTZ!$R;", 20105000, 3, 32).await })
}

/// Sealed door (10000879), Palace 1F (map 20108000): burns a Crest Paper to open Akaz's Room; a GM picks the normal
/// room or the quest room.
pub const AKAZ_ROOM_DOOR: EventDef = event_def(10000879, "Script.P10000879", EventKind::Npc, akaz_room_door);

fn akaz_room_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            return match ctx
                .select("Admin mode", "", &["Akaz's Room (Normal)", "Akaz's Room (Quest)", "Forget it"])
                .await?
            {
                1 => ctx.warp(20120000, 8, 26),
                2 => ctx.warp(50001000, 8, 26),
                _ => Ok(()),
            };
        }
        ctx.say(131, "It's sealed$R;")?;
        if ctx.select("Use 'Crest Paper'?", "", &["Use", "Don't use"]).await? != 1 {
            return Ok(());
        }
        if ctx.count_item(CREST_PAPER)? == 0 {
            return ctx.say(131, "No 'Crest Paper'$R;");
        }
        ctx.take_item(CREST_PAPER, 1)?;
        ctx.play_sound(2218, false, 100, 50)?;
        ctx.say(131, "Burned the 'Crest Paper'$R;")?;
        ctx.play_sound(2444, false, 100, 50)?;
        // not yet done: during the Fareast quest the original sends a non-possessing PC to the quest copy of the
        // room; the reference leaves that branch out
        ctx.warp(20120000, 8, 26)
    })
}

// ---- Border doors (10000665, 10000810) ------------------------------------------------------------------------------

/// Border (10000665), Southern Cape (map 10046000): leads to Demon's Sleeping Rock after the Iron South border check.
pub const SOUTH_BORDER: EventDef = event_def(10000665, "Script.P10000665", EventKind::Npc, south_border);

fn south_border(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            || has_skill_706(ctx)?
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::SouthBorderCheckDone))?
        {
            return ctx.warp(10061000, 145, 3);
        }
        ctx.say(131, "You cannot enter$R;$RPlease accept Ion Saus$R;Border guard immigration check$R;")
    })
}

/// Border (10000810), Eastern Cape (map 10018100): leads to Moo Moo Plains after the Far East border check.
pub const EAST_BORDER: EventDef = event_def(10000810, "Script.P10000810", EventKind::Npc, east_border);

fn east_border(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            || has_skill_706(ctx)?
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(Knights::EastBorderCheckDone))?
        {
            return ctx.warp(10056000, 4, 81);
        }
        ctx.say(131, "You cannot enter$R;Please accept Faist$R;Border guard immigration check.$R;")
    })
}

// ---- Mystery Faction HQ stairs (10000817) ----------------------------------------------------------------------------

/// Stairs (10000817), Mystery Faction HQ (map 30131001): down to Neutral Island or Saint Island; during the pirate
/// quests (10031402, 10031403) Pirate Island replaces Neutral Island.
pub const MYSTERY_HQ_STAIRS: EventDef = event_def(10000817, "Script.P10000817", EventKind::Npc, mystery_hq_stairs);

fn mystery_hq_stairs(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const NEUTRAL: (u32, u8, u8) = (10054100, 224, 86);
        const PIRATE: (u32, u8, u8) = (10054100, 123, 77);
        const SAINT: (u32, u8, u8) = (10054000, 72, 140);
        let dest = if gm_level(ctx)? >= 100 {
            let opts = ["Go to Neutral Island", "Go to Pirate Island", "Go to Saint Island", "Don't go"];
            match ctx.select("Administrator management mode", "", &opts).await? {
                1 => NEUTRAL,
                2 => PIRATE,
                3 => SAINT,
                _ => return Ok(()),
            }
        } else {
            ctx.say(131, "There's a staircase leading down...$R;")?;
            let pirate = ctx.pc_mut(|pc| pc.quest.as_ref().is_some_and(|q| matches!(q.id, 10031402 | 10031403)))?;
            let (first, label) = if pirate { (PIRATE, "Go to Pirate Island") } else { (NEUTRAL, "Go to Neutral Island") };
            match ctx.select("What to do?", "", &[label, "Go to Saint Island", "Don't go"]).await? {
                1 => first,
                2 => SAINT,
                _ => return Ok(()),
            }
        };
        ctx.warp(dest.0, dest.1, dest.2)
    })
}

// ---- Jade trap (10000832) ------------------------------------------------------------------------------------------

const JADE: u32 = 10013002;
const PURPLE_GOLD_ORB: u32 = 10012600;

/// Trap (10000832), East Dungeon forest: the 'Jade' sends its holder to the elves' secret base (Primeval Forest); a
/// 'Purple-Gold Orb' holder who agreed to help Prosana may go to Hades Jungle; anyone else is sent back.
pub const JADE_TRAP: EventDef = event_def(10000832, "Script.P10000832", EventKind::Npc, jade_trap);

fn jade_trap(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            let opts = ["Go to the elves' secret base", "Go to the retired colonel", "Go to Hades Jungle"];
            return match ctx.select("Administrator management mode", "", &opts).await? {
                1 => jade_glows(ctx).await,
                2 => thrown_back(ctx).await,
                3 => to_hades_jungle(ctx).await,
                _ => Ok(()),
            };
        }
        if ctx.count_item(JADE)? >= 1 {
            return jade_glows(ctx).await;
        }
        let helping = ctx.pc_mut(|pc| pc.c_mask.test_flag(Crusade_Pluto::AgreedToHelp))?;
        if ctx.count_item(PURPLE_GOLD_ORB)? >= 1 && helping {
            ctx.say_npc(0, 131, "…!?$R;I seemed to hear Prosana's voice$R;")?;
            ctx.say_npc_t(0, 131, "Can you help defeat the betraying subjects$Rin Hades Jungle?$R;", "Prosana")?;
            return match ctx.select("Go to Hades Jungle?", "", &["Go to Hades Jungle", "I don't want to go"]).await? {
                1 => to_hades_jungle(ctx).await,
                2 => {
                    ctx.say_npc_t(0, 131, "Okay,$RI respect your decision.$R;", "Prosana")?;
                    end_crusade(ctx)
                }
                _ => Ok(()),
            };
        }
        thrown_back(ctx).await
    })
}

async fn jade_glows(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.show_effect(4081)?;
    ctx.say_npc(0, 131, "The 'Jade' is glowing$R;")?;
    ctx.warp(20092000, 168, 33)
}

async fn thrown_back(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc(0, 131, "Unqualified people, get out$R;")?;
    ctx.warp(20090000, 35, 67)
}

/// Clears both Prosana answers and takes the orb (a GM may have none).
fn end_crusade(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| {
        pc.c_mask.set_flag(Crusade_Pluto::AgreedToHelp, false);
        pc.c_mask.set_flag(Crusade_Pluto::RefusedToHelp, false);
    })?;
    if ctx.count_item(PURPLE_GOLD_ORB)? >= 1 {
        ctx.take_item(PURPLE_GOLD_ORB, 1)?;
    }
    Ok(())
}

async fn to_hades_jungle(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.show_effect(4023)?;
    if ctx.count_item(PURPLE_GOLD_ORB)? >= 1 {
        ctx.say_npc(0, 131, "The 'Purple-Gold Orb' shattered$R;")?;
    }
    end_crusade(ctx)?;
    ctx.warp(20092001, 168, 33)
}

// ---- Mystery Faction Fortress (10000978) --------------------------------------------------------------------------

const ENTRY_PERMIT: u32 = 10048001;

/// Gate (10000978), Mystery Faction Fortress (map 10054001): lets in GMs, wearers of the faction headgear or holders
/// of a permit (taken on entry).
pub const FORTRESS_GATE: EventDef = event_def(
    10000978,
    "Script.P10000978",
    EventKind::RandomPortal {
        map: 10054000,
        x1: 153,
        y1: 159,
        x2: 154,
        y2: 160,
    },
    fortress_gate,
);

fn fortress_gate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100 {
            return portal_event(ctx).await;
        }
        let head = ctx.pc_mut(|pc| pc.inventory.equipment(EquipSlot::Head).map(|i| i.id))?;
        if matches!(head, Some(50025000 | 50026800)) {
            return portal_event(ctx).await;
        }
        if ctx.count_item(ENTRY_PERMIT)? > 0 {
            ctx.take_item(ENTRY_PERMIT, 1)?;
            return portal_event(ctx).await;
        }
        ctx.say(
            131,
            "From here on, no entry for outsiders$R;$RTo enter, please show your permit$R;",
        )
    })
}

// ---- Sky Garden routes (10001033..10001050) -----------------------------------------------------------------------

/// Portal (10001033), Mystery Faction Fortress North (map 10054100): leads to the Pirate Lodge.
pub const TO_PIRATE_LODGE: EventDef = portal(10001033, "Script.P10001033", 30131002, 5, 9, 7, 10);

/// Sky Garden (10001034), Battleship Island (map 10035000): flies to Morgan City with skill 706, a GM account, the
/// west border check or a west permit.
pub const SKY_GARDEN_TO_MORGAN: EventDef = event_def(
    10001034,
    "Script.P10001034",
    EventKind::Npc,
    sky_garden_to_morgan,
);

async fn fly_to_morgan(ctx: &mut ScriptCtx, y: u8) -> ScriptResult {
    ctx.play_sound(2438, false, 100, 50)?;
    ctx.show_effect_at(94, 215, 8066)?;
    ctx.wait(2000)?;
    ctx.warp(10060000, 228, y)
}

fn sky_garden_to_morgan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let title = "This is the Sky Garden to Morgan City";
        if has_skill_706(ctx)? {
            match ctx
                .select(
                    title,
                    "",
                    &["Standard seat", "First-class seat", "Not for now"],
                )
                .await?
            {
                1 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ShowedWestPermit, false))?;
                    ctx.play_sound(2426, false, 100, 50)?;
                    ctx.say(131, "Heading to Morgan City!$R;")?;
                    fly_to_morgan(ctx, 175).await?;
                }
                2 => {
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ShowedWestPermit, false))?;
                    ctx.say(131, "I hope you have a pleasant journey$R;")?;
                    ctx.play_sound(2426, false, 100, 50)?;
                    ctx.say(131, "Heading to Morgan City$R;")?;
                    fly_to_morgan(ctx, 185).await?;
                }
                _ => {}
            }
            return Ok(());
        }
        let allowed = gm_level(ctx)? >= 100
            || ctx.pc_mut(|pc| {
                pc.c_mask.test_flag(Knights::WestBorderCheckDone)
                    || pc.c_mask.test_flag(Knights::ShowedWestPermit)
            })?;
        if allowed {
            if ctx
                .select(title, "", &["Board the Sky Garden", "Not for now"])
                .await?
                == 1
            {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(Knights::ShowedWestPermit, false))?;
                ctx.play_sound(2426, false, 100, 50)?;
                ctx.say(131, "Heading to Morgan City!$R;")?;
                fly_to_morgan(ctx, 195).await?;
            }
            return Ok(());
        }
        ctx.say(131, "Please complete boarding procedures$R;")
    })
}

/// Sky Garden (10001035), Morgan City (map 10060000): flies to Battleship Island once the PC has checked in at
/// the counter.
pub const SKY_GARDEN_TO_BATTLESHIP: EventDef =
    scripted_portal(10001035, "Script.P10001035", sky_garden_to_battleship);

fn sky_garden_to_battleship(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(TravelFGarden::CheckedIn))?
        {
            let options = ["Board the Sky Garden", "Not for now"];
            if ctx
                .select("This is the Sky Garden to Battleship Island", "", &options)
                .await?
                == 1
            {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::CheckedIn, false))?;
                ctx.play_sound(2426, false, 100, 50)?;
                ctx.say_npc(0, 131, "Heading to Battleship Island$R;")?;
                ctx.play_sound(2438, false, 100, 50)?;
                ctx.show_effect_at(223, 170, 8066)?;
                ctx.wait(2000)?;
                ctx.warp(10035000, 101, 205)?;
            }
            return Ok(());
        }
        ctx.say_npc(0, 131, "Please complete boarding procedures$R;")
    })
}

/// Sky Garden (10001036), Tower of Light Lower (map 20146000): flies to Morgan City.
pub const SKY_GARDEN_LIGHT_TO_MORGAN: EventDef =
    scripted_portal(10001036, "Script.P10001036", sky_garden_light_to_morgan);

fn sky_garden_light_to_morgan(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let options = ["Board the Sky Garden", "Not for now"];
        if ctx
            .select("This is the Sky Garden to Morgan City", "", &options)
            .await?
            == 1
        {
            ctx.play_sound(2426, false, 100, 50)?;
            ctx.say_npc(0, 131, "Heading to Morgan City$R;")?;
            ctx.play_sound(2438, false, 100, 50)?;
            ctx.show_effect_at(206, 144, 8066)?;
            ctx.wait(2000)?;
            ctx.warp(10060000, 55, 129)?;
        }
        Ok(())
    })
}

/// Sky Garden (10001037), Morgan City (map 10060000): flies to the Tower of Light with a ticket.
pub const SKY_GARDEN_TO_LIGHT: EventDef =
    scripted_portal(10001037, "Script.P10001037", sky_garden_to_light);

fn sky_garden_to_light(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if gm_level(ctx)? >= 100
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(TravelFGarden::BoughtTicket))?
        {
            let options = ["Board the Sky Garden", "Not for now"];
            if ctx
                .select("This is the Sky Garden to the Tower of Light", "", &options)
                .await?
                == 1
            {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::BoughtTicket, false))?;
                ctx.play_sound(2426, false, 100, 50)?;
                ctx.say_npc(0, 131, "Heading to Tower of Light$R;")?;
                ctx.play_sound(2438, false, 100, 50)?;
                ctx.show_effect_at(37, 133, 8066)?;
                ctx.wait(2000)?;
                ctx.warp(20146000, 199, 142)?;
            }
            return Ok(());
        }
        ctx.say_npc(0, 131, "Please complete boarding procedures$R;")
    })
}

/// Exit (10001050), Merchant Guild HQ (map 30097000): the introduction officers bow and the PC leaves for Morgan
/// City.
pub const MERCHANT_HQ_EXIT: EventDef =
    scripted_portal(10001050, "Script.P10001050", merchant_hq_exit);

fn merchant_hq_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.npc_motion(11000828, 159)?;
        ctx.npc_motion(11000829, 159)?;
        ctx.wait(1000)?;
        ctx.say_npc_t(0, 131, "Thank you$R;", "\"Introduction Officer\"")?;
        ctx.warp(10060000, 81, 152)
    })
}

// ---- Gurudu's Mansion, Northern Dungeon (10001096, 10001097) ------------------------------------------------------

/// Portal (10001096), Gurudu's Mansion (map 50021000): leads to Morgan City.
pub const MANSION_EXIT: EventDef = portal(10001096, "Script.P10001096", 10060000, 80, 130, 81, 131);

/// Door (10001097), Northern Dungeon (map 20014000): stays shut.
pub const EMPTY_COTTAGE_DOOR: EventDef = event_def(
    10001097,
    "Script.P10001097",
    EventKind::Npc,
    empty_cottage_door,
);

fn empty_cottage_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say_t(131, "Looks like I can't get in.", " ") })
}

// ---- Tower of Light (10001201..10001219) --------------------------------------------------------------------------

/// Portal (10001201), Main Hall 4F (map 20143000): leads to the Tower of Light Lower, or to its event copy during
/// the Akaneko quest.
pub const TOWER_LOWER_181: EventDef =
    scripted_portal(10001201, "Script.P10001201", tower_lower_181);

fn tower_lower_181(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let event = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(Neko_05::AkanekoQuestStarted)
                && pc.c_mask.test_flag(Neko_05::LearnedNeedMemory)
                && !pc.c_mask.test_flag(Neko_05::EnteredLightTower)
        })?;
        if event {
            return ctx.warp(20146001, 181, 132);
        }
        ctx.warp(20146000, 181, 132)
    })
}

const AKANEKO: &str = "Cat Spirit (Akaneko)";
const HALLELUYA: &str = "Halleluya in the luggage";

/// Portal (10001202), Tower of Light Lower (map 20146000): leads to Main Hall 4F; during the Akaneko quest Halleluya
/// in the luggage stops the PC first.
pub const TOWER_MAIN_HALL: EventDef =
    scripted_portal(10001202, "Script.P10001202", tower_main_hall);

fn tower_main_hall(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (go, inside, outside, entered) = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            let started = a.test_flag(Neko_05::AkanekoQuestStarted);
            let gave = c.test_flag(Neko_05::GaveRomToHarleleri);
            let entered = c.test_flag(Neko_05::EnteredLightTower);
            let greet = c.test_flag(Neko_05::AskedToGreetMarsha);
            (
                started && entered && greet && !gave,
                started && c.test_flag(Neko_05::LearnedMemorySource) && entered && !greet && !gave,
                started && c.test_flag(Neko_05::LearnedNeedMemory) && !entered,
                entered,
            )
        })?;
        if go {
            return ctx.warp(20143000, 110, 77);
        }
        if inside {
            ctx.say_npc_t(
                0,
                131,
                "Wait!! Halleluya!!$R;$RReally enter the Tower of Light?$R;$PYou can't just do whatever you want,$Rno way, I'm right beside you.$R;$RWhat's wrong?$RHalleluya? Answer me!$R;",
                AKANEKO,
            )?;
            ctx.say_npc_t(0, 131, "Hm?$R;$RYou called me? Akane?$R;", HALLELUYA)?;
            ctx.say_npc_t(
                0,
                131,
                "I called, kept calling your name$R;$RCan't you hear me? Are you listening?$R;$RWhat's wrong, are you feeling unwell?$R;",
                AKANEKO,
            )?;
        } else if outside {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_05::AskedToGreetMarsha, true))?;
            ctx.say_npc_t(
                0,
                131,
                "Wait!! Halleluya!!$R;Didn't properly greet Martha, right?$R;Really...be serious...what's wrong...?$R;Halleluya? Quick, answer!$R;",
                AKANEKO,
            )?;
            ctx.say_npc_t(
                0,
                131,
                "Hmm......??$R;$RYou called me? Akane?$R;",
                HALLELUYA,
            )?;
            ctx.say_npc_t(
                0,
                131,
                "I called, kept calling your name$R;Properly greet Martha...are you listening?$R;$RWhat's wrong, are you feeling unwell?$R;",
                AKANEKO,
            )?;
        } else {
            return ctx.warp(20143000, 110, 77);
        }
        ctx.say_npc_t(
            0,
            131,
            "No, just took a nap,$R;$RNothing is wrong$R;",
            HALLELUYA,
        )?;
        ctx.say_npc_t(
            0,
            131,
            "Sleepy......$R;$RHalleluya is a stone statue, right?$RDoesn't need to sleep?$R;",
            "Cat Spirit (Akane)",
        )?;
        ctx.say_npc_t(
            0,
            131,
            "Meow...meow meow......$R;",
            "Halleluya and cat-spirits in the luggage",
        )?;
        ctx.say_npc(
            0,
            131,
            "Halleluya and cat-spirits in the luggage$Rare conversing$R;$PCan Halleluya understand cat-spirit language?$R;How did I not know before!!$R;",
        )?;
        if entered {
            return ctx.warp(20143000, 110, 77);
        }
        ctx.say_npc_t(
            0,
            131,
            "'Customer'!! 'Customer'!!$R;$RAlready thanked Martha and Emil,$Rsend us to the Tower of Light.$R;",
            HALLELUYA,
        )
    })
}

const COMPUTER_ROM: u32 = 10057900;

/// Tower of Light Lower at `(x, y)`, or a fresh event copy with its monsters while the Akaneko quest still needs the
/// ROM; a possessing PC stays put then.
async fn tower_lower(ctx: &mut ScriptCtx, x: u8, y: u8) -> ScriptResult {
    let event = ctx.pc_mut(|pc| {
        pc.a_mask.test_flag(Neko_05::AkanekoQuestStarted)
            && pc.c_mask.test_flag(Neko_05::EnteredLightTower)
            && !pc.c_mask.test_flag(Neko_05::GaveRomToHarleleri)
    })?;
    if event && ctx.count_item(COMPUTER_ROM)? == 0 {
        if ctx.possessioned_count()? == 0 {
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_05_Map_04", 50017000, 20146001, 199, 144)?;
            ctx.load_spawn_file(map, "DB/Spawns/50017000.xml")?;
            return ctx.warp(map as u32, x, y);
        }
        return Ok(());
    }
    ctx.warp(20146000, x, y)
}

/// Portal (10001215), Main Hall 4F (map 20143000): leads to the Tower of Light Lower.
pub const TOWER_LOWER_106: EventDef =
    scripted_portal(10001215, "Script.P10001215", tower_lower_106);
/// Portal (10001217), Main Hall 4F (map 20143000): leads to the Tower of Light Lower.
pub const TOWER_LOWER_126: EventDef =
    scripted_portal(10001217, "Script.P10001217", tower_lower_126);
/// Portal (10001219), Main Hall 4F (map 20143000): leads to the Tower of Light Lower.
pub const TOWER_LOWER_127: EventDef =
    scripted_portal(10001219, "Script.P10001219", tower_lower_127);

fn tower_lower_106(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(tower_lower(ctx, 106, 126))
}

fn tower_lower_126(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(tower_lower(ctx, 126, 115))
}

fn tower_lower_127(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(tower_lower(ctx, 127, 92))
}

// ---- Tonka (10001270, 10001284) -----------------------------------------------------------------------------------

/// Sky Garden (10001270), Market Pier (map 20023000): flies to Tonka with skill 706 or once the PC has checked
/// in at the counter.
pub const SKY_GARDEN_TO_TONKA: EventDef =
    scripted_portal(10001270, "Script.P10001270", sky_garden_to_tonka);

fn sky_garden_to_tonka(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if has_skill_706(ctx)?
            || ctx.pc_mut(|pc| pc.c_mask.test_flag(TravelFGarden::CheckedInForTonka))?
        {
            let options = ["Board the Sky Garden", "Not for now"];
            if ctx
                .select("This is the Sky Garden to Tonka", "", &options)
                .await?
                == 1
            {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(TravelFGarden::CheckedInForTonka, false))?;
                ctx.play_sound(2426, false, 100, 50)?;
                ctx.say_npc(0, 131, "Heading to Tonka$R;")?;
                ctx.play_sound(2438, false, 100, 50)?;
                ctx.show_effect_at(152, 41, 8066)?;
                ctx.wait(2000)?;
                ctx.warp(10062000, 196, 58)?;
            }
            return Ok(());
        }
        ctx.say_npc(0, 131, "Cannot proceed now.$R;")
    })
}

/// The cat-spirit pets that let a PC into the Akaneko quest copy of the workshop.
const CAT_SPIRIT_PETS: [u32; 5] = [10017900, 10017902, 10017903, 10017905, 10017906];

/// Door (10001284), Tonka Island (map 10062000): leads to Rita's Puppet Workshop, or to its event copies during the
/// Akaneko quest.
pub const PUPPET_WORKSHOP: EventDef =
    scripted_portal(10001284, "Script.P10001284", puppet_workshop);

/// Workshop copy of `template` in `key`; a possessing PC goes to the normal workshop.
fn workshop_copy(ctx: &mut ScriptCtx, template: i32, key: &str) -> ScriptResult {
    if ctx.possessioned_count()? != 0 {
        return ctx.warp(30152001, 6, 11);
    }
    let map = lumeris_scripts::bases::renew_instance(ctx, key, template, 10062000, 110, 88)?;
    ctx.warp(map as u32, 6, 11)
}

fn puppet_workshop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (started, done, garden_done, got, gave, entered, talking, searching) =
            ctx.pc_mut(|pc| {
                let (a, c) = (&pc.a_mask, &pc.c_mask);
                (
                    a.test_flag(Neko_05::AkanekoQuestStarted),
                    a.test_flag(Neko_05::AkanekoQuestDone),
                    c.test_flag(Neko_05::FlyingGardenDone),
                    c.test_flag(Neko_05::GotAkaneko),
                    c.test_flag(Neko_05::GaveRomToHarleleri),
                    c.test_flag(Neko_05::EnteredLightTower),
                    c.test_flag(Neko_05::StartedTalking),
                    c.test_flag(Neko_05::SearchMarshaTrail),
                )
            })?;
        if started && garden_done && !got {
            return workshop_copy(ctx, 50016000, "Neko_05_Map_02");
        }
        if (started && gave && !got)
            || (started && entered && !garden_done && ctx.count_item(COMPUTER_ROM)? >= 1)
            || (started && !done && talking && !searching)
        {
            return workshop_copy(ctx, 50015000, "Neko_05_Map_01");
        }
        let (level, fame, pet) = ctx.pc_mut(|pc| {
            (
                pc.level(),
                pc.fame(),
                pc.inventory.equipment(EquipSlot::Pet).map(|i| i.id),
            )
        })?;
        if level > 29 && fame > 19 && !done && pet.is_some_and(|p| CAT_SPIRIT_PETS.contains(&p)) {
            return workshop_copy(ctx, 50015000, "Neko_05_Map_01");
        }
        ctx.warp(30152001, 6, 11)
    })
}

// ---- Eastern Plains village: Emil's tutorial (10001300, 10001301) -------------------------------------------------

/// Portal (10001300): leads to the Aclonia Eastern Plains (map 10025001).
pub const TO_EASTERN_PLAINS: EventDef =
    portal(10001300, "Script.P10001300", 10025001, 22, 126, 24, 129);

const EMIL: &str = "Emil";
const EMIL_LETTER: u32 = 10043081;
const EMIL_BADGE: u32 = 10009550;
const TOPICS: [&str; 5] = [
    "Talk/Attack",
    "Movement method",
    "How to end the game",
    "How to move maps",
    "Other",
];
const TOPIC_TITLE: &str = "Which aspect of operation do you want to ask about?";
const WELCOME: &str = "First, welcome to the ECO world!$R;$RNow, a magical new world is about to unfold before your eyes.$R;$PNow let me teach you some basic operations!$R;";

/// Portal (10001301), Eastern Cape (map 10018101): Emil stops a newcomer once for the tutorial, then the portal
/// leads on to the Eastern Cape.
pub const VILLAGE_EXIT: EventDef =
    event_def(10001301, "Script.P10001301", EventKind::Npc, village_exit);

fn village_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::TalkedToEmil))? {
            return emil_first_talk(ctx).await;
        }
        if ctx
            .select(
                "Go to next place?",
                "",
                &["Go to next place!", "Look around the village more"],
            )
            .await?
            == 1
        {
            let (x, y) = random_cell(ctx, 187, 189, 64, 67)?;
            ctx.warp(10018001, x, y)?;
        }
        Ok(())
    })
}

async fn emil_first_talk(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::TalkedToEmil, true))?;
    ctx.say_npc_t(
        0,
        65535,
        "Wait a moment!$R;$RBefore you leave, listen to me, okay?$R;",
        EMIL,
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Hello!$R;Is this your first time here?$R;$RMy name is Emil,$R;is in charge of helping$R;Beginners in the ECO world.$R;$POnce you're ready, let's start the personal tutorial...$R;",
        EMIL,
    )?;
    match ctx
        .select(
            "Begin the tutorial?",
            "",
            &["Begin tutorial", "Return to game directly"],
        )
        .await?
    {
        1 => ctx.say_npc_t(0, 65535, WELCOME, EMIL)?,
        2 => {
            ctx.say_npc_t(
                0,
                65535,
                "Really, you won't hear the explanation again!$R;",
                EMIL,
            )?;
            let options = ["Listen to explanation first", "No need to listen!"];
            match ctx
                .select("Really not listening to the explanation?", "", &options)
                .await?
            {
                1 => {
                    ctx.say_npc_t(0, 65535, "Let's begin!$R;", EMIL)?;
                    ctx.say_npc_t(0, 65535, WELCOME, EMIL)?;
                }
                2 => {
                    ctx.play_sound(2040, false, 100, 50)?;
                    // gift: once per character, guarded by `Beginner01::TalkedToEmil` set when this talk starts
                    ctx.give_item(EMIL_LETTER, 1, 0, 0)?;
                    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilLetter, true))?;
                    ctx.say_npc_t(0, 65535, "Obtained 'Emil Introduction Letter'!$R;", " ")?;
                    ctx.say_npc_t(
                        0,
                        65535,
                        "Understood, one last thing.$R;$PAfter arriving at Acropolis,$R;Best to visit the 'Tavern' or 'Tavern Branch'.$R;$PThe 'Tavern' is in 'Acropolis'$R;Eastern part of 'Lower City'!$R;$RThe 'Tavern Branch' is in 'Acropolis'$R;Near the center of the East, South, West, North plains!$R;$PI've given you an introduction letter,$R;Check in the item window, ok?$R;$P'Acropolis' is a very big city!$R;If you get lost, use the 'Guide Robot'.$R;$RThe 'Guide Robot' is a slightly strange robot,$R;They're all over 'Acropolis' and easy to find.$R;",
                        EMIL,
                    )?;
                    ctx.say_npc_t(0, 65535, "Let me send you to 'Acropolis'!$R;", EMIL)?;
                    let (x, y) = random_cell(ctx, 245, 250, 126, 131)?;
                    return ctx.warp(10023100, x, y);
                }
                _ => {}
            }
        }
        _ => {}
    }

    let mut selection = ctx.select(TOPIC_TITLE, "", &TOPICS).await?;
    while selection != 5 {
        match selection {
            1 => ctx.say_npc_t(
                0,
                65535,
                "Want to greet the villagers,$R;Or when attacking enemies,$R;Just left-click on the target.$R;$P...Since you greeted me,$R;You should already know, right?$R;$PIf the target overlaps with others,$R;Just right-click.$R;$RA window with overlapping names will appear,$R;You can choose who to greet inside!$R;",
                EMIL,
            )?,
            2 => ctx.say_npc_t(
                0,
                65535,
                "When moving, just left-click the destination.$R;$RIf you keep clicking for a long time,$R;It will automatically follow the mouse direction.$R;$POperation is difficult when too many people are around.$R;$RAt this point use the keyboard arrow keys to move,$R;It will be more convenient!$R;",
                EMIL,
            )?,
            3 => ctx.say_npc_t(
                0,
                65535,
                "If you want to end the game,$R;Please press the ESC key at upper-left of keyboard...$R;$PIf you press this key...$R;Hey! Don't click now!$R;$PThen...$R;$R'Return to game' or 'Log out'$R;$RJust choose between the two options.$R;$POne thing to note,$R;Ending the game during a conversation,$R;You won't hear the rest of the conversation!$R;$PLogging out takes 5 seconds,$R;$RIf you move or are attacked at this time,$R;Logout will be auto-canceled!$R;$PIn cold, heat, or in water etc.$R;Places where HP gradually decreases,$R;You cannot log out!$R;",
                EMIL,
            )?,
            4 => ctx.say_npc_t(
                0,
                65535,
                "When you want to move to the next map,$R;Did you see the blue light pillar?$R;This is a 'portal',$R;Step on it to enter the next map!$R;$PSimilarly, step on the portal to enter shops.$R;$PIf there's no light pillar,$R;The portal may be hidden.$R;$RIf you think there might be one,$R;Just step on it and try,$R;You may discover something new!$R;",
                EMIL,
            )?,
            _ => {}
        }
        selection = ctx.select(TOPIC_TITLE, "", &TOPICS).await?;
    }

    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(Beginner01::GotEmilBadge))? {
        return emil_gives_badge(ctx);
    }
    ctx.say_npc_t(
        0,
        65535,
        "Let me explain the portal!$R;$RJust click on that portal,$R;You can enter the next stage!$R;$PFollow the road and you'll reach Acropolis!$R;$RRest assured,$R;Just follow the minimap and you won't get lost.$R;",
        EMIL,
    )
}

fn emil_gives_badge(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_npc_t(
        0,
        65535,
        "And...$R;$RThrough the portal ahead,$R;You will enter the next map,$R;Follow the road,$R;there will be a 'gate'!$R;$RMy companion is a Dominion boy.$R;$PHe'll teach you a lot about combat!$R;$RWell then, good luck!$R;",
        EMIL,
    )?;
    ctx.say_npc_t(0, 65535, "This is a gift for you!$R;", EMIL)?;
    ctx.play_sound(2040, false, 100, 50)?;
    // gift: once per character, guarded by `Beginner01::GotEmilBadge` read after the last menu and set right after
    ctx.give_item(EMIL_BADGE, 1, 0, 0)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(Beginner01::GotEmilBadge, true))?;
    ctx.say_npc_t(0, 65535, "Obtained 'Emil Badge'!$R;", " ")?;
    ctx.say_npc_t(
        0,
        65535,
        "Put this badge into the so-called 'Item Box'$R;The pink machine can exchange for$R;Various useful items!$R;$PTry placing the badge$R;Put it in the 'Item Box' in front of me!$R;",
        EMIL,
    )?;
    ctx.say_npc_t(
        0,
        65535,
        "Right!$R;$RBefore leaving, take a walk through the village!$;You'll hear lots of information!$R;",
        EMIL,
    )
}

// ---- Sky Garden Courtyard (10001305, 10001316) --------------------------------------------------------------------

/// Door (10001305), Sky Garden Room (map 30202000): leads to the courtyard, or to an event copy during the Anzu
/// quest.
pub const SKY_GARDEN_ROOM_EXIT: EventDef =
    scripted_portal(10001305, "Script.S10001305", sky_garden_room_exit);

fn sky_garden_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let event = ctx.pc_mut(|pc| {
            pc.a_mask.test_flag(Neko_06::AnzuQuestStarted) && !pc.a_mask.test_flag(Neko_06::GotAnzu)
        })?;
        if event {
            let map = lumeris_scripts::bases::renew_instance(ctx, "Neko_06_Map_04", 50038000, 10023000, 135, 64)?;
            return ctx.warp(map as u32, 7, 10);
        }
        ctx.warp(30201000, 7, 9)
    })
}

/// Door (10001316), Sky Garden Room (map 30202002): leads to the Sky Garden Courtyard (map 30201003).
pub const SKY_GARDEN_ROOM_2_EXIT: EventDef =
    portal(10001316, "Script.P10001316", 30201003, 7, 9, 7, 9);

// ---- Beginner Schools (10001317..10001324) ------------------------------------------------------------------------

const SCHOOL_CLOSED: &str = "……??$R;$RCan't enter?$R;$PAh...forgot to mention.$R;$RExperienced people cannot enter the 'Beginner School'!$R;";

/// Door (10001317), Aclonia Eastern Plains (map 10025000): leads to the Beginner School up to level 15, for the
/// Sumireko quest or for GMs.
pub const EAST_SCHOOL_DOOR: EventDef = event_def(
    10001317,
    "Script.P10001317",
    EventKind::Npc,
    east_school_door,
);

fn east_school_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let quest = ctx.pc_mut(|pc| {
            let (a, c) = (&pc.a_mask, &pc.c_mask);
            a.test_flag(Neko_03::SumirekoQuestStarted)
                && !a.test_flag(Neko_03::SumirekoQuestDone)
                && c.test_flag(Neko_03::AcceptedDowntownAuntTask)
                && !c.test_flag(Neko_03::TalkedToNoviceTeacher)
        })?;
        if quest || gm_level(ctx)? >= 100 {
            return ctx.warp(30091001, 6, 15);
        }
        if ctx.pc_mut(|pc| pc.level())? > 15 {
            return ctx.say_npc(
                0,
                111,
                "……??$R;Can't enter?$R;Ah...forgot.$R;Experienced people cannot enter the 'Beginner School'$R;",
            );
        }
        ctx.warp(30091001, 6, 15)
    })
}

/// Door (10001319), Aclonia Western Plains (map 10022000): leads to the Beginner School below level 15.
pub const WEST_SCHOOL_DOOR: EventDef =
    event_def(10001319, "Script.P10001319", EventKind::Npc, school_door);
/// Door (10001321), Aclonia Southern Plains (map 10031000): leads to the Beginner School below level 15.
pub const SOUTH_SCHOOL_DOOR: EventDef =
    event_def(10001321, "Script.P10001321", EventKind::Npc, school_door);
/// Door (10001323), Aclonia Northern Plains (map 10014000): leads to the Beginner School below level 15.
pub const NORTH_SCHOOL_DOOR: EventDef =
    event_def(10001323, "Script.P10001323", EventKind::Npc, school_door);

fn school_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.level())? < 15 {
            return ctx.warp(30091001, 6, 15);
        }
        ctx.say_npc_t(0, 65535, SCHOOL_CLOSED, " ")
    })
}

/// Exit (10001318), Eastern Plains Beginner School (map 30091001): leads to one of the four plains.
pub const EAST_SCHOOL_EXIT: EventDef =
    event_def(10001318, "Script.P10001318", EventKind::Npc, school_exit);
/// Exit (10001320), Western Plains Beginner School (map 30091002): leads to one of the four plains.
pub const WEST_SCHOOL_EXIT: EventDef =
    event_def(10001320, "Script.P10001320", EventKind::Npc, school_exit);
/// Exit (10001322), Southern Plains Beginner School (map 30091003): leads to one of the four plains.
pub const SOUTH_SCHOOL_EXIT: EventDef =
    event_def(10001322, "Script.P10001322", EventKind::Npc, school_exit);
/// Exit (10001324), Northern Plains Beginner School (map 30091004): leads to one of the four plains.
pub const NORTH_SCHOOL_EXIT: EventDef =
    event_def(10001324, "Script.P10001324", EventKind::Npc, school_exit);

fn school_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let options = [
            "Aclonia Eastern Plains",
            "Aclonia Western Plains",
            "Aclonia Southern Plains",
            "Aclonia Northern Plains",
            "Don't leave",
        ];
        match ctx.select("Where do you want to go?", "", &options).await? {
            1 => ctx.warp(10025000, 108, 123),
            2 => ctx.warp(10022000, 143, 133),
            3 => ctx.warp(10031000, 132, 121),
            4 => ctx.warp(10014000, 123, 147),
            _ => Ok(()),
        }
    })
}

// ---- South Army HQ barrier (10001372..10001374) -------------------------------------------------------------------

const INVISIBLE_WALL: &str = "$RThere's an invisible wall,$Rcan't get in$R;";
const GIANT_TRANSISTOR: u32 = 10023509;

/// Portal (10001372): leads to the South Army HQ Entrance (map 30032000).
pub const TO_SOUTH_ARMY_HQ: EventDef = portal(10001372, "Script.P10001372", 30032000, 2, 1, 2, 1);

/// Barrier (10001373): an invisible wall.
pub const BARRIER: EventDef = event_def(10001373, "Script.P10001373", EventKind::Npc, barrier);

async fn bump_wall(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.wait(333)?;
    ctx.show_effect_on(0, 9571)?;
    ctx.wait(1000)?;
    ctx.say_npc(0, 131, INVISIBLE_WALL)
}

fn barrier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(bump_wall(ctx))
}

/// Barrier (10001374): an invisible wall that ten Giant Mechanical Transistors neutralize during the Sumireko quest.
pub const TRANSISTOR_BARRIER: EventDef = event_def(
    10001374,
    "Script.P10001374",
    EventKind::Npc,
    transistor_barrier,
);

fn transistor_barrier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| {
            pc.c_mask.test_flag(Neko_03::UsedTransistor)
                && !pc.c_mask.test_flag(Neko_03::LeftWithRiro)
        })?;
        if used {
            ctx.say_npc_t(0, 131, "Meow...meow meow......$R;", "\"Cat Spirit\"")?;
            return ctx.say_npc(0, 131, "Ah, right$R;$RNeed to take Riro with us...$R;");
        }
        if ctx.count_item(GIANT_TRANSISTOR)? >= 1 {
            // security: the barrier opens only after all ten transistors are taken
            ctx.take_item(GIANT_TRANSISTOR, 10)?;
            ctx.say_npc(0, 131, "The 'Giant Mechanical Transistor' shattered$R;")?;
            ctx.pc_mut(|pc| pc.c_mask.set_flag(Neko_03::UsedTransistor, true))?;
            ctx.wait(333)?;
            ctx.show_effect_on(0, 4023)?;
            ctx.wait(1000)?;
            return ctx.say_npc(0, 131, "The barrier seems neutralized$R;");
        }
        bump_wall(ctx).await
    })
}

// ---- Haunted mansion (10001499..10001506) -------------------------------------------------------------------------

const DOOR_CLOSED: &str = "The door is tightly closed......$R;";

/// Portal (10001499): leads to the mansion hall (map 20117001).
pub const TO_MANSION_HALL: EventDef = portal(10001499, "Script.P10001499", 20117001, 8, 57, 12, 61);

/// Door (10001500): leads to the Horror Room (map 30098001).
pub const TO_HORROR_ROOM: EventDef =
    event_def(10001500, "Script.P10001500", EventKind::Npc, to_horror_room);
warp_fn!(to_horror_room, 30098001, 5, 7);

/// Door (10001501): leads to the hall (map 20117001) unless the switch is on.
pub const HALL_DOOR: EventDef = event_def(10001501, "Script.P10001501", EventKind::Npc, hall_door);

fn hall_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.c_mask.test_flag(Obake::SwitchActive))? {
            ctx.play_sound(2212, false, 100, 50)?;
            return ctx.say_npc_t(0, 0, DOOR_CLOSED, "");
        }
        ctx.play_sound(2212, false, 100, 50)?;
        ctx.play_sound(2445, false, 100, 50)?;
        ctx.warp(20117001, 14, 28)
    })
}

/// Door (10001502): leads to the Horror Room (map 30154002); on the second run only once the door is open.
pub const HORROR_ROOM_DOOR: EventDef = event_def(
    10001502,
    "Script.P10001502",
    EventKind::Npc,
    horror_room_door,
);

fn horror_room_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (second, open) = ctx.pc_mut(|pc| {
            (
                pc.c_mask.test_flag(Obake::SecondRun),
                pc.c_mask.test_flag(Obake::DoorOpened),
            )
        })?;
        if second {
            if open {
                ctx.warp(30154002, 5, 14)?;
            }
            return Ok(());
        }
        ctx.warp(30154002, 6, 14)
    })
}

/// Door (10001503): leads to the hall (map 20117001).
pub const HALL_DOOR_WEST: EventDef =
    event_def(10001503, "Script.P10001503", EventKind::Npc, hall_door_west);
warp_fn!(hall_door_west, 20117001, 1, 31);

/// Door (10001504): leads to the hall (map 20117001).
pub const HALL_DOOR_SOUTH: EventDef = event_def(
    10001504,
    "Script.P10001504",
    EventKind::Npc,
    hall_door_south,
);
warp_fn!(hall_door_south, 20117001, 14, 33);

/// Door (10001505): leads to the Secret Room (map 50049000) with the second key, or on the second run after the
/// puppet.
pub const SECRET_ROOM_DOOR: EventDef = event_def(
    10001505,
    "Script.S10001505",
    EventKind::Npc,
    secret_room_door,
);

fn secret_room_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (second, puppet, key) = ctx.pc_mut(|pc| {
            let c = &pc.c_mask;
            (
                c.test_flag(Obake::SecondRun),
                c.test_flag(Obake::PuppetChecked2),
                c.test_flag(Obake::GotKey2),
            )
        })?;
        if (second && puppet) || (!second && key) {
            ctx.play_sound(2101, false, 100, 50)?;
            return ctx.warp(50049000, 3, 4);
        }
        ctx.play_sound(2212, false, 100, 50)?;
        ctx.say_npc_t(0, 0, DOOR_CLOSED, "")
    })
}

/// Door (10001506): leads to the basement (map 50050000).
pub const TO_BASEMENT: EventDef =
    event_def(10001506, "Script.P10001506", EventKind::Npc, to_basement);
warp_fn!(to_basement, 50050000, 3, 31);

// ---- Sky-Reaching Tower (10001544..10001549) ----------------------------------------------------------------------

/// Exit (10001544): leaves the Emil World part of the tower for the Sky-Reaching Tower (map 10058000).
pub const LEAVE_EMIL_WORLD: EventDef =
    scripted_portal(10001544, "Script.P10001544", leave_emil_world);

fn leave_emil_world(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "Leave? (Emil World)$R;", "")?;
        if ctx
            .select("Leave? (Emil World)", "", &["No", "Yes"])
            .await?
            == 2
        {
            ctx.warp(10058000, 128, 157)?;
        }
        Ok(())
    })
}

const DRAGON_SLAYING_STONE: u32 = 10011605;

/// Tower door (10001545): enters the Elevator Room (map 20170000), or with a Dragon Slaying Stone its other copy.
pub const TOWER_DOOR: EventDef =
    event_def(10001545, "Script.P10001545", EventKind::Npc, tower_door);

fn tower_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(DRAGON_SLAYING_STONE)? > 0 {
            ctx.say_npc_t(0, 0, "……。$R;", "")?;
            ctx.show_effect(4048)?;
            ctx.say_npc_t(
                0,
                0,
                "'Dragon Slaying Stone'$R;Begins emitting a faint glow!$R;",
                "",
            )?;
            ctx.say_npc_t(0, 0, "Want to$R;lift the 'Dragon Slaying Stone'?$R;", "")?;
            if ctx
                .select(
                    "Lift the 'Dragon Slaying Stone'?",
                    "",
                    &["Don't lift", "Lift it"],
                )
                .await?
                == 2
            {
                ctx.say_npc_t(0, 0, "Lifted the 'Dragon Slaying Stone' high.$R;", "")?;
                ctx.show_effect(4007)?;
                ctx.wait(660)?;
                ctx.show_effect(4007)?;
                ctx.wait(660)?;
                ctx.show_effect(4007)?;
                ctx.show_effect_at(127, 153, 5306)?;
                ctx.play_sound(2407, false, 100, 50)?;
                ctx.wait(990)?;
                ctx.wait(3960)?;
                ctx.say_npc_t(0, 0, "The 'Dragon Slaying Stone' shattered.$R;", "")?;
                ctx.take_item(DRAGON_SLAYING_STONE, 1)?;
                return ctx.warp(20170001, 32, 59);
            }
        }
        if ctx
            .select("Enter the tower?", "", &["Don't enter", "Enter"])
            .await?
            == 2
        {
            ctx.show_effect_at(127, 153, 5306)?;
            ctx.play_sound(2407, false, 100, 50)?;
            ctx.wait(990)?;
            ctx.npc_motion(12002089, 621)?;
            ctx.wait(3960)?;
            ctx.warp(20170000, 31, 59)?;
        }
        Ok(())
    })
}

/// Equipment slots checked against the Dominion level on the way to the Dominion world.
const LEVEL_CHECKED_SLOTS: [EquipSlot; 12] = [
    EquipSlot::Back,
    EquipSlot::ChestAcce,
    EquipSlot::Face,
    EquipSlot::FaceAcce,
    EquipSlot::Head,
    EquipSlot::HeadAcce,
    EquipSlot::LeftHand,
    EquipSlot::LowerBody,
    EquipSlot::RightHand,
    EquipSlot::Shoes,
    EquipSlot::Socks,
    EquipSlot::UpperBody,
];

/// Control panel (10001546): teleports to the Tedania world, or without possession and quest transfers the PC to
/// the Dominion world and takes off equipment above its Dominion level.
pub const CONTROL_PANEL: EventDef =
    event_def(10001546, "Script.P10001546", EventKind::Npc, control_panel);

fn control_panel(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "control panel's$R;Power is still connected.$R;", "")?;
        let options = ["Don't", "Press the upper button", "Press the lower button"];
        match ctx.select("Operate the screen?", "", &options).await? {
            2 => {
                ctx.show_effect(5289)?;
                ctx.say_npc_t(
                    0,
                    131,
                    "Beep......$R;$P……。$R;$P…………。$R;$P………………。$R;$PVisit successful.$R;Beginning teleport to Tedania world.$R;",
                    " ",
                )?;
                ctx.show_effect(5314)?;
                ctx.wait(990)?;
                ctx.warp(11058000, 128, 157)
            }
            3 => {
                if ctx.possessioned_count()? != 0 {
                    return ctx.say(131, "You must remove the possession before passing.");
                }
                if ctx.pc_mut(|pc| pc.quest.is_some())? {
                    return ctx.say(131, "You must complete the quest before passing.");
                }
                ctx.show_effect(5289)?;
                ctx.say_npc_t(
                    0,
                    0,
                    "Beep......$R;$P……。$R;$P…………。$R;$P………………。$R;$PConnection successful.$R;Transfer to Dominion world?$R;",
                    "",
                )?;
                if ctx
                    .select("Transfer?", "", &["Begin dimensional rebirth"])
                    .await?
                    != 1
                {
                    return Ok(());
                }
                // security: possession and quest are checked again after the menu
                if ctx.possessioned_count()? != 0 || ctx.pc_mut(|pc| pc.quest.is_some())? {
                    return Ok(());
                }
                let (lv, jlv) = ctx.pc_mut(|pc| (pc.dominion_level(), pc.dominion_job_level()))?;
                ctx.say_npc_t(
                    0,
                    0,
                    &format!(
                        "Currently displaying your info LV in Dominion world$R;$RＬＶ$R;{lv}$RＪＯＢＬＶ$R;{jlv}。$R;"
                    ),
                    "",
                )?;
                ctx.show_effect(5313)?;
                ctx.wait(990)?;
                ctx.warp(12058000, 127, 155)?;
                ctx.set_home_point(12058000, 128, 155)?;
                for slot in LEVEL_CHECKED_SLOTS {
                    let over = ctx.pc_mut(|pc| {
                        let items = &gd().items.items;
                        pc.inventory
                            .equipment(slot)
                            .is_some_and(|it| it.base_data(items).possible_lv > pc.dominion_level())
                    })?;
                    if over {
                        ctx.remove_equipment(slot)?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    })
}

/// Boat (10001547): rents a boat to Drifting Water Town (map 11053000) or to Tedania.
pub const BOAT_TO_ISLAND: EventDef =
    event_def(10001547, "Script.P10001547", EventKind::Npc, boat_to_island);

fn boat_to_island(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Rent our boat?$RThis way you can go to our island.$R;")?;
        match ctx
            .select(
                "Rent a boat?",
                "",
                &["Need to rent a boat", "Go to Tedania", "Cancel"],
            )
            .await?
        {
            1 => ctx.warp(11053000, 19, 230),
            2 => ctx.warp(11075000, 17, 9),
            _ => Ok(()),
        }
    })
}

/// Boat (10001548): rents a boat back to the Sky-Reaching Tower (map 11058000) or to Tedania.
pub const BOAT_TO_TOWER: EventDef =
    event_def(10001548, "Script.P10001548", EventKind::Npc, boat_to_tower);

fn boat_to_tower(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(
            131,
            "Rent our boat?$RThis way you can return to Sky Tower.$R;",
        )?;
        match ctx
            .select(
                "Rent a boat?",
                "",
                &["Need to rent a boat", "Go to Tedania", "Cancel"],
            )
            .await?
        {
            1 => ctx.warp(11058000, 126, 250),
            2 => ctx.warp(11075000, 17, 9),
            _ => Ok(()),
        }
    })
}

/// Current (10001549): leads to the warm Sea Cave copy on even hours, else the cold one.
pub const SEA_CURRENT: EventDef = scripted_portal(10001549, "Script.P10001549", sea_current);

fn sea_current(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if local_hour() % 2 == 0 {
            ctx.say(131, "It's a warm current now$R;")?;
            return ctx.warp(21180002, 68, 253);
        }
        ctx.say(131, "It's a cold current now$R;")?;
        ctx.warp(21180001, 68, 253)
    })
}

// ---- Mermaid's House, whale (10001567..10001735) ------------------------------------------------------------------

/// Portal (10001567): leads to the Sky-Reaching Tower (map 11058001).
pub const TO_SKY_TOWER: EventDef =
    portal(10001567, "Script.P10001567", 11058001, 126, 157, 129, 158);

/// Opening (10001568): sneaks down to the Mermaid's House (map 21003000).
pub const TO_MERMAID_HOUSE: EventDef = event_def(
    10001568,
    "Script.P10001568",
    EventKind::Npc,
    to_mermaid_house,
);

fn to_mermaid_house(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(0, 0, "You can see something below.$R;", "")?;
        if ctx
            .select("What to do?", "", &["Infiltrate", "Do nothing"])
            .await?
            == 1
        {
            ctx.warp(21003000, 82, 48)?;
        }
        Ok(())
    })
}

/// Portal (10001693): leads to map 21193000.
pub const TO_ABYSS: EventDef = portal(10001693, "Script.P10001693", 21193000, 78, 25, 79, 29);

/// Rope (10001723): climbs into the whale's mouth (map 21190000).
pub const WHALE_ROPE: EventDef =
    event_def(10001723, "Script.P10001723", EventKind::Npc, whale_rope);

fn whale_rope(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_npc_t(
            0,
            0,
            "The opening above is this one$R;Connected to the whale's mouth...$R;$RThere's a rope hanging on it$R;Climb into the whale's mouth?$R;",
            "",
        )?;
        if ctx.select("Climb?", "", &["Don't climb", "Climb!"]).await? == 2 {
            ctx.warp(21190000, 32, 184)?;
        }
        Ok(())
    })
}

/// Portal (10001734): leads to map 20125001.
pub const TO_20125001: EventDef = portal(10001734, "Script.P10001734", 20125001, 24, 24, 24, 24);

/// Portal (10001735): leads to map 21193000 and lights two effects there.
pub const TO_ABYSS_SOUTH: EventDef =
    event_def(10001735, "Script.P10001735", EventKind::Npc, to_abyss_south);

fn to_abyss_south(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.warp(21193000, 127, 241)?;
        ctx.show_effect_on(10668, 4539)?;
        ctx.show_effect_on(10698, 4539)
    })
}

/// Portal (10001696): leads to map 21193000.
pub const TO_ABYSS_EAST: EventDef =
    portal(10001696, "Script.P10001696", 21193000, 132, 208, 135, 210);

// ---- Ruins entry, Mystery Faction (12001500, 12001118) ------------------------------------------------------------

const NO_PERMIT: &str = "You cannot enter or leave here$RPlease obtain a new entry permit$R;";
const RUINS_NO_PERMIT: &str =
    "You cannot enter or leave here$R;Please obtain a new entry permit$R;";

/// The PC's quest, its status and the dungeon it names.
fn quest_dungeon(ctx: &mut ScriptCtx) -> Result<Option<(u32, u8, u32)>, ScriptError> {
    let q = ctx.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))?;
    Ok(q.map(|(id, status)| (id, status, gd().quests.get(id).map_or(0, |d| d.dungeon_id))))
}

/// Ruins entry (12001500): enters a dungeon of the PC or its party, or creates the dungeon of the PC's open quest
/// with an exit by the entry it used.
pub const RUINS_ENTRY: EventDef =
    event_def(12001500, "Script.P12001500", EventKind::Npc, ruins_entry);

fn ruins_entry(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.possible_dungeons()?.is_empty() {
            return ctx.warp_to_dungeon().await;
        }
        let Some((id, status, dungeon)) = quest_dungeon(ctx)? else {
            return ctx.say(131, RUINS_NO_PERMIT);
        };
        if matches!(id, 26500002 | 10032027 | 10032028 | 10032029) {
            return ctx.say(131, "Your accepted quest cannot enter from here.$R;");
        }
        if dungeon == 0 {
            return ctx.say(131, "The portal is not active$R;");
        }
        if status != QUEST_STATUS_OPEN {
            return ctx.say(131, RUINS_NO_PERMIT);
        }
        let (exit, x, y) = match ctx.pc_mut(|pc| pc.map_id)? {
            10066000 => (10066000, 79, 112),
            m @ 20080012..=20080014 => (m, 22, 29),
            30100000 => (30100000, 8, 5),
            _ => (10023100, 247, 124),
        };
        ctx.create_dungeon(dungeon, exit, x, y)?;
        ctx.warp_to_dungeon().await
    })
}

/// Passage (12001118), Mystery Faction North: leads to the Mystery Faction HQ (map 30131001); with sakura mochi it
/// offers to send it to Bru first.
pub const MYSTERY_HQ_PASSAGE: EventDef = event_def(
    12001118,
    "Script.P12001118",
    EventKind::Npc,
    mystery_hq_passage,
);

fn mystery_hq_passage(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(10051801)? >= 1 {
            ctx.say(255, "Send sakura mochi to Bru?$R;")?;
            if ctx
                .select("What to do?", "", &["Sure", "No way I'm going"])
                .await?
                == 1
            {
                return Ok(());
            }
        }
        ctx.warp(30131001, 6, 1)
    })
}

// ---- West Fort (10001602..10001658) -------------------------------------------------------------------------------

const WEST_FORT_WAR: u32 = 12021001;
const GATE_GUARD: &str = "Rashomon Gate Guard";
const GUARD_NPC: u32 = 11001722;

/// Portal (10001623), Golden Bridge (map 12019000): leads to West Fort; during a defence battle offers the shortcut
/// to the Rashomon Gate.
pub const TO_WEST_FORT: EventDef =
    event_def(10001623, "Script.P10001623", EventKind::Npc, to_west_fort);

fn to_west_fort(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.odwar_is_defence(WEST_FORT_WAR)? {
            return ctx.warp(WEST_FORT_WAR, 182, 128);
        }
        ctx.say_npc_t(
            0,
            0,
            "Currently, in West Fort City$R;Because the 'Defense Battle' is in progress$R;You cannot enter the city.$R;$RA shortcut to the 'Rashomon Gate'$R;Use it?$R;",
            "",
        )?;
        if ctx
            .select("Move to 'Rashomon Gate'?", "", &["No", "Yes"])
            .await?
            == 2
        {
            ctx.npc_show(11001698, 0)?;
            return ctx.warp(32003001, 20, 81);
        }
        ctx.warp(12021000, 182, 128)
    })
}

/// Portal (10001635): leads to map 32053000.
pub const TO_32053000: EventDef =
    event_def(10001635, "Script.P10001635", EventKind::Npc, to_32053000);
warp_fn!(to_32053000, 32053000, 3, 6);

/// Portal (10001637): leads to West Fort (map 12021000).
pub const TO_WEST_FORT_SOUTH: EventDef = event_def(
    10001637,
    "Script.P10001637",
    EventKind::Npc,
    to_west_fort_south,
);
warp_fn!(to_west_fort_south, 12021000, 62, 131);

/// Rashomon Gate (10001656): during a defence battle that takes applicants the guard sends defenders into the city
/// and explains the defence; otherwise leads to West Fort (map 12021000).
pub const RASHOMON_GATE: EventDef =
    event_def(10001656, "Script.P10001656", EventKind::Npc, rashomon_gate);

fn rashomon_gate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.odwar_is_defence(WEST_FORT_WAR)? && ctx.odwar_can_apply(WEST_FORT_WAR)? {
            ctx.npc_motion(GUARD_NPC, 131)?;
            ctx.say_npc_t(
                0,
                0,
                "During the defense battle, win or lose...$R;Or until you fall$R;Returning here$R;It can't.$R;$RWill you still go?$R;",
                GATE_GUARD,
            )?;
            let options = ["Quit", "Proceed", "I want to confirm the defense method"];
            match ctx.select("Are you ready?", "", &options).await? {
                2 => {
                    ctx.npc_motion(GUARD_NPC, 131)?;
                    ctx.say_npc_t(0, 0, "I pray for your martial fortune!$R;", GATE_GUARD)?;
                    return ctx.warp(WEST_FORT_WAR, 11, 127);
                }
                3 => {
                    ctx.npc_motion(GUARD_NPC, 131)?;
                    ctx.say_npc_t(
                        0,
                        0,
                        "If there's anything you don't understand$R;Ask me anything.$R;",
                        GATE_GUARD,
                    )?;
                    defence_help(ctx).await?;
                }
                _ => {}
            }
            return Ok(());
        }
        ctx.warp(12021000, 9, 127)
    })
}

async fn defence_help(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = [
        "That's enough",
        "How to defend the city?",
        "How to activate broken symbols",
        "How to restore symbols",
        "Where are the symbols?",
        "Note",
    ];
    match ctx.select("Confirm defense method", "", &options).await? {
        2 => ctx.say_npc_t(
            0,
            0,
            "Scattered around West Fort$R;The symbol for 45 minutes$R;If you can protect even one$R;It will be our victory!$R;$RWhy 45 minutes?$R;$PI don't know the details, but$R;This city is normally surrounded by a barrier$R;It is being protected.$R;$RUntil now, thanks to that barrier$R;Enemies easily attacking the city$R;It couldn't, but$R;The appearance of Champ Monsters$R;That situation changed greatly.$R;$PTheir Champ ability$R;Neutralizing this barrier and destruction activity$R;It made it possible.$R;$RIts activity duration is exactly 45 minutes.$R;In other words, the enemy's activity time limit$R;Until the very last moment, if you can defend the symbols$R;If you can defend it$R;Naturally, it becomes our victory.$R;",
            GATE_GUARD,
        ),
        3 => ctx.say_npc_t(
            0,
            0,
            "Scattered in various parts of this city$R;Examine the 'Symbol Generator'$R;Selecting 'Activate Device'$R;The symbol deploys, but$R;There's one thing to be careful of here$R;There are things that won't happen.$R;$PWhere the symbol deploys$R;With obstacles, the symbol cannot$R;It cannot be deployed.$R;$RIn other words, first that obstacle$R;It needs to be removed.$R;$RBetter to remember well.$R;",
            GATE_GUARD,
        ),
        4 => {
            ctx.npc_motion(GUARD_NPC, 131)?;
            ctx.say_npc_t(
                0,
                0,
                "To restore the symbol$R;The skill 'Symbol Repair' is required.$R;$RThis is a skill anyone can use, but$R;Especially backpacker types$R;It's a skill anyone can handle.$R;$POnce you enter the city$R;You should try it once.$R;",
                GATE_GUARD,
            )
        }
        5 => ctx.say_npc_t(
            0,
            0,
            "The symbol's location$R;Displayed on the 'MAP'$R;Red marker, the 'Symbol Generator''s$R;It deploys right next to you.$R;$PFurthermore, on the red marker$R;By hovering the mouse cursor$R;The name of the nearby symbol$R;It will be displayed on the map.$R;$RYou can't try it here, but...$R;Well, you should actually try it.$R;",
            GATE_GUARD,
        ),
        _ => Ok(()),
    }
}

/// Portal (10001658): leads to the Rashomon Gate (map 32003001).
pub const TO_RASHOMON_GATE: EventDef = event_def(
    10001658,
    "Script.P10001658",
    EventKind::Npc,
    to_rashomon_gate,
);

fn to_rashomon_gate(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.npc_show(11001698, 0)?;
        ctx.warp(32003001, 19, 81)
    })
}

/// Portal (10001622): leads to the Golden Bridge (map 12019000).
pub const TO_GOLDEN_BRIDGE: EventDef = event_def(
    10001622,
    "Script.P10001622",
    EventKind::Npc,
    to_golden_bridge,
);
warp_fn!(to_golden_bridge, 12019000, 3, 80);

/// Refugee tent (10001628): enters the tent (map 32200000) and shows the NPC that belongs to the side the PC
/// arrives from (West Fort war map or not).
pub const REFUGEE_TENT: EventDef =
    event_def(10001628, "Script.P10001628", EventKind::Npc, refugee_tent);

fn refugee_tent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let war_side = ctx.pc_mut(|pc| {
            let on = pc.map_id == 12035001;
            pc.c_mask.set_flag(Emojie00::Toggle, on);
            on
        })?;
        ctx.warp(32200000, 2, 5)?;
        ctx.wait(1000)?;
        ctx.npc_show(if war_side { 11001643 } else { 11001642 }, 0)
    })
}

/// Portal (10001608): leads to map 12035000.
pub const PORTAL_10001608: EventDef = event_def(
    10001608,
    "Script.P10001608",
    EventKind::Npc,
    portal_10001608,
);
warp_fn!(portal_10001608, 12035000, 246, 2);
/// Portal (10001609): leads to map 12035001.
pub const PORTAL_10001609: EventDef = event_def(
    10001609,
    "Script.P10001609",
    EventKind::Npc,
    portal_10001609,
);
warp_fn!(portal_10001609, 12035001, 246, 2);
/// Portal (10001610): leads to map 12028000.
pub const PORTAL_10001610: EventDef = event_def(
    10001610,
    "Script.P10001610",
    EventKind::Npc,
    portal_10001610,
);
warp_fn!(portal_10001610, 12028000, 1, 245);
/// Portal (10001611): leads to map 12028001.
pub const PORTAL_10001611: EventDef = event_def(
    10001611,
    "Script.P10001611",
    EventKind::Npc,
    portal_10001611,
);
warp_fn!(portal_10001611, 12028001, 1, 245);
/// Portal (10001612): leads to map 12020000.
pub const PORTAL_10001612: EventDef = event_def(
    10001612,
    "Script.P10001612",
    EventKind::Npc,
    portal_10001612,
);
warp_fn!(portal_10001612, 12020000, 41, 245);
/// Portal (10001613): leads to map 12020001.
pub const PORTAL_10001613: EventDef = event_def(
    10001613,
    "Script.P10001613",
    EventKind::Npc,
    portal_10001613,
);
warp_fn!(portal_10001613, 12020001, 41, 245);
/// Portal (10001602): leads to map 12028000.
pub const PORTAL_10001602: EventDef = event_def(
    10001602,
    "Script.P10001602",
    EventKind::Npc,
    portal_10001602,
);
warp_fn!(portal_10001602, 12028000, 42, 1);
/// Portal (10001615): leads to map 12028001.
pub const PORTAL_10001615: EventDef = event_def(
    10001615,
    "Script.P10001615",
    EventKind::Npc,
    portal_10001615,
);
warp_fn!(portal_10001615, 12028001, 42, 1);
/// Portal (10001616): leads to the Golden Bridge (map 12019000).
pub const PORTAL_10001616: EventDef = event_def(
    10001616,
    "Script.P10001616",
    EventKind::Npc,
    portal_10001616,
);
warp_fn!(portal_10001616, 12019000, 255, 168);
/// Portal (10001617): leads to map 12019001.
pub const PORTAL_10001617: EventDef = event_def(
    10001617,
    "Script.P10001617",
    EventKind::Npc,
    portal_10001617,
);
warp_fn!(portal_10001617, 12019001, 255, 168);
/// Portal (10001618): leads to map 12020000.
pub const PORTAL_10001618: EventDef = event_def(
    10001618,
    "Script.P10001618",
    EventKind::Npc,
    portal_10001618,
);
warp_fn!(portal_10001618, 12020000, 1, 168);
/// Portal (10001619): leads to map 12020001.
pub const PORTAL_10001619: EventDef = event_def(
    10001619,
    "Script.P10001619",
    EventKind::Npc,
    portal_10001619,
);
warp_fn!(portal_10001619, 12020001, 1, 168);
/// Portal (10001632): leads to map 12022000.
pub const PORTAL_10001632: EventDef = event_def(
    10001632,
    "Script.P10001632",
    EventKind::Npc,
    portal_10001632,
);
warp_fn!(portal_10001632, 12022000, 1, 159);
/// Portal (10001633): leads to map 12020000.
pub const PORTAL_10001633: EventDef = event_def(
    10001633,
    "Script.P10001633",
    EventKind::Npc,
    portal_10001633,
);
warp_fn!(portal_10001633, 12020000, 255, 159);

// ---- Trap, Card Lab, DEM customize room (12001090, 10001759, 10001793) --------------------------------------------

/// Trap (12001090): springs and drops the PC on map 20091000.
pub const TRAP: EventDef = event_def(12001090, "Script.P12001090", EventKind::Npc, trap);

fn trap(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.show_effect(4539)?;
        ctx.say_npc(0, 131, "It's a trap!!$R;")?;
        ctx.warp(20091000, 187, 225)
    })
}

/// Portal (10001759), Card Lab (map 30166000): leads to Lower City.
pub const CARD_LAB_EXIT: EventDef =
    event_def(10001759, "Script.P10001759", EventKind::Npc, card_lab_exit);
warp_fn!(card_lab_exit, 10024000, 50, 150);

/// Portal (10001793): leads to Lower City and removes the PC's DEM customize room.
pub const DEM_ROOM_EXIT: EventDef =
    event_def(10001793, "Script.P10001793", EventKind::Npc, dem_room_exit);

fn dem_room_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.warp(10024000, 158, 157)?;
        let room = ctx.pc_mut(|pc| pc.c_int["DEM_Customize_Map"])?;
        ctx.delete_map_instance(room)?;
        // security: the deleted id is cleared, so a later reuse of that id is never taken for this PC's instance
        ctx.pc_mut(|pc| pc.c_int["DEM_Customize_Map"] = 0)
    })
}

// ---- Forgotten Gateway, boats, Al Shar (10002019..10001910) -------------------------------------------------------

/// Gateway (10002019): leads to the east or west Forgotten Gateway (maps 11073050, 11073051).
pub const FORGOTTEN_GATEWAY: EventDef =
    scripted_portal(10002019, "Script.P10002019", forgotten_gateway);

fn forgotten_gateway(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Which way?$R;")?;
        match ctx
            .select("Which way?", "", &["East", "West", "Cancel"])
            .await?
        {
            1 => ctx.warp(11073050, 36, 62),
            2 => ctx.warp(11073051, 36, 62),
            _ => Ok(()),
        }
    })
}

/// Boat (10001909): sails to Sky Tower Island (map 11058000) or Voltrea (map 11053000).
pub const BOAT_PIER: EventDef = scripted_portal(10001909, "Script.P10001909", boat_pier);

fn boat_pier(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "Where to take the boat?$R;")?;
        match ctx
            .select("Where to?", "", &["Sky Tower Island", "Voltrea", "Cancel"])
            .await?
        {
            1 => ctx.warp(11058000, 128, 247),
            2 => ctx.warp(11053000, 21, 232),
            _ => Ok(()),
        }
    })
}

/// Exit (10001823), Al Shar (map 11024000): leads to an exit of the upper or lower floor.
pub const AL_SHAR_EXIT_23: EventDef = scripted_portal(10001823, "Script.P10001823", al_shar_exit);
/// Exit (10001822), Al Shar (map 11024000): leads to an exit of the upper or lower floor.
pub const AL_SHAR_EXIT_22: EventDef = scripted_portal(10001822, "Script.P10001822", al_shar_exit);
/// Exit (10001825), Al Shar (map 11024000): leads to an exit of the upper or lower floor.
pub const AL_SHAR_EXIT_25: EventDef = scripted_portal(10001825, "Script.P10001825", al_shar_exit);
/// Exit (10001824), Al Shar (map 11024000): leads to an exit of the upper or lower floor.
pub const AL_SHAR_EXIT_24: EventDef = scripted_portal(10001824, "Script.P10001824", al_shar_exit);

fn al_shar_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if lumeris_scripts_quests::main_story::hook(ctx).await? {
            return Ok(());
        }
        ctx.say(131, "Where to?$R;")?;
        match ctx
            .select("Where to?", "", &["Upper Floor", "Lower Floor", "Cancel"])
            .await?
        {
            1 => match ctx
                .select("Which exit?", "", &["North", "South", "Cancel"])
                .await?
            {
                1 => ctx.warp(11023000, 128, 37),
                2 => ctx.warp(11023000, 128, 219),
                _ => Ok(()),
            },
            2 => {
                let options = [
                    "Northeast Exit",
                    "Northwest Exit",
                    "Southeast Exit",
                    "Southwest Exit",
                    "Cancel",
                ];
                match ctx.select("Which exit?", "", &options).await? {
                    1 => ctx.warp(11024000, 111, 29),
                    2 => ctx.warp(11024000, 144, 29),
                    3 => ctx.warp(11024000, 144, 226),
                    4 => ctx.warp(11024000, 111, 226),
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    })
}

/// Portal (10002126): leads to map 10005000.
pub const TO_10005000: EventDef = portal(10002126, "Script.P10002126", 10005000, 8, 252, 8, 252);

/// Forgotten Courtyard entrance (10001910): enters a dungeon of the PC or its party, or creates the dungeon of the
/// PC's open quest from one of the two Forgotten Gateways.
pub const FORGOTTEN_COURTYARD: EventDef = event_def(
    10001910,
    "Script.P10001910",
    EventKind::Npc,
    forgotten_courtyard,
);

fn forgotten_courtyard(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.possible_dungeons()?.is_empty() {
            return ctx.warp_to_dungeon().await;
        }
        let Some((_, status, dungeon)) = quest_dungeon(ctx)? else {
            return ctx.say(131, NO_PERMIT);
        };
        if dungeon == 0 {
            return ctx.say(131, "The portal is not active$R;");
        }
        if status != QUEST_STATUS_OPEN {
            return ctx.say(131, NO_PERMIT);
        }
        let map = ctx.pc_mut(|pc| pc.map_id)?;
        if map != 11073050 && map != 11073051 {
            return ctx.say(131, "Strange, where would you enter the courtyard from?");
        }
        let res = ctx.create_dungeon(dungeon, map, 58, 36)?;
        if res == 0 {
            return ctx.say(131, &res.to_string());
        }
        ctx.warp_to_dungeon().await
    })
}

// ---- Theater doors (10000104-10000107) -----------------------------------------------------------------------------

/// Theater door: event id, screen room map, entry cell.
const THEATER_DOORS: &[(u32, u32, u8, u8)] = &[
    (10000104, 30190000, 11, 21),
    (10000105, 30191000, 11, 22),
    (10000106, 30192000, 11, 22),
    (10000107, 30193000, 11, 22),
];

/// "hh:mm" parts of a time of day given in seconds since midnight (wraps past midnight).
fn hm(secs: i64) -> (i64, i64) {
    let s = secs.rem_euclid(86_400);
    (s / 3600, s % 3600 / 60)
}

/// Theater door: lets a PC with a ticket for the next movie into the screen room from 10 minutes before the start
/// until 1 minute before; with no movie scheduled it opens the empty room (`map + 4000`).
fn theater_door(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some(&(_, map, x, y)) = THEATER_DOORS.iter().find(|d| d.0 == ctx.event_id) else {
            return Ok(());
        };
        let Some(next) = ctx.get_next_movie(map) else {
            return ctx.warp(map + 4000, 11, 21);
        };
        let (h, m) = hm(i64::from(next.start));
        if let Some(cur) = ctx.get_current_movie(map) {
            let msg = format!(
                "Currently showing {},$R;cannot enter!$R;The next movie will start at {h:02}:{m:02}$R;{}",
                cur.name, next.name
            );
            return ctx.say(131, &msg);
        }
        let span = i64::from(next.start) - i64::from(secs_of_day(now()));
        if !(0..=600).contains(&span) {
            let (eh, em) = hm(i64::from(next.start) - 600);
            let msg = format!(
                "The next movie will start at {h:02}:{m:02}$R;{}$R;The earliest you can enter is at {eh:02}:{em:02}",
                next.name
            );
            return ctx.say(131, &msg);
        }
        if span < 60 {
            let msg = format!(
                "Movie {} is about to start,$R;you've already missed the entry time$R;Please come back next time!",
                next.name
            );
            return ctx.say(131, &msg);
        }
        if ctx.count_item(next.ticket)? <= 0 {
            let msg = format!(
                "The next movie will start at {h:02}:{m:02}$R;{}$R;But it seems you haven't bought a ticket",
                next.name
            );
            return ctx.say(131, &msg);
        }
        if ctx.possessioned_count()? == 0 {
            return ctx.warp(map, x, y);
        }
        let msg = format!(
            "The next movie will start at {h:02}:{m:02}$R;{}$R;Huh? Someone is possessing?$R;Please come down quickly for ticket check!",
            next.name
        );
        ctx.say(131, &msg)
    })
}

// ---- Infinite Corridor floors (10000501-10000598) ------------------------------------------------------------------

/// Infinite Corridor stairs: event id, key item, target map, target rectangle x1, y1, x2, y2.
const CORRIDOR_STAIRS: &[(u32, u32, u32, i32, i32, i32, i32)] = &[
    (10000501, 10010000, 20070001, 22, 83, 25, 85),
    (10000503, 10010001, 20070002, 22, 83, 25, 85),
    (10000505, 10010002, 20070003, 22, 83, 25, 85),
    (10000507, 10010003, 20070004, 22, 83, 25, 85),
    (10000509, 10010004, 20070005, 22, 83, 25, 85),
    (10000511, 10010005, 20070006, 22, 83, 25, 85),
    (10000513, 10010006, 20070007, 22, 83, 25, 85),
    (10000515, 10010007, 20070008, 22, 83, 25, 85),
    (10000517, 10010008, 20071009, 22, 83, 25, 85),
    (10000519, 10010009, 20070010, 22, 83, 25, 85),
    (10000521, 10010010, 20070011, 22, 83, 25, 85),
    (10000523, 10010011, 20070012, 22, 83, 25, 85),
    (10000525, 10010012, 20070013, 22, 83, 25, 85),
    (10000527, 10010013, 20070014, 22, 83, 25, 85),
    (10000529, 10010014, 20070015, 22, 83, 25, 85),
    (10000531, 10010015, 20070016, 22, 83, 25, 85),
    (10000533, 10010016, 20070017, 22, 83, 25, 85),
    (10000535, 10010017, 20070018, 22, 83, 25, 85),
    (10000537, 10010018, 20071019, 22, 83, 25, 85),
    (10000539, 10010019, 20070020, 22, 83, 25, 85),
    (10000541, 10010020, 20070021, 22, 83, 25, 85),
    (10000543, 10010021, 20070022, 22, 83, 25, 85),
    (10000545, 10010022, 20070023, 22, 83, 25, 85),
    (10000547, 10010023, 20070024, 22, 83, 25, 85),
    (10000549, 10010024, 20070025, 22, 83, 25, 85),
    (10000551, 10010025, 20070026, 22, 83, 25, 85),
    (10000553, 10010026, 20070027, 22, 83, 25, 85),
    (10000555, 10010027, 20070028, 22, 83, 25, 85),
    (10000557, 10010028, 20071029, 22, 83, 25, 85),
    (10000559, 10010029, 20070030, 22, 83, 25, 85),
    (10000561, 10010030, 20070031, 22, 83, 25, 85),
    (10000563, 10010031, 20070032, 22, 83, 25, 85),
    (10000565, 10010032, 20070033, 22, 83, 25, 85),
    (10000567, 10010033, 20070034, 22, 83, 25, 85),
    (10000569, 10010034, 20070035, 22, 83, 25, 85),
    (10000571, 10010035, 20070036, 22, 83, 25, 85),
    (10000573, 10010036, 20070037, 22, 83, 25, 85),
    (10000575, 10010037, 20070038, 22, 83, 25, 85),
    (10000577, 10010038, 20071039, 22, 83, 25, 85),
];

/// Infinite Corridor stairs: one key item per person (the PC and every actor it possesses) opens them; every key
/// the PC carries is used up.
fn corridor_stairs(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some(&(_, item, map, x1, y1, x2, y2)) =
            CORRIDOR_STAIRS.iter().find(|d| d.0 == ctx.event_id)
        else {
            return Ok(());
        };
        let need = ctx.possessioned_count()? + 1;
        let have = ctx.count_item(item)?;
        if usize::try_from(have).is_ok_and(|h| need <= h) {
            let (x, y) = random_cell(ctx, x1, x2, y1, y2)?;
            ctx.take_item(item, u16::try_from(have).unwrap_or(u16::MAX))?;
            return ctx.warp(map, x, y);
        }
        ctx.say(
            131,
            "The portal is not active$R;$PYou may not have enough items$R;",
        )
    })
}

/// Infinite Corridor exit: back to the entrance in Step Desert.
fn corridor_exit(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx
            .select("Return to entrance?", "", &["No", "Yes"])
            .await?
            == 2
        {
            ctx.warp(10042000, 80, 134)?;
        }
        Ok(())
    })
}

/// Every event of this module, in file order.
pub static EVENTS: &[EventDef] = &[
    SOUTH_BRIDGE_TO_LOWER_CITY,
    SOUTH_ARMY_COMMANDER_ROOM,
    COMMAND_ROOM,
    COMMAND_ROOM_EXIT,
    CITY_WALKWAY_EXIT,
    NORTHERN_PLAINS_TO_NORTH_BRIDGE,
    LIFT_COURTYARD,
    LIFT_2F,
    LIFT_3F,
    LIFT_4F,
    LIFT_5F,
    FROZEN_TUNNEL,
    SOUTHERN_DUNGEON_WEST,
    SOUTHERN_DUNGEON_EAST,
    TO_ADVENTURERS_GUILD,
    TO_MERCHANT_GUILD,
    TO_MINORITY_ROOM,
    TO_HIDDEN_ROOM,
    FARMER_GUILD_EXIT,
    ALCHEMIST_GUILD_EXIT,
    PUPPETEER_GUILD_EXIT,
    ADVENTURERS_GUILD_EXIT,
    MERCHANT_GUILD_EXIT,
    TANIA_ROOM_EXIT,
    MINORITY_ROOM_EXIT,
    HIDDEN_ROOM_EXIT,
    SEA_CAVE_EXIT,
    TO_SEA_CAVE,
    TO_SKY_GARDEN,
    GARDEN_ROOM_ENTER,
    GARDEN_ROOM_EXIT,
    TAILOR_HOUSE_EXIT,
    MERFOLK_HIDEOUT,
    TENT_EXIT,
    TO_EASTERN_CAPE,
    END_TUTORIAL,
    EASTERN_CAPE_WEST,
    TO_RESIDENCE,
    RESIDENCE_EXIT,
    TO_MERCHANT_SHOP,
    TO_ARENA,
    NORTH_BORDER,
    TO_AISU_ISLAND,
    TO_POLAR_REGION,
    TO_INFINITE_CORRIDOR,
    TO_NORTON_CAFE,
    MAGIC_HQ_EXIT,
    MAGIC_HQ_ROOMS,
    BEDROOM_EXIT,
    FIREPLACE_PASSAGE,
    CHAPEL_EXIT,
    SEALED_CHAPEL_DOOR,
    FORTRESS_GATE,
    TO_PIRATE_LODGE,
    SKY_GARDEN_TO_MORGAN,
    SKY_GARDEN_TO_BATTLESHIP,
    SKY_GARDEN_LIGHT_TO_MORGAN,
    SKY_GARDEN_TO_LIGHT,
    MERCHANT_HQ_EXIT,
    MANSION_EXIT,
    EMPTY_COTTAGE_DOOR,
    TOWER_LOWER_181,
    TOWER_MAIN_HALL,
    TOWER_LOWER_106,
    TOWER_LOWER_126,
    TOWER_LOWER_127,
    SKY_GARDEN_TO_TONKA,
    PUPPET_WORKSHOP,
    TO_EASTERN_PLAINS,
    VILLAGE_EXIT,
    SKY_GARDEN_ROOM_EXIT,
    SKY_GARDEN_ROOM_2_EXIT,
    EAST_SCHOOL_DOOR,
    EAST_SCHOOL_EXIT,
    WEST_SCHOOL_DOOR,
    WEST_SCHOOL_EXIT,
    SOUTH_SCHOOL_DOOR,
    SOUTH_SCHOOL_EXIT,
    NORTH_SCHOOL_DOOR,
    NORTH_SCHOOL_EXIT,
    TO_SOUTH_ARMY_HQ,
    BARRIER,
    TRANSISTOR_BARRIER,
    TO_MANSION_HALL,
    TO_HORROR_ROOM,
    HALL_DOOR,
    HORROR_ROOM_DOOR,
    HALL_DOOR_WEST,
    HALL_DOOR_SOUTH,
    SECRET_ROOM_DOOR,
    TO_BASEMENT,
    LEAVE_EMIL_WORLD,
    TOWER_DOOR,
    CONTROL_PANEL,
    BOAT_TO_ISLAND,
    BOAT_TO_TOWER,
    SEA_CURRENT,
    TO_SKY_TOWER,
    TO_MERMAID_HOUSE,
    TO_ABYSS,
    WHALE_ROPE,
    TO_20125001,
    TO_ABYSS_SOUTH,
    TO_ABYSS_EAST,
    RUINS_ENTRY,
    MYSTERY_HQ_PASSAGE,
    TO_WEST_FORT,
    TO_32053000,
    TO_WEST_FORT_SOUTH,
    RASHOMON_GATE,
    TO_RASHOMON_GATE,
    TO_GOLDEN_BRIDGE,
    REFUGEE_TENT,
    PORTAL_10001608,
    PORTAL_10001609,
    PORTAL_10001610,
    PORTAL_10001611,
    PORTAL_10001612,
    PORTAL_10001613,
    PORTAL_10001602,
    PORTAL_10001615,
    PORTAL_10001616,
    PORTAL_10001617,
    PORTAL_10001618,
    PORTAL_10001619,
    PORTAL_10001632,
    PORTAL_10001633,
    TRAP,
    CARD_LAB_EXIT,
    DEM_ROOM_EXIT,
    FORGOTTEN_GATEWAY,
    BOAT_PIER,
    AL_SHAR_EXIT_23,
    AL_SHAR_EXIT_22,
    AL_SHAR_EXIT_25,
    AL_SHAR_EXIT_24,
    TO_10005000,
    FORGOTTEN_COURTYARD,
    UNDEAD_CASTLE_GATE,
    KINGS_BEDROOM_DOOR,
    SAINT_ROOM_DOOR,
    PRISON_DOOR,
    AKAZ_ROOM_DOOR,
    SOUTH_BORDER,
    EAST_BORDER,
    MYSTERY_HQ_STAIRS,
    JADE_TRAP,
    event_def(10000104, "Script.P10000104", EventKind::Npc, theater_door),
    event_def(10000105, "Script.P10000105", EventKind::Npc, theater_door),
    event_def(10000106, "Script.P10000106", EventKind::Npc, theater_door),
    event_def(10000107, "Script.P10000107", EventKind::Npc, theater_door),
    event_def(
        10000501,
        "Script.P10000501",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000503,
        "Script.P10000503",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000505,
        "Script.P10000505",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000507,
        "Script.P10000507",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000509,
        "Script.P10000509",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000511,
        "Script.P10000511",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000513,
        "Script.P10000513",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000515,
        "Script.P10000515",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000517,
        "Script.P10000517",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000519,
        "Script.P10000519",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000521,
        "Script.P10000521",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000523,
        "Script.P10000523",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000525,
        "Script.P10000525",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000527,
        "Script.P10000527",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000529,
        "Script.P10000529",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000531,
        "Script.P10000531",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000533,
        "Script.P10000533",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000535,
        "Script.P10000535",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000537,
        "Script.P10000537",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000539,
        "Script.P10000539",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000541,
        "Script.P10000541",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000543,
        "Script.P10000543",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000545,
        "Script.P10000545",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000547,
        "Script.P10000547",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000549,
        "Script.P10000549",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000551,
        "Script.P10000551",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000553,
        "Script.P10000553",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000555,
        "Script.P10000555",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000557,
        "Script.P10000557",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000559,
        "Script.P10000559",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000561,
        "Script.P10000561",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000563,
        "Script.P10000563",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000565,
        "Script.P10000565",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000567,
        "Script.P10000567",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000569,
        "Script.P10000569",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000571,
        "Script.P10000571",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000573,
        "Script.P10000573",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000575,
        "Script.P10000575",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(
        10000577,
        "Script.P10000577",
        EventKind::Npc,
        corridor_stairs,
    ),
    event_def(10000502, "Script.P10000502", EventKind::Npc, corridor_exit),
    event_def(10000504, "Script.P10000504", EventKind::Npc, corridor_exit),
    event_def(10000506, "Script.P10000506", EventKind::Npc, corridor_exit),
    event_def(10000508, "Script.P10000508", EventKind::Npc, corridor_exit),
    event_def(10000510, "Script.P10000510", EventKind::Npc, corridor_exit),
    event_def(10000512, "Script.P10000512", EventKind::Npc, corridor_exit),
    event_def(10000514, "Script.P10000514", EventKind::Npc, corridor_exit),
    event_def(10000516, "Script.P10000516", EventKind::Npc, corridor_exit),
    event_def(10000518, "Script.P10000518", EventKind::Npc, corridor_exit),
    event_def(10000520, "Script.P10000520", EventKind::Npc, corridor_exit),
    event_def(10000522, "Script.P10000522", EventKind::Npc, corridor_exit),
    event_def(10000524, "Script.P10000524", EventKind::Npc, corridor_exit),
    event_def(10000526, "Script.P10000526", EventKind::Npc, corridor_exit),
    event_def(10000528, "Script.P10000528", EventKind::Npc, corridor_exit),
    event_def(10000530, "Script.P10000530", EventKind::Npc, corridor_exit),
    event_def(10000532, "Script.P10000532", EventKind::Npc, corridor_exit),
    event_def(10000534, "Script.P10000534", EventKind::Npc, corridor_exit),
    event_def(10000536, "Script.P10000536", EventKind::Npc, corridor_exit),
    event_def(10000538, "Script.P10000538", EventKind::Npc, corridor_exit),
    event_def(10000540, "Script.P10000540", EventKind::Npc, corridor_exit),
    event_def(10000542, "Script.P10000542", EventKind::Npc, corridor_exit),
    event_def(10000544, "Script.P10000544", EventKind::Npc, corridor_exit),
    event_def(10000546, "Script.P10000546", EventKind::Npc, corridor_exit),
    event_def(10000548, "Script.P10000548", EventKind::Npc, corridor_exit),
    event_def(10000550, "Script.P10000550", EventKind::Npc, corridor_exit),
    event_def(10000552, "Script.P10000552", EventKind::Npc, corridor_exit),
    event_def(10000554, "Script.P10000554", EventKind::Npc, corridor_exit),
    event_def(10000556, "Script.P10000556", EventKind::Npc, corridor_exit),
    event_def(10000558, "Script.P10000558", EventKind::Npc, corridor_exit),
    event_def(10000560, "Script.P10000560", EventKind::Npc, corridor_exit),
    event_def(10000562, "Script.P10000562", EventKind::Npc, corridor_exit),
    event_def(10000564, "Script.P10000564", EventKind::Npc, corridor_exit),
    event_def(10000566, "Script.P10000566", EventKind::Npc, corridor_exit),
    event_def(10000568, "Script.P10000568", EventKind::Npc, corridor_exit),
    event_def(10000570, "Script.P10000570", EventKind::Npc, corridor_exit),
    event_def(10000572, "Script.P10000572", EventKind::Npc, corridor_exit),
    event_def(10000574, "Script.P10000574", EventKind::Npc, corridor_exit),
    event_def(10000576, "Script.P10000576", EventKind::Npc, corridor_exit),
    event_def(10000578, "Script.P10000578", EventKind::Npc, corridor_exit),
    event_def(10000580, "Script.P10000580", EventKind::Npc, corridor_exit),
    event_def(10000582, "Script.P10000582", EventKind::Npc, corridor_exit),
    event_def(10000584, "Script.P10000584", EventKind::Npc, corridor_exit),
    event_def(10000586, "Script.P10000586", EventKind::Npc, corridor_exit),
    event_def(10000588, "Script.P10000588", EventKind::Npc, corridor_exit),
    event_def(10000590, "Script.P10000590", EventKind::Npc, corridor_exit),
    event_def(10000592, "Script.P10000592", EventKind::Npc, corridor_exit),
    event_def(10000594, "Script.P10000594", EventKind::Npc, corridor_exit),
    event_def(10000596, "Script.P10000596", EventKind::Npc, corridor_exit),
    event_def(10000598, "Script.P10000598", EventKind::Npc, corridor_exit),
];
