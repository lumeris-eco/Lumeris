//! Flying-castle farm: seeds, farm book, the persisted crop plot and harvest box.
//! The care and harvest packet flows live in the map server.

use std::collections::HashMap;

use chrono::{Duration, NaiveDate, NaiveDateTime};

use super::{keys, row_err, stat};
use crate::data::csv::s_lines;
use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};
use crate::global::DATETIME_MIN;

pub const SEED_FILE: &str = "DB/fcastle_seed.csv";
pub const BOOK_FILE: &str = "DB/fcastle_farm_book.csv";

/// Crop category of a seed; the seed file's `type` column.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CropCategory {
    #[default]
    Grain = 0,
    Vegetable = 1,
    Fruit = 2,
}

impl CropCategory {
    fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::Grain,
            1 => Self::Vegetable,
            2 => Self::Fruit,
            _ => return None,
        })
    }

    /// The farm book assigns categories by data-row order: 0 Vegetable, 1 Fruit, 2 Grain.
    fn of_book_row(row: usize) -> Self {
        [Self::Vegetable, Self::Fruit, Self::Grain][row % 3]
    }
}

/// One plantable seed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CropInfo {
    pub seed_item_id: u32,
    pub category: CropCategory,
    /// Always > 0 ([`CropPlot::DEFAULT_GROWTH_SECONDS`] when the file has none).
    pub growth_seconds: i32,
    // The max growth and max love columns are not kept: no game code reads them.
    // Products: `CropDb::products(category)`. Stages: `CropInfo::STAGES`.
}

impl CropInfo {
    /// Growth stages of every crop.
    pub const STAGES: u8 = 4;
}

/// Seeds plus the per-category product lists from the farm book.
#[derive(Debug, Default, Clone)]
pub struct CropDb {
    pub crops: Table<u32, CropInfo>,
    /// Indexed by `CropCategory as usize`: distinct products in first-seen order.
    category_products: [Vec<u32>; 3],
}

impl CropDb {
    pub fn get(&self, seed_item_id: u32) -> Option<&CropInfo> {
        self.crops.get(&seed_item_id)
    }

    /// The products of a category (one shared list per category).
    pub fn products(&self, category: CropCategory) -> &[u32] {
        &self.category_products[category as usize]
    }
}

/// One page of the farm book.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FarmBookPage {
    /// The 0-based data-row order (not column 0, which coincides in the data). Persisted in `farm_book`.
    pub page_id: u8,
    pub category: CropCategory,
    /// Distinct, slot order.
    pub products: Vec<u32>,
    /// Bronze, silver, gold, another.
    pub rewards: [u32; 4],
}

/// The farm book pages, plus a product -> page index.
#[derive(Debug, Default, Clone)]
pub struct FarmBook {
    pub pages: Vec<FarmBookPage>,
    product_to_page: HashMap<u32, usize>,
}

impl FarmBook {
    /// The first page listing `product`.
    pub fn page_for_product(&self, product: u32) -> Option<&FarmBookPage> {
        self.product_to_page.get(&product).map(|&i| &self.pages[i])
    }

    pub fn page(&self, page_id: u8) -> Option<&FarmBookPage> {
        self.pages.get(usize::from(page_id))
    }
}

/// Both farm files; the book is parsed once and feeds both the book and the seed products. A missing file is
/// `None` and leaves its part empty. Returns the seed stat then the book stat.
pub fn parse_farm(seeds: Option<&str>, book: Option<&str>) -> (CropDb, FarmBook, [LoadStat; 2]) {
    let mut db = CropDb::default();
    let mut fb = FarmBook::default();
    let mut bst = stat(BOOK_FILE);
    for (n, line) in book.map(|t| s_lines(t, false)).into_iter().flatten() {
        bst.rows += 1;
        let p: Vec<&str> = line.split(',').collect();
        if p.len() < 13 || parse_int::<u32>(p[0]).is_none() {
            continue; // non-data lines are skipped silently
        }
        let row = fb.pages.len();
        let Ok(page_id) = u8::try_from(row) else {
            row_err(&mut bst, n, "more than 256 pages");
            continue;
        };
        let category = CropCategory::of_book_row(row);
        let mut products = Vec::new();
        for c in (12..p.len()).step_by(5).take(8) {
            if let Some(id) = parse_int::<u32>(p[c]).filter(|&id| id > 0)
                && !products.contains(&id)
            {
                products.push(id);
                let cat = &mut db.category_products[category as usize];
                if !cat.contains(&id) {
                    cat.push(id);
                }
                fb.product_to_page.entry(id).or_insert(row);
            }
        }
        let rewards = [4, 5, 6, 7].map(|c| parse_int(p[c]).unwrap_or(0));
        fb.pages.push(FarmBookPage { page_id, category, products, rewards });
    }
    bst.keys = fb.pages.len() as u32;

    let mut sst = stat(SEED_FILE);
    for (n, line) in seeds.map(|t| s_lines(t, false)).into_iter().flatten() {
        sst.rows += 1;
        let p: Vec<&str> = line.split(',').collect();
        let Some(seed) = (p.len() >= 8).then(|| parse_int::<u32>(p[0])).flatten() else { continue };
        // An unparsable or unknown type is a row error; the seed is not added.
        let Some(category) = parse_int(p[1]).and_then(CropCategory::from_i32) else {
            row_err(&mut sst, n, format!("bad seed type {:?}", p[1]));
            continue;
        };
        let growth_seconds = parse_int::<i32>(p[7]).filter(|&s| s > 0).unwrap_or(CropPlot::DEFAULT_GROWTH_SECONDS);
        if !db.crops.insert(seed, CropInfo { seed_item_id: seed, category, growth_seconds }, Dup::LastWins) {
            sst.dups += 1;
        }
    }
    keys(&mut sst, &db.crops);
    (db, fb, [sst, bst])
}

/// One planted farm slot. All times are UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CropPlot {
    /// Identity column: regenerated on every save, so not stable across saves.
    pub plot_id: u32,
    pub ff_id: u32,
    pub planter_char_id: u32,
    pub farm_actor_id: u32,
    /// 0..3
    pub furrow: u8,
    /// 0..9
    pub slot: u8,
    pub seed_item_id: u32,
    pub product_item_id: u32,
    pub product_count: u16,
    pub planted_time: NaiveDateTime,
    pub growth_seconds: i32,
    pub stages: u8,
    /// Percent.
    pub growth_rate: i32,
    /// Percent.
    pub love_rate: i32,
    pub harvested: bool,
    /// Care actions today by the planter, by ring members, by others; not persisted.
    pub care: [u8; 3],
    /// The care day of the `care` counters; not persisted.
    pub care_reset_date: NaiveDate,
}

impl Default for CropPlot {
    fn default() -> Self {
        Self {
            plot_id: 0,
            ff_id: 0,
            planter_char_id: 0,
            farm_actor_id: 0,
            furrow: 0,
            slot: 0,
            seed_item_id: 0,
            product_item_id: 0,
            product_count: 1,
            planted_time: DATETIME_MIN,
            growth_seconds: 0,
            stages: 1,
            growth_rate: 0,
            love_rate: 0,
            harvested: false,
            care: [0; 3],
            care_reset_date: DATETIME_MIN.date(),
        }
    }
}

impl CropPlot {
    /// 48 hours.
    pub const DEFAULT_GROWTH_SECONDS: i32 = 172_800;
    pub const CARE_WATER_GROWTH: i32 = 20;
    pub const CARE_WEED_GROWTH: i32 = 10;
    pub const CARE_WEED_LOVE: i32 = 10;
    pub const CARE_THIN_GROWTH: i32 = -30;
    pub const CARE_THIN_LOVE: i32 = 30;
    pub const CARE_TALK_LOVE: i32 = 20;

    /// Seconds to maturity after growth care: 100 % growth halves it, the factor never drops below 0.1.
    fn effective_growth_seconds(&self) -> f64 {
        if self.growth_seconds <= 0 {
            return 0.0;
        }
        let factor = (1.0 - f64::from(self.growth_rate) / 200.0).max(0.1);
        f64::from(self.growth_seconds) * factor
    }

    /// Seconds since planting, with millisecond precision; negative before `planted_time`.
    fn elapsed(&self, now: NaiveDateTime) -> f64 {
        (now - self.planted_time).num_milliseconds() as f64 / 1000.0
    }

    pub fn is_mature(&self, now: NaiveDateTime) -> bool {
        let total = self.effective_growth_seconds();
        total <= 0.0 || self.elapsed(now) >= total
    }

    /// 0 while growing, then 1 for the first 24 h after maturity, 2 for the next, ...
    pub fn days_since_mature(&self, now: NaiveDateTime) -> i32 {
        let total = self.effective_growth_seconds();
        let elapsed = self.elapsed(now);
        if elapsed < total { 0 } else { 1 + ((elapsed - total) / 86400.0) as i32 }
    }

    /// Current growth stage, 0-based. Can equal `stages` once mature.
    pub fn stage(&self, now: NaiveDateTime) -> u8 {
        let total = self.effective_growth_seconds();
        if self.stages == 0 || total <= 0.0 {
            return self.stages;
        }
        let elapsed = self.elapsed(now);
        if elapsed <= 0.0 {
            return 0;
        }
        let stage = (elapsed / (total / f64::from(self.stages))) as i64;
        stage.clamp(0, i64::from(self.stages)) as u8
    }

    /// Negative once mature (GM display).
    pub fn hours_to_mature(&self, now: NaiveDateTime) -> f64 {
        (self.effective_growth_seconds() - self.elapsed(now)) / 3600.0
    }

    /// The care day of `now`: days run from 09:00 to 08:59:59 of `now`'s clock.
    /// intentional: callers pass UTC, so care resets at 09:00 UTC (18:00 JST); players see that reset time.
    pub fn care_day(now: NaiveDateTime) -> NaiveDate {
        let d = now.date();
        if now.time() < chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap_or_default() {
            d - Duration::days(1)
        } else {
            d
        }
    }

    /// Zeroes the care counters when `now` is in a new care day.
    pub fn rollover_care(&mut self, now: NaiveDateTime) {
        let day = Self::care_day(now);
        if self.care_reset_date != day {
            self.care_reset_date = day;
            self.care = [0; 3];
        }
    }
}

/// The farm harvest box: at most 31 item types, 99 of each.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct HarvestBox {
    /// `(item_id, count)`, insertion order.
    pub contents: Vec<(u32, u16)>,
}

impl HarvestBox {
    pub const MAX_TYPES: usize = 31;
    pub const MAX_PER_TYPE: u16 = 99;

    /// Stores what fits and returns it; the overflow is the caller's to destroy.
    pub fn add(&mut self, item: u32, count: i32) -> u16 {
        if count <= 0 {
            return 0;
        }
        let i = match self.contents.iter().position(|e| e.0 == item) {
            Some(i) => i,
            None if self.contents.len() >= Self::MAX_TYPES => return 0,
            None => {
                self.contents.push((item, 0));
                self.contents.len() - 1
            }
        };
        let room = Self::MAX_PER_TYPE.saturating_sub(self.contents[i].1);
        let stored = room.min(u16::try_from(count).unwrap_or(u16::MAX));
        self.contents[i].1 += stored;
        stored
    }

    /// Removes up to `count`; the entry goes away at 0.
    pub fn remove(&mut self, item: u32, count: i32) -> u16 {
        let Some(i) = self.contents.iter().position(|e| e.0 == item) else { return 0 };
        if count <= 0 {
            return 0;
        }
        let removed = self.contents[i].1.min(u16::try_from(count).unwrap_or(u16::MAX));
        self.contents[i].1 -= removed;
        if self.contents[i].1 == 0 {
            self.contents.remove(i);
        }
        removed
    }

    pub fn get(&self, item: u32) -> u16 {
        self.contents.iter().find(|e| e.0 == item).map_or(0, |e| e.1)
    }

    pub fn clear(&mut self) {
        self.contents.clear();
    }
}
