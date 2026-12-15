//! Lottery (kuji) lists from `DB/KujiList.xml` (on disk `Kujilist.xml`) and item transforms from
//! `DB/item_transform.csv`.

use super::{num, s_rows};
use crate::data::num::parse_int;
use crate::data::xml::{attr, elements, inner_text, parse_document, parse_xml_bytes};
use crate::data::{Dup, LoadStat, Table};

/// One lottery entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kuji {
    /// stored unclamped
    pub rank: i32,
    /// [`kuji_rate`] of the rank
    pub rate: i32,
    pub item_id: u32,
}

/// Kuji number -> entries in document order.
#[derive(Debug, Default, Clone)]
pub struct KujiDb(Table<u32, Vec<Kuji>>);

/// Draw weight of a rank, clamped to 1..=10.
/// intentional: rank 0 (1297 items) weighs 3, like the rarest rank 1; players see these odds.
pub fn kuji_rate(rank: i32) -> i32 {
    const RATES: [i32; 10] = [3, 17, 80, 100, 160, 200, 260, 280, 300, 600];
    RATES[(rank.clamp(1, 10) - 1) as usize]
}

impl KujiDb {
    /// Parses `KujiList.xml`. A bad or missing attribute or a duplicate kujinumber is a data bug, so it is an error
    /// for the whole file (startup fails, never silent).
    pub fn parse(&mut self, file: &str, bytes: &[u8]) -> Result<LoadStat, String> {
        let text = parse_xml_bytes(bytes).map_err(|e| e.to_string())?;
        let doc = parse_document(&text).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        if root.tag_name().name() != "KujiDB" {
            return Err("root element is not <KujiDB>".into());
        }
        let mut stat = LoadStat {
            file: file.to_owned(),
            ..LoadStat::default()
        };
        for group in elements(root) {
            // the line number scans from the file start: only computed on error
            let err = |m: String| format!("line {}: {m}", doc.text_pos_at(group.range().start).row);
            let num_attr = |n: &str| -> Result<&str, String> {
                attr(group, n).ok_or_else(|| err(format!("no {n}")))
            };
            let kuji_number = parse_int::<u32>(num_attr("kujinumber")?)
                .ok_or_else(|| err("bad kujinumber".into()))?;
            num_attr("name")?;
            let mut list = Vec::new();
            for item in elements(group) {
                let rank = attr(item, "rank")
                    .and_then(parse_int::<i32>)
                    .ok_or_else(|| err("bad or no rank".into()))?;
                let item_id =
                    parse_int::<u32>(&inner_text(item)).ok_or_else(|| err("bad item id".into()))?;
                list.push(Kuji {
                    rank,
                    rate: kuji_rate(rank),
                    item_id,
                });
            }
            stat.rows += 1;
            if !self.0.insert(kuji_number, list, Dup::FirstWins) {
                return Err(err(format!("duplicate kujinumber {kuji_number}")));
            }
            stat.keys += 1;
        }
        Ok(stat)
    }

    pub fn get(&self, kuji_number: u32) -> Option<&[Kuji]> {
        self.0.get(&kuji_number).map(Vec::as_slice)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Entries over every group.
    pub fn entries(&self) -> usize {
        self.0.iter().map(Vec::len).sum()
    }
}

/// An item transform: the product, its material item ids and its condition flag.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemTransform {
    pub product: u32,
    pub stuffs: Vec<u32>,
    /// The character flag (hex in column 3) that must be unlocked before the transform; `0` is none. A non-hex
    /// value (the automata rows whose value starts with Xc) is not gated either: nothing is known to unlock it.
    pub cond_flag: Option<u16>,
}

/// Transform id -> transform.
#[derive(Debug, Default, Clone)]
pub struct ItemTransformDb(Table<u32, ItemTransform>);

impl ItemTransformDb {
    /// Rows as in `s_rows`; a row with an empty first field is skipped. A `TRANSFORM` line starts transform `col1`
    /// with product `col2`; other lines add `col0` to the last transform id. A duplicate id still becomes the current
    /// id (its stuffs go to the first entry), and stuffs before any transform fail (id 0 is unknown). Column 3 is the
    /// condition flag. The stat-transfer columns are ignored.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        let mut tid = 0u32;
        s_rows(file, text, |f| {
            if f[0].is_empty() {
                return Ok(true);
            }
            if f[0] == "TRANSFORM" {
                let product = num(f, 2)?;
                tid = num(f, 1)?;
                let cond_flag = f.get(3).and_then(|v| u16::from_str_radix(v.trim(), 16).ok()).filter(|&v| v != 0);
                if !self.0.insert(
                    tid,
                    ItemTransform {
                        product,
                        stuffs: Vec::new(),
                        cond_flag,
                    },
                    Dup::FirstWins,
                ) {
                    return Err(format!("duplicate transform {tid}"));
                }
                return Ok(true);
            }
            let stuff = num(f, 0)?;
            let t = self
                .0
                .get_mut(&tid)
                .ok_or_else(|| format!("no transform {tid} for {}", f[0]))?;
            t.stuffs.push(stuff);
            Ok(true)
        })
    }

    pub fn get(&self, tid: u32) -> Option<&ItemTransform> {
        self.0.get(&tid)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Stuffs over every transform.
    pub fn stuffs(&self) -> usize {
        self.0.iter().map(|t| t.stuffs.len()).sum()
    }
}
