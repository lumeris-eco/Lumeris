//! Sends and the actor-update event drain.

use lumeris_db::actor::ActorUpdate;

use crate::ids::SessionId;
use crate::world::World;

impl World {
    /// Sends under the lock, immediately, in call order: drain the pending actor updates first, then queue. A full
    /// queue kicks that session; a closed one drops the packet.
    pub fn send(&mut self, sid: SessionId, pkt: Vec<u8>) {
        self.flush_events();
        if let Some(s) = self.sessions.get(&sid) {
            s.out.send(pkt);
        }
    }

    /// Batch-recursive drain: updates posted while one update is handled run before the next older one.
    pub fn flush_events(&mut self) {
        let batch: Vec<ActorUpdate> = self.events_rx.try_iter().collect();
        for u in batch {
            handle(self, u);
            self.flush_events();
        }
    }
}

#[cfg(not(test))]
fn handle(w: &mut World, u: ActorUpdate) {
    crate::pc::property::property_update(w, u);
}

#[cfg(test)]
thread_local! {
    /// The `sink_order` test replaces `property_update` with a recorder.
    static HANDLER: std::cell::Cell<fn(&mut World, ActorUpdate)> =
        std::cell::Cell::new(crate::pc::property::property_update);
}

#[cfg(test)]
fn handle(w: &mut World, u: ActorUpdate) {
    HANDLER.with(|h| h.get())(w, u)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumeris_db::actor::UpdateEvent;
    use lumeris_db::ids::{ActorId, ActorKey};
    use lumeris_lib::outbound::Outbound;
    use tokio::sync::Notify;

    use super::*;

    const SID: SessionId = SessionId(1);

    fn post(w: &World, e: UpdateEvent) {
        let actor = ActorKey { id: ActorId(1), generation: 1 };
        w.events_tx.send(ActorUpdate { actor, event: e, para: 0 }).unwrap();
    }

    /// Stands in for `property_update`: sends one byte per event; Gold with para 1 first posts CharInfo (a nested
    /// update).
    fn recorder(w: &mut World, u: ActorUpdate) {
        if u.event == UpdateEvent::Gold && u.para == 1 {
            post(w, UpdateEvent::CharInfo);
        }
        w.send(SID, vec![u.event as u8]);
    }

    fn world() -> (World, tokio::sync::mpsc::Receiver<Vec<u8>>) {
        HANDLER.with(|h| h.set(recorder));
        let mut w = World::new();
        let (out, rx) = Outbound::channel(16, Arc::new(Notify::new()));
        w.sessions.insert(SID, crate::session::Session::new(out, Arc::new(Notify::new()), None));
        (w, rx)
    }

    fn sent(rx: &mut tokio::sync::mpsc::Receiver<Vec<u8>>) -> Vec<Vec<u8>> {
        std::iter::from_fn(|| rx.try_recv().ok()).collect()
    }

    /// Siblings: `set_gold` (U1), `set_speed` (U2), `send(P)` -> GOLD, SPEED, P.
    #[test]
    fn sink_order_siblings() {
        let (mut w, mut rx) = world();
        post(&w, UpdateEvent::Gold);
        post(&w, UpdateEvent::Speed);
        w.send(SID, vec![0xFF]);
        let (g, s) = (UpdateEvent::Gold as u8, UpdateEvent::Speed as u8);
        assert_eq!(sent(&mut rx), [vec![g], vec![s], vec![0xFF]]);
    }

    /// Nested: U1's handler sets U3 before it sends: U3, U1, U2, P (a plain FIFO loop would give U1, U2, U3).
    #[test]
    fn sink_order_nested() {
        let (mut w, mut rx) = world();
        w.events_tx.send(ActorUpdate { actor: ActorKey { id: ActorId(1), generation: 1 }, event: UpdateEvent::Gold, para: 1 }).unwrap();
        post(&w, UpdateEvent::Speed);
        w.send(SID, vec![0xFF]);
        let (g, s, c) = (UpdateEvent::Gold as u8, UpdateEvent::Speed as u8, UpdateEvent::CharInfo as u8);
        assert_eq!(sent(&mut rx), [vec![c], vec![g], vec![s], vec![0xFF]]);
    }
}
