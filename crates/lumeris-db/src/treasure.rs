//! Treasure groups: `DB/Treasure/**/*.xml` and the weighted pick.
use roxmltree::Node;

use crate::data::num::parse_int;
use crate::data::xml::{
    XmlRecord, first_attr, get_attr, inner_text, name_lc, parse_document, parse_xml_bytes, walk_factory,
};
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};

/// One entry of a treasure group: item id, pick weight and stack count.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TreasureItem {
    pub id: u32,
    pub rate: i32,
    pub count: i32,
}

/// A named treasure group and its weighted entries.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TreasureGroup {
    pub name: String,
    /// File order.
    pub items: Vec<TreasureItem>,
    /// Sum of the rates as an i32, wrapping on overflow.
    pub total_rate: i32,
}

/// Parse state: `name` stays `None` when `<TreasureList>` had no attribute.
#[derive(Default)]
struct Parsed {
    name: Option<String>,
    group: TreasureGroup,
}

impl XmlRecord for Parsed {
    /// Switches on the element's own name, at any depth.
    fn visit(&mut self, _parent: Node, cur: Node) -> Result<(), String> {
        match name_lc(cur).as_str() {
            "treasurelist" => self.name = Some(first_attr(cur).ok_or("<TreasureList> without a name")?.to_owned()),
            "item" => {
                let t = inner_text(cur);
                let item = TreasureItem {
                    id: parse_int(&t).ok_or_else(|| format!("bad item id {t:?}"))?,
                    rate: parse_int(get_attr(cur, "rate")).ok_or("bad rate")?,
                    count: parse_int(get_attr(cur, "count")).ok_or("bad count")?,
                };
                self.group.total_rate = self.group.total_rate.wrapping_add(item.rate);
                self.group.items.push(item);
            }
            _ => {}
        }
        Ok(())
    }
}

/// All treasure groups, keyed by group name; the first definition wins across files.
#[derive(Debug, Default, Clone)]
pub struct TreasureDb(pub Table<String, TreasureGroup>);

impl TreasureDb {
    pub fn get(&self, group: &str) -> Option<&TreasureGroup> {
        self.0.get(&group.to_owned())
    }

    /// Weighted pick with the draw `r` taken by the caller from `0..total_rate` (lumeris-db holds no RNG).
    /// Item `i` wins when `r < cum`, so every entry gets exactly its own weight; an empty or zero-total group
    /// returns `None`.
    pub fn pick(&self, group: &str, r: u32) -> Option<&TreasureItem> {
        let g = self.get(group)?;
        if g.total_rate <= 0 {
            return None;
        }
        let mut cum = 0i64;
        g.items.iter().find(|i| {
            cum += i64::from(i.rate);
            i64::from(r) < cum
        })
    }
}

/// One treasure file, added to `db`.
/// A bad element skips only that element (an `<Item>`, or a whole group without a name); the rest of the file still
/// loads.
pub fn parse_treasure_file(text: &str, db: &mut TreasureDb, st: &mut LoadStat) -> Result<(), String> {
    let doc = parse_document(text).map_err(|e| e.to_string())?;
    for (p, errs) in walk_factory::<Parsed>(doc.root_element()) {
        st.rows += 1;
        for e in &errs {
            tracing::warn!("treasure: {e}");
        }
        st.errors += errs.len() as u32;
        let Some(name) = p.name else { continue };
        if !db.0.insert(name.clone(), TreasureGroup { name, ..p.group }, Dup::FirstWins) {
            st.dups += 1;
        }
    }
    st.keys = db.0.len() as u32;
    Ok(())
}

/// Loads `DB/Treasure/**` (a missing dir is fatal). A file that fails to load is logged and skipped.
pub fn load(cx: &mut LoadCx) -> Result<TreasureDb, LoadError> {
    let mut db = TreasureDb::default();
    let mut st = LoadStat { file: "DB/Treasure".into(), ..LoadStat::default() };
    for f in cx.search("DB/Treasure", "*.xml", true)? {
        let r = cx
            .read_bytes(&f)
            .map_err(|e| e.to_string())
            .and_then(|b| parse_xml_bytes(&b).map_err(|e| e.to_string()))
            .and_then(|t| parse_treasure_file(&t, &mut db, &mut st));
        if let Err(e) = r {
            tracing::warn!("{f}: {e}");
            st.errors += 1;
        }
    }
    cx.report.push(st);
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_pick() {
        let mut db = TreasureDb::default();
        let mut st = LoadStat::default();
        let x = "<TreasureDB><TreasureList GroupName=\"A\"><Item rate=\"1\" count=\"1\">5</Item>\
                 <Item rate=\"x\" count=\"1\">6</Item><Item rate=\"3\" count=\"2\">7</Item></TreasureList>\
                 <TreasureList/><TreasureList GroupName=\"Z\"/></TreasureDB>";
        parse_treasure_file(x, &mut db, &mut st).unwrap();
        parse_treasure_file("<T><TreasureList GroupName=\"A\"/></T>", &mut db, &mut st).unwrap();
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (4, 2, 1, 2));
        let a = db.get("A").unwrap();
        assert_eq!((a.items.len(), a.total_rate), (2, 4));
        let ids: Vec<_> = (0..4).map(|r| db.pick("A", r).map(|i| i.id)).collect();
        assert_eq!(ids, [Some(5), Some(7), Some(7), Some(7)]);
        assert_eq!(db.pick("A", 4), None);
        assert_eq!((db.pick("Z", 0), db.pick("Q", 0)), (None, None));
    }
}
