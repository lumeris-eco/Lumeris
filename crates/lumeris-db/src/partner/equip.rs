//! Partner equipment from `partner_equip.csv`.

use super::{num, s_rows};
use crate::data::{Dup, LoadStat, Table};
use crate::item::{ItemDb, ItemStatPatch};

/// Partner equipment slot: wire and DB value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PartnerEquipSlot {
    Weapon = 0,
    Costume = 1,
}

/// One partner equipment row (the fields something reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerEquip {
    pub item_id: u32,
    pub partner_rank: u8,
    pub system_id: u8,
    // not kept: elements and abnormal status; the stat fields go to `ItemData` through an `ItemStatPatch`
}

/// Rows as in `s_rows` with the `"" / "null" -> "0"` pass. Returns the equip table and one `ItemData` override per
/// accepted row.
///
/// The stat columns follow the file header, which includes two `%` columns: mdef/hit/avoid/crit sit after them and
/// rank/system are cols 38/40.
/// An unknown item id rejects the row, so the dummy item 10000000 is never patched.
/// A failing or duplicate row changes no `ItemData`: patches are built only for kept rows.
pub fn parse_equip(
    file: &str,
    text: &str,
    items: &ItemDb,
) -> ((Table<u32, PartnerEquip>, Vec<ItemStatPatch>), LoadStat) {
    let mut t = Table::default();
    let mut patches = Vec::new();
    let mut st = s_rows(file, text, true, |p| {
        let (eq, patch) = equip_row(p, items)?;
        let new = t.insert(eq.item_id, eq, Dup::FirstWins);
        if new {
            patches.push(patch);
        }
        Ok(new)
    });
    st.keys = t.len() as u32;
    ((t, patches), st)
}

fn equip_row(p: &[&str], items: &ItemDb) -> Result<(PartnerEquip, ItemStatPatch), String> {
    let item_id: u32 = num(p, 0)?;
    if items.get(item_id).is_none() {
        return Err(format!("item {item_id} does not exist"));
    }
    // Every numeric column is validated with its type; a row is accepted only when all of them parse.
    for i in (2..=16).chain(19..=21).chain(27..=35) {
        num::<i16>(p, i)?;
    }
    for i in 20..=26 {
        num::<i32>(p, i)?;
    }
    let s = |i| num::<i16>(p, i);
    let patch = ItemStatPatch {
        item_id,
        hp: s(2)?,
        mp: s(3)?,
        sp: s(4)?,
        atk: s(5)?,
        matk: s(6)?,
        def: s(7)?,
        mdef: s(9)?,
        hit_melee: s(11)?,
        hit_ranged: s(12)?,
        hit_magic: s(13)?,
        avoid_melee: s(14)?,
        avoid_ranged: s(15)?,
        avoid_magic: s(16)?,
        // validated as i32 above; every shipped value fits the i16 `ItemData` field
        hit_critical: s(17)?,
        avoid_critical: s(18)?,
        hp_recover: s(19)?,
        mp_recover: s(20)?,
        sp_recover: s(21)?,
    };
    num::<u8>(p, 36)?;
    let eq = PartnerEquip { item_id, partner_rank: num(p, 38)?, system_id: num(p, 40)? };
    Ok((eq, patch))
}
