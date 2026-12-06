//! Pet rows: `pet.csv`, partner rows as pet data, and `pet_limit.csv`.

use std::sync::Arc;

use crate::data::csv::s_lines;
use crate::data::{LoadStat, Table};

use super::{MobData, MobType, attack_col, attack_type, col, fields, float, insert, num};

type Rows = Table<u32, Arc<MobData>>;

/// Runs `row` over every line of `text` (as in `s_lines`), inserting with the mob-table duplicate rule.
fn each_row(text: &str, file: &str, t: &mut Rows, row: impl Fn(&[&str]) -> Result<MobData, String>) -> LoadStat {
    let mut st = LoadStat { file: file.to_owned(), ..LoadStat::default() };
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        match row(&fields(line)) {
            Ok(m) => insert(t, m, file, n, &mut st),
            Err(e) => {
                tracing::error!("{file}:{n}: {e}");
                st.errors += 1;
            }
        }
    }
    st
}

/// The text before the last `_` (`MAGIC_CREATURE_0` → `MAGIC_CREATURE`).
fn strip_suffix(s: &str) -> Option<&str> {
    s.rfind('_').map(|i| &s[..i])
}

/// `pet.csv` into `pets`.
pub fn parse_pets(text: &str, file: &str, pets: &mut Rows) -> LoadStat {
    each_row(text, file, pets, |p| {
        let mut m = MobData { id: num(p, 0)?, name: col(p, 1)?.to_owned(), pictid: num(p, 2)?, ..MobData::default() };
        let ty = col(p, 3)?;
        // intentional: an unknown type without `_` has no fallback and the row is dropped.
        m.mob_type = MobType::parse(ty)
            .or_else(|| strip_suffix(ty).and_then(MobType::parse))
            .ok_or_else(|| format!("unknown pet type {ty:?}"))?;
        if !m.mob_type.name().contains("RIDE") {
            return Ok(m);
        }
        float(p, 4)?; // mob size: unused, still validated
        // Level, the base stats, cri/criavd and aspd/cspd come from the column under their own header, not the one
        // to its right (Dark Drago has aspd 150, not 0).
        m.level = num(p, 8)?;
        m.str = num(p, 9)?;
        m.mag = num(p, 10)?;
        m.vit = num(p, 11)?;
        m.dex = num(p, 12)?;
        m.agi = num(p, 13)?;
        m.intel = num(p, 14)?;
        m.hp = num(p, 17)?;
        m.mp = num(p, 18)?;
        m.sp = num(p, 19)?;
        m.speed = num(p, 20)?;
        m.atk_min = num(p, 21)?;
        m.atk_max = num(p, 22)?;
        m.attack_type = attack_col(p, 23)?;
        m.matk_min = num(p, 24)?;
        m.matk_max = num(p, 25)?;
        m.def_add = num(p, 26)?;
        m.def = num(p, 27)?;
        m.mdef_add = num(p, 28)?;
        m.mdef = num(p, 29)?;
        m.hit_melee = num(p, 30)?;
        m.hit_ranged = num(p, 31)?;
        m.hit_magic = num(p, 32)?;
        m.avoid_melee = num(p, 33)?;
        m.avoid_ranged = num(p, 34)?;
        m.avoid_magic = num(p, 35)?;
        m.cri = num(p, 36)?;
        m.criavd = num(p, 37)?;
        m.aspd = num(p, 40)?;
        m.cspd = num(p, 41)?;
        Ok(m)
    })
}

/// `partner_info.csv` as pet data, appended to `pets`.
pub fn parse_partner_pets(text: &str, file: &str, pets: &mut Rows) -> LoadStat {
    each_row(text, file, pets, |p| {
        let ty = col(p, 6)?;
        Ok(MobData {
            id: num(p, 0)?,
            name: col(p, 1)?.to_owned(),
            pictid: num(p, 2)?,
            mob_type: {
                float(p, 3)?; // mob size: unused, still validated
                MobType::parse(ty).or_else(|| MobType::parse(strip_suffix(ty).unwrap_or(""))).unwrap_or(MobType::ANIMAL)
            },
            speed: crate::data::num::parse_int(col(p, 9)?).unwrap_or(0),
            attack_type: attack_type(col(p, 10)?).unwrap_or(crate::global::AttackType::Blow),
            // intentional: column 15 is the normal AI id (41 everywhere); nothing reads a partner's level.
            level: crate::data::num::parse_int(col(p, 15)?).unwrap_or(1),
            hp: 2000,
            mp: 1000,
            sp: 1000,
            atk_min: 200,
            atk_max: 250,
            matk_min: 200,
            matk_max: 250,
            def_add: 100,
            def: 20,
            mdef_add: 100,
            mdef: 15,
            hit_melee: 200,
            hit_ranged: 200,
            hit_magic: 200,
            avoid_melee: 50,
            avoid_ranged: 50,
            avoid_magic: 50,
            cri: 200,
            criavd: 50,
            aspd: 500,
            ..MobData::default()
        })
    })
}

/// `pet_limit.csv`. Only the stat caps are read later; the other columns still have to
/// parse or the row is dropped.
pub fn parse_pet_limits(text: &str, file: &str) -> (Rows, LoadStat) {
    let mut t = Rows::default();
    let st = each_row(text, file, &mut t, |p| {
        let mut m = MobData { id: num(p, 0)?, name: col(p, 1)?.to_owned(), ..MobData::default() };
        m.str = num(p, 10)?;
        m.mag = num(p, 11)?;
        m.vit = num(p, 12)?;
        m.dex = num(p, 13)?;
        m.agi = num(p, 14)?;
        m.intel = num(p, 15)?;
        m.hp = num(p, 18)?;
        m.mp = num(p, 19)?;
        m.sp = num(p, 20)?;
        m.speed = num(p, 21)?;
        m.atk_min = num(p, 22)?;
        m.atk_max = num(p, 23)?;
        m.attack_type = attack_col(p, 24)?;
        // some rows carry an attack-type name here; then the column is not matk_min
        if !matches!(col(p, 25)?, "BLOW" | "SLASH" | "STAB") {
            m.matk_min = num(p, 25)?;
        }
        m.matk_max = num(p, 26)?;
        m.def_add = num(p, 27)?;
        m.def = num(p, 28)?;
        m.mdef_add = num(p, 29)?;
        m.mdef = num(p, 30)?;
        m.hit_melee = num(p, 31)?;
        m.hit_ranged = num(p, 32)?;
        m.hit_magic = num(p, 33)?;
        m.avoid_melee = num(p, 34)?;
        m.avoid_ranged = num(p, 35)?;
        m.avoid_magic = num(p, 36)?;
        m.cri = num(p, 37)?;
        m.criavd = num(p, 38)?;
        m.aspd = num(p, 41)?;
        m.cspd = num(p, 42)?;
        m.base_exp = num(p, 96)?;
        m.job_exp = num(p, 97)?;
        num::<i32>(p, 98)?; // AI mode: unused, still validated
        for i in 0..7 {
            let cell = col(p, 99 + i)?;
            if cell == "0" {
                continue;
            }
            // every "P_" is removed, not just a prefix; errors skip the cell silently
            let parts: Vec<&str> = cell.split('|').collect();
            let id = crate::data::num::parse_int(&parts[0].replace("P_", ""));
            let rate = if parts.len() == 2 { crate::data::num::parse_int(parts[1]) } else { Some(100) };
            if let (Some(item_id), Some(rate)) = (id, rate) {
                m.drop_items.push(super::DropData { item_id, rate, ..Default::default() });
            }
        }
        if col(p, 106)? != "0" {
            // intentional: column 107 does not exist in the shipped file, so a stamp here drops the row
            m.stamp_drop = Some(super::DropData { item_id: num(p, 106)?, rate: num(p, 107)?, ..Default::default() });
        }
        Ok(m)
    });
    (t, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_type_fallback() {
        let mut t = Rows::default();
        let st = parse_pets("1,a,2,MAGIC_CREATURE_0\n2,b,3,NOUNDERSCORE\n3,c,4,XX_YY\n", "p", &mut t);
        assert_eq!((st.keys, st.errors), (1, 2));
        assert_eq!(t.get(&1).unwrap().mob_type, MobType::MAGIC_CREATURE);
        let st = parse_partner_pets("1,dup,2,1,,,PLANT_139,,,,,,,,,\n9,x,2,1,,,ZZZ,,,450,STAB,,,,,oops\n", "q", &mut t);
        assert_eq!((st.keys, st.dups), (1, 1));
        let m = t.get(&9).unwrap();
        assert_eq!((m.mob_type, m.speed, m.level, m.hp), (MobType::ANIMAL, 450, 1, 2000));
        assert_eq!(m.attack_type, crate::global::AttackType::Stab);
    }

    #[test]
    fn limit_drops() {
        let mut v = vec!["0"; 107];
        v[0] = "5";
        v[24] = "BLOW";
        v[25] = "STAB";
        v[99] = "P_1P_2|30";
        v[100] = "7";
        v[101] = "x|1";
        let (t, st) = parse_pet_limits(&v.join(","), "l");
        assert_eq!(st.errors, 0);
        let m = t.get(&5).unwrap();
        assert_eq!(m.drop_items.iter().map(|d| (d.item_id, d.rate)).collect::<Vec<_>>(), [(12, 30), (7, 100)]);
        v[106] = "9";
        let (t, st) = parse_pet_limits(&v.join(","), "l");
        assert_eq!((t.len(), st.errors), (0, 1));
    }
}
