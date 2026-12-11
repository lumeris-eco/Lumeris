//! NPCs. The shop tables (`ShopDB.xml`) belong to the `econ` module.
use crate::data::csv::factory_rows;
use crate::data::num::parse_int;
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};

/// One NPC row.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Npc {
    pub id: u32,
    pub name: String,
    pub map_id: u32,
    pub x: u8,
    pub y: u8,
}

/// NPCs in file order. File order is client-visible (NPC states are paged to the client in it).
#[derive(Debug, Default, Clone)]
pub struct NpcDb(pub Table<u32, Npc>);

impl NpcDb {
    pub fn get(&self, id: u32) -> Option<&Npc> {
        self.0.get(&id)
    }

    /// Removes `id`, keeping the order of the rest (event configuration uses it to drop NPCs).
    pub fn remove(&mut self, id: u32) {
        if self.0.contains_key(&id) {
            let mut t = Table::default();
            for n in self.0.iter().filter(|n| n.id != id) {
                t.insert(n.id, n.clone(), Dup::FirstWins);
            }
            self.0 = t;
        }
    }
}

/// One trimmed CSV row (as `factory_rows` yields it).
fn parse_row(f: &[&str]) -> Option<Npc> {
    let id = parse_int::<u32>(f[0])?;
    let name = if f[1] == "0" { "_" } else { f[1] };
    // parsed as i64, truncated to u32 (wraps); negative → 0
    let map_id = f.get(2).and_then(|s| parse_int::<i64>(s)).map_or(0, |v| if v < 0 { 0 } else { v as u32 });
    let coord = |i: usize| f.get(i).and_then(|s| parse_int::<i32>(s)).map_or(0, |v| v.clamp(0, 255) as u8);
    Some(Npc { id, name: name.to_owned(), map_id, x: coord(3), y: coord(4) })
}

/// `npc.csv` text; first wins.
pub fn parse_npcs(text: &str) -> (NpcDb, LoadStat) {
    let mut st = LoadStat::default();
    let mut t = Table::default();
    for r in factory_rows(text) {
        st.rows += 1;
        let row = r.map_err(|e| e.reason).and_then(|r| {
            let f: Vec<&str> = r.fields().collect();
            parse_row(&f).ok_or_else(|| format!("line {}: bad NPC id", r.line))
        });
        match row {
            Ok(n) => {
                if !t.insert(n.id, n, Dup::FirstWins) {
                    st.dups += 1;
                }
            }
            Err(e) => {
                tracing::warn!("npc.csv: {e}");
                st.errors += 1;
            }
        }
    }
    st.keys = t.len() as u32;
    (NpcDb(t), st)
}

/// Loads `npc.csv`, then `npc2.csv` when present (its NPCs, such as Amis and the tutorial NPCs, are clicked like
/// any other; an id in both keeps the `npc.csv` row).
pub fn load(cx: &mut LoadCx) -> Result<NpcDb, LoadError> {
    const FILE: &str = "DB/npc.csv";
    const FILE2: &str = "DB/npc2.csv";
    let (mut db, st) = parse_npcs(&cx.read_text(FILE)?);
    cx.report.push(LoadStat { file: FILE.into(), ..st });
    if let Some(text) = cx.read_text_opt(FILE2) {
        let (more, mut st) = parse_npcs(&text);
        for n in more.0.iter() {
            if !db.0.insert(n.id, n.clone(), Dup::FirstWins) {
                st.dups += 1;
            }
        }
        cx.report.push(LoadStat { file: FILE2.into(), ..st });
    }
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows() {
        let (db, st) = parse_npcs("#c\n1, ,-5,300,-2\n2,Tiny,4294967297,7,8\n3,A,\nx,B\n1,Dup\n");
        assert_eq!(db.get(1), Some(&Npc { id: 1, name: "_".into(), map_id: 0, x: 255, y: 0 }));
        assert_eq!(db.get(2), Some(&Npc { id: 2, name: "Tiny".into(), map_id: 1, x: 7, y: 8 }));
        assert_eq!(db.get(3), Some(&Npc { id: 3, name: "A".into(), ..Npc::default() }));
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (5, 3, 1, 1));
        let mut db = db;
        db.remove(2);
        db.remove(9);
        assert_eq!(db.0.iter().map(|n| n.id).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(db.get(3).map(|n| n.id), Some(3));
    }
}
