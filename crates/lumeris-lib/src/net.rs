//! Async connection setup: key exchange, then a packet reader and writer.
//! Generic over any byte stream so it runs on `TcpStream` halves and in-memory pipes.

use crate::crypto::{Cipher, KeyExchange, MODULUS_HEX};
use crate::frame::{self, Deframer, FrameError, Prefix};
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::timeout;

/// Bound on the handshake and on reading the rest of a frame once its header arrived.
pub const IO_TIMEOUT: Duration = Duration::from_secs(30);

const HELLO_LEN: usize = 8;
const SERVER_KEY_LEN: usize = 529;
const CLIENT_KEY_LEN: usize = 260;

fn invalid(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

async fn read_exact_timed<R: AsyncRead + Unpin>(r: &mut R, buf: &mut [u8]) -> io::Result<()> {
    match timeout(IO_TIMEOUT, r.read_exact(buf)).await {
        Ok(res) => res.map(|_| ()),
        Err(_) => Err(io::ErrorKind::TimedOut.into()),
    }
}

/// The 529-byte server key message sent after the 8-byte hello.
pub fn server_key_message(kx: &KeyExchange) -> Vec<u8> {
    let mut m = vec![0u8; SERVER_KEY_LEN];
    m[4..8].copy_from_slice(&1u32.to_be_bytes());
    m[8] = 0x32;
    m[9..13].copy_from_slice(&0x100u32.to_be_bytes());
    m[13..269].copy_from_slice(MODULUS_HEX.as_bytes()); // the modulus goes out as lower-case hex
    m[269..273].copy_from_slice(&0x100u32.to_be_bytes());
    let public = kx.public_hex();
    m[273..273 + public.len()].copy_from_slice(public.as_bytes());
    m
}

/// The 260-byte client key reply.
pub fn client_key_message(kx: &KeyExchange) -> Vec<u8> {
    let mut m = vec![0u8; CLIENT_KEY_LEN];
    m[0..4].copy_from_slice(&0x100u32.to_be_bytes());
    let public = kx.public_hex();
    m[4..4 + public.len()].copy_from_slice(public.as_bytes());
    m
}

/// Server side (game client or map server connecting to us): reads the 8-byte hello,
/// sends the 529-byte key and reads the 260-byte client key.
pub async fn accept<S: AsyncRead + AsyncWrite + Unpin>(s: &mut S) -> io::Result<Cipher> {
    let mut hello = [0u8; HELLO_LEN];
    read_exact_timed(s, &mut hello).await?;
    let kx = KeyExchange::new();
    s.write_all(&server_key_message(&kx)).await?;
    let mut reply = [0u8; CLIENT_KEY_LEN];
    read_exact_timed(s, &mut reply).await?;
    kx.derive_cipher(&reply[4..]).map_err(invalid)
}

/// Client side, used by the map server towards the login server.
pub async fn connect<S: AsyncRead + AsyncWrite + Unpin>(s: &mut S) -> io::Result<Cipher> {
    let mut hello = [0u8; HELLO_LEN];
    hello[7] = 0x10;
    s.write_all(&hello).await?;
    let mut server = vec![0u8; SERVER_KEY_LEN];
    read_exact_timed(s, &mut server).await?;
    let kx = KeyExchange::new();
    s.write_all(&client_key_message(&kx)).await?;
    kx.derive_cipher(&server[273..]).map_err(invalid)
}

pub struct PacketReader<R> {
    inner: R,
    cipher: Cipher,
    deframer: Deframer,
    pending: std::collections::VecDeque<Vec<u8>>,
}

impl<R: AsyncRead + Unpin> PacketReader<R> {
    pub fn new(inner: R, cipher: Cipher, prefix: Prefix) -> Self {
        Self { inner, cipher, deframer: Deframer::new(prefix), pending: Default::default() }
    }

    /// Next packet (opcode + body). `Ok(None)` on clean EOF between frames.
    pub async fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        loop {
            if let Some(p) = self.pending.pop_front() {
                return Ok(Some(p));
            }
            let mut head = [0u8; 4];
            // the frame header has no timeout: an idle connection is normal; the game layer handles keepalive
            match self.inner.read_exact(&mut head).await {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
                Err(e) => return Err(e),
            }
            let enc_len = Deframer::check_enc_len(u32::from_be_bytes(head)).map_err(invalid)?;
            // Grows with the bytes that actually arrive: a bare header must not pin MAX_FRAME of memory.
            let want = 4 + enc_len;
            let mut body = Vec::new();
            match timeout(IO_TIMEOUT, (&mut self.inner).take(want as u64).read_to_end(&mut body)).await {
                Ok(Ok(n)) if n == want => {}
                Ok(Ok(_)) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(Err(e)) => return Err(e),
                Err(_) => return Err(io::ErrorKind::TimedOut.into()),
            }
            let content_len = u32::from_be_bytes(body[..4].try_into().unwrap());
            let packets = self
                .deframer
                .push(content_len, &mut body[4..], &self.cipher)
                .map_err(|e: FrameError| invalid(e))?;
            self.pending.extend(packets);
        }
    }
}

pub struct PacketWriter<W> {
    inner: W,
    cipher: Cipher,
    prefix: Prefix,
}

impl<W: AsyncWrite + Unpin> PacketWriter<W> {
    pub fn new(inner: W, cipher: Cipher, prefix: Prefix) -> Self {
        Self { inner, cipher, prefix }
    }

    pub async fn send(&mut self, packet: &[u8]) -> io::Result<()> {
        let f = frame::encode(packet, self.prefix, &self.cipher).map_err(invalid)?;
        self.inner.write_all(&f).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn handshake_and_packets_over_pipe() {
        let (mut srv, mut cli) = tokio::io::duplex(4096);
        let (sc, cc) = tokio::join!(accept(&mut srv), connect(&mut cli));
        let (sc, cc) = (sc.unwrap(), cc.unwrap());
        assert_eq!(sc.key(), cc.key());

        let (sr, sw) = tokio::io::split(srv);
        let (cr, cw) = tokio::io::split(cli);
        let mut server_rx = PacketReader::new(sr, sc.clone(), Prefix::U16);
        let mut client_tx = PacketWriter::new(cw, cc.clone(), Prefix::U16);
        let mut server_tx = PacketWriter::new(sw, sc, Prefix::U16);
        let mut client_rx = PacketReader::new(cr, cc, Prefix::U16);

        client_tx.send(&[0x00, 0x0A, 1, 2, 3]).await.unwrap();
        client_tx.send(&[0x00, 0x32]).await.unwrap();
        assert_eq!(server_rx.next().await.unwrap(), Some(vec![0x00, 0x0A, 1, 2, 3]));
        assert_eq!(server_rx.next().await.unwrap(), Some(vec![0x00, 0x32]));
        server_tx.send(&[0x00, 0x33, 0xFF]).await.unwrap();
        assert_eq!(client_rx.next().await.unwrap(), Some(vec![0x00, 0x33, 0xFF]));

        drop(client_tx);
        drop(client_rx); // both halves gone -> server sees EOF
        assert_eq!(server_rx.next().await.unwrap(), None);
    }

    #[test]
    fn server_key_message_layout() {
        let kx = KeyExchange::from_private(&[10]);
        let m = server_key_message(&kx);
        assert_eq!(m.len(), 529);
        assert_eq!(&m[4..13], &[0, 0, 0, 1, 0x32, 0, 0, 1, 0]);
        assert_eq!(&m[13..15], b"f4");
        assert_eq!(&m[273..277], b"0400");
        assert_eq!(m[277], 0);
    }
}
