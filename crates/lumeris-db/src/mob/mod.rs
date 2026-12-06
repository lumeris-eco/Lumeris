//! Mob tables: mobs, pets, pet limits, drop groups and mob AI.

mod actor;
pub mod ai;
pub mod data;
pub mod drop;
pub mod mob_type;
pub mod pet;
pub mod spawn;

use std::sync::Arc;

use crate::data::num::{enum_parse, parse_f32, parse_int};
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};
use crate::global::{AttackType, Element};
use crate::item::ItemTables;
use crate::treasure::TreasureDb;

pub use ai::{AiMode, AiModeDb};
pub use data::{MobData, race_of};
pub use drop::DropData;
pub use mob_type::MobType;

use drop::{DropGroups, drop_rate};

/// Mobs (`monster.csv`), pets (`pet.csv` + `partner_info.csv`) and pet limits (`pet_limit.csv`).
#[derive(Debug, Default, Clone)]
pub struct MobDb {
    mobs: Table<u32, Arc<MobData>>,
    pets: Table<u32, Arc<MobData>>,
    pet_limits: Table<u32, Arc<MobData>>,
}

/// Fallback key of [`MobDb::pet_limit`].
pub const DEFAULT_PET_LIMIT: u32 = 10010003;

impl MobDb {
    /// The mob row `id`; `None` for an unknown id.
    pub fn mob(&self, id: u32) -> Option<&Arc<MobData>> {
        self.mobs.get(&id)
    }

    pub fn contains(&self, id: u32) -> bool {
        self.mobs.contains_key(&id)
    }

    /// Mobs in file order (a lookup by name picks the first matching row of `monster.csv`).
    pub fn mobs(&self) -> impl Iterator<Item = &Arc<MobData>> {
        self.mobs.iter()
    }

    /// The pet row `id`.
    pub fn pet(&self, id: u32) -> Option<&Arc<MobData>> {
        self.pets.get(&id)
    }

    /// The limit row of `id`, else that of 10010003; `None` when that is missing too.
    pub fn pet_limit(&self, id: u32) -> Option<&Arc<MobData>> {
        self.pet_limits.get(&id).or_else(|| self.pet_limits.get(&DEFAULT_PET_LIMIT))
    }
}

/// A line split on `,` with `""` and `"null"` (any case) replaced by `"0"` (every mob and drop-group loader).
fn fields(line: &str) -> Vec<&str> {
    line.split(',').map(|f| if f.is_empty() || f.eq_ignore_ascii_case("null") { "0" } else { f }).collect()
}

fn col<'a>(p: &[&'a str], i: usize) -> Result<&'a str, String> {
    p.get(i).copied().ok_or_else(|| format!("column {i} missing"))
}

/// Column `i` parsed as an integer.
fn num<T: TryFrom<i128>>(p: &[&str], i: usize) -> Result<T, String> {
    let s = col(p, i)?;
    parse_int(s).ok_or_else(|| format!("column {i}: bad number {s:?}"))
}

fn float(p: &[&str], i: usize) -> Result<f32, String> {
    let s = col(p, i)?;
    parse_f32(s).ok_or_else(|| format!("column {i}: bad float {s:?}"))
}

/// An attack type by name or number; an out-of-range number is refused (no shipped row has one).
fn attack_type(s: &str) -> Option<AttackType> {
    u8::try_from(enum_parse(s, &["BLOW", "SLASH", "STAB"])?).ok().and_then(AttackType::from_u8)
}

fn attack_col(p: &[&str], i: usize) -> Result<AttackType, String> {
    let s = col(p, i)?;
    attack_type(s).ok_or_else(|| format!("column {i}: bad attack type {s:?}"))
}

/// One `monster.csv` row. `Err` drops the row.
fn parse_mob_row(p: &[&str], groups: &DropGroups, has_group: &dyn Fn(&str) -> bool) -> Result<MobData, String> {
    let mut m = MobData { id: num(p, 0)?, name: col(p, 1)?.to_owned(), pictid: num(p, 2)?, ..MobData::default() };
    let ty = col(p, 3)?;
    m.mob_type = MobType::parse(&ty.replace(' ', "_")).ok_or_else(|| format!("unknown mob type {ty:?}"))?;
    m.race = race_of(ty);
    float(p, 4)?; // mob size: unused, but a bad value drops the row
    m.fly = col(p, 7)? == "1";
    m.undead = col(p, 8)? == "1";
    m.boss = ty.contains("BOSS");
    m.level = num(p, 10)?;
    m.str = num(p, 11)?;
    m.mag = num(p, 12)?;
    m.vit = num(p, 13)?;
    m.dex = num(p, 14)?;
    m.agi = num(p, 15)?;
    m.intel = num(p, 16)?;
    m.hp = num(p, 19)?;
    m.mp = num(p, 20)?;
    m.sp = num(p, 21)?;
    m.speed = num(p, 22)?;
    m.atk_min = num(p, 23)?;
    m.atk_max = num(p, 24)?;
    m.attack_type = attack_col(p, 25)?;
    m.matk_min = num(p, 26)?;
    m.matk_max = num(p, 27)?;
    m.def_add = num(p, 28)?;
    m.def = num(p, 29)?;
    m.mdef_add = num(p, 30)?;
    m.mdef = num(p, 31)?;
    float(p, 32)?; // physical and magic reduce: unused, still validated
    float(p, 33)?;
    m.hit_melee = num(p, 34)?;
    m.hit_ranged = num(p, 35)?;
    m.hit_magic = num(p, 36)?;
    m.avoid_melee = num(p, 37)?;
    m.avoid_ranged = num(p, 38)?;
    m.avoid_magic = num(p, 39)?;
    m.cri = num(p, 40)?;
    m.criavd = num(p, 41)?;
    m.resilience = i32::from(num::<i16>(p, 42)?);
    m.aspd = num(p, 44)?;
    m.cspd = num(p, 45)?;
    m.range = float(p, 46)?;
    for (i, &e) in Element::ALL.iter().enumerate() {
        m.elements[e] = num(p, 47 + i)?;
    }
    for i in 0..9 {
        m.abnormal_status.0[i] = num(p, 54 + i)?;
    }
    m.base_exp = num(p, 108)?;
    m.job_exp = num(p, 109)?;
    let rates = drop_rate(groups, num(p, 112)?);
    for i in 0..7 {
        // a bad slot is skipped and the row kept
        match drop_slot(p.get(113 + i).copied(), rates.get(i).copied(), has_group) {
            Ok(Some((d, true))) if i >= 5 => m.drop_items_special.push(d),
            Ok(Some((d, _))) => m.drop_items.push(d),
            Ok(None) => {}
            Err(e) => tracing::debug!("mob {}: drop slot {i}: {e}", m.id),
        }
    }
    if let Some(id) = p.get(120).and_then(|s| parse_int::<u32>(s)).filter(|&id| id > 0) {
        // intentional: column 121 (the stamp's own rate) is ignored; the rate is group column 8, and a bad group
        // rate drops the whole row, unlike a bad drop slot.
        let r = rates.get(7).ok_or("drop group has no stamp rate")?;
        let rate = parse_int(r).ok_or_else(|| format!("bad stamp rate {r:?}"))?;
        m.stamp_drop = Some(DropData { item_id: id, rate, ..DropData::default() });
    }
    m.guide_flag = p.get(122).and_then(|s| parse_int(s)).unwrap_or(0);
    m.guide_id = p.get(123).and_then(|s| parse_int(s)).unwrap_or(0);
    Ok(m)
}

/// One drop cell. `Some((drop, placeholder))`; `None` = skipped with a warning.
fn drop_slot(
    cell: Option<&str>,
    rate: Option<&str>,
    has_group: &dyn Fn(&str) -> bool,
) -> Result<Option<(DropData, bool)>, String> {
    let args = cell.ok_or("column missing")?;
    let parse_rate = || rate.and_then(parse_int::<i32>).ok_or_else(|| format!("bad rate {rate:?}"));
    if args == "0" {
        let d = DropData { item_id: 10000000, party: true, rate: parse_rate()?, ..DropData::default() };
        return Ok(Some((d, true)));
    }
    let public = args.starts_with("E_");
    let party = args.starts_with("P_");
    let mut rest = args;
    if public {
        rest = &rest[2..];
    }
    if party {
        rest = &rest[2..];
    }
    let mut d = DropData { public, party, ..DropData::default() };
    match parse_int::<u32>(rest) {
        Some(id) => d.item_id = id,
        None => {
            if !has_group(rest) {
                tracing::warn!("Can't find Drop Group: {rest}");
                return Ok(None);
            }
            d.treasure_group = Some(rest.to_owned());
        }
    }
    d.rate = parse_rate()?;
    if d.item_id == 0 && d.treasure_group.as_deref() == Some("") {
        return Ok(None);
    }
    Ok(Some((d, false)))
}

/// `monster.csv`: lines as in `s_lines`, first id wins.
pub fn parse_monsters(
    text: &str,
    file: &str,
    groups: &DropGroups,
    has_group: &dyn Fn(&str) -> bool,
) -> (Table<u32, Arc<MobData>>, LoadStat) {
    let mut t = Table::default();
    let mut st = LoadStat { file: file.to_owned(), ..LoadStat::default() };
    for (n, line) in crate::data::csv::s_lines(text, false) {
        st.rows += 1;
        match parse_mob_row(&fields(line), groups, has_group) {
            Ok(m) => insert(&mut t, m, file, n, &mut st),
            Err(e) => {
                tracing::error!("{file}:{n}: {e}");
                st.errors += 1;
            }
        }
    }
    (t, st)
}

/// Insert with the mob-table rule: a duplicate id is logged and dropped (first wins).
fn insert(t: &mut Table<u32, Arc<MobData>>, m: MobData, file: &str, n: u32, st: &mut LoadStat) {
    let id = m.id;
    if t.insert(id, Arc::new(m), Dup::FirstWins) {
        st.keys += 1;
    } else {
        tracing::error!("{file}:{n}: id {id} exists, row skipped");
        st.dups += 1;
    }
}

/// Loads monsterdrop, monster, pet, partner_info as pets, pet_limit.
pub fn load(cx: &mut LoadCx, _items: &ItemTables, treasure: &TreasureDb) -> Result<MobDb, LoadError> {
    let (groups, st) = drop::parse_drop_groups(&cx.read_text("DB/monsterdrop.csv")?, "DB/monsterdrop.csv");
    cx.report.push(st);
    let has_group = |g: &str| treasure.get(g).is_some();
    let (mobs, st) = parse_monsters(&cx.read_text("DB/monster.csv")?, "DB/monster.csv", &groups, &has_group);
    cx.report.push(st);
    let mut pets = Table::default();
    let st = pet::parse_pets(&cx.read_text("DB/pet.csv")?, "DB/pet.csv", &mut pets);
    cx.report.push(st);
    let st = pet::parse_partner_pets(&cx.read_text("DB/partner_info.csv")?, "DB/partner_info.csv", &mut pets);
    cx.report.push(st);
    let (pet_limits, st) = pet::parse_pet_limits(&cx.read_text("DB/pet_limit.csv")?, "DB/pet_limit.csv");
    cx.report.push(st);
    Ok(MobDb { mobs, pets, pet_limits })
}

/// Loads `MobAI.xml` (gb2312), then `TTMobAI/**`, then `AnMobAI/**`; the last definition wins.
pub fn load_mob_ai(cx: &mut LoadCx) -> Result<AiModeDb, LoadError> {
    let mut db = AiModeDb::default();
    ai::load_files(cx, &mut db, "DB/MobAI.xml", &["DB/MobAI.xml".to_owned()]);
    for dir in ["DB/TTMobAI", "DB/AnMobAI"] {
        let files = cx.search(dir, "*.xml", true)?;
        ai::load_files(cx, &mut db, dir, &files);
    }
    Ok(db)
}

/// Loads the AI `files` (used for `DB/PartnerAI/**`).
pub fn load_ai_files(cx: &mut LoadCx, files: &[String]) -> Result<AiModeDb, LoadError> {
    let mut db = AiModeDb::default();
    ai::load_files(cx, &mut db, "DB/PartnerAI", files);
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_type_names() {
        assert_eq!(MobType::NAMES.len(), 658);
        assert_eq!(MobType::parse("MACHINE_BOSS_BSEARCH ".replace(' ', "_").as_str()).map(|t| t as u16), Some(202));
        assert_eq!(MobType::parse("PLANT"), Some(MobType::PLANT));
        assert_eq!(MobType::parse("0"), Some(MobType::CC_BOSS));
        assert_eq!(MobType::parse("658"), None);
        assert_eq!(MobType::MACHINE_SKILL_BOSS_SKILL.name(), "MACHINE_SKILL_BOSS_SKILL");
    }

    /// Race from mob type names.
    #[test]
    fn race_helper() {
        assert_eq!(race_of("WATER_ANIMAL_BOSS"), crate::global::Race::WATER_ANIMAL);
        assert_eq!(race_of("CC_BOSS"), crate::global::Race::NONE);
        assert_eq!(race_of("LANT_MATERIAL_SKILL"), crate::global::Race::NONE);
        assert_eq!(race_of("ANIMAL_RIDE"), crate::global::Race::ANIMAL);
    }

    fn row(cells: &[(usize, &str)]) -> String {
        let mut v = vec![""; 126];
        v[0] = "1";
        v[3] = "PLANT";
        for &(i, s) in cells {
            v[i] = s;
        }
        v.join(",")
    }

    #[test]
    fn drop_slots_and_stamp() {
        let (groups, _) = drop::parse_drop_groups("3,5000,4000,1000,100,2000,10,1,7,x,y\n", "g");
        let has = |g: &str| g == "Kizuna";
        let text = row(&[
            (112, "3"),
            (113, "P_10001805"),
            (114, "E_P_5"),
            (115, "Kizuna"),
            (116, "Nope"),
            (118, "P_Kizuna"),
            (120, "10050900"),
            (121, "99"),
            (122, "x"),
            (123, "475"),
        ]);
        let (t, st) = parse_monsters(&text, "m", &groups, &has);
        assert_eq!((st.rows, st.keys, st.errors), (1, 1, 0));
        let m = t.get(&1).unwrap();
        let d = |item, tg: Option<&str>, party, public, rate| DropData {
            item_id: item,
            treasure_group: tg.map(str::to_owned),
            rate,
            party,
            public,
        };
        assert_eq!(
            m.drop_items,
            [
                // slot 1 "E_P_5" is Public only, so "P_5" is looked up as a group and skipped; slot 3 likewise
                d(10001805, None, true, false, 5000),
                d(0, Some("Kizuna"), false, false, 1000),
                d(10000000, None, true, false, 2000),
                // a real drop in slot 5 goes to the normal list
                d(0, Some("Kizuna"), true, false, 10),
            ]
        );
        assert_eq!(m.drop_items_special, [d(10000000, None, true, false, 1)]);
        assert_eq!(m.stamp_drop, Some(d(10050900, None, false, false, 7)));
        assert_eq!((m.guide_flag, m.guide_id), (0, 475));
        assert_eq!(m.race, crate::global::Race::PLANT);
    }

    #[test]
    fn bad_stamp_rate_drops_row() {
        let (groups, _) = drop::parse_drop_groups("3,1,1,1,1,1,1,1\n", "g");
        let (t, st) = parse_monsters(&row(&[(112, "3"), (120, "5")]), "m", &groups, &|_| true);
        assert_eq!((t.len(), st.errors), (0, 1));
        let (t, _) = parse_monsters(&row(&[(112, "3")]), "m", &groups, &|_| true);
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn short_and_bad_rows() {
        let (groups, _) = drop::parse_drop_groups("", "g");
        let (t, st) = parse_monsters("1,a,1,PLANT\n#x\n\n2,b,x\n", "m", &groups, &|_| true);
        assert_eq!((t.len(), st.rows, st.errors), (0, 2, 2));
        // a row cut after drop slot 0 still loads; the missing slots and the stamp are skipped silently
        let v = row(&[(112, "999")]);
        let short: Vec<&str> = v.split(',').take(114).collect();
        let (t, _) = parse_monsters(&short.join(","), "m", &groups, &|_| true);
        let m = t.get(&1).unwrap();
        assert_eq!(m.drop_items.len(), 1);
        assert_eq!(m.stamp_drop, None);
    }
}
