//! Runtime ids of the map server. Actor and character ids come from the database crate (`ActorKey`, `CharId`).

/// A connection, monotonic in accept order, never reused, so `BTreeMap` order of sessions is accept order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SessionId(pub u64);

/// A scheduler slot. `generation` changes when the slot is reused, so a stale id never hits a new task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TaskId {
    pub idx: u32,
    pub generation: u32,
}

/// A script run, from a process-wide counter; it tells one run of a script from a later one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RunId(pub u64);
