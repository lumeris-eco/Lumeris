//! Random dungeons: a template's map pieces laid out on a 20 x 20 grid and linked through their gates, each piece a
//! map instance, with a collapse countdown. Also the gate events 12001501..=12001505 and the script commands
//! `create_dungeon`, `warp_to_dungeon` and `possible_dungeons`. Also the private dungeons of the Private Dungeon
//! Maker: one instance of a PD- map for a player and its party.

use std::collections::{BTreeMap, HashMap};

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::{ActorKey, CharId, PartyId};
use lumeris_db::map::dungeon::{DungeonDb, DungeonDef, DungeonMapDef, DungeonMapType};

pub use lumeris_db::map::dungeon::GateType;

use crate::content::daily_dungeon::{self, DailyDungeonType};
use crate::ids::{SessionId, TaskId};
use crate::l10n::strings;
use crate::packets::content as pk;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::instance::{InstanceCreator, create_map_instance, delete_map_instance};

/// Gate event ids: north, east, south, west, then the exit.
pub const EVENT_NORTH: u32 = 12001501;
pub const EVENT_EAST: u32 = 12001502;
pub const EVENT_SOUTH: u32 = 12001503;
pub const EVENT_WEST: u32 = 12001504;
pub const EVENT_EXIT: u32 = 12001505;
/// Gate area effects: a gate leading deeper, a gate leading back (also the exit), the entrance.
pub const EFFECT_IN: u32 = 9002;
pub const EFFECT_OUT: u32 = 9005;
pub const EFFECT_ENTRANCE: u32 = 9003;
/// Motion of a gate NPC whose gate is linked.
pub const GATE_NPC_MOTION: u16 = 621;
/// Seconds left after a boss kill, a quest cancel or a party change.
pub const COLLAPSE_AFTER_S: i32 = 31;

const GRID: u8 = 20;
const MAX_LAYOUT_ATTEMPTS: usize = 20;
const MSG_PARTY_MEMBER_CHANGE: &str = "Party member changed unexpectedly!";

/// Why a dungeon is destroyed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestroyType {
    BossDown,
    QuestCancel,
    PartyDismiss,
    PartyMemberChange,
    TimeOver,
}

/// Which way a linked gate leads: `In` away from the start piece, `Out` back towards it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDir {
    In,
    Out,
}

/// A gate of a placed piece; `link` is the index of the piece behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub kind: GateType,
    pub x: u8,
    pub y: u8,
    pub npc_id: u32,
    pub link: Option<usize>,
    pub dir: GateDir,
}

/// A placed piece: its grid cell, its turn (`dir`, steps of 2 from 4) and its gates after the turns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// The piece's id in the dungeon map data (also the instance template).
    pub def: u32,
    pub kind: DungeonMapType,
    /// The instance map id; 0 until the instance exists.
    pub map_id: u32,
    pub gates: Vec<Gate>,
    pub dir: u8,
    pub x: u8,
    pub y: u8,
}

impl Piece {
    fn new(d: &DungeonMapDef) -> Self {
        let gates = d
            .gates
            .iter()
            .map(|g| Gate {
                kind: g.kind,
                x: g.x,
                y: g.y,
                npc_id: g.npc_id,
                link: None,
                dir: GateDir::In,
            })
            .collect();
        Self {
            def: d.id,
            kind: d.kind,
            map_id: 0,
            gates,
            dir: 4,
            x: 0,
            y: 0,
        }
    }

    pub fn gate(&self, k: GateType) -> Option<&Gate> {
        self.gates.iter().find(|g| g.kind == k)
    }

    fn gate_mut(&mut self, k: GateType) -> Option<&mut Gate> {
        self.gates.iter_mut().find(|g| g.kind == k)
    }

    /// Direction gates without a link.
    pub fn free_gates(&self) -> usize {
        self.gates
            .iter()
            .filter(|g| g.kind.is_direction() && g.link.is_none())
            .count()
    }

    /// The grid cell behind direction gate `k`; `None` without that gate or past the grid edge.
    pub fn cell(&self, k: GateType) -> Option<(u8, u8)> {
        self.gate(k)?;
        let (x, y) = match k {
            GateType::North => (self.x, self.y.wrapping_sub(1)),
            GateType::East => (self.x.wrapping_add(1), self.y),
            GateType::South => (self.x, self.y.wrapping_add(1)),
            GateType::West => (self.x.wrapping_sub(1), self.y),
            _ => return None,
        };
        (x < GRID && y < GRID).then_some((x, y))
    }

    /// A quarter turn: north becomes west, east north, south east, west south. The gate cells stay; only direction
    /// gates survive the turn, in the order west, north, east, south.
    pub fn rotate(&mut self) {
        self.dir = (self.dir + 2) % 8;
        let take = |k| self.gate(k).copied();
        let turned = [
            (take(GateType::North), GateType::West),
            (take(GateType::East), GateType::North),
            (take(GateType::South), GateType::East),
            (take(GateType::West), GateType::South),
        ];
        self.gates = turned
            .into_iter()
            .filter_map(|(g, k)| g.map(|g| Gate { kind: k, ..g }))
            .collect();
    }
}

/// A laid-out dungeon: piece 0 is the start; `end` is the end piece when the template has one.
#[derive(Debug, Clone)]
pub struct Layout {
    pub pieces: Vec<Piece>,
    pub end: Option<usize>,
}

fn try_layout(
    def: &DungeonDef,
    db: &DungeonDb,
    rnd: &mut dyn FnMut(i32, i32) -> i32,
) -> Option<Layout> {
    let start = db.maps.get(&def.start_map)?;
    let end_def = match def.end_map {
        0 => None,
        id => Some(db.maps.get(&id)?),
    };
    let pool = |t| {
        db.maps
            .iter()
            .filter(|m| m.theme == def.theme && m.kind == t)
            .collect::<Vec<_>>()
    };
    let pools = [
        pool(DungeonMapType::Room),
        pool(DungeonMapType::Cross),
        pool(DungeonMapType::Floor),
    ];
    let mut counts = [def.max_room, def.max_cross, def.max_floor];
    let mut end_left = end_def.is_some();
    let mut end = None;
    // every draw below includes its upper bound, so every candidate (also the last one) can be picked
    let pick = |rnd: &mut dyn FnMut(i32, i32) -> i32, n: usize| {
        rnd(0, n as i32 - 1).clamp(0, n as i32 - 1) as usize
    };
    let mut pieces = vec![Piece::new(start)];
    pieces[0].x = rnd(0, i32::from(GRID) - 1) as u8;
    pieces[0].y = rnd(0, i32::from(GRID) - 1) as u8;
    let mut grid = [[None::<usize>; GRID as usize]; GRID as usize];
    grid[pieces[0].x as usize][pieces[0].y as usize] = Some(0);
    let mut open = vec![0usize];
    // each pass closes an open piece or uses up one count, so the loop ends
    while counts.iter().any(|&c| c > 0) || end_left {
        if open.is_empty() {
            return None;
        }
        let oi = pick(rnd, open.len());
        let src = open[oi];
        let dirs: Vec<GateType> = [
            GateType::North,
            GateType::East,
            GateType::South,
            GateType::West,
        ]
        .into_iter()
        .filter(|&k| pieces[src].gate(k).is_some_and(|g| g.link.is_none()))
        .filter(|&k| {
            pieces[src]
                .cell(k)
                .is_some_and(|(x, y)| grid[x as usize][y as usize].is_none())
        })
        .collect();
        if dirs.is_empty() {
            open.remove(oi);
            continue;
        }
        let now_dir = dirs[pick(rnd, dirs.len())];
        let dst_dir = now_dir.opposite();
        let types: Vec<usize> = (0..3).filter(|&i| counts[i] > 0).collect();
        let is_end = types.is_empty();
        let mut piece = if is_end {
            end_left = false;
            Piece::new(end_def?)
        } else {
            let t = types[pick(rnd, types.len())];
            counts[t] -= 1;
            // a theme without pieces of this type uses the count up without placing anything
            if pools[t].is_empty() {
                continue;
            }
            Piece::new(pools[t][pick(rnd, pools[t].len())])
        };
        let (x, y) = pieces[src].cell(now_dir)?;
        (piece.x, piece.y) = (x, y);
        for _ in 0..rnd(1, 2) {
            piece.rotate();
        }
        let mut turns = 0;
        while piece.gate(dst_dir).is_none() && turns < 4 {
            piece.rotate();
            turns += 1;
        }
        // a piece without direction gates fits nowhere; it is dropped (its count stays used), the end piece retries
        if piece.gate(dst_dir).is_none() {
            if is_end {
                return None;
            }
            continue;
        }
        let new = pieces.len();
        if let Some(g) = pieces[src].gate_mut(now_dir) {
            (g.link, g.dir) = (Some(new), GateDir::In);
        }
        if let Some(g) = piece.gate_mut(dst_dir) {
            (g.link, g.dir) = (Some(src), GateDir::Out);
        }
        grid[x as usize][y as usize] = Some(new);
        let piece_free = piece.free_gates();
        pieces.push(piece);
        if is_end {
            end = Some(new);
        }
        if pieces[src].free_gates() == 0 || src == 0 {
            open.retain(|&i| i != src);
        }
        if piece_free > 0 {
            open.push(new);
        }
    }
    Some(Layout { pieces, end })
}

/// Lays out template `def`. A layout that runs out of open gates before every piece is placed starts over, at most
/// `MAX_LAYOUT_ATTEMPTS` times; `None` when the start or end piece is unknown or no attempt succeeds.
pub fn layout(
    def: &DungeonDef,
    db: &DungeonDb,
    rnd: &mut dyn FnMut(i32, i32) -> i32,
) -> Option<Layout> {
    for _ in 0..MAX_LAYOUT_ATTEMPTS {
        if let Some(l) = try_layout(def, db, rnd) {
            return Some(l);
        }
        if !db.maps.contains_key(&def.start_map)
            || (def.end_map != 0 && !db.maps.contains_key(&def.end_map))
        {
            break;
        }
        tracing::warn!(
            "Dungeon({}): all nodes closed, but still rooms remaining, recreating",
            def.id
        );
    }
    tracing::warn!("Dungeon({}): no layout", def.id);
    None
}

/// The daily part of a daily dungeon run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyRun {
    pub kind: DailyDungeonType,
    pub first_clear: bool,
    pub rewarded: bool,
}

/// A live dungeon.
#[derive(Debug, Clone)]
pub struct Dungeon {
    pub id: u32,
    pub template: u32,
    pub creator: CharId,
    pub creator_name: String,
    pub pieces: Vec<Piece>,
    pub end: Option<usize>,
    pub timer: Option<TaskId>,
    pub boss_defeated: bool,
    pub daily: Option<DailyRun>,
}

impl Dungeon {
    pub fn map_ids(&self) -> Vec<u32> {
        self.pieces.iter().map(|p| p.map_id).collect()
    }
}

/// Live dungeons by id, and the dungeon of each instance map.
#[derive(Debug, Default)]
pub struct DungeonWorld {
    pub dungeons: BTreeMap<u32, Dungeon>,
    pub by_map: HashMap<u32, (u32, usize)>,
    pub last_id: u32,
    /// Private dungeons by instance map id.
    pub private: HashMap<u32, PrivateDungeon>,
}

/// A private dungeon: an instance of a PD- map open to its creator and the creator's party.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrivateDungeon {
    pub template: u32,
    pub creator: CharId,
    /// The creator's party at creation, used while the creator is offline.
    pub party: Option<PartyId>,
}

/// Kill exp factor on a private dungeon (http://manchi.extrem.ne.jp/ecohp/econline.gungho.jp/gamedata/facility/dimensiondungeon.html).
pub const PRIVATE_EXP_FACTOR: f32 = 1.5;

/// True when `map_id` is a private dungeon instance.
pub fn is_private_dungeon(w: &World, map_id: u32) -> bool {
    w.content.dungeon.private.contains_key(&map_id)
}

/// The private dungeon of PD- map `template` that `pc` may enter: its own or one made by a member of its party,
/// else a new instance with the template's spawns and its exit at `exit`. Private dungeons no player stands in
/// are removed first. `None` when the template is not hosted.
pub fn private_dungeon(w: &mut World, pc: ActorKey, template: u32, exit: (u32, u8, u8)) -> Option<u32> {
    // Limit: an empty private dungeon is removed at the next private dungeon entry, not the moment its last player
    // leaves; add a timer if idle instances ever cost enough to matter (maps without players are dormant)
    let empty: Vec<u32> = w
        .content
        .dungeon
        .private
        .keys()
        .copied()
        .filter(|id| w.maps.get(id).is_none_or(|m| !m.actors_by_id.values().any(|&k| w.pc(k).is_ok())))
        .collect();
    for id in empty {
        w.content.dungeon.private.remove(&id);
        delete_map_instance(w, id);
    }
    let (me, party) = w.pc(pc).ok().map(|p| (p.char_id, p.party_id))?;
    let open_to_me = |d: &PrivateDungeon| {
        let creator_party = w
            .pc_by_char
            .get(&d.creator)
            .and_then(|&k| w.pc(k).ok())
            .map_or(d.party, |c| c.party_id);
        d.template == template && (d.creator == me || (party.is_some() && creator_party == party))
    };
    if let Some(id) = w.content.dungeon.private.iter().find(|(_, d)| open_to_me(d)).map(|(&id, _)| id) {
        return Some(id);
    }
    let id = create_map_instance(w, InstanceCreator::Pc(pc), template, exit.0, exit.1, exit.2, false, 999, false);
    if id == 0 {
        return None;
    }
    crate::combat::mob::load_spawn_file(w, &format!("DB/Spawns/{template}.xml"), id);
    w.content.dungeon.private.insert(id, PrivateDungeon { template, creator: me, party });
    Some(id)
}

/// The dungeon and piece of `map_id`.
pub fn piece_of(w: &World, map_id: u32) -> Option<(&Dungeon, &Piece)> {
    let &(id, i) = w.content.dungeon.by_map.get(&map_id)?;
    let d = w.content.dungeon.dungeons.get(&id)?;
    Some((d, d.pieces.get(i)?))
}

/// True when the map belongs to a dungeon.
pub fn is_dungeon(w: &World, map_id: u32) -> bool {
    w.content.dungeon.by_map.contains_key(&map_id)
}

/// Direction, grid x and grid y sent in the map change packet when the map is a dungeon piece.
pub fn change_map_fields(w: &World, map_id: u32) -> Option<(u8, u8, u8)> {
    piece_of(w, map_id).map(|(_, p)| (p.dir, p.x, p.y))
}

/// x, y, dir for the party member dungeon position (0x1C84).
pub fn dungeon_map_pos(w: &World, map_id: u32) -> Option<(u8, u8, u8)> {
    piece_of(w, map_id).map(|(_, p)| (p.x, p.y, p.dir))
}

/// True when a dungeon template with this id exists.
pub fn has_template(template: u32) -> bool {
    gd().dungeons.templates.contains_key(&template)
}

/// The maps of a dungeon.
pub fn dungeon_maps(w: &World, dungeon_id: u32) -> Vec<u32> {
    w.content
        .dungeon
        .dungeons
        .get(&dungeon_id)
        .map(Dungeon::map_ids)
        .unwrap_or_default()
}

/// True when `map_id` is a piece of a daily dungeon.
pub fn is_daily_map(w: &World, map_id: u32) -> bool {
    piece_of(w, map_id).is_some_and(|(d, _)| d.daily.is_some())
}

/// Online PCs standing on `maps`.
fn online_pcs_on(w: &World, maps: &[u32]) -> Vec<ActorKey> {
    maps.iter()
        .filter_map(|m| w.maps.get(m))
        .flat_map(|m| m.actors_by_id.values().copied())
        .filter(|&k| w.pc(k).is_ok_and(|p| p.online))
        .collect()
}

/// Creates a dungeon of `template` for `creator`: lays it out, makes one instance per piece (exits at
/// `exit_map`/`exit_x`/`exit_y`), spawns the mobs, tells the creator's party (or the creator) and starts the
/// countdown. Returns the dungeon id; `None` when the template is unknown or no instance could be made.
pub fn create(
    w: &mut World,
    creator: ActorKey,
    template: u32,
    exit_map: u32,
    exit_x: u8,
    exit_y: u8,
) -> Option<u32> {
    let db = &gd().dungeons;
    let def = db.templates.get(&template)?;
    let (char_id, name, party) = w
        .pc(creator)
        .ok()
        .map(|p| (p.char_id, p.base.name.clone(), p.party_id))?;
    let Layout { mut pieces, end } = layout(def, db, &mut |a, b| w.rnd(a, b))?;
    for i in 0..pieces.len() {
        let id = create_map_instance(
            w,
            InstanceCreator::Pc(creator),
            pieces[i].def,
            exit_map,
            exit_x,
            exit_y,
            false,
            999,
            false,
        );
        if id == 0 {
            tracing::warn!("Dungeon({template}): map {} is not hosted", pieces[i].def);
            for p in &pieces[..i] {
                delete_map_instance(w, p.map_id);
            }
            return None;
        }
        pieces[i].map_id = id;
    }
    // the start piece has no mobs; the end piece gets the spawns without delay (the boss), the others the rest
    for (i, p) in pieces.iter().enumerate().skip(1) {
        let defs = crate::combat::mob::parse_spawns(&def.spawn_xml, p.map_id);
        let is_end = Some(i) == end;
        crate::combat::mob::spawn_defs(w, &defs, !is_end, is_end);
    }
    let dw = &mut w.content.dungeon;
    dw.last_id = dw.last_id.wrapping_add(1).max(1);
    while dw.dungeons.contains_key(&dw.last_id) {
        dw.last_id = dw.last_id.wrapping_add(1).max(1);
    }
    let id = dw.last_id;
    for (i, p) in pieces.iter().enumerate() {
        dw.by_map.insert(p.map_id, (id, i));
    }
    let maps: Vec<u32> = pieces.iter().map(|p| p.map_id).collect();
    dw.dungeons.insert(
        id,
        Dungeon {
            id,
            template,
            creator: char_id,
            creator_name: name.clone(),
            pieces,
            end,
            timer: None,
            boss_defeated: false,
            daily: None,
        },
    );
    if let Ok(p) = w.pc_mut(creator) {
        p.dungeon_id = id;
    }
    let text = format!("{name}{}", strings().itd_created.unwrap_or_default());
    let told = match party.and_then(|p| crate::social::party::members_online(w, p)) {
        Some((members, _)) => members,
        None => vec![creator],
    };
    for k in told {
        if let Some(sid) = w.session_of(k) {
            send_system_text(w, sid, &text);
        }
    }
    // a template without a time limit has no countdown until a boss kill, quest cancel or party change starts one
    if def.time_limit > 0 {
        let t = crate::timed::tasks::spawn_dungeon_timer(w, id, maps, def.time_limit);
        if let Some(d) = w.content.dungeon.dungeons.get_mut(&id) {
            d.timer = Some(t);
        }
    }
    Some(id)
}

/// Restarts the countdown of `id` with `COLLAPSE_AFTER_S` seconds.
fn collapse_soon(w: &mut World, id: u32) {
    restart_countdown(w, id, COLLAPSE_AFTER_S);
}

/// Restarts the countdown of `id` with `secs` seconds.
fn restart_countdown(w: &mut World, id: u32, secs: i32) {
    let Some(d) = w.content.dungeon.dungeons.get_mut(&id) else {
        return;
    };
    let old = d.timer.take();
    let maps = d.map_ids();
    if let Some(t) = old.filter(|&t| w.task_active(t)) {
        w.deactivate_task(t);
    }
    let t = crate::timed::tasks::spawn_dungeon_timer(w, id, maps, secs);
    if let Some(d) = w.content.dungeon.dungeons.get_mut(&id) {
        d.timer = Some(t);
    }
}

/// A PC that returns home from daily dungeon `id` makes it collapse one second later, if its countdown runs.
pub fn collapse_on_return_home(w: &mut World, id: u32, sid: SessionId) {
    let running = w
        .content
        .dungeon
        .dungeons
        .get(&id)
        .and_then(|d| d.timer)
        .is_some_and(|t| w.task_active(t));
    if running {
        send_system_text(w, sid, "The daily dungeon collapsed when you fell. Please re-enter to try again.");
        restart_countdown(w, id, 1);
    }
}

/// Destroys a dungeon: a boss kill opens the exit of the end piece; a quest cancel or party change tells every PC
/// inside; all three leave `COLLAPSE_AFTER_S` seconds. Time over removes every piece (PCs go to the exit map) and
/// clears the creator's dungeon.
pub fn destroy(w: &mut World, dungeon_id: u32, why: DestroyType) {
    let Some(d) = w.content.dungeon.dungeons.get(&dungeon_id) else {
        return;
    };
    match why {
        DestroyType::BossDown => {
            let Some(p) = d.end.and_then(|i| d.pieces.get(i)) else {
                return;
            };
            let (x, y) = match p.gate(GateType::Exit) {
                Some(g) => (g.x, g.y),
                None => w.maps.get(&p.map_id).map_or((0, 0), |m| {
                    ((m.info.width / 2) as u8, (m.info.height / 2) as u8)
                }),
            };
            let (x, y) = (u32::from(x), u32::from(y));
            let pkt = pk::npc_set_event_area(EVENT_EXIT, x, y, x, y, EFFECT_OUT);
            for k in online_pcs_on(w, &[p.map_id]) {
                if let Some(sid) = w.session_of(k) {
                    w.send(sid, pkt.clone());
                }
            }
            collapse_soon(w, dungeon_id);
        }
        DestroyType::PartyDismiss | DestroyType::PartyMemberChange | DestroyType::QuestCancel => {
            let s = strings();
            let text = match why {
                DestroyType::PartyDismiss => s.itd_party_dismissed.unwrap_or_default(),
                DestroyType::PartyMemberChange => MSG_PARTY_MEMBER_CHANGE,
                _ => s.itd_quest_cancel.unwrap_or_default(),
            };
            for k in online_pcs_on(w, &d.map_ids()) {
                if let Some(sid) = w.session_of(k) {
                    send_system_text(w, sid, text);
                }
            }
            collapse_soon(w, dungeon_id);
        }
        DestroyType::TimeOver => {
            let Some(d) = w.content.dungeon.dungeons.remove(&dungeon_id) else {
                return;
            };
            if let Some(t) = d.timer.filter(|&t| w.task_active(t)) {
                w.deactivate_task(t);
            }
            // the pieces stop being dungeon maps first, so deleting their mobs does not count as a boss kill
            for p in &d.pieces {
                w.content.dungeon.by_map.remove(&p.map_id);
            }
            for p in &d.pieces {
                delete_map_instance(w, p.map_id);
            }
            // only this dungeon is forgotten: a newer dungeon of the creator stays
            if let Some(p) = w
                .pc_by_char
                .get(&d.creator)
                .copied()
                .and_then(|k| w.pc_mut(k).ok())
                && p.dungeon_id == dungeon_id
            {
                p.dungeon_id = 0;
            }
        }
    }
}

/// Called when the last mob is gone from a dungeon map: on the end piece that is the boss kill.
pub fn on_end_map_cleared(w: &mut World, map_id: u32) {
    let Some(&(id, i)) = w.content.dungeon.by_map.get(&map_id) else {
        return;
    };
    let Some(d) = w.content.dungeon.dungeons.get_mut(&id) else {
        return;
    };
    // once per dungeon: PCs leaving the cleared end piece do not restart the countdown
    if d.end != Some(i) || d.boss_defeated {
        return;
    }
    d.boss_defeated = true;
    destroy(w, id, DestroyType::BossDown);
}

/// Enter-map packets of a dungeon piece: gate NPCs, the event area of every linked gate and of the entrance.
pub fn send_dungeon_event(w: &mut World, pc: ActorKey) {
    let Some(sid) = w.session_of(pc) else { return };
    let Ok(map_id) = w.pc(pc).map(|p| p.base.map_id) else {
        return;
    };
    let Some((_, piece)) = piece_of(w, map_id) else {
        return;
    };
    let mut out = Vec::new();
    for g in &piece.gates {
        let (x, y) = (u32::from(g.x), u32::from(g.y));
        if g.npc_id != 0 {
            out.push(pk::npc_show(g.npc_id));
        }
        if g.link.is_some() {
            let (event, effect) = match g.kind {
                GateType::Central | GateType::Exit => (EVENT_EXIT, EFFECT_OUT),
                k => {
                    let event = match k {
                        GateType::North => EVENT_NORTH,
                        GateType::East => EVENT_EAST,
                        GateType::South => EVENT_SOUTH,
                        GateType::West => EVENT_WEST,
                        _ => 0,
                    };
                    (
                        event,
                        if g.dir == GateDir::In {
                            EFFECT_IN
                        } else {
                            EFFECT_OUT
                        },
                    )
                }
            };
            out.push(pk::npc_set_event_area(event, x, y, x, y, effect));
            if g.npc_id != 0 {
                out.push(crate::packets::world::actor::chat_motion(
                    g.npc_id,
                    GATE_NPC_MOTION,
                    0,
                ));
            }
        } else if g.kind == GateType::Entrance {
            out.push(pk::npc_set_event_area(
                EVENT_EXIT,
                x,
                y,
                x,
                y,
                EFFECT_ENTRANCE,
            ));
        }
    }
    for p in out {
        w.send(sid, p);
    }
}

/// The dungeons the PC can enter: its own, then those of its online party members.
pub fn possible_dungeons(w: &World, pc: ActorKey) -> Vec<u32> {
    let Ok(p) = w.pc(pc) else { return Vec::new() };
    let mut out = Vec::new();
    if p.dungeon_id != 0 {
        out.push(p.dungeon_id);
    }
    if let Some((members, _)) = p
        .party_id
        .and_then(|id| crate::social::party::members_online(w, id))
    {
        for k in members.into_iter().filter(|&k| k != pc) {
            if let Ok(m) = w.pc(k)
                && m.dungeon_id != 0
            {
                out.push(m.dungeon_id);
            }
        }
    }
    out
}

/// Map units of cell (`x`, `y`) on hosted map `map`.
fn map_pos(w: &World, map: u32, x: u8, y: u8) -> Option<(i16, i16)> {
    let info = w.maps.get(&map)?.info;
    Some((pos_x8to16(x, info.width), pos_y8to16(y, info.height)))
}

/// Sends `pc` to the exit map of dungeon `dungeon_id` when it stands on one of that dungeon's pieces.
pub fn send_to_exit(w: &mut World, dungeon_id: u32, pc: ActorKey) {
    let Ok(map) = w.pc(pc).map(|p| p.base.map_id) else {
        return;
    };
    if w.content
        .dungeon
        .by_map
        .get(&map)
        .is_none_or(|&(d, _)| d != dungeon_id)
    {
        return;
    }
    let Some(inst) = w.maps.get(&map).and_then(|m| m.inst.as_ref()) else {
        return;
    };
    let (exit, ex, ey) = (inst.exit_map, inst.exit_x, inst.exit_y);
    let Some((x, y)) = map_pos(w, exit, ex, ey) else {
        return;
    };
    crate::world::map_change::send_actor_to_map(w, pc, exit, x, y, false);
}

/// The start map and entrance of a live dungeon.
fn entrance(w: &World, id: u32) -> Option<(u32, u8, u8)> {
    let p = w.content.dungeon.dungeons.get(&id)?.pieces.first()?;
    let g = p.gate(GateType::Entrance)?;
    Some((p.map_id, g.x, g.y))
}

impl ScriptCtx {
    /// Script command: creates a dungeon of `template` with the run's PC as creator; the dungeon's exit is
    /// `exit_map`/`exit_x`/`exit_y`. Returns the dungeon id, 0 on failure.
    pub fn create_dungeon(
        &mut self,
        template: u32,
        exit_map: u32,
        exit_x: u8,
        exit_y: u8,
    ) -> Result<u32, ScriptError> {
        self.with(|w, h| create(w, h.pc, template, exit_map, exit_x, exit_y).unwrap_or(0))
    }

    /// The end of a quest (completed, canceled or failed) that names a dungeon collapses the dungeon the run's PC
    /// created.
    pub fn quest_dungeon_cancel(&mut self) -> ScriptResult {
        self.with(|w, h| {
            let Ok(p) = w.pc(h.pc) else { return };
            let has = p
                .quest
                .as_ref()
                .and_then(|q| gd().quests.get(q.id))
                .is_some_and(|i| i.dungeon_id != 0);
            let d = p.dungeon_id;
            if has && d != 0 {
                destroy(w, d, DestroyType::QuestCancel);
            }
        })
    }

    /// Script command: the private dungeon of PD- map `template` for the run's PC (see [`private_dungeon`]); 0 when
    /// none could be made.
    pub fn private_dungeon(&mut self, template: u32, exit_map: u32, exit_x: u8, exit_y: u8) -> Result<u32, ScriptError> {
        self.with(|w, h| private_dungeon(w, h.pc, template, (exit_map, exit_x, exit_y)).unwrap_or(0))
    }

    /// Script command: the dungeons the run's PC can enter (its own first, then its party's).
    pub fn possible_dungeons(&mut self) -> Result<Vec<u32>, ScriptError> {
        self.with(|w, h| possible_dungeons(w, h.pc))
    }

    /// Script command: warps the run's PC to the entrance of a dungeon it can enter. With several, the player picks
    /// one by creator name; nothing happens with none.
    pub async fn warp_to_dungeon(&mut self) -> ScriptResult {
        let ids = self.possible_dungeons()?;
        let id = match ids.as_slice() {
            [] => return Ok(()),
            [one] => *one,
            _ => {
                let suffix = strings().itd_dungeon_name.unwrap_or_default();
                let names = self.with(|w, _| {
                    ids.iter()
                        .map(|i| {
                            w.content
                                .dungeon
                                .dungeons
                                .get(i)
                                .map_or(String::new(), |d| format!("{}{suffix}", d.creator_name))
                        })
                        .collect::<Vec<_>>()
                })?;
                let opts: Vec<&str> = names.iter().map(String::as_str).collect();
                let r = self
                    .select(strings().itd_select_duungeon.unwrap_or_default(), "", &opts)
                    .await?;
                let Some(&id) = usize::from(r).checked_sub(1).and_then(|i| ids.get(i)) else {
                    return Ok(());
                };
                id
            }
        };
        // security: re-checks access after the selection; the party may have changed or the dungeon collapsed
        let Some((map, x, y)) = self.with(|w, h| {
            possible_dungeons(w, h.pc)
                .contains(&id)
                .then(|| entrance(w, id).filter(|&(m, ..)| is_dungeon(w, m)))
                .flatten()
        })?
        else {
            return Ok(());
        };
        let Some((x, y)) = self.with(|w, _| map_pos(w, map, x, y))? else {
            return Ok(());
        };
        self.warp_pos(map, x, y)
    }
}

/// Body of the gate events 12001501..=12001505: on a dungeon piece, a direction gate warps to the facing gate of the
/// linked piece; the exit grants the daily reward (after a boss kill) and warps to the dungeon's exit map.
pub fn gate_event(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let gate = match ctx.event_id {
            EVENT_NORTH => GateType::North,
            EVENT_EAST => GateType::East,
            EVENT_SOUTH => GateType::South,
            EVENT_WEST => GateType::West,
            _ => GateType::Exit,
        };
        let target = ctx.with(|w, h| {
            let map_id = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?.base.map_id;
            let Some((d, p)) = piece_of(w, map_id) else {
                return Ok(None);
            };
            if gate == GateType::Exit {
                let inst = w.maps.get(&map_id).and_then(|m| m.inst.as_ref());
                let reward = w
                    .pc(h.pc)
                    .ok()
                    .filter(|p| p.dungeon_id == d.id)
                    .and(d.daily)
                    .filter(|r| !r.rewarded);
                // security: the daily reward needs the boss kill, so walking in and straight out earns nothing
                let reward = reward.filter(|_| d.boss_defeated);
                let (id, exit) = (d.id, inst.map(|i| (i.exit_map, i.exit_x, i.exit_y)));
                if let Some(r) = reward {
                    if let Some(dd) = w.content.dungeon.dungeons.get_mut(&id)
                        && let Some(run) = dd.daily.as_mut()
                    {
                        run.rewarded = true;
                    }
                    daily_dungeon::grant_rewards(w, h.pc, r.kind, r.first_clear);
                }
                return Ok(exit.and_then(|(m, x, y)| Some((m, map_pos(w, m, x, y)?))));
            }
            let next = p
                .gate(gate)
                .and_then(|g| g.link)
                .and_then(|i| d.pieces.get(i));
            Ok(next.and_then(|n| {
                let g = n.gate(gate.opposite())?;
                Some((n.map_id, map_pos(w, n.map_id, g.x, g.y)?))
            }))
        })??;
        match target {
            Some((map, (x, y))) => ctx.warp_pos(map, x, y),
            None => Ok(()),
        }
    })
}

/// Creates a daily dungeon for `creator` and warps the creator to its entrance; false when no dungeon could be
/// made.
pub fn create_daily(
    w: &mut World,
    creator: ActorKey,
    template: u32,
    exit: (u32, u8, u8),
    kind: DailyDungeonType,
    first_clear: bool,
) -> bool {
    let Some(id) = create(w, creator, template, exit.0, exit.1, exit.2) else {
        return false;
    };
    if let Some(d) = w.content.dungeon.dungeons.get_mut(&id) {
        d.daily = Some(DailyRun {
            kind,
            first_clear,
            rewarded: false,
        });
    }
    let Some((map, x, y)) = entrance(w, id) else {
        return true;
    };
    let Some((x, y)) = map_pos(w, map, x, y) else {
        return true;
    };
    if w.pc(creator).is_ok_and(|p| p.marionette.is_some()) {
        crate::partner::marionette::marionette_deactivate(w, creator);
    }
    crate::world::map_change::send_actor_to_map(w, creator, map, x, y, false);
    if let Ok(p) = w.pc_mut(creator) {
        p.c_int
            .0
            .insert("LastPartnerEquipTick".into(), crate::partner::tick());
    }
    true
}
