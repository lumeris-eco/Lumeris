//! A session's bounded outbound packet queue.

use std::sync::Arc;

use tokio::sync::{Notify, mpsc};

/// Sending half of a session's bounded outbound queue. A full queue kicks the session instead of
/// growing without limit.
#[derive(Clone)]
pub struct Outbound {
    tx: mpsc::Sender<Vec<u8>>,
    kick: Arc<Notify>,
}

impl Outbound {
    pub fn new(tx: mpsc::Sender<Vec<u8>>, kick: Arc<Notify>) -> Self {
        Self { tx, kick }
    }

    /// A queue holding at most `cap` packets, and its receiving half for the writer task.
    pub fn channel(cap: usize, kick: Arc<Notify>) -> (Self, mpsc::Receiver<Vec<u8>>) {
        let (tx, rx) = mpsc::channel(cap);
        (Self::new(tx, kick), rx)
    }

    /// False if the packet was dropped (queue full -> session kicked, or session gone).
    pub fn send(&self, p: Vec<u8>) -> bool {
        match self.tx.try_send(p) {
            Ok(()) => true,
            Err(mpsc::error::TrySendError::Full(_)) => {
                self.kick.notify_one();
                false
            }
            Err(mpsc::error::TrySendError::Closed(_)) => false,
        }
    }

    /// For traffic caused by another session where a full queue must not kick the receiver, so one
    /// client cannot disconnect another (or a map-server link) by flooding it: the packet is dropped.
    pub fn send_relay(&self, p: Vec<u8>) -> bool {
        self.tx.try_send(p).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn full_queue_kicks_at_cap() {
        let kick = Arc::new(Notify::new());
        let (o, _rx) = Outbound::channel(2, kick.clone());
        assert!(o.send(vec![1]) && o.send(vec![2]));
        assert!(!o.send(vec![3]));
        tokio::time::timeout(Duration::from_millis(100), kick.notified()).await.unwrap();
    }

    #[tokio::test]
    async fn closed_queue_drops_without_kick() {
        let kick = Arc::new(Notify::new());
        let (o, rx) = Outbound::channel(1, kick.clone());
        drop(rx);
        assert!(!o.send(vec![1]));
        assert!(tokio::time::timeout(Duration::from_millis(20), kick.notified()).await.is_err());
    }
}
