//! Marionette transformations from `DB/marionette.csv`.

use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};
use crate::partner::{col, num, run, s_rows};

/// Gathering kind: the index into [`Marionette::gather`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GatherType {
    Plant = 0,
    Mineral = 1,
    Food = 2,
    Magic = 3,
    Treasurebox = 4,
    Excavation = 5,
    Any = 6,
    Strange = 7,
}

/// One marionette row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marionette {
    pub id: u32,
    pub pict_id: u32,
    /// seconds
    pub duration: i32,
    /// seconds
    pub delay: i32,
    pub str: i16,
    pub mag: i16,
    pub vit: i16,
    pub dex: i16,
    pub agi: i16,
    pub intel: i16,
    pub hp: i16,
    pub sp: i16,
    pub mp: i16,
    pub min_atk1: i16,
    pub max_atk1: i16,
    pub min_atk2: i16,
    pub max_atk2: i16,
    pub min_atk3: i16,
    pub max_atk3: i16,
    pub min_matk: i16,
    pub max_matk: i16,
    pub def_add: i16,
    pub def: i16,
    pub mdef_add: i16,
    pub mdef: i16,
    pub hp_recover: i16,
    pub mp_recover: i16,
    pub skills: Vec<u16>,
    /// indexed by [`GatherType`]
    pub gather: [bool; 8],
    // not kept (nothing reads them): name, mob type, move_speed, hit_*/avoid_*, hit_cri, avoid_cri, aspd, cspd
}

impl Marionette {
    pub fn can_gather(&self, g: GatherType) -> bool {
        self.gather[g as usize]
    }
}

#[derive(Debug, Default)]
pub struct MarionetteDb {
    pub items: Table<u32, Marionette>,
}

impl MarionetteDb {
    /// The marionette `id`; `None` when unknown.
    pub fn get(&self, id: u32) -> Option<&Marionette> {
        self.items.get(&id)
    }
}

/// Loads `DB/marionette.csv`.
pub fn load(cx: &mut LoadCx) -> Result<MarionetteDb, LoadError> {
    Ok(MarionetteDb { items: run(cx, "DB/marionette.csv", parse_marionettes)? })
}

/// Rows as in `s_rows` with the `"" / "null" -> "0"` pass; a duplicate id is logged and the first kept.
pub fn parse_marionettes(file: &str, text: &str) -> (Table<u32, Marionette>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, true, |p| {
        let m = row(p)?;
        Ok(t.insert(m.id, m, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

fn row(p: &[&str]) -> Result<Marionette, String> {
    let s = |i| num::<i16>(p, i);
    col(p, 1)?;
    // Column 3 (the mob type name) is only checked to be non-empty; nothing reads the type, so it is not run
    // through `MobType::parse`. Every shipped row has a valid name.
    if col(p, 3)?.trim().is_empty() {
        return Err("column 3: empty MobType".into());
    }
    for i in (35..=35).chain(48..=55).chain(58..=59) {
        s(i)?; // unused columns, still validated as numbers
    }
    let mut m = Marionette {
        id: num(p, 0)?,
        pict_id: num(p, 2)?,
        duration: num(p, 4)?,
        delay: num(p, 5)?,
        str: s(24)?,
        mag: s(25)?,
        vit: s(26)?,
        dex: s(27)?,
        agi: s(28)?,
        intel: s(29)?,
        hp: s(32)?,
        sp: s(33)?,
        mp: s(34)?,
        min_atk1: s(36)?,
        max_atk1: s(37)?,
        min_atk2: s(38)?,
        max_atk2: s(39)?,
        min_atk3: s(40)?,
        max_atk3: s(41)?,
        min_matk: s(42)?,
        max_matk: s(43)?,
        def_add: s(44)?,
        def: s(45)?,
        mdef_add: s(46)?,
        mdef: s(47)?,
        hp_recover: s(56)?,
        mp_recover: s(57)?,
        ..Default::default()
    };
    for i in 77..=82 {
        if col(p, i)? != "0" {
            m.skills.push(num(p, i)?);
        }
    }
    for (i, g) in m.gather.iter_mut().enumerate() {
        *g = col(p, 83 + i)? == "1";
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_row_is_an_error() {
        let (t, st) = parse_marionettes("x", "1,A,1,HUMAN,1,1\n");
        assert_eq!((t.len(), st.errors), (0, 1));
    }
}
