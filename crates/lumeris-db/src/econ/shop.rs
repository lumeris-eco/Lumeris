//! Shops: the four virtual-point shops, the DEMIC chip shop and the NPC shops. All are XML files where a bad value
//! loses only its element and a duplicate top-level id replaces the earlier one in place. Category and item order is
//! shown by the client and kept.

use roxmltree::Node;

use super::{keys, row_err, with_doc};
use crate::data::num::parse_int;
use crate::data::xml::{elements, inner_text, name_lc};
use crate::data::{Dup, LoadStat, Table};
use crate::item::ItemDb;

pub const NPC_SHOP_FILE: &str = "DB/ShopDB.xml";
pub const ECO_SHOP_FILE: &str = "DB/ECOShop.xml";
pub const CHIP_SHOP_FILE: &str = "DB/ChipShop.xml";
pub const NC_SHOP_FILE: &str = "DB/NCShop.xml";
pub const G_SHOP_FILE: &str = "DB/GShop.xml";
pub const G_SHOP_ACTION_FILE: &str = "DB/GShopAction.xml";

/// One item of a virtual-point shop category.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ShopItem {
    pub item_id: u32,
    pub points: u32,
    /// `<RentalMinutes>`; no shipped file has one.
    pub rental_minutes: i32,
    pub comment: Option<String>,
}

/// One category of the ECO, NC, G or G-action shop (all share this shape).
#[derive(Debug, Default, Clone)]
pub struct VShopCategory {
    pub id: u32,
    pub name: String,
    pub items: Table<u32, ShopItem>,
}

/// One virtual-point shop file: the ECO, NC, G or G-action shop.
#[derive(Debug, Default, Clone)]
pub struct VShopDb {
    pub categories: Table<u32, VShopCategory>,
}

impl VShopDb {
    pub fn get(&self, id: u32) -> Option<&VShopCategory> {
        self.categories.get(&id)
    }

    /// The category at position `p` in file order (G and G-action shop pages).
    pub fn by_position(&self, p: usize) -> Option<&VShopCategory> {
        self.categories.rows().get(p)
    }

    /// For the buy handlers: the first category holding `item_id`.
    pub fn find_item(&self, item_id: u32) -> Option<(&VShopCategory, &ShopItem)> {
        self.categories.iter().find_map(|c| c.items.get(&item_id).map(|i| (c, i)))
    }
}

/// The category's own fields (element children whose parent is named `category`), and every `<Item>` below the top
/// element (each parsed as a whole).
fn category_parts<'a, 'i>(cat: Node<'a, 'i>) -> (Vec<Node<'a, 'i>>, Vec<Node<'a, 'i>>) {
    let below = cat.descendants().filter(|e| e.is_element() && *e != cat);
    let parent_is = |e: &Node, n: &str| e.parent_element().is_some_and(|p| name_lc(p) == n);
    below.fold((Vec::new(), Vec::new()), |(mut f, mut i), e| {
        if name_lc(e) == "item" {
            i.push(e);
        } else if parent_is(&e, "category") {
            f.push(e);
        }
        (f, i)
    })
}

fn bad(e: Node, what: &str) -> String {
    format!("bad <{}> {:?} ({what})", e.tag_name().name(), inner_text(e))
}

/// Parses `<ID>` first, then the other fields of one `<Item>`, so every field lands on its own item whatever the
/// element order.
fn parse_item<T>(
    it: Node,
    st: &mut LoadStat,
    new: impl FnOnce(u32) -> T,
    mut field: impl FnMut(&mut T, &str, Node) -> bool,
) -> Option<T> {
    let fields: Vec<Node> = elements(it).collect();
    let Some(id) = fields.iter().find(|e| name_lc(**e) == "id").and_then(|e| parse_int(&inner_text(*e))) else {
        row_err(st, it.range().start, "<Item> without a valid <ID>");
        return None;
    };
    let mut t = new(id);
    for e in fields {
        if !field(&mut t, &name_lc(e), e) {
            row_err(st, e.range().start, bad(e, "left at its default"));
        }
    }
    Some(t)
}

/// One virtual-point shop file. intentional (the client sees it): a duplicate item id in one category keeps the first
/// entry with its own values.
pub fn parse_vshop(text: &str, file: &str) -> (VShopDb, LoadStat) {
    with_doc(text, file, |root, st| {
        let mut db = VShopDb::default();
        for cat in elements(root) {
            st.rows += 1;
            let mut c = VShopCategory::default();
            let (fields, items) = category_parts(cat);
            for e in fields {
                match name_lc(e).as_str() {
                    "id" => match parse_int(&inner_text(e)) {
                        Some(v) => c.id = v,
                        None => row_err(st, e.range().start, bad(e, "category id")),
                    },
                    "name" => c.name = inner_text(e),
                    _ => {}
                }
            }
            for it in items {
                let item = parse_item(
                    it,
                    st,
                    |item_id| ShopItem { item_id, ..ShopItem::default() },
                    |t, name, e| {
                        let s = inner_text(e);
                        match name {
                            "points" => parse_int(&s).map(|v| t.points = v).is_some(),
                            "rentalminutes" => parse_int(&s).map(|v| t.rental_minutes = v).is_some(),
                            "comment" => {
                                t.comment = Some(s);
                                true
                            }
                            _ => true,
                        }
                    },
                );
                if let Some(item) = item
                    && !c.items.insert(item.item_id, item, Dup::FirstWins)
                {
                    tracing::warn!("{file}: category {}: duplicate item kept first", c.id);
                }
            }
            if !db.categories.insert(c.id, c, Dup::LastWins) {
                st.dups += 1;
            }
        }
        keys(st, &db.categories);
        db
    })
}

/// One chip on sale in the DEMIC chip shop.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ShopChip {
    pub item_id: u32,
    pub exp: u64,
    pub jexp: u64,
    pub description: Option<String>,
}

/// One chip shop category, open from `possible_lv`.
#[derive(Debug, Default, Clone)]
pub struct ChipShopCategory {
    pub id: u32,
    pub name: String,
    pub possible_lv: u8,
    pub items: Table<u32, ShopChip>,
}

/// The DEMIC chip shop categories by id.
#[derive(Debug, Default, Clone)]
pub struct ChipShopDb {
    pub categories: Table<u32, ChipShopCategory>,
}

impl ChipShopDb {
    pub fn get(&self, id: u32) -> Option<&ChipShopCategory> {
        self.categories.get(&id)
    }

    /// Categories with `possible_lv <= lv`, in file order.
    pub fn categories_for_level(&self, lv: u8) -> impl Iterator<Item = &ChipShopCategory> {
        self.categories.iter().filter(move |c| c.possible_lv <= lv)
    }
}

/// `ChipShop.xml`; `<EXP>`/`<JEXP>` are parsed as u32, so they stay within `u32`.
pub fn parse_chip_shop(text: &str) -> (ChipShopDb, LoadStat) {
    with_doc(text, CHIP_SHOP_FILE, |root, st| {
        let mut db = ChipShopDb::default();
        for cat in elements(root) {
            st.rows += 1;
            let mut c = ChipShopCategory::default();
            let (fields, items) = category_parts(cat);
            for e in fields {
                let s = inner_text(e);
                let ok = match name_lc(e).as_str() {
                    "id" => parse_int(&s).map(|v| c.id = v).is_some(),
                    "lv" => parse_int(&s).map(|v| c.possible_lv = v).is_some(),
                    "name" => {
                        c.name = s;
                        true
                    }
                    _ => true,
                };
                if !ok {
                    row_err(st, e.range().start, bad(e, "category field"));
                }
            }
            for it in items {
                let item = parse_item(
                    it,
                    st,
                    |item_id| ShopChip { item_id, ..ShopChip::default() },
                    |t, name, e| {
                        let s = inner_text(e);
                        match name {
                            "exp" => parse_int::<u32>(&s).map(|v| t.exp = v.into()).is_some(),
                            "jexp" => parse_int::<u32>(&s).map(|v| t.jexp = v.into()).is_some(),
                            "comment" => {
                                t.description = Some(s);
                                true
                            }
                            _ => true,
                        }
                    },
                );
                if let Some(item) = item
                    && !c.items.insert(item.item_id, item, Dup::FirstWins)
                {
                    tracing::warn!("{CHIP_SHOP_FILE}: category {}: duplicate item kept first", c.id);
                }
            }
            if !db.categories.insert(c.id, c, Dup::LastWins) {
                st.dups += 1;
            }
        }
        keys(st, &db.categories);
        db
    })
}

/// The currency an NPC shop charges.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ShopType {
    #[default]
    None = 0,
    Cp = 1,
    ECoin = 2,
    Unknown = 3,
}

/// One NPC shop.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NpcShop {
    pub id: u32,
    pub sell_rate: u32,
    pub buy_rate: u32,
    pub buy_limit: u32,
    /// Shown by the client in this order.
    pub goods: Vec<u32>,
    pub shop_type: ShopType,
}

/// NPC shops by id.
#[derive(Debug, Default, Clone)]
pub struct NpcShopDb {
    pub shops: Table<u32, NpcShop>,
}

impl NpcShopDb {
    pub fn get(&self, id: u32) -> Option<&NpcShop> {
        self.shops.get(&id)
    }
}

/// `ShopDB.xml`. Goods are kept as written, including ids missing from the item tables (they resolve to the dummy
/// item of type NONE); unknown goods are only counted in one warning.
pub fn parse_npc_shops(text: &str, items: &ItemDb) -> (NpcShopDb, LoadStat) {
    with_doc(text, NPC_SHOP_FILE, |root, st| {
        let mut db = NpcShopDb::default();
        let mut unknown = 0u32;
        for shop in elements(root) {
            st.rows += 1;
            let mut s = NpcShop::default();
            let fields = shop
                .descendants()
                .filter(|e| e.is_element() && *e != shop && e.parent_element().is_some_and(|p| name_lc(p) == "shop"));
            for e in fields {
                let t = inner_text(e);
                let ok = match name_lc(e).as_str() {
                    "id" => parse_int(&t).map(|v| s.id = v).is_some(),
                    "sellrate" => parse_int(&t).map(|v| s.sell_rate = v).is_some(),
                    "buyrate" => parse_int(&t).map(|v| s.buy_rate = v).is_some(),
                    "buylimit" => parse_int(&t).map(|v| s.buy_limit = v).is_some(),
                    "goods" => parse_int::<u32>(&t)
                        .map(|v| {
                            unknown += u32::from(items.get(v).is_none());
                            s.goods.push(v);
                        })
                        .is_some(),
                    // only the named shop type values are accepted
                    "shoptype" => parse_int::<usize>(&t)
                        .and_then(|v| {
                            [ShopType::None, ShopType::Cp, ShopType::ECoin, ShopType::Unknown].get(v).copied()
                        })
                        .map(|v| s.shop_type = v)
                        .is_some(),
                    _ => true,
                };
                if !ok {
                    row_err(st, e.range().start, bad(e, "shop field"));
                }
            }
            if !db.shops.insert(s.id, s, Dup::LastWins) {
                st.dups += 1;
            }
        }
        if unknown > 0 {
            tracing::warn!("{NPC_SHOP_FILE}: {unknown} goods are not in the item tables");
        }
        keys(st, &db.shops);
        db
    })
}
