//! Key exchange and packet cipher: Diffie-Hellman over a fixed 1024-bit modulus, base 2,
//! exchanged as hex strings, then AES-128-ECB with no padding.

use aes::Aes128;
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use num_bigint::BigUint;
use thiserror::Error;

pub const MODULUS_HEX: &str = "f488fd584e49dbcd20b49de49107366b336c380d451d0f7c88b31c7c5b2d8ef6f3c923c043f0a55b188d8ebb558cb85d38d334fd7c175743a31d186cde33212cb52aff3ce1b1294018118d7c84a70a72d686c40319c807297aca950cd9969fabd00a509b0246d3083d66a45d419f9c7cbd894b221926baaba25ec355e92f78c7";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CryptoError {
    #[error("peer key is not valid hex")]
    BadPeerKey,
    #[error("shared secret shorter than 16 bytes")]
    ShortSecret,
    #[error("ciphertext length {0} is not a multiple of 16")]
    Unaligned(usize),
}

fn modulus() -> BigUint {
    BigUint::parse_bytes(MODULUS_HEX.as_bytes(), 16).unwrap()
}

/// One side of the key exchange.
pub struct KeyExchange {
    private: BigUint,
}

impl KeyExchange {
    /// security: the private key is random, so it is secret and unpredictable; the client accepts any value, so
    /// this stays wire-compatible.
    pub fn new() -> Self {
        Self::from_private(&rand::random::<[u8; 40]>())
    }

    pub fn from_private(bytes: &[u8]) -> Self {
        Self { private: BigUint::from_bytes_be(bytes) }
    }

    /// `2^private mod M` as uppercase hex, two digits per byte.
    pub fn public_hex(&self) -> String {
        to_hex_upper(&BigUint::from(2u8).modpow(&self.private, &modulus()).to_bytes_be())
    }

    /// Parses the peer's hex public key (NUL padding ignored), computes the shared
    /// secret, takes its first 16 big-endian bytes and folds each nibble > 9 down by 9.
    pub fn derive_cipher(&self, peer_hex: &[u8]) -> Result<Cipher, CryptoError> {
        let end = peer_hex.iter().position(|&b| b == 0).unwrap_or(peer_hex.len());
        let peer = BigUint::parse_bytes(&peer_hex[..end], 16).ok_or(CryptoError::BadPeerKey)?;
        let secret = peer.modpow(&self.private, &modulus()).to_bytes_be();
        let key: [u8; 16] = secret.get(..16).ok_or(CryptoError::ShortSecret)?.try_into().unwrap();
        Ok(Cipher::new(fold_key(key)))
    }
}

impl Default for KeyExchange {
    fn default() -> Self {
        Self::new()
    }
}

fn fold_key(mut key: [u8; 16]) -> [u8; 16] {
    for b in &mut key {
        let fold = |n: u8| if n > 9 { n - 9 } else { n };
        *b = fold(*b >> 4) << 4 | fold(*b & 0xF);
    }
    key
}

fn to_hex_upper(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// AES-128-ECB, no padding.
#[derive(Clone)]
pub struct Cipher {
    aes: Aes128,
    key: [u8; 16],
}

impl Cipher {
    pub fn new(key: [u8; 16]) -> Self {
        Self { aes: Aes128::new(&key.into()), key }
    }

    pub fn key(&self) -> [u8; 16] {
        self.key
    }

    pub fn encrypt(&self, buf: &mut [u8]) -> Result<(), CryptoError> {
        if !buf.len().is_multiple_of(16) {
            return Err(CryptoError::Unaligned(buf.len()));
        }
        for block in buf.chunks_exact_mut(16) {
            self.aes.encrypt_block(block.try_into().unwrap());
        }
        Ok(())
    }

    pub fn decrypt(&self, buf: &mut [u8]) -> Result<(), CryptoError> {
        if !buf.len().is_multiple_of(16) {
            return Err(CryptoError::Unaligned(buf.len()));
        }
        for block in buf.chunks_exact_mut(16) {
            self.aes.decrypt_block(block.try_into().unwrap());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_derive_same_key() {
        let a = KeyExchange::new();
        let b = KeyExchange::new();
        let ka = a.derive_cipher(b.public_hex().as_bytes()).unwrap().key();
        let kb = b.derive_cipher(a.public_hex().as_bytes()).unwrap().key();
        assert_eq!(ka, kb);
        // every nibble is folded into 0..=9
        assert!(ka.iter().all(|b| b >> 4 <= 9 && b & 0xF <= 9));
    }

    #[test]
    fn fold_matches_expected() {
        let mut k = [0u8; 16];
        k[0] = 0xAF; // A->1, F->6
        k[1] = 0x9A; // 9 stays, A->1
        let f = fold_key(k);
        assert_eq!(f[0], 0x16);
        assert_eq!(f[1], 0x91);
    }

    #[test]
    fn small_private_key_known_public() {
        // 2^10 mod M = 1024 = 0x0400 -> minimal big-endian bytes [04, 00]
        assert_eq!(KeyExchange::from_private(&[10]).public_hex(), "0400");
    }

    #[test]
    fn aes_fips197_vector() {
        let key = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f];
        let mut block = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
        let c = Cipher::new(key);
        c.encrypt(&mut block).unwrap();
        assert_eq!(block, [0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a]);
        c.decrypt(&mut block).unwrap();
        assert_eq!(block[0], 0x00);
        assert!(c.encrypt(&mut [0u8; 15]).is_err());
    }
}
