//! Inventory / item / warehouse blob codecs (little-endian binary records).
//!
//! Every count and length read from a blob is checked against the bytes actually left before
//! anything is allocated, so a hostile blob can only produce `Truncated`, never a huge allocation.

#[cfg(test)]
use super::instance::BINARY_LOCAL;
pub use super::instance::{DEFAULT_RENTAL_TIME, Item};
use super::types::WarehousePlace;
use crate::model::ContainerType;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BlobError {
    /// A "BZ" prefix marks a compressed serialized-object blob, which is not supported.
    #[error("unsupported compressed object blob (BZ prefix)")]
    OldFormat,
    #[error("blob truncated")]
    Truncated,
    #[error("unsupported item version {0}")]
    ItemVersion(u16),
    /// [`add_items`] does not accept items in this container.
    #[error("unsupported container {0:?}")]
    Container(ContainerType),
    /// A container value that is no `ContainerType`. Rejected so the rest of the inventory is never silently dropped
    /// (and then lost on the next save).
    #[error("unknown container value {0}")]
    UnknownContainer(i32),
    /// Over a hard cap, or a duplicate DEMIC page.
    #[error("invalid blob: {0}")]
    Invalid(&'static str),
}

pub(super) type Result<T> = std::result::Result<T, BlobError>;

pub(super) const INVENTORY_VERSION: u16 = 6;
const ITEM_VERSION: u16 = 12;
const MAX_STACK: u16 = 9999;

const BINARY_TICKS_MASK: i64 = 0x3FFF_FFFF_FFFF_FFFF;

/// A fresh item with the stack the start-item config sets. `durability` = the item data's durability. Unknown ids
/// are the caller's job (it substitutes item 10000000).
pub fn new_item(id: u32, durability: u16, stack: u16) -> Item {
    Item {
        id,
        durability,
        max_durability: durability,
        stack,
        identified: 1,
        rental_time: DEFAULT_RENTAL_TIME,
        ..Item::default()
    }
}

impl Item {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut w = |b: &[u8]| out.extend_from_slice(b);
        // v12 only for an item with a potential roll, so every other item keeps its v11 bytes
        let ver: u16 = if self.potential_bonus.is_some() { ITEM_VERSION } else { 11 };
        w(&ver.to_le_bytes());
        // v1
        w(&self.id.to_le_bytes());
        w(&self.durability.to_le_bytes());
        w(&self.stack.to_le_bytes());
        w(&[self.identified]);
        for s in self.stats {
            w(&s.to_le_bytes());
        }
        w(&self.refine.to_le_bytes());
        w(&self.pict_id.to_le_bytes());
        w(&self.slot.to_le_bytes());
        // v2. The card count is one byte, so at most 255 cards are written and the count always matches the cards that
        // follow instead of corrupting the blob.
        let cards = &self.cards[..self.cards.len().min(255)];
        w(&[self.current_slot, cards.len() as u8]);
        for c in cards {
            w(&c.to_le_bytes());
        }
        w(&[self.locked as u8]);
        // v3
        w(&[self.rental as u8]);
        w(&self.rental_time.to_le_bytes());
        // v4
        w(&[self.change_mode as u8, self.change_mode2 as u8]);
        // v5
        for r in self.refine_type {
            w(&r.to_le_bytes());
        }
        // v6, v7
        for r in self.refine_stats {
            w(&r.to_le_bytes());
        }
        w(&self.refine_hit.to_le_bytes());
        w(&self.refine_mhit.to_le_bytes());
        w(&self.actor_partner_id.to_le_bytes());
        // v8: string = 7-bit varint byte length + UTF-8
        let mut n = self.name.len();
        while n >= 0x80 {
            w(&[n as u8 | 0x80]);
            n >>= 7;
        }
        w(&[n as u8]);
        w(self.name.as_bytes());
        w(&[
            self.partner_level,
            self.partner_rebirth,
            self.old as u8,
            self.potential as u8,
            self.release as u8,
        ]);
        // v9, v10, v11
        w(&self.max_durability.to_le_bytes());
        w(&[
            self.life_enhance,
            self.power_enhance,
            self.crit_enhance,
            self.mag_enhance,
            self.dye,
        ]);
        // v12
        if let Some((i, v)) = self.potential_bonus {
            w(&[i]);
            w(&v.to_le_bytes());
        }
    }

    /// Decodes one item record, returning it and the number of bytes used. Versions 1..=12 are read per their
    /// `>= n` gates; missing sections keep `Item::default()` values, with rental time [`DEFAULT_RENTAL_TIME`].
    pub fn decode(buf: &[u8]) -> Result<(Item, usize)> {
        let mut r = Reader { buf, pos: 0 };
        let item = r.item()?;
        Ok((item, r.pos))
    }
}

pub(super) struct Reader<'a> {
    pub(super) buf: &'a [u8],
    pub(super) pos: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.bytes(N)?.try_into().map_err(|_| BlobError::Truncated)
    }
    fn bytes(&mut self, n: usize) -> Result<&[u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|e| *e <= self.buf.len())
            .ok_or(BlobError::Truncated)?;
        let b = &self.buf[self.pos..end];
        self.pos = end;
        Ok(b)
    }
    pub(super) fn u8(&mut self) -> Result<u8> {
        Ok(self.take::<1>()?[0])
    }
    fn bool(&mut self) -> Result<bool> {
        Ok(self.u8()? != 0) // any nonzero byte is true
    }
    pub(super) fn u16(&mut self) -> Result<u16> {
        self.take().map(u16::from_le_bytes)
    }
    pub(super) fn i16(&mut self) -> Result<i16> {
        self.take().map(i16::from_le_bytes)
    }
    fn u32(&mut self) -> Result<u32> {
        self.take().map(u32::from_le_bytes)
    }
    pub(super) fn i32(&mut self) -> Result<i32> {
        self.take().map(i32::from_le_bytes)
    }
    fn i64(&mut self) -> Result<i64> {
        self.take().map(i64::from_le_bytes)
    }

    /// 7-bit varint length (at most 5 bytes), then UTF-8.
    fn string(&mut self) -> Result<String> {
        let mut len = 0usize;
        for shift in (0..35).step_by(7) {
            let b = self.u8()?;
            len |= ((b & 0x7F) as usize) << shift;
            if b & 0x80 == 0 {
                // bytes() bounds len against what is left before anything is copied
                return Ok(String::from_utf8_lossy(self.bytes(len)?).into_owned());
            }
        }
        Err(BlobError::Truncated) // a varint longer than 5 bytes is rejected
    }

    pub(super) fn item(&mut self) -> Result<Item> {
        let v = self.u16()?;
        if !(1..=ITEM_VERSION).contains(&v) {
            return Err(BlobError::ItemVersion(v));
        }
        let mut it = Item {
            rental_time: DEFAULT_RENTAL_TIME,
            ..Item::default()
        };
        it.id = self.u32()?;
        it.durability = self.u16()?;
        it.stack = self.u16()?;
        it.identified = self.u8()?;
        for s in &mut it.stats {
            *s = self.i16()?;
        }
        it.refine = self.u16()?;
        it.pict_id = self.u32()?;
        it.slot = self.u32()?;
        if v >= 2 {
            it.current_slot = self.u8()?;
            let n = self.u8()?;
            for _ in 0..n {
                it.cards.push(self.u32()?);
            }
            it.locked = self.bool()?;
        }
        if v >= 3 {
            it.rental = self.bool()?;
            it.rental_time = self.i64()?;
        }
        if v >= 4 {
            it.change_mode = self.bool()?;
            it.change_mode2 = self.bool()?;
        }
        if v >= 5 {
            for r in &mut it.refine_type {
                *r = self.i16()? as u16; // stored as i16, reinterpreted as u16
            }
        }
        if v >= 6 {
            for r in &mut it.refine_stats {
                *r = self.u32()?;
            }
        }
        if v >= 7 {
            it.refine_hit = self.u32()?;
            it.refine_mhit = self.u32()?;
            it.actor_partner_id = self.u32()?;
        }
        if v >= 8 {
            it.name = self.string()?;
            it.partner_level = self.u8()?;
            it.partner_rebirth = self.u8()?;
            it.old = self.bool()?;
            it.potential = self.bool()?;
            it.release = self.bool()?;
        }
        if v >= 9 {
            it.max_durability = self.u16()?;
        }
        if v >= 10 {
            it.life_enhance = self.u8()?;
            it.power_enhance = self.u8()?;
            it.crit_enhance = self.u8()?;
            it.mag_enhance = self.u8()?;
        }
        if v >= 11 {
            it.dye = self.u8()?;
        }
        if v >= 12 {
            it.potential_bonus = Some((self.u8()?, self.i16()?));
        }
        Ok(it)
    }
}

/// DEMIC section of a fresh inventory: pages 0, 100, 101, each
/// `u8 page, u8 engage_task1=255, u8 engage_task2=255, u8 chip_count=0`.
/// Written twice (DEMIC then Dominion DEMIC).
const FRESH_DEMIC: [u8; 13] = [3, 0, 255, 255, 0, 100, 255, 255, 0, 101, 255, 255, 0];

/// The blob of a fresh inventory holding `items`. Items are
/// written per container in `BLOB_ORDER`, keeping their order within a container.
pub fn encode_inventory(items: &[(ContainerType, Item)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&INVENTORY_VERSION.to_le_bytes());
    out.extend_from_slice(&(ContainerType::BLOB_ORDER.len() as i32).to_le_bytes());
    for c in ContainerType::BLOB_ORDER {
        let n = items.iter().filter(|(k, _)| *k == c).count();
        out.extend_from_slice(&(c as i32).to_le_bytes());
        out.extend_from_slice(&(n as i32).to_le_bytes());
        for (_, it) in items.iter().filter(|(k, _)| *k == c) {
            it.encode(&mut out);
        }
    }
    out.extend_from_slice(&FRESH_DEMIC);
    out.extend_from_slice(&FRESH_DEMIC);
    out
}

/// What [`add_items`] needs from the item's base type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddKind {
    Normal,
    /// Item type BULLET or ARROW.
    BulletArrow,
    /// Item type CARD or THROW.
    CardThrow,
}

/// Adds items in order to a fresh inventory (each item gets a new slot index), as character creation does.
/// Returns the items with their slot indexes, ready for `encode_inventory`.
///
/// Stackable bag items with the same id are NOT merged; that needs the item's stackable flag, to be added if a
/// start-item config ever lists one item twice in a bag.
pub fn add_items(
    adds: impl IntoIterator<Item = (ContainerType, Item)>,
    kind: impl Fn(u32) -> AddKind,
) -> Result<Vec<(ContainerType, Item)>> {
    use ContainerType::*;
    let mut out: Vec<(ContainerType, Item)> = Vec::new();
    let mut index = 1u32; // first slot index of a fresh inventory
    let mut golem_index = 300_000_001u32; // golem warehouse slot indexes start here
    for (c, mut item) in adds {
        let stackable_in_slot = match c {
            Body | LeftBag | RightBag | BackBag | GolemWarehouse => {
                item.stack = item.stack.min(MAX_STACK);
                let i = if c == GolemWarehouse {
                    &mut golem_index
                } else {
                    &mut index
                };
                item.slot = *i;
                *i += 1;
                out.push((c, item));
                continue;
            }
            _ if c.equip_slot().is_some() => kind(item.id) != AddKind::Normal, // ammo and card-type items may stack
            Head2 | HeadAcce2 | FaceAcce2 | Face2 | ChestAcce2 | UpperBody2 | LowerBody2
            | Back2 | RightHand2 | LeftHand2 | Shoes2 | Socks2 | Pet2 => {
                kind(item.id) == AddKind::BulletArrow
            } // in the second-set slots only bullets and arrows may stack
            _ => return Err(BlobError::Container(c)),
        };
        match out.iter_mut().find(|(k, _)| *k == c) {
            Option::None => {
                item.slot = index;
                index += 1;
                out.push((c, item));
            }
            Some(_) if !stackable_in_slot => {} // occupied slot that cannot stack: the new item is dropped
            // occupied ammo slot: same id stacks (u16 wraps), else replaced, slot not reassigned
            Some((_, old)) if old.id == item.id => old.stack = old.stack.wrapping_add(item.stack),
            Some((_, old)) => *old = item,
        }
    }
    Ok(out)
}

/// The 14 `S_CHAR_EQUIP` values (equip slots HEAD..EFFECT) of an inventory blob.
/// `hidden(item_id)` = base item type is PET_NEKOMATA / PARTNER / RIDE_PARTNER.
///
/// Reads the blob far enough to fill the equip slots:
/// expired rentals are skipped, the first item of a slot wins (a valid blob holds at most one per equip
/// container), and parsing stops after EFFECT, the last equip container in blob order.
pub fn equip_display(
    blob: &[u8],
    now_ticks_utc: i64,
    hidden: impl Fn(u32) -> bool,
) -> Result<[u32; 14]> {
    use ContainerType::*;
    if blob.starts_with(b"BZ") {
        return Err(BlobError::OldFormat);
    }
    if blob.len() > crate::persist::MAX_BLOB {
        return Err(BlobError::Invalid("blob larger than 16 MiB"));
    }
    let mut out = [0u32; 14];
    let mut set = [false; 14];
    let mut r = Reader { buf: blob, pos: 0 };
    if r.u16()? < 1 {
        return Ok(out);
    }
    let containers = r.i32()?;
    for _ in 0..containers {
        let raw = r.i32()?;
        let c = ContainerType::from_i32(raw);
        for _ in 0..r.i32()? {
            let it = r.item()?;
            // an item counts when it is not a rental or its rental time is still in the future
            if it.rental && rental_ticks_utc(it.rental_time) <= now_ticks_utc {
                continue;
            }
            match c {
                Some(c) => match c.equip_slot().map(|s| s as usize) {
                    Some(j) if !set[j] => {
                        set[j] = true;
                        // picture id when set; a hidden base type shows nothing, otherwise the item id
                        out[j] = match it.pict_id {
                            0 => it.id,
                            _ if hidden(it.id) => 0,
                            p => p,
                        };
                    }
                    Some(_) => {}
                    Option::None
                        if matches!(
                            c,
                            OtherWarehouse
                                | ExGun
                                | ExSword
                                | Warehouse
                                | FgWarehouse
                                | EtcWeapon
                                | None
                        ) =>
                    {
                        // an item in a non-inventory container ends the parse: the rest of the blob is ignored
                        return Ok(out);
                    }
                    Option::None => {}
                },
                // unknown container value: the parse ends the same way
                Option::None => return Ok(out),
            }
        }
        if raw == Effect as i32 {
            break;
        }
    }
    Ok(out)
}

/// Ticks to compare against UTC now. The stored value is a 64-bit binary timestamp whose low 62 bits hold the ticks;
/// local-kind values written by the server hold UTC ticks there.
/// UTC/unspecified-kind values are compared raw, so they are off by the server's UTC offset when they hold
/// local-time ticks; handle that if such blobs ever show up.
pub(super) fn rental_ticks_utc(binary: i64) -> i64 {
    binary & BINARY_TICKS_MASK
}

/// The blob of a fresh warehouse: 57 bytes.
pub fn encode_new_warehouse() -> Vec<u8> {
    let mut out = Vec::with_capacity(57);
    out.extend_from_slice(&INVENTORY_VERSION.to_le_bytes());
    out.extend_from_slice(&(WarehousePlace::FRESH_ORDER.len() as i32).to_le_bytes());
    for p in WarehousePlace::FRESH_ORDER {
        out.extend_from_slice(&[p as u8, 0, 0]); // u8 place, u16 item_count = 0
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ContainerType::*;

    fn le(v: &[(u64, usize)]) -> Vec<u8> {
        v.iter()
            .flat_map(|&(x, n)| x.to_le_bytes()[..n].to_vec())
            .collect()
    }

    /// Byte layout of new_item(0x0A, 100, 1), field by field:
    /// u16 ver 11 | u32 id | u16 dur | u16 stack | u8 identified=1 | 32 x i16 0 | u16 refine |
    /// u32 pict | u32 slot | u8 current_slot, u8 cards=0, u8 locked | u8 rental, i64 rental_time |
    /// 2 x bool | 12 x u16 | 13 x u32 (refine 10 + hit, mhit, partner) | string "" = 00 |
    /// 5 x u8 | u16 maxdur | 5 x u8 (4 enhance + dye)  => 188 bytes
    fn golden_item() -> Vec<u8> {
        let mut v = le(&[(11, 2), (0x0A, 4), (100, 2), (1, 2), (1, 1)]);
        v.extend([0u8; 64 + 2 + 4 + 4 + 3 + 1]);
        v.extend(DEFAULT_RENTAL_TIME.to_le_bytes());
        v.extend([0u8; 2 + 24 + 52 + 1 + 5]);
        v.extend(le(&[(100, 2)]));
        v.extend([0u8; 5]);
        v
    }

    #[test]
    fn empty_item_is_188_golden_bytes() {
        let mut out = Vec::new();
        new_item(0x0A, 100, 1).encode(&mut out);
        assert_eq!(out.len(), 188);
        assert_eq!(out, golden_item());
    }

    #[test]
    fn default_rental_time_is_2000_local() {
        let epoch = chrono::NaiveDate::from_ymd_opt(1, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let y2k = chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let ticks = (y2k - epoch).num_microseconds().unwrap() * 10;
        assert_eq!(DEFAULT_RENTAL_TIME, i64::MIN | ticks);
    }

    #[test]
    fn item_roundtrip_all_fields() {
        let mut it = new_item(7, 5, 3);
        it.stats = std::array::from_fn(|i| i as i16 - 16);
        it.cards = vec![1, 0xDEAD_BEEF];
        it.name = "ä".repeat(100); // 200 UTF-8 bytes -> varint C8 01
        it.refine_type[11] = 0xFFFF;
        it.refine_stats[9] = 9;
        it.rental = true;
        it.dye = 4;
        let mut out = Vec::new();
        it.encode(&mut out);
        let name_at = 175 + 8; // v1..v7 = 175 bytes, plus 2 cards
        assert_eq!(out[name_at..name_at + 2], [0xC8, 0x01]);
        assert_eq!(Item::decode(&out), Ok((it, out.len())));
    }

    #[test]
    fn potential_roll_roundtrips_as_v12_and_resets() {
        let mut it = new_item(7, 5, 1);
        it.stats[26] = 3;
        it.potential = true;
        it.potential_bonus = Some((26, -2));
        it.stats[26] -= 2;
        let mut out = Vec::new();
        it.encode(&mut out);
        assert_eq!(out[..2], [12, 0]);
        assert_eq!(out.len(), 188 + 3);
        assert_eq!(Item::decode(&out), Ok((it.clone(), out.len())));
        // released abilities lock the roll in
        let mut locked = it.clone();
        locked.release = true;
        assert!(!locked.reset_potential());
        assert!(it.reset_potential());
        assert_eq!((it.stats[26], it.potential, it.potential_bonus), (3, false, Option::None));
        assert!(!it.reset_potential());
        let mut out = Vec::new();
        it.encode(&mut out);
        assert_eq!(out[..2], [11, 0]);
        // a potential item from an older blob has no recorded roll and is not reset
        it.potential = true;
        assert!(!it.reset_potential());
    }

    #[test]
    fn decode_v1_keeps_defaults() {
        let v1: Vec<u8> = [&le(&[(1, 2)])[..], &golden_item()[2..85]].concat();
        let (it, n) = Item::decode(&v1).unwrap();
        assert_eq!(n, 85);
        assert_eq!(
            (it.id, it.durability, it.stack, it.identified),
            (0x0A, 100, 1, 1)
        );
        assert_eq!(
            (it.max_durability, it.rental_time),
            (0, DEFAULT_RENTAL_TIME)
        );
    }

    #[test]
    fn decode_rejects_bad_version_and_truncation() {
        assert_eq!(Item::decode(&[0, 0]), Err(BlobError::ItemVersion(0)));
        assert_eq!(Item::decode(&[13, 0]), Err(BlobError::ItemVersion(13)));
        assert_eq!(Item::decode(b"BZh9"), Err(BlobError::ItemVersion(0x5A42)));
        let g = golden_item();
        assert_eq!(Item::decode(&g[..187]), Err(BlobError::Truncated));
        // name length claims 0x7FFFFFFF bytes: rejected without allocating
        let mut bad = g[..175].to_vec();
        bad.extend([0xFF, 0xFF, 0xFF, 0xFF, 0x07]);
        assert_eq!(Item::decode(&bad), Err(BlobError::Truncated));
        // varint longer than 5 bytes
        let mut bad = g[..175].to_vec();
        bad.extend([0x80; 6]);
        assert_eq!(Item::decode(&bad), Err(BlobError::Truncated));
    }

    /// 2 + 4 + 39 x (i32 type, i32 0) + 2 x 13 DEMIC = 344. A fresh inventory always has the DEMIC pages.
    #[test]
    fn fresh_inventory_is_344_golden_bytes() {
        // `ContainerType` values in blob order (sorted by value as unsigned, so NONE = -1 is last),
        // written out by hand so the test does not trust BLOB_ORDER.
        let values: Vec<i32> = [0]
            .into_iter()
            .chain(2..=21)
            .chain([30, 31, 51])
            .chain(206..=219)
            .chain([-1])
            .collect();
        assert_eq!(values.len(), 39);
        let mut want = le(&[(6, 2), (39, 4)]);
        for v in values {
            want.extend(v.to_le_bytes());
            want.extend([0; 4]);
        }
        let demic = [
            3, 0, 0xFF, 0xFF, 0, 0x64, 0xFF, 0xFF, 0, 0x65, 0xFF, 0xFF, 0,
        ];
        want.extend(demic);
        want.extend(demic);
        let got = encode_inventory(&[]);
        assert_eq!(got.len(), 344);
        assert_eq!(got, want);
        assert_eq!(
            got[2 + 4 + 38 * 8..2 + 4 + 39 * 8],
            [0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]
        ); // NONE = -1 last
    }

    #[test]
    fn inventory_groups_items_by_container_order() {
        let items = [(UpperBody, new_item(2, 1, 1)), (Body, new_item(1, 1, 1))];
        let out = encode_inventory(&items);
        assert_eq!(out.len(), 344 + 2 * 188);
        // BODY is the 2nd container: offset 6 + 8, count 1, item id 1 right after
        assert_eq!(out[14..22], [2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(out[24..28], [1, 0, 0, 0]);
    }

    #[test]
    fn new_warehouse_is_57_golden_bytes() {
        let want = [
            6, 0, 17, 0, 0, 0, //
            0, 0, 0, 114, 0, 0, 100, 0, 0, 110, 0, 0, 115, 0, 0, 112, 0, 0, 113, 0, 0, 111, 0, 0,
            12, 0, 0, 116, 0, 0, 15, 0, 0, 118, 0, 0, 117, 0, 0, 13, 0, 0, 14, 0, 0, 31, 0, 0, 32,
            0, 0,
        ];
        assert_eq!(encode_new_warehouse(), want);
    }

    fn kind(id: u32) -> AddKind {
        match id {
            900 => AddKind::BulletArrow,
            800 => AddKind::CardThrow,
            _ => AddKind::Normal,
        }
    }

    #[test]
    fn add_items_assigns_slots_like_c_sharp() {
        let adds = [
            (Body, new_item(1, 0, 20000)),
            (UpperBody, new_item(2, 0, 1)),
            (UpperBody, new_item(3, 0, 1)), // occupied, not ammo: dropped
            (LeftHand, new_item(900, 0, 10)),
            (LeftHand, new_item(900, 0, 5)), // same ammo: stacks
            (RightHand, new_item(4, 0, 1)),
            (RightHand, new_item(800, 0, 1)), // card replaces, keeps its own slot (0)
            (Head2, new_item(5, 0, 1)),
            (Head2, new_item(800, 0, 1)), // parts accept only bullet/arrow: dropped
            (GolemWarehouse, new_item(6, 0, 1)),
            (BackBag, new_item(7, 0, 1)),
        ];
        let got = add_items(adds, kind).unwrap();
        let summary: Vec<_> = got
            .iter()
            .map(|(c, i)| (*c, i.id, i.stack, i.slot))
            .collect();
        assert_eq!(
            summary,
            [
                (Body, 1, 9999, 1),
                (UpperBody, 2, 1, 2),
                (LeftHand, 900, 15, 3),
                (RightHand, 800, 1, 0),
                (Head2, 5, 1, 5),
                (GolemWarehouse, 6, 1, 300_000_001),
                (BackBag, 7, 1, 6),
            ]
        );
        assert_eq!(
            add_items([(Warehouse, new_item(1, 0, 1))], kind),
            Err(BlobError::Container(Warehouse))
        );
    }

    #[test]
    fn equip_display_rules() {
        let mut pict = new_item(10, 0, 1);
        pict.pict_id = 77;
        let mut partner = new_item(11, 0, 1);
        partner.pict_id = 88;
        let mut partner_no_pict = new_item(11, 0, 1);
        partner_no_pict.pict_id = 0;
        let mut expired = new_item(12, 0, 1);
        expired.rental = true;
        expired.rental_time = BINARY_LOCAL | 1000;
        let mut alive = new_item(13, 0, 1);
        alive.rental = true;
        alive.rental_time = BINARY_LOCAL | 1001;
        let items = [
            (Body, new_item(1, 0, 1)),
            (Head, new_item(2, 0, 1)),
            (UpperBody, pict),
            (Pet, partner),
            (Back, partner_no_pict),
            (Shoes, expired),
            (Socks, alive),
            (Effect, new_item(14, 0, 1)),
            (Head2, new_item(15, 0, 1)),
        ];
        let blob = encode_inventory(&items);
        let got = equip_display(&blob, 1000, |id| id == 11).unwrap();
        let mut want = [0u32; 14];
        want[0] = 2; // HEAD
        want[5] = 77; // UPPER_BODY: picture id
        want[7] = 11; // BACK: partner with picture id 0 still shows the item id
        want[11] = 13; // SOCKS: rental still alive
        want[13] = 14; // EFFECT
        assert_eq!(got, want); // PET hidden, SHOES expired
    }

    #[test]
    fn equip_display_errors_and_abort() {
        assert_eq!(
            equip_display(b"BZh91AY", 0, |_| false),
            Err(BlobError::OldFormat)
        );
        let blob = encode_inventory(&[(Head, new_item(2, 0, 1))]);
        assert_eq!(
            equip_display(&blob[..100], 0, |_| false),
            Err(BlobError::Truncated)
        );
        // stops after EFFECT: garbage afterwards is never read
        let cut = 2 + 4 + 19 * 8 + 188;
        assert_eq!(equip_display(&blob[..cut], 0, |_| false).unwrap()[0], 2);
        // a non-empty OTHER_WAREHOUSE (first container) aborts the parse
        let mut bad = encode_inventory(&[(Head, new_item(2, 0, 1))]);
        bad[10] = 1;
        let mut it = Vec::new();
        new_item(9, 0, 1).encode(&mut it);
        bad.splice(14..14, it);
        assert_eq!(equip_display(&bad, 0, |_| false), Ok([0; 14]));
        // inventory version 0: nothing is read
        assert_eq!(equip_display(&[0, 0], 0, |_| false), Ok([0; 14]));
        // hostile counts: i32::MAX containers / items with no data behind them
        let huge = [&le(&[(6, 2)])[..], &i32::MAX.to_le_bytes()].concat();
        assert_eq!(
            equip_display(&huge, 0, |_| false),
            Err(BlobError::Truncated)
        );
        let huge = [&le(&[(6, 2), (1, 4), (6, 4)])[..], &i32::MAX.to_le_bytes()].concat();
        assert_eq!(
            equip_display(&huge, 0, |_| false),
            Err(BlobError::Truncated)
        );
        // negative item count = no items
        let neg = [&le(&[(6, 2), (1, 4), (6, 4)])[..], &(-5i32).to_le_bytes()].concat();
        assert_eq!(equip_display(&neg, 0, |_| false), Ok([0; 14]));
    }
}
