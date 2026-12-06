//! Writer task: owns the write half and the cipher, drains the session's outbound queue. One writer per
//! socket, so writes never overlap or interleave on the wire.

use lumeris_lib::crypto::Cipher;
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::PacketWriter;
use tokio::io::AsyncWrite;
use tokio::sync::mpsc;

use crate::ids::SessionId;
use crate::extras::packet_tap;

/// Writes queued packets until the queue closes (session removed: every queued packet is still written) or the
/// socket fails. Dropping `sock` afterwards closes the write side.
pub async fn run<W: AsyncWrite + Unpin>(sock: W, cipher: Cipher, mut rx: mpsc::Receiver<Vec<u8>>, sid: SessionId) {
    let mut w = PacketWriter::new(sock, cipher, Prefix::U16);
    while let Some(p) = rx.recv().await {
        if let Some(t) = packet_tap::tap() {
            let op = p.get(..2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
            (t.sent)(sid, op, &p);
        }
        if let Err(e) = w.send(&p).await {
            tracing::debug!("{sid:?} write: {e}");
            return;
        }
    }
}
