//! `Map` and its registries.

use std::collections::HashMap;
use std::hash::Hash;

use lumeris_db::ids::{ActorId, ActorKey, CharId, RingId};
use lumeris_db::map::MapInfo;

/// Actor id ranges per actor kind: each kind's ids start just above its border.
pub const ID_BORDER_MOB: u32 = 10000;
pub const ID_BORDER_PET: u32 = 20000;
pub const ID_BORDER_GOLEM: u32 = 40000;
pub const ID_BORDER_ITEM: u32 = 50000;
pub const ID_BORDER_EVENT: u32 = 60000;
pub const ID_BORDER_ANOMOB: u32 = 110000;
pub const ID_BORDER_SKILL: u32 = 120000;
/// The id offset of possession items.
pub const ID_BORDER2: u32 = 0x3B9A_CA00;

/// The next actor id per kind (each starts at its border + 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextIds {
    pub mob: u32,
    pub item: u32,
    pub pet: u32,
    pub event: u32,
    pub golem: u32,
    pub another_mob: u32,
    pub skill: u32,
}

impl Default for NextIds {
    fn default() -> Self {
        Self {
            mob: ID_BORDER_MOB + 1,
            item: ID_BORDER_ITEM + 1,
            pet: ID_BORDER_PET + 1,
            event: ID_BORDER_EVENT + 1,
            golem: ID_BORDER_GOLEM + 1,
            another_mob: ID_BORDER_ANOMOB + 1,
            skill: ID_BORDER_SKILL + 1,
        }
    }
}

/// The instance fields of a `Map`.
#[derive(Debug, Clone, Default)]
pub struct MapInstance {
    /// The creator's char id (kept after the creator logs out).
    pub creator: Option<CharId>,
    /// The creator's flying garden equipment, snapshotted at creation.
    pub creator_fg_equips: Option<[u32; 8]>,
    pub ring: Option<RingId>,
    pub exit_map: u32,
    pub exit_x: u8,
    pub exit_y: u8,
    pub auto_dispose: bool,
    /// Set, never read.
    pub resurrection_limit: u32,
    /// Story field level sync: the stats of a PC on this map count at most this base level; 0 = none.
    pub level_sync: u8,
}

/// A hosted map. Instances are maps too.
#[derive(Debug)]
pub struct Map {
    pub id: u32,
    /// Shared with the template for instances.
    pub info: &'static MapInfo,
    pub actors_by_id: SlotDict<ActorId, ActorKey>,
    /// Region code -> actors; list order reaches the client.
    pub actors_by_region: HashMap<u32, Vec<ActorKey>>,
    pub pc_by_name: HashMap<String, ActorKey>,
    pub next: NextIds,
    pub returnori: bool,
    pub ori_id: u32,
    pub inst: Option<MapInstance>,
}

impl Map {
    /// An empty map for `info` (the PC counter shared by all maps lives in `World`).
    pub fn new(info: &'static MapInfo) -> Self {
        Self {
            id: info.id,
            info,
            actors_by_id: SlotDict::default(),
            actors_by_region: HashMap::new(),
            pc_by_name: HashMap::new(),
            next: NextIds::default(),
            returnori: false,
            ori_id: 0,
            inst: None,
        }
    }

    /// The actor with id `id` on this map.
    pub fn get_actor(&self, id: ActorId) -> Option<ActorKey> {
        self.actors_by_id.get(&id).copied()
    }

    /// The PC named `name` on this map.
    pub fn get_pc(&self, name: &str) -> Option<ActorKey> {
        self.pc_by_name.get(name).copied()
    }

    /// Appends `k` to the actor list of `region`, creating the list.
    pub(crate) fn region_push(&mut self, region: u32, k: ActorKey) {
        self.actors_by_region.entry(region).or_default().push(k);
    }

    /// Removes the first occurrence of `k` from the actor list of `region`.
    pub(crate) fn region_remove(&mut self, region: u32, k: ActorKey) {
        if let Some(l) = self.actors_by_region.get_mut(&region)
            && let Some(i) = l.iter().position(|x| x.generation == k.generation)
        {
            l.remove(i);
        }
    }
}

/// A map that iterates in entry-slot order: insert reuses the most recently freed slot, iteration walks the slots in
/// order. Unlike the linear `lumeris_db` `SlotDict`, lookups are hashed: a map holds thousands of actors.
#[derive(Debug)]
pub struct SlotDict<K, V> {
    slots: Vec<Option<(K, V)>>,
    free: Vec<usize>,
    index: HashMap<K, usize>,
}

impl<K, V> Default for SlotDict<K, V> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            index: HashMap::new(),
        }
    }
}

impl<K: Copy + Eq + Hash, V> SlotDict<K, V> {
    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn contains_key(&self, k: &K) -> bool {
        self.index.contains_key(k)
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        let i = *self.index.get(k)?;
        self.slots.get(i)?.as_ref().map(|(_, v)| v)
    }

    /// Inserts `v`; an existing key is overwritten in place.
    pub fn insert(&mut self, k: K, v: V) {
        if let Some(&i) = self.index.get(&k) {
            self.slots[i] = Some((k, v));
            return;
        }
        let i = match self.free.pop() {
            Some(i) => {
                self.slots[i] = Some((k, v));
                i
            }
            None => {
                self.slots.push(Some((k, v)));
                self.slots.len() - 1
            }
        };
        self.index.insert(k, i);
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let i = self.index.remove(k)?;
        self.free.push(i);
        self.slots[i].take().map(|(_, v)| v)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|(k, v)| (k, v))
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }
}
