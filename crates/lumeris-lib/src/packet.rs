//! Wire packet buffer with a read/write cursor.
//!
//! Integers are big-endian; floats are little-endian, as the client expects.
//! Every get/put moves `offset` to just past the value, including the indexed ones, because
//! packet code relies on chaining cursor reads/writes after an indexed one.
//! Puts grow the buffer; gets past the end return `OutOfRange`.

use crate::text;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PacketError {
    #[error("read of {len} bytes at {index} past end ({size})")]
    OutOfRange { index: usize, len: usize, size: usize },
}

pub type Result<T> = std::result::Result<T, PacketError>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Packet {
    pub data: Vec<u8>,
    pub offset: usize,
}

macro_rules! int_accessors {
    ($($get:ident $get_at:ident $put:ident $put_at:ident : $t:ty),* $(,)?) => {$(
        pub fn $get_at(&mut self, index: usize) -> Result<$t> {
            const N: usize = std::mem::size_of::<$t>();
            let b = self.slice(index, N)?;
            let v = <$t>::from_be_bytes(b.try_into().unwrap());
            self.offset = index + N;
            Ok(v)
        }
        pub fn $get(&mut self) -> Result<$t> { self.$get_at(self.offset) }
        pub fn $put_at(&mut self, v: $t, index: usize) { self.write(index, &v.to_be_bytes()) }
        pub fn $put(&mut self, v: $t) { self.$put_at(v, self.offset) }
    )*};
}

impl Packet {
    /// Zeroed buffer of `len` bytes, cursor at 4.
    pub fn with_len(len: usize) -> Self {
        Self { data: vec![0; len], offset: 4 }
    }

    /// Wrap received bytes, cursor at 4 (the default for every packet).
    pub fn from_data(data: Vec<u8>) -> Self {
        Self { data, offset: 4 }
    }

    /// Opcode at bytes 0..2.
    pub fn id(&self) -> u16 {
        match self.data.get(0..2) {
            Some(b) => u16::from_be_bytes([b[0], b[1]]),
            None => 0,
        }
    }

    pub fn set_id(&mut self, id: u16) {
        self.put_u16_at(id, 0);
    }

    fn slice(&self, index: usize, len: usize) -> Result<&[u8]> {
        self.data
            .get(index..index.saturating_add(len))
            .ok_or(PacketError::OutOfRange { index, len, size: self.data.len() })
    }

    fn ensure_len(&mut self, len: usize) {
        if self.data.len() < len {
            self.data.resize(len, 0);
        }
    }

    fn write(&mut self, index: usize, bytes: &[u8]) {
        self.ensure_len(index + bytes.len());
        self.data[index..index + bytes.len()].copy_from_slice(bytes);
        self.offset = index + bytes.len();
    }

    int_accessors! {
        get_u16 get_u16_at put_u16 put_u16_at: u16,
        get_i16 get_i16_at put_i16 put_i16_at: i16,
        get_u32 get_u32_at put_u32 put_u32_at: u32,
        get_i32 get_i32_at put_i32 put_i32_at: i32,
        get_u64 get_u64_at put_u64 put_u64_at: u64,
        get_i64 get_i64_at put_i64 put_i64_at: i64,
    }

    pub fn get_u8_at(&mut self, index: usize) -> Result<u8> {
        let v = self.slice(index, 1)?[0];
        self.offset = index + 1;
        Ok(v)
    }
    pub fn get_u8(&mut self) -> Result<u8> {
        self.get_u8_at(self.offset)
    }
    pub fn put_u8_at(&mut self, v: u8, index: usize) {
        self.write(index, &[v])
    }
    pub fn put_u8(&mut self, v: u8) {
        self.put_u8_at(v, self.offset)
    }

    /// intentional: floats are little-endian on the wire, unlike integers; the client expects that.
    pub fn get_f32_at(&mut self, index: usize) -> Result<f32> {
        let v = f32::from_le_bytes(self.slice(index, 4)?.try_into().unwrap());
        self.offset = index + 4;
        Ok(v)
    }
    pub fn get_f32(&mut self) -> Result<f32> {
        self.get_f32_at(self.offset)
    }
    pub fn put_f32_at(&mut self, v: f32, index: usize) {
        self.write(index, &v.to_le_bytes())
    }
    pub fn put_f32(&mut self, v: f32) {
        self.put_f32_at(v, self.offset)
    }

    /// Returns zeroes (never an error) when the range is past the end, since handlers rely on it.
    /// `count` is capped at `u16::MAX`, the widest count the protocol carries:
    /// a peer-supplied count can't make us allocate more than 64 KiB.
    pub fn get_bytes_at(&mut self, count: usize, index: usize) -> Vec<u8> {
        let count = count.min(u16::MAX as usize);
        let end = index.saturating_add(count);
        self.offset = end;
        match self.data.get(index..end) {
            Some(b) => b.to_vec(),
            None => vec![0; count],
        }
    }
    pub fn get_bytes(&mut self, count: usize) -> Vec<u8> {
        self.get_bytes_at(count, self.offset)
    }
    pub fn put_bytes_at(&mut self, bytes: &[u8], index: usize) {
        self.write(index, bytes)
    }
    pub fn put_bytes(&mut self, bytes: &[u8]) {
        self.put_bytes_at(bytes, self.offset)
    }

    /// Scans for a `00 00` pair (aligning to an even length), decodes
    /// `[index, end)` with the client encoding and moves the cursor past the terminator.
    pub fn get_string_at(&mut self, index: usize) -> String {
        let size = self.data.len();
        let mut end = index;
        while end + 1 < size {
            if self.data[end] == 0 && self.data[end + 1] == 0 {
                if !(end - index).is_multiple_of(2) {
                    end += 1;
                }
                break;
            }
            end += 1;
        }
        self.offset = end + 2;
        let end = end.min(size);
        let start = index.min(end);
        text::decode(&self.data[start..end])
    }
    pub fn get_string(&mut self) -> String {
        self.get_string_at(self.offset)
    }

    /// Returns the literal "OUT_OF_RANGE" when the range is past the end.
    pub fn get_string_fixed_at(&mut self, index: usize, size: usize) -> String {
        match self.data.get(index..index.saturating_add(size)) {
            Some(b) => {
                let s = text::decode(b);
                self.offset += size; // intentional: advances from the old offset, not to index+size
                s
            }
            None => "OUT_OF_RANGE".to_owned(),
        }
    }
    pub fn get_string_fixed(&mut self, size: usize) -> String {
        self.get_string_fixed_at(self.offset, size)
    }

    /// Length byte (including the NUL) + encoded text + NUL; text cut to 254 bytes so the length byte never wraps.
    pub fn put_string_at(&mut self, s: &str, index: usize) {
        let buf = text::encode_lp(s);
        self.ensure_len(index + buf.len() + 1);
        self.put_u8_at(buf.len() as u8, index);
        self.put_bytes_at(&buf, index + 1);
    }
    pub fn put_string(&mut self, s: &str) {
        self.put_string_at(s, self.offset)
    }

    /// Like `put_string` but without the trailing NUL.
    pub fn put_tstr_at(&mut self, s: &str, index: usize) {
        let buf = text::encode_max(s, 255);
        self.ensure_len(index + buf.len() + 1);
        self.put_u8_at(buf.len() as u8, index);
        self.put_bytes_at(&buf, index + 1);
    }
    pub fn put_tstr(&mut self, s: &str) {
        self.put_tstr_at(s, self.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_endian_ints_and_cursor() {
        let mut p = Packet::with_len(2);
        p.set_id(0x1234);
        assert_eq!(p.offset, 2);
        p.put_u32(0xDEADBEEF);
        p.put_i16(-2);
        p.put_u8(7);
        assert_eq!(p.data, [0x12, 0x34, 0xDE, 0xAD, 0xBE, 0xEF, 0xFF, 0xFE, 7]);
        assert_eq!(p.id(), 0x1234);
        assert_eq!(p.get_u32_at(2), Ok(0xDEADBEEF));
        assert_eq!(p.get_i16(), Ok(-2));
        assert_eq!(p.get_u8(), Ok(7));
        assert!(p.get_u8().is_err());
    }

    #[test]
    fn floats_are_little_endian() {
        let mut p = Packet::default();
        p.put_f32_at(1.0, 0);
        assert_eq!(p.data, [0, 0, 0x80, 0x3F]);
        assert_eq!(p.get_f32_at(0), Ok(1.0));
    }

    #[test]
    fn put_string_layout() {
        let mut p = Packet::default();
        p.put_string_at("ab", 0);
        assert_eq!(p.data, [3, b'a', b'b', 0]);
        assert_eq!(p.offset, 4);
        p.put_tstr("cd");
        assert_eq!(&p.data[4..], [2, b'c', b'd']);
    }

    #[test]
    fn put_string_overlong_prefix_matches_bytes() {
        let long = "x".repeat(300);
        let mut p = Packet::default();
        p.put_string(&long);
        assert_eq!((p.data[0], p.data.len(), p.data[255]), (255, 256, 0));
        p.put_tstr(&long);
        assert_eq!((p.data[256], p.data.len()), (255, 512));
    }

    #[test]
    fn get_bytes_past_end_is_zeroes() {
        let mut p = Packet::from_data(vec![1, 2]);
        assert_eq!(p.get_bytes_at(3, 1), vec![0, 0, 0]);
        assert_eq!(p.offset, 4);
    }

    #[test]
    fn hostile_counts_are_bounded() {
        let mut p = Packet::from_data(vec![1, 2]);
        assert_eq!(p.get_bytes_at(usize::MAX, 0).len(), u16::MAX as usize);
        assert_eq!(p.get_bytes_at(1, usize::MAX), vec![0]);
        assert!(p.get_u32_at(usize::MAX - 1).is_err());
        assert_eq!(p.get_string_fixed_at(usize::MAX, 4), "OUT_OF_RANGE");
    }

    #[test]
    fn get_string_double_nul() {
        let mut p = Packet::from_data(b"\0\0hi\0\0x".to_vec());
        assert_eq!(p.get_string_at(2), "hi");
        assert_eq!(p.offset, 6);
        // odd-length run gets aligned up by one byte
        let mut p = Packet::from_data(b"abc\0\0".to_vec());
        assert_eq!(p.get_string_at(0), "abc\0");
        // no terminator: reads to size-1
        let mut p = Packet::from_data(b"xyz".to_vec());
        assert_eq!(p.get_string_at(0), "xy");
    }
}
