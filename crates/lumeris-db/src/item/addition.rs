//! Item addition bonuses from `DB/Addition*.csv`, keyed by item id. The shipped file has 0 rows.

use std::sync::Arc;

use super::{f_rows, field, num};
use crate::data::{Dup, LoadStat, Table};

/// One bonus entry of an item addition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemBonus {
    pub effect_type: u8,
    /// 0 `bonus`, 1 `bonus2`, 2 `bonus3`, 3 `bonus4`
    pub kind: u8,
    pub attribute: String,
    /// Only the first `kind + 1` values are set; the rest stay 0.
    pub values: [i32; 4],
}

/// The bonuses one item grants.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemAddition {
    pub id: u32,
    pub item_id: u32,
    pub bonuses: Vec<ItemBonus>,
}

#[derive(Debug, Default, Clone)]
pub struct ItemAdditionDb(Table<u32, Arc<ItemAddition>>);

/// Col 4 is a `;`-separated list of `bonus attr,v1,..` entries (`bonus`, `bonus2`..`bonus4`); unknown keywords are
/// ignored. Col 3 (effect type) is parsed only inside a kept bonus, so a bad col 3 drops the row only when a bonus
/// is kept.
fn parse_row(f: &[&str]) -> Result<ItemAddition, String> {
    let mut bonuses = Vec::new();
    for entry in field(f, 4)?.split(';').filter(|e| !e.is_empty()) {
        let mut tok = entry.split(' ');
        let kind = match tok.next().and_then(|k| k.chars().last()) {
            Some('s') => 0,
            Some('2') => 1,
            Some('3') => 2,
            Some('4') => 3,
            Some(_) => continue,
            None => return Err(format!("bad bonus {entry:?}")), // an empty keyword drops the row
        };
        let args: Vec<&str> = tok
            .next()
            .ok_or_else(|| format!("bonus without arguments {entry:?}"))?
            .split(',')
            .collect();
        let mut values = [0; 4];
        for (k, v) in values.iter_mut().enumerate().take(kind + 1) {
            *v = num(&args, k + 1)?;
        }
        bonuses.push(ItemBonus {
            effect_type: num(f, 3)?,
            kind: kind as u8,
            attribute: args[0].to_owned(),
            values,
        });
    }
    field(f, 2)?;
    Ok(ItemAddition {
        id: num(f, 0)?,
        item_id: num(f, 1)?,
        bonuses,
    })
}

impl ItemAdditionDb {
    /// One `Addition*.csv` (trimmed rows, first item id wins).
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        f_rows(file, text, |f| {
            let a = parse_row(f)?;
            Ok(self.0.insert(a.item_id, Arc::new(a), Dup::FirstWins))
        })
    }

    /// The addition of `item_id`.
    pub fn get(&self, item_id: u32) -> Option<Arc<ItemAddition>> {
        self.0.get(&item_id).cloned()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonus_entries() {
        let mut db = ItemAdditionDb::default();
        let st = db.parse(
            "t",
            "1,500,d,0,\"bonus Str,5;bonus2 Atk,1,2;;bonusX y;bonus4 Hit,1,2,3,4\"\n2,501,d,x,\"bonus3 A,1,2,3\"\n3,502,d,x,zzz q\n",
        );
        assert_eq!((st.rows, st.keys, st.errors), (3, 2, 1));
        let a = db.get(500).unwrap();
        assert_eq!(a.bonuses.len(), 3);
        assert_eq!(
            a.bonuses[1],
            ItemBonus {
                effect_type: 0,
                kind: 1,
                attribute: "Atk".into(),
                values: [1, 2, 0, 0]
            }
        );
        assert_eq!(a.bonuses[2].values, [1, 2, 3, 4]);
        // a bad col 3 only matters when a bonus is kept (row 2 dropped, row 3 kept with no bonuses)
        assert!(db.get(501).is_none());
        assert!(db.get(502).unwrap().bonuses.is_empty());

        let mut db = ItemAdditionDb::default();
        let st = db.parse(
            "t",
            "1,60015700,test,0,\"bonus bStr,30;bonus bAgi,30;bonus2 bSkillAtk,2543,300;\"\n\
             2,60015701,test,0,\"bonus bStr,30; bonus bAgi,30\"\n3,60015702,test,0,\n",
        );
        assert_eq!((st.keys, st.errors), (2, 1));
        let b = &db.get(60015700).unwrap().bonuses;
        let flat: Vec<_> = b.iter().map(|b| (b.effect_type, b.kind, b.attribute.as_str(), b.values)).collect();
        assert_eq!(flat, [(0, 0, "bStr", [30, 0, 0, 0]), (0, 0, "bAgi", [30, 0, 0, 0]), (0, 1, "bSkillAtk", [2543, 300, 0, 0])]);
        assert!(db.get(60015701).is_none()); // " bonus bAgi" starts with a space: row dropped
        assert!(db.get(60015702).unwrap().bonuses.is_empty()); // empty col 4 reads as "0"
    }
}
