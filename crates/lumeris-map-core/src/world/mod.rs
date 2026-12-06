//! The game state behind the one world lock. Each module keeps its state in its own field; the accessors below are
//! the shared lookup helpers.

pub mod actors;
pub mod broadcast;
pub mod custom_map;
pub mod flags;
pub mod ground_item;
pub mod instance;
pub mod map;
pub mod map_change;
pub mod movement;
pub mod pc_view;
pub mod region;
pub mod rng;
pub mod send;
pub mod spatial;
pub mod tasks;
pub mod visibility;

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc;

use rand::SeedableRng;
use rand::rngs::StdRng;
use lumeris_db::actor::{Actor, ActorPc, ActorUpdate};
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::persist::ServerVars;
use lumeris_lib::startup::StartupSetting;

pub use actors::{MapWorld, WorldActor, WorldSession};
pub use map::Map;

use crate::db_writer::DbQueue;
use crate::hooks::{AiRunner, MobAi, PartnerAi};
use crate::ids::{SessionId, TaskId};
use crate::link::LinkHandle;
use crate::sched::TaskTable;
use crate::session::Session;
use crate::spawn::Spawner;
use crate::{HErr, combat, content, core, housing, item, partner, pc, quest, script, social, timed};

/// Which event handler the actor carries; `events` dispatches every actor event with one `match` on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerKind {
    /// A PC viewer with its session; `None` for fictitious PCs (no client).
    Pc(Option<SessionId>),
    Mob,
    Pet,
    Partner,
    Skill,
    Item,
    Null,
}

/// Runtime state kept next to the stored actor.
pub struct ActorRuntime {
    pub key: ActorKey,
    pub handler: HandlerKind,
    /// The actor's named tasks.
    pub tasks: HashMap<String, TaskId>,
    /// Mob AI, reached in place by downcast.
    pub ai: Option<Box<dyn MobAi>>,
    /// Partner AI.
    pub partner_ai: Option<Box<dyn PartnerAi>>,
    /// Script callbacks of a mob.
    pub mob_hooks: combat::MobHooks,
    pub world: WorldActor,
    pub item: item::ItemActor,
    pub combat: combat::CombatActor,
    pub partner: partner::PartnerActor,
    pub housing: housing::HousingActor,
}

impl ActorRuntime {
    pub fn new(key: ActorKey, handler: HandlerKind) -> Self {
        Self {
            key,
            handler,
            tasks: HashMap::new(),
            ai: None,
            partner_ai: None,
            mob_hooks: Default::default(),
            world: Default::default(),
            item: Default::default(),
            combat: Default::default(),
            partner: Default::default(),
            housing: Default::default(),
        }
    }
}

pub struct MapActor {
    pub actor: Actor,
    pub rt: ActorRuntime,
}

pub struct World {
    /// Client sessions, in accept order.
    pub sessions: BTreeMap<SessionId, Session>,
    pub next_session: u64,
    /// Hosted maps, instances included.
    pub maps: HashMap<u32, Map>,
    /// The hosted map ids from the configuration, plus instances.
    pub hosted_maps: Vec<u32>,
    /// Every live actor, keyed by the generation of their `ActorKey`.
    pub actors: HashMap<u32, MapActor, std::hash::BuildHasherDefault<KeyHasher>>,
    /// Process-wide, never reused.
    pub next_gen: u32,
    /// The next PC actor id, shared by all maps; starts at 0x10.
    pub next_pc_id: u32,
    /// Online PCs by char id.
    pub pc_by_char: HashMap<CharId, ActorKey>,
    /// Actor update channel: registration clones `events_tx` into each actor's sink.
    pub events_tx: mpsc::Sender<ActorUpdate>,
    pub events_rx: mpsc::Receiver<ActorUpdate>,
    pub rng: StdRng,
    /// Scripted RNG values and the draw log, for tests.
    #[cfg(any(test, feature = "testkit"))]
    pub rng_test: rng::RngTest,
    /// Trace events of the core entry points.
    #[cfg(any(test, feature = "testkit"))]
    pub trace: Vec<crate::testkit::trace::Tr>,
    pub sched: TaskTable,
    /// Mob AI runners, one per map.
    pub ai_runners: BTreeMap<u32, Box<dyn AiRunner>>,
    /// Server-wide script variables.
    pub server_vars: ServerVars,
    /// Startup settings per server, overwritten by every link identify (0xFFF2).
    pub startup: BTreeMap<u8, StartupSetting>,
    pub link: LinkHandle,
    pub db: DbQueue,
    pub spawn: Spawner,
    /// Set while the server shuts down.
    pub shutting_down: bool,
    /// New logins are refused while set.
    pub stop_login: bool,
    /// Ops on additions that are out for a callback, by `(actor, serial)`.
    pub addition_pending: HashMap<(ActorKey, u64), Vec<combat::additions::PendingOp>>,
    /// Additions removed without their end whose timer still runs (`additions::detach`), by serial.
    pub detached_additions: HashMap<u64, (ActorKey, combat::additions::Buff)>,
    /// The next addition serial.
    pub next_addition_serial: u64,
    /// Reserved for the skill crate's state.
    pub skill_ext: Option<Box<dyn std::any::Any + Send>>,

    pub core: core::CoreWorld,
    pub map_world: MapWorld,
    pub pc: pc::PcWorld,
    pub script: script::ScriptWorld,
    pub item: item::ItemWorld,
    pub item_window: item::window::ItemWindowWorld,
    pub social: social::SocialWorld,
    pub quest: quest::QuestWorld,
    pub combat: combat::CombatWorld,
    pub partner: partner::PartnerWorld,
    pub housing: housing::HousingWorld,
    pub content: content::ContentWorld,
    pub timed: timed::TimedWorld,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    /// An empty world: no maps, no sessions, detached link/DB/spawner (the server connects them later).
    pub fn new() -> Self {
        let (events_tx, events_rx) = mpsc::channel();
        Self {
            sessions: BTreeMap::new(),
            next_session: 1,
            maps: HashMap::new(),
            hosted_maps: Vec::new(),
            actors: HashMap::default(),
            next_gen: 1,
            next_pc_id: 0x10,
            pc_by_char: HashMap::new(),
            events_tx,
            events_rx,
            rng: StdRng::from_rng(&mut rand::rng()),
            #[cfg(any(test, feature = "testkit"))]
            rng_test: Default::default(),
            #[cfg(any(test, feature = "testkit"))]
            trace: Vec::new(),
            sched: Default::default(),
            ai_runners: BTreeMap::new(),
            server_vars: Default::default(),
            startup: BTreeMap::new(),
            link: Default::default(),
            db: Default::default(),
            spawn: Default::default(),
            shutting_down: false,
            stop_login: false,
            addition_pending: HashMap::new(),
            detached_additions: HashMap::new(),
            next_addition_serial: 1,
            skill_ext: None,
            core: Default::default(),
            map_world: Default::default(),
            pc: Default::default(),
            script: Default::default(),
            item: Default::default(),
            item_window: Default::default(),
            social: Default::default(),
            quest: Default::default(),
            combat: Default::default(),
            partner: Default::default(),
            housing: Default::default(),
            content: Default::default(),
            timed: Default::default(),
        }
    }

    /// The actor only if both id and generation still match.
    pub fn resolve(&self, k: ActorKey) -> Option<&MapActor> {
        self.actors.get(&k.generation).filter(|a| a.actor.actor_id == k.id)
    }

    pub fn resolve_mut(&mut self, k: ActorKey) -> Option<&mut MapActor> {
        self.actors.get_mut(&k.generation).filter(|a| a.actor.actor_id == k.id)
    }

    pub fn actor(&self, k: ActorKey) -> Result<&Actor, HErr> {
        self.resolve(k).map(|a| &a.actor).ok_or(HErr::Gone("actor"))
    }

    pub fn actor_mut(&mut self, k: ActorKey) -> Result<&mut Actor, HErr> {
        self.resolve_mut(k).map(|a| &mut a.actor).ok_or(HErr::Gone("actor"))
    }

    pub fn pc(&self, k: ActorKey) -> Result<&ActorPc, HErr> {
        self.actor(k)?.as_pc().ok_or(HErr::Gone("pc"))
    }

    pub fn pc_mut(&mut self, k: ActorKey) -> Result<&mut ActorPc, HErr> {
        self.actor_mut(k)?.as_pc_mut().ok_or(HErr::Gone("pc"))
    }

    pub fn actor_rt(&self, k: ActorKey) -> Result<&ActorRuntime, HErr> {
        self.resolve(k).map(|a| &a.rt).ok_or(HErr::Gone("actor"))
    }

    pub fn actor_rt_mut(&mut self, k: ActorKey) -> Result<&mut ActorRuntime, HErr> {
        self.resolve_mut(k).map(|a| &mut a.rt).ok_or(HErr::Gone("actor"))
    }

    pub fn session(&self, sid: SessionId) -> Result<&Session, HErr> {
        self.sessions.get(&sid).ok_or(HErr::Gone("session"))
    }

    pub fn session_mut(&mut self, sid: SessionId) -> Result<&mut Session, HErr> {
        self.sessions.get_mut(&sid).ok_or(HErr::Gone("session"))
    }

    /// The session's PC; `Err(NotInWorld)` when the session has none.
    pub fn session_pc(&self, sid: SessionId) -> Result<ActorKey, HErr> {
        self.session(sid)?.pc.ok_or(HErr::NotInWorld)
    }

    /// The session of a PC actor; `None` for other actors and fictitious PCs.
    pub fn session_of(&self, k: ActorKey) -> Option<SessionId> {
        match self.resolve(k)?.rt.handler {
            HandlerKind::Pc(sid) => sid,
            _ => None,
        }
    }

    /// Sessions whose character is set and online, in connection order.
    pub fn online_players(&self) -> impl Iterator<Item = SessionId> + '_ {
        self.sessions
            .iter()
            .filter(|(_, s)| s.pc.and_then(|k| self.pc(k).ok()).is_some_and(|p| p.online))
            .map(|(&sid, _)| sid)
    }
}

/// Multiplicative hasher for the u32 actor generation keys.
#[derive(Default)]
pub struct KeyHasher(u64);

impl std::hash::Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0.rotate_left(5) ^ u64::from(x)).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = u64::from(n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}
