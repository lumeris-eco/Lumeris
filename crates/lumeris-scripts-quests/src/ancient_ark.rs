//! Ancient Ark lobby 1 (map 30210000): Tai Brother opens the Another Chronicle prologue, the Necronomicon gives the EX
//! capture 「知りたがりの少女」, and reporting its clear to Tai Brother unlocks the Another Book (navi 12120030).
//!
//! The capture runs on instance copies of the three capture maps, then a reward room. A one-second timer per PC
//! drives it step by step: each step shows its goal in the capture window, plays its talk scenes, spawns its
//! fighters and ends on its condition (a wave killed, a pack leader killed, a spot reached, a time held). Dr. Iris
//! and later Iris Another fight at the PC's side; if either falls, or the time runs out, the capture fails.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{PcRace, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_map_core::combat::skill_util::is_pc_ally_npc;
use lumeris_map_core::packets::content::ancient_ark as aa;
use lumeris_map_core::pc::actor::{ANOTHER_UNLOCK_NAVI, another_unlocked, unlock_another, unlock_title};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::world::World;
use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance, delete_map_instance, is_map_instance};
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::world::spatial::{CombatNpc, spawn_combat_npc};

pub const LOBBY: u32 = 30210000;
const TAI: u32 = 18002257;
const BOOK: u32 = 18002254;

/// Char var: 1 once the prologue was opened at Tai Brother.
const PROLOGUE: &str = "AnotherArk_Prologue";
/// Char var: 1 capture taken, 2 cleared, 3 reported.
const GIRL: &str = "AnotherArk_Girl";

const NAVI_PROLOGUE_OPEN: u32 = 12101010;
const NAVI_TAKEN: u32 = 12120010;
const NAVI_CLEARED: u32 = 12120020;
const TITLE_GIRL: i32 = 169;
/// Fame the capture needs: a player measured 20 for 「知りたがりの少女」.
const FAME_NEEDED: u32 = 20;

/// Entry rule of the EX captures: a third job at level 100 or more, or a DEM at level 100 or more.
pub fn capture_entry_ok(pc: &ActorPc) -> bool {
    let third = pc.race != PcRace::Dem && pc.job == pc.job_3();
    (third || pc.race == PcRace::Dem) && pc.level() >= 100
}

/// The lobby NPCs this module shows per PC; the Necronomicon appears once the prologue is open.
pub fn npc_visible(pc: &ActorPc, npc: u32) -> Option<bool> {
    match npc {
        TAI => Some(true),
        BOOK => Some(pc.c_int[PROLOGUE] != 0),
        _ => None,
    }
}

fn tai(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (prologue, girl, unlocked, third95) = ctx.pc_mut(|pc| {
            let third95 = (pc.race == PcRace::Dem || pc.job == pc.job_3()) && pc.level() >= 95;
            (pc.c_int[PROLOGUE], pc.c_int[GIRL], another_unlocked(pc), third95)
        })?;
        const NAME: &str = "Tai Brother";
        if girl == 2 && !unlocked {
            ctx.say_t(
                131,
                "You're back! And Dr. Iris's little$R;double came home with you.$R;$PThat book... the Another Book$R;answers you now. Open it from$R;your equipment window.$R;",
                NAME,
            )?;
            ctx.pc_mut(|pc| {
                pc.c_int[GIRL] = 3;
                unlock_another(pc);
                unlock_title(pc, TITLE_GIRL);
            })?;
            ctx.navi_quest_completed_up(NAVI_CLEARED)?;
            ctx.navi_quest_completed_up(ANOTHER_UNLOCK_NAVI)?;
            ctx.with(|w, h| {
                if let Some(sid) = h.sid {
                    w.send(sid, lumeris_map_core::packets::pc::ano_button(1));
                }
            })?;
            return Ok(());
        }
        if unlocked {
            return ctx.say_t(131, "Collect the pieces of an Another$R;and bind them into a page.$R;", NAME);
        }
        if prologue == 0 {
            if !third95 {
                return ctx.say_t(131, "The stories in this library are$R;too heavy for you yet.$R;", NAME);
            }
            ctx.say_t(
                131,
                "That book on the table... the$R;Necronomicon. Pages flew out of it$R;and the Roa's shadows hid inside.$R;$PIf you want to follow them, talk$R;to the book.$R;",
                NAME,
            )?;
            ctx.pc_mut(|pc| pc.c_int[PROLOGUE] = 1)?;
            ctx.navi_quest_completed_up(NAVI_PROLOGUE_OPEN)?;
            return Ok(());
        }
        ctx.say_t(131, "The Necronomicon is waiting.$R;", NAME)
    })
}


fn book(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const NAME: &str = "Necronomicon";
        let (prologue, entry, fame, map, running) = ctx.pc_mut(|pc| {
            (pc.c_int[PROLOGUE], capture_entry_ok(pc), pc.fame(), pc.map_id, pc.t_int[STEP] != 0)
        })?;
        // security: the book answers only a PC in the lobby that opened the prologue and meets the entry rule;
        // NPC activation itself does not check where the PC stands
        if prologue == 0 || map != LOBBY || running {
            return Ok(());
        }
        if !entry {
            return ctx.say_t(0, "The pages stay shut.$R;(Third job Lv100 or more, or a DEM$R;at Lv100 or more.)$R;", NAME);
        }
        if fame < FAME_NEEDED {
            return ctx.say_t(0, "The pages stay shut.$R;(Fame 20 or more.)$R;", NAME);
        }
        if ctx.select("EX capture", "", &["The Curious Girl", "Leave"]).await? != 1 {
            return Ok(());
        }
        ctx.pc_mut(|pc| {
            if pc.c_int[GIRL] == 0 {
                pc.c_int[GIRL] = 1;
            }
        })?;
        ctx.navi_quest_completed_up(NAVI_TAKEN)?;
        begin(ctx).await
    })
}

/// Capture id of 「知りたがりの少女」 in the client's capture table.
pub const CAPTURE: u32 = 200014;
/// Time limit, seconds.
const LIMIT: i32 = 3600;
/// Reward room time, seconds.
const REWARD_TIME: i32 = 300;
/// The PC goes back this long after the last reward chest broke, seconds.
const REWARD_AFTER_CHESTS: i32 = 60;
const TIMER: &str = "AncientArkCapture";

// Temp vars of the running capture.
/// Step, 1-based; [`REWARD`] in the reward room; 0 none.
pub const STEP: &str = "AA_Step";
const MAP: &str = "AA_Map";
const STEP_AT: &str = "AA_StepAt";
const DEADLINE: &str = "AA_Deadline";
/// The step whose window lines were sent.
const SHOWN: &str = "AA_Shown";
/// The floor whose goal list was sent, 1-based.
const FLOOR_SHOWN: &str = "AA_FloorShown";
const LEFT: &str = "AA_Left";
const TOTAL: &str = "AA_Total";
const LEADER: &str = "AA_Leader";
const IRIS_ID: &str = "AA_Iris";
const ANOTHER_ID: &str = "AA_Another";
const BOSS_ID: &str = "AA_Boss";
/// Bit per minimap icon slot sent as shown.
const ICONS: &str = "AA_Icons";
pub const REWARD: i32 = 100;

const LOBBY_EXIT: (u8, u8) = (63, 70);

// Combat NPC rows of the client table.
const IRIS: u32 = 10006100;
const IRIS_ANOTHER: u32 = 10006500;
const BALULU: u32 = 10005800;
const BALULU_KID: u32 = 10005801;
const DEM_XXX: u32 = 10005900;
const LAND_RUNNER: u32 = 10006000;
const DIGAUTA: u32 = 10006400;
const IRREGULAR: u32 = 10006600;
/// Combat NPC side of the players' allies and of their enemies.
const SIDE_ALLY: u32 = 0;
const SIDE_FOE: u32 = 1;

// Goal and situation lines of the client gimmick table.
const PROTECT_IRIS: u32 = 40000000;
const PROTECT_ANOTHER: u32 = 40000002;

/// Who a step spawns: (drawn id, stats mob). Mobs are drawn from the monster table, foes and allies from the
/// combat NPC table. Rows without stats fight with the stats of a mob of their level and kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Who {
    Mob(u32, u32),
    Foe(u32, u32),
    Ally(u32, u32),
}

const OLD_DRAGO: Who = Who::Mob(10960301, 10070401);
const OLD_BIRD: Who = Who::Mob(10140301, 10140901);
const PROTECTOR: Who = Who::Mob(10870701, 10340308);
const DEM_XX: Who = Who::Mob(14330508, 14320200);
const DEVICE: Who = Who::Mob(14600003, 14460000);
const fn rock_symbol(n: u32) -> Who {
    Who::Mob(41154499 + n, 14460000)
}
const CHEST: Who = Who::Mob(10370051, 10370051);
const W_IRIS: Who = Who::Ally(IRIS, 10410002);
const W_ANOTHER: Who = Who::Ally(IRIS_ANOTHER, 10400002);
const W_BALULU: Who = Who::Ally(BALULU, 10070401);
const W_BALULU_KID: Who = Who::Ally(BALULU_KID, 10130703);
const W_DEM_XXX: Who = Who::Foe(DEM_XXX, 14330000);
const W_LAND_RUNNER: Who = Who::Foe(LAND_RUNNER, 14330000);
const W_IRREGULAR: Who = Who::Foe(IRREGULAR, 19070400);
const W_DIGAUTA: Who = Who::Foe(DIGAUTA, 14170501);

#[derive(Debug, Clone, Copy)]
struct Spawn {
    who: Who,
    n: u8,
    at: (u8, u8),
}

const fn sp(who: Who, n: u8, at: (u8, u8)) -> Spawn {
    Spawn { who, n, at }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Done {
    /// Every enemy on the floor is down.
    Kill,
    /// The first spawn of the step is down; the rest of its pack flees.
    Leader,
    /// The PC stands within [`REACH`] cells of the spot.
    Reach(u8, u8),
    /// The time has passed, seconds.
    Hold(u32),
    /// The goal shows as done at once; the step ends after the time, seconds.
    Ending(u32),
}

/// Cells around a spot that count as reaching it.
const REACH: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hook {
    None,
    /// The boss takes no damage until the next step.
    BossShield,
    BossOpen,
}

struct Step {
    floor: usize,
    goal: u32,
    talks: &'static [u16],
    situation: &'static [u32],
    spawn: &'static [Spawn],
    done: Done,
    hook: Hook,
}

const fn st(floor: usize, goal: u32, talks: &'static [u16], spawn: &'static [Spawn], done: Done) -> Step {
    Step { floor, goal, talks, situation: &[], spawn, done, hook: Hook::None }
}

struct Floor {
    template: u32,
    arrive: (u8, u8),
    goals: &'static [u32],
    allies: &'static [Who],
}

const FLOORS: [Floor; 3] = [
    Floor { template: 80020000, arrive: (40, 140), goals: &[PROTECT_IRIS], allies: &[W_IRIS] },
    Floor { template: 80030000, arrive: (128, 136), goals: &[PROTECT_IRIS, PROTECT_ANOTHER], allies: &[W_IRIS, W_ANOTHER] },
    Floor { template: 80040000, arrive: (60, 160), goals: &[PROTECT_IRIS, PROTECT_ANOTHER], allies: &[W_IRIS, W_ANOTHER] },
];
const REWARD_ROOM: Floor = Floor { template: 80010000, arrive: (32, 44), goals: &[], allies: &[] };
const BOSS_AT: (u8, u8) = (100, 128);
const CHESTS: [(u8, u8); 2] = [(26, 26), (38, 26)];

/// The capture as the recordings show it; goal cells are the minimap marks of the client gimmick table.
const STEPS: [Step; 23] = [
    // floor 1: the island
    st(0, 50000000, &[10003, 10004, 10005], &[sp(OLD_DRAGO, 1, (55, 68)), sp(OLD_BIRD, 3, (55, 68))], Done::Leader),
    st(0, 50000001, &[10006], &[sp(PROTECTOR, 1, (42, 112)), sp(OLD_BIRD, 4, (42, 112))], Done::Leader),
    st(0, 50000002, &[10007, 10008], &[sp(W_BALULU, 1, (128, 193)), sp(W_BALULU_KID, 1, (128, 193)), sp(OLD_BIRD, 5, (128, 193))], Done::Kill),
    st(0, 50000003, &[10009, 10011, 10012, 10013], &[sp(DEM_XX, 4, (167, 105))], Done::Kill),
    st(0, 50000004, &[10014], &[], Done::Reach(170, 75)),
    st(0, 50000005, &[10015], &[sp(W_ANOTHER, 1, (170, 75)), sp(W_LAND_RUNNER, 1, (170, 75)), sp(DEM_XX, 2, (170, 75))], Done::Kill),
    Step { situation: &[60000014], ..st(0, 50000006, &[10016, 10017], &[], Done::Reach(221, 181)) },
    st(0, 50000007, &[10018], &[sp(W_DEM_XXX, 1, (221, 181))], Done::Kill),
    st(0, 50000008, &[10019], &[], Done::Reach(138, 90)),
    // floor 2: the ruins
    st(1, 50000014, &[10020, 10021], &[], Done::Reach(215, 126)),
    st(1, 50000015, &[10022, 10023], &[sp(DEVICE, 1, (215, 126))], Done::Kill),
    st(1, 50000016, &[10024, 10025], &[sp(DEM_XX, 5, (215, 126))], Done::Kill),
    st(1, 50000017, &[], &[sp(rock_symbol(1), 1, (215, 126))], Done::Kill),
    st(1, 50000018, &[10026, 10027], &[sp(rock_symbol(2), 1, (128, 40)), sp(DEM_XX, 2, (128, 40))], Done::Kill),
    st(1, 50000024, &[10028], &[sp(rock_symbol(3), 1, (39, 127)), sp(DEM_XX, 2, (39, 127))], Done::Kill),
    st(1, 50000026, &[10030, 10031, 10032, 10033], &[sp(W_IRREGULAR, 1, (39, 127))], Done::Kill),
    st(1, 50000027, &[], &[sp(rock_symbol(4), 1, (128, 215))], Done::Kill),
    st(1, 50000028, &[10034, 10035], &[sp(W_IRREGULAR, 2, (128, 215))], Done::Kill),
    st(1, 50000029, &[10036], &[sp(DEM_XX, 4, (128, 215))], Done::Hold(45)),
    st(1, 50000030, &[], &[], Done::Reach(127, 127)),
    // floor 3: the boss terrace
    Step {
        situation: &[60000020, 60000028],
        hook: Hook::BossShield,
        ..st(2, 50000010, &[10037, 10038, 10039], &[sp(W_DIGAUTA, 1, BOSS_AT)], Done::Hold(60))
    },
    Step { situation: &[60000023, 60000029], hook: Hook::BossOpen, ..st(2, 50000011, &[10040, 10041], &[], Done::Kill) },
    st(2, 50000012, &[10042], &[], Done::Ending(15)),
];

/// Minimap slots of the capture: (kind, slot, drawn id); kind 0 combat NPCs, 1 monsters.
const ICON_SLOTS: [(u8, u8, u32); 8] = [
    (0, 0, IRIS),
    (0, 1, IRIS_ANOTHER),
    (0, 3, BALULU),
    (0, 4, DEM_XXX),
    (0, 5, LAND_RUNNER),
    (0, 7, IRREGULAR),
    (1, 0, 10960301),
    (1, 1, 10870701),
];

/// Talk scenes when Dr. Iris or Iris Another falls.
const TALK_IRIS_DOWN: u16 = 10044;
const TALK_ANOTHER_DOWN: u16 = 10045;

fn now() -> i32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i32)
}

fn send(w: &mut World, pc: ActorKey, p: Vec<u8>) {
    if let Some(sid) = w.session_of(pc) {
        w.send(sid, p);
    }
}

fn tv(w: &World, pc: ActorKey, k: &str) -> i32 {
    w.pc(pc).map_or(0, |p| p.t_int[k])
}

fn set_tv(w: &mut World, pc: ActorKey, k: &str, v: i32) {
    if let Ok(p) = w.pc_mut(pc) {
        p.t_int[k] = v;
    }
}

/// The live actor with id `id` on `map`.
fn live(w: &World, map: u32, id: i32) -> Option<ActorKey> {
    let k = w.maps.get(&map)?.get_actor(ActorId(id as u32))?;
    alive(w, k).then_some(k)
}

fn alive(w: &World, k: ActorKey) -> bool {
    w.resolve(k).is_some_and(|a| a.actor.hp > 0 && !a.actor.buff.test(BuffFlag::Dead))
}

/// The live enemies on `map`: every mob that is no players' ally.
fn enemies(w: &World, map: u32) -> Vec<ActorKey> {
    let Some(m) = w.maps.get(&map) else { return Vec::new() };
    m.actors_by_id
        .values()
        .copied()
        .filter(|&k| alive(w, k) && w.resolve(k).is_some_and(|a| a.actor.as_mob().is_some()) && !is_pc_ally_npc(w, k))
        .collect()
}

/// Starts the capture for `pc`: floor 1 and the driving timer.
async fn begin(ctx: &mut ScriptCtx) -> ScriptResult {
    let pc = ctx.pc();
    let ok = ctx.with(|w, _| {
        set_tv(w, pc, DEADLINE, now() + LIMIT);
        set_tv(w, pc, FLOOR_SHOWN, 0);
        enter_floor(w, pc, 0, 1)
    })?;
    if !ok {
        return Ok(());
    }
    let key = ctx.add_timer(TIMER, 1000, 1000, true, true, true, on_timer)?;
    ctx.activate_timer(&key)
}

fn on_timer(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pc = ctx.pc();
        if !ctx.with(|w, _| tick(w, pc))? {
            ctx.deactivate_timer(&key)?;
            ctx.delete_timer(TIMER)?;
        }
        Ok(())
    })
}

/// Moves `pc` to a new instance of `floor` (index into [`FLOORS`], or the reward room past them) and starts step
/// `step` there. False when the instance could not be made.
fn enter_floor(w: &mut World, pc: ActorKey, floor: usize, step: i32) -> bool {
    let f = FLOORS.get(floor).unwrap_or(&REWARD_ROOM);
    let here = w.pc(pc).map_or(0, |p| p.map_id);
    let id = create_map_instance(w, InstanceCreator::Pc(pc), f.template, LOBBY, LOBBY_EXIT.0, LOBBY_EXIT.1, true, 999, false);
    let Some(info) = w.maps.get(&id).map(|m| m.info).filter(|_| id != 0) else { return false };
    let (x, y) = (pos_x8to16(f.arrive.0, info.width), pos_y8to16(f.arrive.1, info.height));
    send_actor_to_map(w, pc, id, x, y, false);
    drop_floor(w, pc, here);
    set_tv(w, pc, MAP, id as i32);
    set_tv(w, pc, ICONS, 0);
    for &(kind, slot, _) in &ICON_SLOTS {
        set_tv(w, pc, icon_key(kind, slot), 0);
    }
    for k in [IRIS_ID, ANOTHER_ID, BOSS_ID] {
        set_tv(w, pc, k, 0);
    }
    for &who in f.allies {
        place(w, pc, id, who, (f.arrive.0, f.arrive.1.saturating_sub(2)));
    }
    start_step(w, pc, step);
    true
}

/// Spawns one fighter of `who` near cell `at` of `map`; remembers Dr. Iris, Iris Another and the boss.
fn place(w: &mut World, pc: ActorKey, map: u32, who: Who, at: (u8, u8)) -> Option<ActorKey> {
    let info = w.maps.get(&map)?.info;
    let (x, y) = (pos_x8to16(at.0, info.width), pos_y8to16(at.1, info.height));
    let jitter = |w: &mut World| (w.rnd(-200, 200) as i16, w.rnd(-200, 200) as i16);
    let (dx, dy) = jitter(w);
    let (x, y) = (x.saturating_add(dx), y.saturating_add(dy));
    let base = CombatNpc { map_id: map, x, y, move_range: 1000, ..Default::default() };
    let n = match who {
        Who::Mob(look, stats) => CombatNpc { look, stats, active: !is_still(look), ..base },
        Who::Foe(id, stats) => CombatNpc { npc_id: id, stats, side: SIDE_FOE, active: true, ..base },
        Who::Ally(id, stats) => CombatNpc { npc_id: id, stats, side: SIDE_ALLY, master: Some(pc), active: true, ..base },
    };
    let n = if is_still_who(who) { CombatNpc { move_range: 0, ..n } } else { n };
    let k = spawn_combat_npc(w, n)?;
    let slot = match who {
        Who::Ally(IRIS, _) => Some(IRIS_ID),
        Who::Ally(IRIS_ANOTHER, _) => Some(ANOTHER_ID),
        Who::Foe(DIGAUTA, _) => Some(BOSS_ID),
        _ => None,
    };
    if let Some(s) = slot {
        set_tv(w, pc, s, k.id.0 as i32);
    }
    Some(k)
}

/// Rock symbols, devices and chests stand still and never attack.
fn is_still(look: u32) -> bool {
    (41154500..=41154503).contains(&look) || look == 14600003 || look == 10370051
}

fn is_still_who(who: Who) -> bool {
    matches!(who, Who::Mob(look, _) if is_still(look))
}

/// Sets up step `n` (1-based): spawns its fighters; its window lines go out on the next tick.
fn start_step(w: &mut World, pc: ActorKey, n: i32) {
    set_tv(w, pc, STEP, n);
    set_tv(w, pc, STEP_AT, now());
    set_tv(w, pc, LEFT, -1);
    set_tv(w, pc, LEADER, 0);
    let Some(s) = STEPS.get(n as usize - 1) else { return };
    let map = tv(w, pc, MAP) as u32;
    let mut first = true;
    for p in s.spawn {
        for _ in 0..p.n {
            let k = place(w, pc, map, p.who, p.at);
            if first && let Some(k) = k {
                set_tv(w, pc, LEADER, k.id.0 as i32);
                first = false;
            }
        }
    }
    let boss = live(w, map, tv(w, pc, BOSS_ID));
    match (s.hook, boss) {
        (Hook::BossShield, Some(b)) => {
            additions::apply(w, b, default_buff(None, "DamageNullify", s.done_secs() as i32 * 1000 + 5000))
        }
        (Hook::BossOpen, Some(b)) => additions::remove(w, b, "DamageNullify"),
        _ => {}
    }
    let total = enemies(w, map).len() as i32;
    set_tv(w, pc, TOTAL, total);
}

impl Step {
    fn done_secs(&self) -> u32 {
        match self.done {
            Done::Hold(s) | Done::Ending(s) => s,
            _ => 0,
        }
    }

    fn count(&self, left: i32, total: i32, elapsed: i32) -> aa::GoalCount {
        match self.done {
            Done::Kill => aa::GoalCount::Left { done: (total - left).max(0) as u32, total: total.max(0) as u32 },
            Done::Hold(s) => aa::GoalCount::Seconds((s as i32 - elapsed).max(0) as u32),
            _ => aa::GoalCount::None,
        }
    }
}

/// One second of the capture. False once it is over for `pc`.
pub fn tick(w: &mut World, pc: ActorKey) -> bool {
    let Ok(p) = w.pc(pc) else { return false };
    let (step, map, here) = (p.t_int[STEP], p.t_int[MAP] as u32, p.map_id);
    if step == 0 {
        return false;
    }
    // the PC left the capture map (death warp, logout, GM move): the capture ends
    if here != map {
        clear(w, pc);
        drop_floor(w, pc, map);
        return false;
    }
    if step == REWARD {
        return reward_tick(w, pc, map);
    }
    let Some(s) = STEPS.get(step as usize - 1) else { return false };
    show(w, pc, step, s);
    let t = now();
    if t >= tv(w, pc, DEADLINE) {
        return fail(w, pc, None);
    }
    // the escorts fail the capture once they joined and fell
    for (k, talk) in [(IRIS_ID, TALK_IRIS_DOWN), (ANOTHER_ID, TALK_ANOTHER_DOWN)] {
        let id = tv(w, pc, k);
        if id != 0 && live(w, map, id).is_none() {
            return fail(w, pc, Some(talk));
        }
    }
    icons(w, pc, map);
    let elapsed = t - tv(w, pc, STEP_AT);
    let finished = match s.done {
        Done::Kill => {
            let left = enemies(w, map).len() as i32;
            if left != tv(w, pc, LEFT) {
                set_tv(w, pc, LEFT, left);
                let c = s.count(left, tv(w, pc, TOTAL), elapsed);
                send(w, pc, aa::goal(0, s.goal, 0, c));
            }
            left == 0
        }
        Done::Leader => {
            let down = live(w, map, tv(w, pc, LEADER)).is_none();
            if down {
                // the pack flees once its leader is down
                for k in enemies(w, map) {
                    lumeris_map_core::combat::mob::on_die_with(w, k, false);
                }
            }
            down
        }
        Done::Reach(x, y) => w.pc(pc).ok().and_then(|p| w.maps.get(&map).map(|m| (p.x, p.y, m.info))).is_some_and(
            |(px, py, info)| {
                let (cx, cy) = (i32::from(pos_x16to8(px, info.width)), i32::from(pos_y16to8(py, info.height)));
                (cx - i32::from(x)).abs() <= REACH && (cy - i32::from(y)).abs() <= REACH
            },
        ),
        Done::Hold(secs) | Done::Ending(secs) => elapsed >= secs as i32,
    };
    if finished {
        next(w, pc, step);
    }
    true
}

/// Sends the floor's goal list on arrival and the step's window lines once.
fn show(w: &mut World, pc: ActorKey, step: i32, s: &Step) {
    let floor = s.floor as i32 + 1;
    if tv(w, pc, FLOOR_SHOWN) != floor {
        let left = (tv(w, pc, DEADLINE) - now()).max(0) as u32;
        send(w, pc, if floor == 1 { aa::capture_start(CAPTURE, left) } else { aa::time_left(left) });
        let f = &FLOORS[s.floor];
        let goals: Vec<(u32, u8)> = f.goals.iter().map(|&g| (g, 0)).collect();
        send(w, pc, aa::floor_goals(floor as u8, &goals));
        send(w, pc, aa::room(13, f.template, 0, &[], &[]));
        set_tv(w, pc, FLOOR_SHOWN, floor);
    }
    if tv(w, pc, SHOWN) == step {
        return;
    }
    set_tv(w, pc, SHOWN, step);
    if step == 6 {
        send(w, pc, aa::goal(0, PROTECT_ANOTHER, 0, aa::GoalCount::None));
    }
    let state = u8::from(matches!(s.done, Done::Ending(_)));
    let elapsed = now() - tv(w, pc, STEP_AT);
    let c = s.count(tv(w, pc, TOTAL), tv(w, pc, TOTAL), elapsed);
    send(w, pc, aa::goal(0, s.goal, state, c));
    for &g in s.situation {
        send(w, pc, aa::goal(2, g, 0, aa::GoalCount::None));
    }
    for &t in s.talks {
        send(w, pc, aa::talk(t));
    }
}

/// Ends step `step`: its goal turns done, then the next step starts, on a new floor when it changes.
fn next(w: &mut World, pc: ActorKey, step: i32) {
    let s = &STEPS[step as usize - 1];
    if !matches!(s.done, Done::Ending(_)) {
        send(w, pc, aa::goal(0, s.goal, 1, aa::GoalCount::None));
    }
    let n = step + 1;
    match STEPS.get(n as usize - 1) {
        Some(nx) if nx.floor == s.floor => start_step(w, pc, n),
        Some(nx) => {
            if !enter_floor(w, pc, nx.floor, n) {
                fail(w, pc, None);
            }
        }
        None => finish(w, pc),
    }
}

/// The boss fell and the ending played: the capture counts as cleared and the PC moves to the reward room.
fn finish(w: &mut World, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc)
        && p.c_int[GIRL] < 2
    {
        p.c_int[GIRL] = 2;
    }
    send(w, pc, aa::capture_end(REWARD_TIME as u32));
    if !enter_floor(w, pc, FLOORS.len(), REWARD) {
        back_to_lobby(w, pc);
        return;
    }
    let map = tv(w, pc, MAP) as u32;
    for at in CHESTS {
        place(w, pc, map, CHEST, at);
    }
    set_tv(w, pc, LEADER, 0);
}

/// The reward room: back to the lobby when its time is up, or a minute after the last chest broke.
fn reward_tick(w: &mut World, pc: ActorKey, map: u32) -> bool {
    let t = now();
    let chests = enemies(w, map).len();
    if chests == 0 && tv(w, pc, LEADER) == 0 {
        set_tv(w, pc, LEADER, t);
    }
    let broke = tv(w, pc, LEADER);
    let over = t - tv(w, pc, STEP_AT) >= REWARD_TIME || (broke != 0 && t - broke >= REWARD_AFTER_CHESTS);
    if over {
        back_to_lobby(w, pc);
        return false;
    }
    true
}

/// The capture failed: the scene of the fallen ally, the window closes, back to the lobby.
fn fail(w: &mut World, pc: ActorKey, talk: Option<u16>) -> bool {
    if let Some(t) = talk {
        send(w, pc, aa::talk(t));
    }
    send(w, pc, aa::capture_end(0));
    back_to_lobby(w, pc);
    false
}

fn back_to_lobby(w: &mut World, pc: ActorKey) {
    let here = tv(w, pc, MAP) as u32;
    clear(w, pc);
    if let Some(info) = w.maps.get(&LOBBY).map(|m| m.info) {
        send_actor_to_map(w, pc, LOBBY, pos_x8to16(LOBBY_EXIT.0, info.width), pos_y8to16(LOBBY_EXIT.1, info.height), false);
    }
    drop_floor(w, pc, here);
}

fn clear(w: &mut World, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc) {
        for k in [STEP, MAP, STEP_AT, DEADLINE, SHOWN, FLOOR_SHOWN, LEFT, TOTAL, LEADER, IRIS_ID, ANOTHER_ID, BOSS_ID, ICONS] {
            p.t_int.remove(k);
        }
        for &(kind, slot, _) in &ICON_SLOTS {
            p.t_int.remove(icon_key(kind, slot));
        }
    }
}

/// Minimap icons of the capture's named fighters, with their HP; an icon goes once its fighter is gone.
fn icons(w: &mut World, pc: ActorKey, map: u32) {
    let Some(info) = w.maps.get(&map).map(|m| m.info) else { return };
    let mut found: Vec<(u8, u8, u32, u8, u8, u8)> = Vec::new();
    for k in w.maps.get(&map).map(|m| m.actors_by_id.values().copied().collect::<Vec<_>>()).unwrap_or_default() {
        let Some(a) = w.resolve(k) else { continue };
        let Some(m) = a.actor.as_mob().filter(|_| alive(w, k)) else { continue };
        let id = if m.another_id != 0 { m.another_id } else { m.mob_id() };
        let Some(&(kind, slot, _)) = ICON_SLOTS.iter().find(|s| s.2 == id) else { continue };
        if found.iter().any(|f| f.0 == kind && f.1 == slot) {
            continue;
        }
        let hp = (u64::from(a.actor.hp) * 100 / u64::from(a.actor.max_hp.max(1))) as u8;
        found.push((kind, slot, k.id.0, pos_x16to8(a.actor.x, info.width), pos_y16to8(a.actor.y, info.height), hp));
    }
    let before = tv(w, pc, ICONS);
    let mut now_shown = 0;
    for (kind, slot, actor, x, y, hp) in found {
        let bit = 1 << (kind * 10 + slot);
        now_shown |= bit;
        // an icon goes out again only when its fighter moved to another cell or its HP changed
        let key = icon_key(kind, slot);
        let sig = (i32::from(x) << 16 | i32::from(y) << 8 | i32::from(hp)) + 1;
        if tv(w, pc, key) != sig {
            set_tv(w, pc, key, sig);
            send(w, pc, aa::icon(kind, slot, actor, kind, true, x, y, hp));
        }
    }
    for &(kind, slot, _) in &ICON_SLOTS {
        let bit = 1 << (kind * 10 + slot);
        if before & bit != 0 && now_shown & bit == 0 {
            set_tv(w, pc, icon_key(kind, slot), 0);
            send(w, pc, aa::icon(kind, slot, 0, kind, false, 0, 0, 0));
        }
    }
    set_tv(w, pc, ICONS, now_shown);
}

/// Temp var with the last icon sent for a slot.
fn icon_key(kind: u8, slot: u8) -> &'static str {
    const KEYS: [&str; 20] = [
        "AA_Ic0", "AA_Ic1", "AA_Ic2", "AA_Ic3", "AA_Ic4", "AA_Ic5", "AA_Ic6", "AA_Ic7", "AA_Ic8", "AA_Ic9", "AA_Ic10",
        "AA_Ic11", "AA_Ic12", "AA_Ic13", "AA_Ic14", "AA_Ic15", "AA_Ic16", "AA_Ic17", "AA_Ic18", "AA_Ic19",
    ];
    KEYS[usize::from(kind * 10 + slot) % 20]
}

/// Deletes a capture floor `pc` made and just left; other maps are left alone.
fn drop_floor(w: &mut World, pc: ActorKey, map: u32) {
    let Ok(char_id) = w.pc(pc).map(|p| p.char_id) else { return };
    let ours = w.maps.get(&map).is_some_and(|m| {
        (FLOORS.iter().any(|f| f.template == m.ori_id) || m.ori_id == REWARD_ROOM.template)
            && m.inst.as_ref().is_some_and(|i| i.creator == Some(char_id))
    });
    if ours && is_map_instance(w, map) {
        delete_map_instance(w, map);
    }
}

/// Every cell the capture puts someone on or sends the PC to, with its map template: for the walkable check.
pub fn capture_cells() -> Vec<(u32, u8, u8)> {
    let mut v: Vec<(u32, u8, u8)> =
        FLOORS.iter().chain([&REWARD_ROOM]).map(|f| (f.template, f.arrive.0, f.arrive.1)).collect();
    for s in &STEPS {
        let t = FLOORS[s.floor].template;
        v.extend(s.spawn.iter().map(|p| (t, p.at.0, p.at.1)));
        if let Done::Reach(x, y) = s.done {
            v.push((t, x, y));
        }
    }
    v.extend(CHESTS.iter().map(|c| (REWARD_ROOM.template, c.0, c.1)));
    v
}

pub static EVENTS: &[EventDef] = &[
    event_def(TAI, "Script.M30210000.S18002257", EventKind::Npc, tai),
    event_def(BOOK, "Script.M30210000.S18002254", EventKind::Npc, book),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_walk_the_three_floors_in_order() {
        let floors: Vec<usize> = STEPS.iter().map(|s| s.floor).collect();
        assert!(floors.windows(2).all(|p| p[1] == p[0] || p[1] == p[0] + 1));
        assert_eq!((floors[0], *floors.last().unwrap()), (0, 2));
        assert!(STEPS.iter().all(|s| (50000000..=50000033).contains(&s.goal)));
        // the ally that joins on floor 1 is spawned at the step that shows her goal
        assert!(STEPS[5].spawn.iter().any(|p| p.who == W_ANOTHER));
    }

    #[test]
    fn book_shows_after_the_prologue() {
        let mut pc = ActorPc::new();
        assert_eq!(npc_visible(&pc, BOOK), Some(false));
        pc.c_int[PROLOGUE] = 1;
        assert_eq!(npc_visible(&pc, BOOK), Some(true));
        assert_eq!(npc_visible(&pc, 1), None);
    }
}
