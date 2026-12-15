//! Version handshake packets shared by the login and validation servers (byte-identical in both).

use num_bigint::BigUint;
use sha2::{Digest, Sha256};

use crate::Packet;

pub const C_SEND_VERSION: u16 = 0x0001;
/// The signed challenge packet sent first on both client-facing links.
pub const C_SIGNED_HANDSHAKE: u16 = 0xF101;
/// Prefix inside the signed digest, before the echoed challenge. Fixed 32 bytes the client extension expects
/// (a NUL-terminated ASCII tag); kept as raw bytes so the build carries no vendor string.
pub const HANDSHAKE_MARKER: &[u8; 32] = &[
    0x4E, 0x45, 0x4B, 0x4F, 0x47, 0x41, 0x4D, 0x45, 0x2D, 0x45, 0x43, 0x4F, 0x2D, 0x4C, 0x4F, 0x47,
    0x49, 0x4E, 0x2D, 0x48, 0x41, 0x4E, 0x44, 0x53, 0x48, 0x41, 0x4B, 0x45, 0x2D, 0x56, 0x31, 0x00,
];
/// Challenge length and signature length on the wire.
pub const HANDSHAKE_CHALLENGE_LEN: usize = 28;
pub const HANDSHAKE_SIGNATURE_LEN: usize = 384;
/// No field is read: no parser.
pub const C_PING: u16 = 0x000A;
pub const S_VERSION_ACK: u16 = 0x0002;
pub const S_PONG: u16 = 0x000B;
pub const S_LOGIN_ALLOWED: u16 = 0x001E;
/// Raw blob sent first in reply to `C_SEND_VERSION`; read as opcode 0xFFFF.
pub const S_PREAMBLE: u16 = 0xFFFF;

fn new_packet(op: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(op);
    p
}

/// 0x0001. `get_bytes_at(6, 4)` zero-fills past the end, so it never fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendVersion {
    pub version: [u8; 6],
}

pub fn parse_send_version(data: &[u8]) -> Option<SendVersion> {
    let b = Packet::from_data(data.to_vec()).get_bytes_at(6, 4);
    Some(SendVersion {
        version: b.try_into().ok()?,
    })
}

/// Fixed bytes the client expects before the version ack, framed like any packet.
pub fn preamble() -> Vec<u8> {
    vec![
        0xFF, 0xFF, 0xE8, 0x6A, 0x6A, 0xCA, 0xDC, 0xE8, 0x06, 0x05, 0x2B, 0x29, 0xF8, 0x96, 0x2F,
        0x86, 0x7C, 0xAB, 0x2A, 0x57, 0xAD, 0x30,
    ]
}

/// Fixed version-ack value the validation server sends; clients with the login extension accept only this.
pub const VALIDATION_ACK_VERSION: [u8; 6] = [0x03, 0xEB, 0x01, 0x5F, 0x37, 0x71];
/// Fixed version-ack value the login server sends (the extension also accepts 0x042109AA1B31).
pub const LOGIN_ACK_VERSION: [u8; 6] = [0x03, 0xFA, 0x17, 0x2E, 0x93, 0x71];

/// RSA key that signs the answer to the client's challenge.
#[derive(Clone)]
pub struct SigningKey {
    modulus: BigUint,
    private_exponent: BigUint,
    modulus_len: usize,
}

impl SigningKey {
    /// Both values are hex, big-endian, without separators. The modulus must be 384 bytes for this client.
    pub fn from_hex(modulus: &str, private_exponent: &str) -> Option<Self> {
        let modulus = BigUint::parse_bytes(modulus.trim().as_bytes(), 16)?;
        let private_exponent = BigUint::parse_bytes(private_exponent.trim().as_bytes(), 16)?;
        let modulus_len = modulus.bits().div_ceil(8) as usize;
        if !(64..=HANDSHAKE_SIGNATURE_LEN).contains(&modulus_len) {
            return None;
        }
        let key = Self {
            modulus,
            private_exponent,
            modulus_len,
        };
        // blinding needs the public exponent the client checks with: a key that does not match it is refused
        let m = BigUint::from(0x1234_5678u32);
        let e = BigUint::from(PUBLIC_EXPONENT);
        (m.modpow(&key.private_exponent, &key.modulus).modpow(&e, &key.modulus) == m).then_some(key)
    }

    /// Reads the key from `LUMERIS_HANDSHAKE_N` and `LUMERIS_HANDSHAKE_D`. Absent or malformed values disable the
    /// signed handshake; the rest of the server keeps working.
    pub fn from_env() -> Option<Self> {
        let n = std::env::var("LUMERIS_HANDSHAKE_N").ok()?;
        let d = std::env::var("LUMERIS_HANDSHAKE_D").ok()?;
        let key = Self::from_hex(&n, &d)?;
        (key.modulus_len == HANDSHAKE_SIGNATURE_LEN).then_some(key)
    }

    /// PKCS#1 v1.5 signature over the digest of the marker followed by the challenge.
    pub fn sign(&self, challenge: &[u8]) -> Vec<u8> {
        let mut hash = Sha256::new();
        hash.update(HANDSHAKE_MARKER);
        hash.update(&challenge[..HANDSHAKE_CHALLENGE_LEN]);
        let digest = hash.finalize();

        // SHA-256 DER prefix (19 bytes) followed by the 32-byte digest.
        let mut encoded = Vec::with_capacity(self.modulus_len);
        encoded.push(0x00);
        encoded.push(0x01);
        encoded.resize(self.modulus_len - 52, 0xFF);
        encoded.push(0x00);
        encoded.extend_from_slice(&[
            0x30, 0x31, 0x30, 0x0D, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
            0x01, 0x05, 0x00, 0x04, 0x20,
        ]);
        encoded.extend_from_slice(&digest);

        // security: RSA blinding, so the time of the private-key step does not follow the (known) message
        let n = &self.modulus;
        let (r, r_inv) = loop {
            let r = BigUint::from_bytes_be(&rand::random::<[u8; HANDSHAKE_SIGNATURE_LEN]>()) % n;
            if let Some(inv) = r.modinv(n) {
                break (r, inv);
            }
        };
        let blinded = BigUint::from_bytes_be(&encoded) * r.modpow(&BigUint::from(PUBLIC_EXPONENT), n) % n;
        let signature = blinded.modpow(&self.private_exponent, n) * r_inv % n;
        let mut bytes = signature.to_bytes_be();
        let mut out = vec![0u8; self.modulus_len - bytes.len()];
        out.append(&mut bytes);
        out
    }
}

/// Public exponent of the handshake key (the client verifies with it).
const PUBLIC_EXPONENT: u32 = 65537;
/// security: signatures per second for the whole process. Connections are capped per IP, but each new one could still
/// ask for an RSA op before login; past this budget the challenge goes unanswered and the client retries.
const SIGNATURES_PER_SECOND: u32 = 20;

fn take_signature_budget() -> bool {
    static BUDGET: std::sync::Mutex<Option<(std::time::Instant, u32)>> = std::sync::Mutex::new(None);
    take_budget(&mut BUDGET.lock().unwrap_or_else(|e| e.into_inner()), std::time::Instant::now())
}

fn take_budget(b: &mut Option<(std::time::Instant, u32)>, now: std::time::Instant) -> bool {
    let (start, used) = b.get_or_insert((now, 0));
    if now.duration_since(*start).as_secs() >= 1 {
        (*start, *used) = (now, 0);
    }
    *used += 1;
    *used <= SIGNATURES_PER_SECOND
}

/// 0xF101 reply: the echoed challenge followed by its signature; `None` past the per-second signature budget.
pub fn signed_handshake_reply(key: &SigningKey, challenge: &[u8]) -> Option<Vec<u8>> {
    if !take_signature_budget() {
        return None;
    }
    let signature = key.sign(challenge);
    let mut p = new_packet(
        C_SIGNED_HANDSHAKE,
        2 + HANDSHAKE_CHALLENGE_LEN + signature.len(),
    );
    p.put_bytes_at(&challenge[..HANDSHAKE_CHALLENGE_LEN], 2);
    p.put_bytes_at(&signature, 2 + HANDSHAKE_CHALLENGE_LEN);
    Some(p.data)
}

/// 0x0002: result is always OK, then 6 version bytes; the packet is 10 bytes.
pub fn version_ack(version: &[u8; 6]) -> Vec<u8> {
    let mut p = new_packet(S_VERSION_ACK, 10);
    p.put_bytes_at(version, 4);
    p.data
}

pub fn pong() -> Vec<u8> {
    new_packet(S_PONG, 6).data
}

pub fn login_allowed(front_word: u32, back_word: u32) -> Vec<u8> {
    let mut p = new_packet(S_LOGIN_ALLOWED, 10);
    p.put_u32_at(front_word, 2);
    p.put_u32(back_word);
    p.data
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test-only key: never used by a running server.
    const TEST_N: &str = "be9a13640c03062bd0b0d32a5a5a0fe3f39214b28bc885c03906ff9a071c2b5f7af3422ef51cc355c0d77a25ba53deb7a4ca51c7ee21b066dc373cc67fec89a8640cd77242d00679843b41efc3d8edd68ec9cf598eaf8721153e45ba16fdefde7d638ab7c99dda855ab29f8bef034fd6c2775536761a722d10ba47264c210891";
    const TEST_D: &str = "aa45162180218b77c4dcd227b9c34f02c26ab396b50d137f1ef2c39023dde4594d8ad68b00690b8f25d0d8cbaf629149d92aec5800c193c6afdfa0a96b4a31c5f119157a7cde672415c73c50d44a1297321304073ae96b403c0b540a2b5663803d24ed6e38582f4c3426a631f95e982761e28c09512f085882b8d4a3024d3081";

    #[test]
    fn signed_handshake_round_trip() {
        let key = SigningKey::from_hex(TEST_N, TEST_D).unwrap();
        let challenge = [0x11u8; HANDSHAKE_CHALLENGE_LEN];
        let reply = signed_handshake_reply(&key, &challenge).unwrap();
        assert_eq!(reply.len(), 2 + HANDSHAKE_CHALLENGE_LEN + key.modulus_len);
        assert_eq!(&reply[0..2], &C_SIGNED_HANDSHAKE.to_be_bytes());
        assert_eq!(&reply[2..30], &challenge);

        let signature = BigUint::from_bytes_be(&reply[30..]);
        let mut bytes = signature
            .modpow(&BigUint::from(65537u32), &key.modulus)
            .to_bytes_be();
        let mut encoded = vec![0u8; key.modulus_len - bytes.len()];
        encoded.append(&mut bytes);
        assert_eq!(&encoded[0..2], &[0x00, 0x01]);
        assert!(encoded[2..encoded.len() - 52].iter().all(|b| *b == 0xFF));
        assert_eq!(encoded[encoded.len() - 52], 0x00);
        assert_eq!(
            &encoded[encoded.len() - 51..encoded.len() - 32],
            &[
                0x30, 0x31, 0x30, 0x0D, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
                0x01, 0x05, 0x00, 0x04, 0x20,
            ]
        );

        let mut hash = Sha256::new();
        hash.update(HANDSHAKE_MARKER);
        hash.update(challenge);
        assert_eq!(&encoded[encoded.len() - 32..], hash.finalize().as_slice());
    }

    #[test]
    fn key_must_match_the_public_exponent() {
        // a private exponent that is not the inverse of 65537 for this modulus
        assert!(SigningKey::from_hex(TEST_N, "10001").is_none());
    }

    #[test]
    fn signature_budget_resets_each_second() {
        let t = std::time::Instant::now();
        let mut b = None;
        assert!((0..SIGNATURES_PER_SECOND).all(|_| take_budget(&mut b, t)));
        assert!(!take_budget(&mut b, t));
        assert!(take_budget(&mut b, t + std::time::Duration::from_secs(1)));
    }
}
