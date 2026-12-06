//! Encrypted packet framing.
//!
//! On the wire, after the key exchange:
//! ```text
//! [u32 BE enc_len] [u32 BE content_len] AES-ECB( content ++ zero padding )   // enc_len % 16 == 0
//! content = { [size prefix (u16 or u32 BE)] [packet bytes: u16 opcode + body] }*
//! ```
//! Sending always pads (1..=16 zero bytes, a full block when already aligned) and sends one packet
//! per frame; receiving accepts several packets per frame and packets split across frames.

use crate::crypto::{Cipher, CryptoError};
use thiserror::Error;

/// Hard cap, in bytes, on any length field we accept from the peer.
pub const MAX_FRAME: usize = 1_024_000;

/// Width of the per-packet size prefix. Game clients and the map->login link both use `U16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    U16,
    U32,
}

impl Prefix {
    fn width(self) -> usize {
        match self {
            Prefix::U16 => 2,
            Prefix::U32 => 4,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrameError {
    #[error("frame length {0} out of bounds")]
    BadLength(usize),
    #[error("content length {content} exceeds ciphertext {cipher}")]
    ContentTooLong { content: usize, cipher: usize },
    #[error(transparent)]
    Crypto(#[from] CryptoError),
}

/// Build one encrypted frame for `packet` (opcode + body), in the exact byte layout the client expects.
pub fn encode(packet: &[u8], prefix: Prefix, cipher: &Cipher) -> Result<Vec<u8>, FrameError> {
    let w = prefix.width();
    let inner_len = packet.len() + w;
    if inner_len > MAX_FRAME || (prefix == Prefix::U16 && packet.len() > u16::MAX as usize) {
        return Err(FrameError::BadLength(inner_len));
    }
    let enc_len = inner_len + (16 - inner_len % 16);
    let mut out = Vec::with_capacity(8 + enc_len);
    out.extend_from_slice(&(enc_len as u32).to_be_bytes());
    out.extend_from_slice(&(inner_len as u32).to_be_bytes());
    match prefix {
        Prefix::U16 => out.extend_from_slice(&(packet.len() as u16).to_be_bytes()),
        Prefix::U32 => out.extend_from_slice(&(packet.len() as u32).to_be_bytes()),
    }
    out.extend_from_slice(packet);
    out.resize(8 + enc_len, 0);
    cipher.encrypt(&mut out[8..])?;
    Ok(out)
}

/// Splits decrypted frame content into packets, carrying partial packets to the next frame.
#[derive(Debug)]
pub struct Deframer {
    prefix: Prefix,
    carry: Vec<u8>,
}

impl Deframer {
    pub fn new(prefix: Prefix) -> Self {
        Self { prefix, carry: Vec::new() }
    }

    /// Validate the plaintext `enc_len` header before reading the body.
    pub fn check_enc_len(enc_len: u32) -> Result<usize, FrameError> {
        let n = enc_len as usize;
        if n == 0 || !n.is_multiple_of(16) || n > MAX_FRAME + 16 {
            return Err(FrameError::BadLength(n));
        }
        Ok(n)
    }

    /// `content_len` is the plaintext u32 after the header, `body` the ciphertext (decrypted in
    /// place). Returns complete packets; packets shorter than 2 bytes (no opcode) are dropped.
    pub fn push(&mut self, content_len: u32, body: &mut [u8], cipher: &Cipher) -> Result<Vec<Vec<u8>>, FrameError> {
        cipher.decrypt(body)?;
        let content = content_len as usize;
        if content > body.len() {
            return Err(FrameError::ContentTooLong { content, cipher: body.len() });
        }
        if content == 0 {
            return Ok(Vec::new()); // a frame with length 0 is skipped
        }
        self.carry.extend_from_slice(&body[..content]);
        if self.carry.len() > MAX_FRAME {
            return Err(FrameError::BadLength(self.carry.len()));
        }
        let w = self.prefix.width();
        let mut packets = Vec::new();
        let mut pos = 0;
        while self.carry.len() - pos >= w {
            let size = match self.prefix {
                Prefix::U16 => u16::from_be_bytes([self.carry[pos], self.carry[pos + 1]]) as usize,
                Prefix::U32 => u32::from_be_bytes(self.carry[pos..pos + 4].try_into().unwrap()) as usize,
            };
            if size > MAX_FRAME {
                return Err(FrameError::BadLength(size));
            }
            if self.carry.len() - pos - w < size {
                break; // rest arrives in a later frame
            }
            let start = pos + w;
            if size >= 2 {
                packets.push(self.carry[start..start + size].to_vec());
            }
            pos = start + size;
        }
        self.carry.drain(..pos);
        Ok(packets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher() -> Cipher {
        Cipher::new(*b"0123456789012345")
    }

    #[test]
    fn encode_layout_matches_expected() {
        // 14-byte packet + 2-byte prefix = 16 -> a full zero block is still added.
        let pkt: Vec<u8> = (0..14).collect();
        let f = encode(&pkt, Prefix::U16, &cipher()).unwrap();
        assert_eq!(f.len(), 8 + 32);
        assert_eq!(&f[0..4], &32u32.to_be_bytes());
        assert_eq!(&f[4..8], &16u32.to_be_bytes());
        let mut body = f[8..].to_vec();
        cipher().decrypt(&mut body).unwrap();
        assert_eq!(&body[..2], &14u16.to_be_bytes());
        assert_eq!(&body[2..16], &pkt[..]);
        assert!(body[16..].iter().all(|&b| b == 0));
    }

    #[test]
    fn roundtrip_both_prefixes() {
        for prefix in [Prefix::U16, Prefix::U32] {
            let pkt = vec![0x00, 0x0A, 1, 2, 3];
            let f = encode(&pkt, prefix, &cipher()).unwrap();
            let mut d = Deframer::new(prefix);
            let content = u32::from_be_bytes(f[4..8].try_into().unwrap());
            let out = d.push(content, &mut f[8..].to_vec(), &cipher()).unwrap();
            assert_eq!(out, vec![pkt]);
        }
    }

    fn frame_of(content: &[u8]) -> (u32, Vec<u8>) {
        let mut body = content.to_vec();
        body.resize(content.len().div_ceil(16).max(1) * 16, 0);
        cipher().encrypt(&mut body).unwrap();
        (content.len() as u32, body)
    }

    #[test]
    fn multiple_and_split_packets() {
        // two packets in frame 1, third one split across frames 1 and 2 (even inside its prefix)
        let mut stream = Vec::new();
        for p in [&[0u8, 1, 0xAA][..], &[0, 2][..], &[0, 3, 9, 9, 9, 9]] {
            stream.extend_from_slice(&(p.len() as u16).to_be_bytes());
            stream.extend_from_slice(p);
        }
        let mut d = Deframer::new(Prefix::U16);
        let (c1, mut b1) = frame_of(&stream[..10]);
        let got = d.push(c1, &mut b1, &cipher()).unwrap();
        assert_eq!(got, vec![vec![0, 1, 0xAA], vec![0, 2]]);
        let (c2, mut b2) = frame_of(&stream[10..]);
        assert_eq!(d.push(c2, &mut b2, &cipher()).unwrap(), vec![vec![0, 3, 9, 9, 9, 9]]);
    }

    #[test]
    fn rejects_hostile_lengths() {
        assert!(Deframer::check_enc_len(0).is_err());
        assert!(Deframer::check_enc_len(17).is_err());
        assert!(Deframer::check_enc_len(u32::MAX).is_err());
        let mut d = Deframer::new(Prefix::U16);
        let (_, mut b) = frame_of(&[0, 4, 0, 1]);
        assert_eq!(
            d.push(999, &mut b, &cipher()),
            Err(FrameError::ContentTooLong { content: 999, cipher: 16 })
        );
    }
}
