//! Event registry: static events by id, the built-in portals and runtime event clones.

use std::collections::HashMap;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::Quest;

use crate::script::ctx::{ScriptCtx, ScriptFn, ScriptResult};
use crate::content::dungeon as dg;

pub type QuestHookFn = for<'a> fn(&'a mut ScriptCtx, &'a Quest) -> BoxFuture<'a, ScriptResult>;
pub type CanTakeFn = fn(&ScriptCtx, &Quest) -> bool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A plain NPC event.
    Npc,
    /// An item event (the map default event check skips it).
    Item,
    /// A portal to (`x`, `y`) on `map`.
    Portal { map: u32, x: u8, y: u8 },
    /// A portal to a random cell of (`x1`, `y1`)-(`x2`, `y2`) on `map`; refused inside an instance.
    RandomPortal { map: u32, x1: u8, y1: u8, x2: u8, y2: u8 },
    /// A portal to a random cell of (`x1`, `y1`)-(`x2`, `y2`) on the party leader's instance of `map`.
    RandomPortalForInstance { map: u32, x1: u8, y1: u8, x2: u8, y2: u8 },
    /// A built-in event with its own body.
    Builtin,
}

/// The quest texts of an event.
pub struct QuestTexts {
    pub already_has_quest: &'static str,
    pub got_normal_quest: &'static str,
    pub got_transport_quest: &'static str,
    pub quest_completed: &'static str,
    pub transport: &'static str,
    pub quest_canceled: &'static str,
    pub quest_failed: &'static str,
    /// default 1
    pub least_quest_point: i32,
    pub not_enough_quest_point: &'static str,
    pub quest_too_easy: &'static str,
    pub quest_too_hard: &'static str,
    pub transport_source: &'static str,
    pub transport_complete_src: &'static str,
    pub transport_dest: &'static str,
    pub transport_complete_dest: &'static str,
}

impl QuestTexts {
    /// All texts empty, `least_quest_point = 1`.
    pub const DEFAULT: QuestTexts = QuestTexts {
        already_has_quest: "",
        got_normal_quest: "",
        got_transport_quest: "",
        quest_completed: "",
        transport: "",
        quest_canceled: "",
        quest_failed: "",
        least_quest_point: 1,
        not_enough_quest_point: "",
        quest_too_easy: "",
        quest_too_hard: "",
        transport_source: "",
        transport_complete_src: "",
        transport_dest: "",
        transport_complete_dest: "",
    };
}

impl Default for QuestTexts {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Overrides of the four transport-quest hooks (no event sets them; the default bodies are in `runner.rs`).
pub struct TransportHooks {
    pub source: Option<ScriptFn>,
    pub dest: Option<ScriptFn>,
    pub complete_src: Option<ScriptFn>,
    pub complete_dest: Option<ScriptFn>,
}

/// The static part of an event.
pub struct EventDef {
    pub id: u32,
    pub kind: EventKind,
    /// The event's script name, used in error messages and logs.
    pub name: &'static str,
    pub on_event: ScriptFn,
    pub on_quest_update: Option<QuestHookFn>,
    pub can_take_quest: Option<CanTakeFn>,
    pub texts: QuestTexts,
    /// The event's own shop goods (max 12)
    pub goods: &'static [u32],
    /// default 2000
    pub buy_limit: u32,
    pub transport: Option<TransportHooks>,
}

/// A runtime clone of an event actor (flying garden rope, camp).
pub struct DynamicEvent {
    pub def: &'static EventDef,
    pub actor: ActorKey,
}

/// All events by id: the static ones and the runtime clones.
#[derive(Default)]
pub struct Registry {
    statics: HashMap<u32, &'static EventDef>,
    dynamic: HashMap<u32, DynamicEvent>,
}

impl Registry {
    /// Load rules: id 0 is dropped silently, the first of two events with one id wins (the other is logged as
    /// dropped), built-ins are added only where their id is free. `sets` are the event tables of the script crates, in
    /// load order.
    pub fn build(sets: &[&'static [EventDef]]) -> Self {
        let mut r = Self::default();
        for ev in sets.iter().flat_map(|s| s.iter()) {
            if ev.id == 0 {
                continue;
            }
            if r.statics.contains_key(&ev.id) {
                tracing::warn!("EventID:{} already exists, Class:{} droped", ev.id, ev.name);
                continue;
            }
            r.statics.insert(ev.id, ev);
        }
        for ev in &BUILTINS {
            r.statics.entry(ev.id).or_insert(ev);
        }
        r
    }

    pub fn get(&self, id: u32) -> Option<&'static EventDef> {
        self.statics.get(&id).copied().or_else(|| self.dynamic.get(&id).map(|d| d.def))
    }

    pub fn contains(&self, id: u32) -> bool {
        self.get(id).is_some()
    }

    /// The first id in `since..since + max` that no event uses; 0xFFFFFFFF when none.
    pub fn free_id_since(&self, since: u32, max: u32) -> u32 {
        // summed in u64, so the range never wraps
        let end = (u64::from(since) + u64::from(max)).min(u64::from(u32::MAX));
        (u64::from(since)..end).map(|i| i as u32).find(|&i| !self.contains(i)).unwrap_or(u32::MAX)
    }

    pub fn insert_dynamic(&mut self, id: u32, ev: DynamicEvent) {
        self.dynamic.insert(id, ev);
    }

    pub fn remove_dynamic(&mut self, id: u32) {
        self.dynamic.remove(&id);
    }
}

/// An `EventDef` with the defaults; the scripts override fields with struct update syntax.
pub const fn event_def(id: u32, name: &'static str, kind: EventKind, on_event: ScriptFn) -> EventDef {
    EventDef {
        id,
        kind,
        name,
        on_event,
        on_quest_update: None,
        can_take_quest: None,
        texts: QuestTexts::DEFAULT,
        goods: &[],
        buy_limit: 2000,
        transport: None,
    }
}

/// The West Fort gate and field portals and the dungeon gate events, added only if their id is free.
static BUILTINS: [EventDef; 7] = [
    event_def(0xF100_0000, "Script.WestFortGate", EventKind::Portal { map: 32003001, x: 20, y: 81 }, crate::script::runner::portal_event),
    event_def(0xF100_0001, "Script.WestFortField", EventKind::Portal { map: 12019000, x: 5, y: 80 }, crate::script::runner::portal_event),
    event_def(dg::EVENT_NORTH, "Script.DungeonNorth", EventKind::Builtin, dg::gate_event),
    event_def(dg::EVENT_EAST, "Script.DungeonEast", EventKind::Builtin, dg::gate_event),
    event_def(dg::EVENT_SOUTH, "Script.DungeonSouth", EventKind::Builtin, dg::gate_event),
    event_def(dg::EVENT_WEST, "Script.DungeonWest", EventKind::Builtin, dg::gate_event),
    event_def(dg::EVENT_EXIT, "Script.DungeonExit", EventKind::Builtin, dg::gate_event),
];
