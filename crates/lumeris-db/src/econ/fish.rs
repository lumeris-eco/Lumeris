//! Fishing: catch tables, fish book, bait and rod tables. The random roll is drawn by the map server; the
//! weighted pick over a roll is here. `CanFish.xml` is loaded by the map module.

use std::collections::HashMap;

use roxmltree::Node;

use super::{row_err, with_doc};
use crate::data::LoadStat;
use crate::data::num::parse_int;
use crate::data::xml::{attr, elements, get_attr, inner_text, name_lc};

pub const FISH_FILE: &str = "DB/FishList.xml";
pub const BOOK_FILE: &str = "DB/FishBook.xml";

/// Bait colour. The value is a bait id's offset inside its family.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FishColor {
    #[default]
    None = 0,
    Red = 1,
    Blue = 2,
    Yellow = 3,
    Green = 4,
    White = 5,
    Black = 6,
}

impl FishColor {
    const ALL: [FishColor; 7] =
        [Self::None, Self::Red, Self::Blue, Self::Yellow, Self::Green, Self::White, Self::Black];
}

/// One catchable fish in a fishing group.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Fish {
    pub item_id: u32,
    pub rate: u32,
    pub count: u16,
    /// Bit `c - 1` set = bites bait colour `c`.
    pub color_mask: u8,
    pub rare: bool,
}

impl Fish {
    /// True when this fish bites bait of `color`. Plain bait (`None`) catches every fish.
    pub fn likes_color(&self, color: FishColor) -> bool {
        color == FishColor::None || (self.color_mask >> (color as u8 - 1)) & 1 == 1
    }
}

/// Fishing groups: group name -> fish in file order; the order drives the weighted draw.
#[derive(Debug, Default, Clone)]
pub struct FishDb {
    pub groups: HashMap<String, Vec<Fish>>,
    // A group's total rate is not stored: `candidates` sums the filtered pool instead.
}

impl FishDb {
    /// The draw pool for `group`, `color` and `allow_rare`, and its total weight; `None` for an unknown group.
    pub fn candidates(&self, group: &str, color: FishColor, allow_rare: bool) -> Option<(Vec<&Fish>, u32)> {
        let pool: Vec<&Fish> =
            self.groups.get(group)?.iter().filter(|f| (allow_rare || !f.rare) && f.likes_color(color)).collect();
        let total = pool.iter().fold(0u32, |a, f| a.saturating_add(f.rate));
        Some((pool, total))
    }
}

/// The fish whose cumulative weight first exceeds `roll`; the caller draws `roll` uniformly in `[0, total)`, so
/// `total` itself is never drawn. A `roll >= total` or an empty pool is `None`.
pub fn pick_weighted<'a>(pool: &[&'a Fish], roll: u32) -> Option<&'a Fish> {
    let mut acc = 0u32;
    pool.iter().copied().find(|f| {
        acc = acc.saturating_add(f.rate);
        roll < acc
    })
}

/// Bait families: each family is `base + 0..=6`, the offset being the [`FishColor`].
pub const BAIT_FAMILIES: [u32; 5] = [10104900, 10103400, 10120300, 10120400, 10120500];
const WORM: u32 = 10120300;
const FLY: u32 = 10120400;
const LURE: u32 = 10120500;
const NERIE: u32 = 10103400;

/// Item ids that count as fishing rods.
pub const FISHING_RODS: [u32; 11] =
    [60088200, 60088300, 60088400, 60088500, 60088600, 16016500, 16016600, 16016700, 60088900, 60089000, 90000092];

fn bait_family(id: u32) -> Option<(u32, u32)> {
    BAIT_FAMILIES.iter().find(|&&b| (b..=b + 6).contains(&id)).map(|&b| (b, id - b))
}

pub fn is_bait(id: u32) -> bool {
    bait_family(id).is_some()
}

/// The colour of a bait item; a non-bait is `None`.
pub fn bait_color(id: u32) -> FishColor {
    bait_family(id).map_or(FishColor::None, |(_, off)| FishColor::ALL[off as usize])
}

/// Rare bait: the lure and neri-e families.
pub fn is_rare_bait(id: u32) -> bool {
    matches!(bait_family(id), Some((LURE | NERIE, _)))
}

/// Seconds a bait takes off the cast time: worm 20, fly and lure 5, others 0.
pub fn cast_reduction(id: u32) -> u32 {
    match bait_family(id) {
        Some((WORM, _)) => 20,
        Some((FLY | LURE, _)) => 5,
        _ => 0,
    }
}

pub fn is_rod(id: u32) -> bool {
    FISHING_RODS.contains(&id)
}

/// `<FishList name=…><Item rate count color rare>id</Item>…`. Duplicate group: first wins. A bad element is
/// skipped alone; the rest of the file still loads.
pub fn parse_fish_list(text: &str) -> (FishDb, LoadStat) {
    with_doc(text, FISH_FILE, |root, st| {
        let mut db = FishDb::default();
        for list in elements(root) {
            st.rows += 1;
            // Each element must be a `<FishList>` with a `name` attribute (the group name); anything else is a
            // row error.
            let Some(name) = attr(list, "name").filter(|_| name_lc(list) == "fishlist") else {
                row_err(st, list.range().start, "not a <FishList name=…>");
                continue;
            };
            let mut fish = Vec::new();
            for it in list.descendants().filter(|e| e.is_element() && *e != list && name_lc(*e) == "item") {
                match parse_fish(it) {
                    Ok(f) => fish.push(f),
                    Err(e) => row_err(st, it.range().start, e),
                }
            }
            if db.groups.contains_key(name) {
                st.dups += 1;
            } else {
                db.groups.insert(name.to_owned(), fish);
            }
        }
        st.keys = db.groups.len() as u32;
        db
    })
}

fn parse_fish(it: Node) -> Result<Fish, String> {
    let color = get_attr(it, "color");
    let color_mask = if color.is_empty() { 0 } else { int_attr(it, "color")? };
    if color_mask > 63 {
        return Err(format!("color mask {color_mask} > 63"));
    }
    Ok(Fish {
        item_id: parse_int(&inner_text(it)).ok_or("bad fish id")?,
        rate: int_attr(it, "rate")?,
        count: int_attr(it, "count")?,
        color_mask,
        rare: get_attr(it, "rare") == "1",
    })
}

fn int_attr<T: TryFrom<i128>>(it: Node, name: &str) -> Result<T, String> {
    let s = get_attr(it, name);
    parse_int(s).ok_or_else(|| format!("bad {name} {s:?}"))
}

/// One page of the fish book and its completion reward.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FishBookPage {
    pub index: u8,
    pub reward_item: u32,
    pub reward_count: u16,
    pub reward_gold: u32,
    /// Fish id per bit; 0 = empty slot.
    pub fish: [u32; 16],
    /// The defined bits.
    pub full_mask: u16,
    // The group and sub-page attributes are not kept: no game code reads them.
}

/// Fish book pages by index, plus a fish -> `(page, bit)` index.
#[derive(Debug, Default, Clone)]
pub struct FishBook {
    pub pages: HashMap<u8, FishBookPage>,
    lookup: HashMap<u32, (u8, u8)>,
}

impl FishBook {
    pub fn page(&self, index: u8) -> Option<&FishBookPage> {
        self.pages.get(&index)
    }

    /// `(page, bit)` of the first page holding `fish`.
    pub fn try_get_location(&self, fish: u32) -> Option<(u8, u8)> {
        self.lookup.get(&fish).copied()
    }
}

/// Root `<FishBook>` (exact name), `<page index …><fish bit="n">id</fish>`. A bad page or fish is skipped alone;
/// `bit` must be 0..=15; a duplicate page index skips the later page, so pages and lookup always agree.
pub fn parse_fish_book(text: &str) -> (FishBook, LoadStat) {
    with_doc(text, BOOK_FILE, |root, st| {
        let mut book = FishBook::default();
        if root.tag_name().name() != "FishBook" {
            row_err(st, 0, "missing <FishBook> root");
            return book;
        }
        for p in elements(root).filter(|e| name_lc(*e) == "page") {
            st.rows += 1;
            let Some(index) = parse_int::<u8>(get_attr(p, "index")) else {
                row_err(st, p.range().start, format!("bad page index {:?}", get_attr(p, "index")));
                continue;
            };
            if book.pages.contains_key(&index) {
                st.dups += 1;
                continue;
            }
            let rc = get_attr(p, "rewardCount");
            let mut page = FishBookPage {
                index,
                reward_item: parse_int(get_attr(p, "rewardItem")).unwrap_or(0),
                // empty keeps the default 1, unparsable is 0
                reward_count: if rc.is_empty() { 1 } else { parse_int(rc).unwrap_or(0) },
                reward_gold: parse_int(get_attr(p, "rewardGold")).unwrap_or(0),
                ..FishBookPage::default()
            };
            for f in elements(p).filter(|e| name_lc(*e) == "fish") {
                let bit = parse_int::<u8>(get_attr(f, "bit")).filter(|b| *b < 16);
                let id = parse_int::<u32>(inner_text(f).trim());
                let (Some(bit), Some(id)) = (bit, id) else {
                    row_err(st, f.range().start, "bad <Fish> bit or id");
                    continue;
                };
                page.fish[bit as usize] = id;
                page.full_mask |= 1 << bit;
                book.lookup.entry(id).or_insert((index, bit));
            }
            book.pages.insert(index, page);
        }
        st.keys = book.pages.len() as u32;
        book
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fish_list_skips_bad_items_only() {
        let x = r#"<FishDB><FishList name="A"><Item rate="x" count="1">1</Item><Item rate="2" count="1" color="">2</Item>
            </FishList><FishList other="B"/><FishList name="A"><Item rate="1" count="1">3</Item></FishList></FishDB>"#;
        let (db, st) = parse_fish_list(x);
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (3, 1, 1, 2));
        assert_eq!(db.groups["A"], [Fish { item_id: 2, rate: 2, count: 1, color_mask: 0, rare: false }]);
    }

    #[test]
    fn fish_book_rules() {
        let x = r#"<FishBook><Page index="1" rewardCount="x"><Fish bit="16">5</Fish><Fish bit="2"> 7 </Fish></Page>
            <Page index="1"/><Page index="2" rewardCount=""><Fish bit="0">7</Fish></Page></FishBook>"#;
        let (b, st) = parse_fish_book(x);
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (3, 2, 1, 1));
        let p = b.page(1).unwrap();
        assert_eq!((p.reward_count, p.full_mask, p.fish[2]), (0, 4, 7));
        assert_eq!(b.page(2).unwrap().reward_count, 1);
        assert_eq!(b.try_get_location(7), Some((1, 2)));
        assert_eq!(parse_fish_book("<Other/>").1.errors, 1);
    }

    #[test]
    fn pick_bounds() {
        let (a, b) = (Fish { rate: 2, ..Fish::default() }, Fish { item_id: 1, rate: 3, ..Fish::default() });
        let pool = [&a, &b];
        assert_eq!(pick_weighted(&pool, 1).map(|f| f.item_id), Some(0));
        assert_eq!(pick_weighted(&pool, 4).map(|f| f.item_id), Some(1));
        assert!(pick_weighted(&pool, 5).is_none());
    }
}
