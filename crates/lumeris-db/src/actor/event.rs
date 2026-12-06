//! Property-update hooks. A property change becomes a message on the actor's sink; the map server drains the
//! receiver before every outbound send, so the update packets keep their order relative to other packets.

use std::sync::mpsc::Sender;

use crate::ids::ActorKey;

/// Property that changed; the client gets a matching update packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum UpdateEvent {
    Gold = 0,
    Cp = 1,
    Ep = 2,
    ECoin = 3,
    Speed = 4,
    CharInfo = 5,
    Level = 6,
    StatPoint = 7,
    Mode = 8,
    EventTitle = 9,
    VcashPoint = 10,
    Wrp = 11,
    QuestPoint = 12,
    NcPoint = 13,
}

/// One property-update notification: `(event, para)` for `actor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorUpdate {
    pub actor: ActorKey,
    pub event: UpdateEvent,
    pub para: i32,
}

/// Per-actor event sink. The registry builds one per registered actor, so it carries that actor's key.
#[derive(Debug, Clone)]
pub struct EventSink {
    tx: Sender<ActorUpdate>,
    key: ActorKey,
}

impl EventSink {
    pub fn new(tx: Sender<ActorUpdate>, key: ActorKey) -> Self {
        Self { tx, key }
    }

    pub fn key(&self) -> ActorKey {
        self.key
    }

    pub(crate) fn post(&self, event: UpdateEvent, para: i32) {
        // A closed receiver means the map is tearing the actor down; nobody is left to notify.
        let _ = self.tx.send(ActorUpdate { actor: self.key, event, para });
    }
}
