//! `PartnerData` from `partner_basestat.csv`, `partner_info.csv` and `partner_base_rank.csv`.

use std::collections::HashMap;
use std::sync::Arc;

use super::{col, enum_name, float, num, s_rows, try_num};
use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};
use crate::global::AttackType;

macro_rules! partner_types {
    ($($v:ident),* $(,)?) => {
        /// Partner type; values follow the declaration order and never leave the server.
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #[repr(u8)]
        pub enum PartnerType { #[default] $($v),* }
        impl PartnerType {
            pub const ALL: &[PartnerType] = &[$(Self::$v),*];
            pub const NAMES: &[&str] = &[$(stringify!($v)),*];
        }
    };
}

#[rustfmt::skip]
partner_types!(
    ANIMAL_RIDE_NOPITEM, ANIMAL_NOPITEM, BIRD_NOPITEM, MAGIC_CREATURE_NOPITEM, INSECT_NOPITEM, WATER_ANIMAL_NOPITEM,
    UNDEAD_NOPITEM, MACHINE_NOPITEM, ELEMENT_NOPITEM, ROCK_NOPITEM, PLANT_NOPITEM, HUMAN_NOPITEM, UNDEAD_RIDE, ANIMAL,
    ANIMAL_RIDE, ANIMAL_RIDE_BREEDER, BIRD, BIRD_RIDE, ELEMENT, ELEMENT_RIDE, HUMAN, HUMAN_RIDE, INSECT, INSECT_RIDE,
    MACHINE, MACHINE_RIDE, MAGIC_CREATURE, MAGIC_CREATURE_RIDE, PLANT, PLANT_RIDE, WATER_ANIMAL, WATER_ANIMAL_RIDE,
);

impl PartnerType {
    /// A declared name only (no numbers, no comma lists).
    pub fn parse(s: &str) -> Option<Self> {
        Some(Self::ALL[enum_name(s, Self::NAMES)?])
    }
}

/// Attack type names by value (the shared `AttackType` in `global.rs` has no name table).
const ATTACK_TYPE_NAMES: &[&str] = &["BLOW", "SLASH", "STAB"];

pub(crate) fn parse_attack_type(s: &str) -> Option<AttackType> {
    AttackType::from_u8(u8::try_from(enum_name(s, ATTACK_TYPE_NAMES)?).ok()?)
}

/// One of the four stat blocks of a partner (Lv1, Lv110, and both again after rebirth).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatBlock {
    pub hp: u32,
    pub mp: u32,
    pub sp: u32,
    pub hp_rec: u32,
    pub mp_rec: u32,
    pub sp_rec: u32,
    pub atk_min: u16,
    pub atk_max: u16,
    pub matk_min: u16,
    pub matk_max: u16,
    pub def: u16,
    pub def_add: u16,
    pub mdef: u16,
    pub mdef_add: u16,
    pub hit_melee: u16,
    pub hit_ranged: u16,
    pub hit_magic: u16,
    pub hit_critical: u16,
    /// The four `avoid_*` are never set from `partner_info.csv`: default 0.
    pub avoid_melee: u16,
    pub avoid_ranged: u16,
    pub avoid_magic: u16,
    pub avoid_critical: u16,
    pub aspd: i16,
    pub cspd: i16,
}

impl StatBlock {
    /// The built-in defaults of a partner without a `partner_basestat.csv` row.
    const fn with(hp: u32, mp: u32, sp: u32) -> Self {
        Self {
            hp,
            mp,
            sp,
            hp_rec: 0,
            mp_rec: 0,
            sp_rec: 0,
            atk_min: 1,
            atk_max: 1,
            matk_min: 1,
            matk_max: 1,
            def: 1,
            def_add: 1,
            mdef: 1,
            mdef_add: 1,
            hit_melee: 1,
            hit_ranged: 1,
            hit_magic: 1,
            hit_critical: 1,
            avoid_melee: 0,
            avoid_ranged: 0,
            avoid_magic: 0,
            avoid_critical: 0,
            aspd: 1,
            cspd: 1,
        }
    }

    /// Applies one level's 20 `partner_basestat.csv` values (`v`) to this block, clamped to each field's range.
    fn apply_wiki(&mut self, v: &[i32; 20]) {
        let u = |x: i32| x.max(0) as u32;
        let s = |x: i32| x.clamp(0, 65535) as u16;
        let ss = |x: i32| x.clamp(-32768, 32767) as i16;
        self.hp = u(v[0]);
        self.mp = u(v[1]);
        self.sp = u(v[2]);
        self.atk_min = s(v[3]);
        self.atk_max = s(v[4]);
        self.matk_min = s(v[5]);
        self.matk_max = s(v[6]);
        self.hit_melee = s(v[7]);
        self.hit_ranged = s(v[8]);
        self.def_add = s(v[9]);
        self.def = s(v[10]);
        self.mdef_add = s(v[11]);
        self.mdef = s(v[12]);
        self.avoid_melee = s(v[13]);
        self.avoid_ranged = s(v[14]);
        self.aspd = ss(v[15]);
        self.cspd = ss(v[16]);
        self.hp_rec = u(v[17]);
        self.mp_rec = u(v[18]);
        self.sp_rec = u(v[19]);
    }
}

/// One partner row.
#[derive(Debug, Clone, PartialEq)]
pub struct PartnerData {
    pub id: u32,
    pub name: String,
    pub pictid: u32,
    pub partner_type: PartnerType,
    pub partner_system_id: u16,
    pub speed: u16,
    pub attack_type: AttackType,
    pub range: f32,
    /// from `partner_base_rank.csv` (empty today)
    pub base_rank: u32,
    /// Lv1 (`*_in`)
    pub init: StatBlock,
    /// Lv110 (`*_fn`)
    pub fin: StatBlock,
    pub init_re: StatBlock,
    pub fin_re: StatBlock,
    pub has_wiki_stats: bool,
    pub born_skills: Vec<u32>,
    /// act-cube unique ids
    pub born_cubes: Vec<u32>,
    // not kept (nothing reads them): partner size, motion set number, partner type id, fly, isrange, level_in,
    // elements, abnormal status, AI mode
}

/// `partner_basestat.csv` rows: id -> 20 Lv1 values then 20 Lv110 values. Used only while building partners.
pub type BaseStats = HashMap<u32, [[i32; 20]; 2]>;

/// `partner_basestat.csv`: no normalisation, every bad row skipped, first id wins.
pub fn parse_basestat(file: &str, text: &str) -> (BaseStats, LoadStat) {
    let mut m = BaseStats::new();
    let mut st = s_rows(file, text, false, |p| {
        if p.len() < 41 {
            return Err(format!("{} fields, need 41", p.len()));
        }
        let id: u32 = num(p, 0)?;
        let mut v = [[0i32; 20]; 2];
        for (i, x) in v.iter_mut().flatten().enumerate() {
            *x = num(p, 1 + i)?;
        }
        if m.contains_key(&id) {
            return Ok(false);
        }
        m.insert(id, v);
        Ok(true)
    });
    st.keys = m.len() as u32;
    (m, st)
}

/// Splits a `partnertype` cell into `(type, typeid)`: a trailing `_<number>` is the type id; when the rest is not a
/// type name, the text is cut back to its last `_` and tried once more; otherwise `(ANIMAL, 0)`.
pub fn parse_partner_type(s: &str) -> (PartnerType, u16) {
    fn split(s: &str) -> Option<(PartnerType, u16)> {
        let (head, id) = match s.rsplit_once('_') {
            Some((h, last)) => match parse_int(last) {
                Some(id) => (h, id),
                None => (s, 0),
            },
            None => match parse_int(s) {
                Some(id) => ("", id),
                None => (s, 0),
            },
        };
        Some((PartnerType::parse(head)?, id))
    }
    split(s)
        .or_else(|| {
            // strip back to the last '_' and drop it
            let cut = s.rfind('_').map_or("", |i| &s[..i]);
            split(cut)
        })
        .unwrap_or((PartnerType::ANIMAL, 0))
}

/// `partner_info.csv`: rows as in `s_rows` with the `"" / "null" -> "0"` pass, first id wins.
pub fn parse_partner_info(file: &str, text: &str, base: &BaseStats) -> (Table<u32, Arc<PartnerData>>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, true, |p| {
        let row = partner_row(p, base)?;
        Ok(t.insert(row.id, Arc::new(row), Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

fn partner_row(p: &[&str], base: &BaseStats) -> Result<PartnerData, String> {
    let id = num(p, 0)?;
    let name = col(p, 1)?.to_owned();
    let pictid = num(p, 2)?;
    float(p, 3)?; // partner size: validated, not kept
    num::<u16>(p, 4)?; // motion set number: validated, not kept
    let (partner_type, _) = parse_partner_type(col(p, 6)?);
    let partner_system_id = num(p, 7)?;
    col(p, 8)?; // fly: any text is a valid flag, only presence is checked
    let speed = num(p, 9)?;
    let at = col(p, 10)?;
    let attack_type = parse_attack_type(at).ok_or_else(|| format!("column 10: bad attack type {at:?}"))?;
    col(p, 11)?; // isrange
    let range = float(p, 12)?;
    let mut d = PartnerData {
        id,
        name,
        pictid,
        partner_type,
        partner_system_id,
        speed,
        attack_type,
        range,
        base_rank: 0,
        init: StatBlock::with(100, 80, 80),
        fin: StatBlock::with(1000, 80, 80),
        init_re: StatBlock::with(100, 100, 100),
        fin_re: StatBlock::with(500, 0, 0),
        has_wiki_stats: false,
        born_skills: Vec::new(),
        born_cubes: Vec::new(),
    };
    if let Some([lv1, lv110]) = base.get(&id) {
        d.init.apply_wiki(lv1);
        d.init_re.apply_wiki(lv1);
        d.fin.apply_wiki(lv110);
        d.fin_re.apply_wiki(lv110);
        d.has_wiki_stats = true;
    }
    let ids = |r: std::ops::RangeInclusive<usize>| r.filter_map(|i| try_num::<u32>(p, i)).filter(|&v| v > 0);
    d.born_skills = ids(17..=24).collect();
    d.born_cubes = ids(25..=39).collect();
    Ok(d)
}

/// `partner_base_rank.csv`: no normalisation, later rows overwrite. No per-rank partner lists are built: nothing
/// reads them.
pub fn apply_base_rank(file: &str, text: &str, partners: &mut Table<u32, Arc<PartnerData>>) -> LoadStat {
    let mut st = s_rows(file, text, false, |p| {
        let id: u32 = num(p, 0)?;
        let rank: u8 = num(p, 1)?;
        let d = partners.get_mut(&id).ok_or_else(|| format!("Partner ID {id} does not exist"))?;
        Arc::make_mut(d).base_rank = rank.into();
        Ok(true)
    });
    st.keys = st.rows - st.errors;
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_type_strings() {
        assert_eq!(parse_partner_type("MACHINE_RIDE_ROBOT_4"), (PartnerType::ANIMAL, 0));
        assert_eq!(parse_partner_type("ANIMAL_RIDE_4"), (PartnerType::ANIMAL_RIDE, 4));
        assert_eq!(parse_partner_type("HUMAN_NOPITEM"), (PartnerType::HUMAN_NOPITEM, 0));
        assert_eq!(parse_partner_type("PLANT_139"), (PartnerType::PLANT, 139));
        // the retry: "BIRD_x" fails, cut back to "BIRD"
        assert_eq!(parse_partner_type("BIRD_x"), (PartnerType::BIRD, 0));
        assert_eq!(parse_partner_type(""), (PartnerType::ANIMAL, 0));
        // numeric and comma-combined forms are not names
        assert_eq!(PartnerType::parse("13"), None);
        assert_eq!(PartnerType::parse("BIRD,ANIMAL"), None);
        assert_eq!(parse_attack_type("1"), None);
        assert_eq!(PartnerType::WATER_ANIMAL_RIDE as u8, 31);
    }

    /// A partner without a base-stat row keeps the built-in defaults.
    #[test]
    fn default_only_partner() {
        let (t, st) = parse_partner_info("x", "1,X,1,1,0,0,HUMAN_5,3,0,400,BLOW,0,1.5,\n", &BaseStats::new());
        assert_eq!((st.rows, st.keys, st.errors), (1, 1, 0));
        let d = t.get(&1).unwrap();
        assert!(!d.has_wiki_stats);
        assert_eq!((d.init.hp, d.init.mp, d.init_re.mp), (100, 80, 100));
        assert_eq!((d.fin.hp, d.fin_re.hp, d.fin_re.mp), (1000, 500, 0));
        assert_eq!((d.init.atk_min, d.fin_re.aspd, d.init.hit_magic), (1, 1, 1));
        assert_eq!((d.init.avoid_melee, d.fin_re.avoid_critical), (0, 0));
        assert_eq!(d.range, 1.5);
        assert_eq!(d.partner_type, PartnerType::HUMAN);
        assert_eq!(d.attack_type, AttackType::Blow);
    }

    #[test]
    fn wiki_conversions_clamp() {
        let mut b = StatBlock::with(0, 0, 0);
        let mut v = [0; 20];
        v[0] = -5;
        v[3] = 70000;
        v[15] = -40000;
        b.apply_wiki(&v);
        assert_eq!((b.hp, b.atk_min, b.aspd), (0, 65535, -32768));
    }
}
