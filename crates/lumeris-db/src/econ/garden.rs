//! Flying castle and flying garden models. Furniture lists hold `ActorFurniture` values; owner and rope links are
//! runtime state kept by the map server.

use std::collections::HashSet;

use chrono::NaiveDate;

use super::farm::{CropPlot, HarvestBox};
use crate::actor::ActorFurniture;
use crate::persist::{CropPlotRow, FfCrops, FfRow, FfSave, FurnitureRow};

/// Where a flying-castle furniture piece stands (persisted as `ff_furniture.place`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FfFurniturePlace {
    #[default]
    Garden = 0,
    Room = 1,
    Farm = 2,
    Fishery = 3,
    House = 4,
}

/// A ring's flying castle.
/// The derived default keeps `farm_level` 0, which [`FfGarden::farm_level`] reads as 1 (the initial level).
#[derive(Debug, Default, Clone)]
pub struct FfGarden {
    pub ff_id: u32,
    pub ring_id: u32,
    pub name: String,
    pub content: String,
    pub map_id: u32,
    pub room_map_id: u32,
    pub is_lock: bool,
    /// 0 none, 1 craftable, 3 owned (the loader sets 3).
    pub ob_mode: u8,
    /// 0 normal, 1 stagnant, 2 seized, 3 unmaintainable.
    pub health_mode: u8,
    pub level: u32,
    pub ff_exp: u32,
    pub f_level: u32,
    pub ff_f_exp: u32,
    pub su_level: u32,
    pub ff_su_exp: u32,
    pub bp_level: u32,
    pub ff_bp_exp: u32,
    pub dem_level: u32,
    pub ff_dem_exp: u32,
    pub material_point: u32,
    pub material_consume: u32,
    pub expand_point: u32,
    pub attraction_expand_steps: u32,
    pub furniture_expand_steps: u32,
    farm_level: u32,
    pub farm_harvest_count: u32,
    /// Not persisted.
    pub ep_earned_today: u32,
    /// Not persisted; the default (1970-01-01) means "never".
    pub ep_earn_date: NaiveDate,
    pub crop_plots: Vec<CropPlot>,
    pub harvest_box: HarvestBox,
    /// `farm_book` kind 0: registered product ids.
    pub book_registered: HashSet<u32>,
    /// `farm_book` kind 1: rewarded page ids.
    pub book_pages_rewarded: HashSet<u8>,
    /// Furniture lists, indexed by [`FfFurniturePlace`], list order kept.
    pub furnitures: [Vec<ActorFurniture>; 5],
    /// Highest plot id handed out by [`FfGarden::alloc_plot_id`].
    last_plot_id: u32,
    // The owner is runtime state kept by the map server.
}

impl FfGarden {
    pub const FARM_LV2_HARVESTS: u32 = 8;
    pub const FARM_LV3_HARVESTS: u32 = 50;
    pub const FARM_LV4_HARVESTS: u32 = 100;
    pub const MAX_FARM_LEVEL: u32 = 4;
    pub const EP_DAILY_EARN_CAP: u32 = 80;
    const BASE_ATTRACTION_SLOTS: u32 = 2;

    /// The farm level, never below 1.
    pub fn farm_level(&self) -> u32 {
        self.farm_level.max(1)
    }

    pub fn set_farm_level(&mut self, v: u32) {
        self.farm_level = v;
    }

    /// The level follows the harvest count and never goes down.
    pub fn recalc_farm_level(&mut self) {
        let lv = match self.farm_harvest_count {
            c if c >= Self::FARM_LV4_HARVESTS => 4,
            c if c >= Self::FARM_LV3_HARVESTS => 3,
            c if c >= Self::FARM_LV2_HARVESTS => 2,
            _ => 1,
        };
        self.farm_level = self.farm_level.max(lv);
    }

    /// One 10-slot furrow per farm level, at most 4.
    pub fn usable_furrows(&self) -> u32 {
        self.farm_level().min(Self::MAX_FARM_LEVEL)
    }

    pub fn max_attraction_count(&self) -> u32 {
        Self::BASE_ATTRACTION_SLOTS.wrapping_add(self.attraction_expand_steps)
    }

    /// Builds a castle from its `ff` row, furniture rows and crop data. A furniture place above `House` and a book
    /// page id outside 0..=255 cannot be represented; such rows are skipped with a warning.
    pub fn from_rows(ff: FfRow, furniture: Vec<FurnitureRow>, crops: FfCrops) -> Self {
        let mut f = Self {
            ff_id: ff.ff_id,
            ring_id: ff.ring_id,
            name: ff.name,
            content: ff.content,
            ob_mode: 3,
            level: ff.level,
            expand_point: ff.expand_point,
            attraction_expand_steps: ff.attraction_expand,
            furniture_expand_steps: ff.furniture_expand,
            farm_level: ff.farm_level,
            farm_harvest_count: ff.farm_harvest_count,
            ..Self::default()
        };
        for r in furniture {
            match f.furnitures.get_mut(usize::from(r.place)) {
                Some(list) => list.push(ActorFurniture::from_row(r)),
                None => tracing::warn!("ff {}: furniture place {} skipped", f.ff_id, r.place),
            }
        }
        f.crop_plots = crops.plots.into_iter().map(|r| CropPlot::from_row(f.ff_id, r)).collect();
        for (item, count) in crops.harvest {
            f.harvest_box.add(item, count);
        }
        for (kind, v) in crops.book {
            if kind == 0 {
                f.book_registered.insert(v as u32); // wrapping cast: a negative stored id becomes a large u32
            } else if let Ok(page) = u8::try_from(v) {
                f.book_pages_rewarded.insert(page);
            } else {
                tracing::warn!("ff {}: farm book page {v} skipped", f.ff_id);
            }
        }
        f
    }

    /// The rows to save for this castle (castle row, furniture, crop plots).
    /// intentional: the castle row's `name` is the ring's name. Book sets are written sorted.
    pub fn capture(&self, ring_name: &str) -> FfSave {
        let ff = FfRow {
            ff_id: self.ff_id,
            ring_id: self.ring_id,
            name: ring_name.to_owned(),
            content: self.content.clone(),
            level: self.level,
            expand_point: self.expand_point,
            attraction_expand: self.attraction_expand_steps,
            furniture_expand: self.furniture_expand_steps,
            farm_level: self.farm_level,
            farm_harvest_count: self.farm_harvest_count,
        };
        let furniture = self
            .furnitures
            .iter()
            .zip(0u8..)
            .flat_map(|(list, place)| list.iter().map(move |a| FurnitureRow::of(place, a)))
            .collect();
        let mut reg: Vec<u32> = self.book_registered.iter().copied().collect();
        reg.sort_unstable();
        let mut pages: Vec<u8> = self.book_pages_rewarded.iter().copied().collect();
        pages.sort_unstable();
        let crops = FfCrops {
            plots: self.crop_plots.iter().map(CropPlot::row).collect(),
            harvest: self.harvest_box.contents.iter().map(|&(i, n)| (i, i32::from(n))).collect(),
            book: reg.into_iter().map(|v| (0, v as i32)).chain(pages.into_iter().map(|p| (1, i32::from(p)))).collect(),
        };
        FfSave { ff, furniture, crops }
    }

    /// A fresh plot id for a newly sown plot, so it has a real id before the next reload. Ids are castle-local and
    /// above every loaded plot; `ff_save` reassigns them, which the client never notices.
    pub fn alloc_plot_id(&mut self) -> u32 {
        let max = self.crop_plots.iter().map(|p| p.plot_id).max().unwrap_or(0);
        self.last_plot_id = self.last_plot_id.max(max).wrapping_add(1);
        self.last_plot_id
    }

    /// intentional (the client sees it): no base count, the cap is the expansion steps alone.
    pub fn max_furniture_count(&self) -> u32 {
        self.furniture_expand_steps
    }
}

/// Index into [`FGarden::equipments`] (`part1..8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FGardenSlot {
    FlyingBase = 0,
    FlyingSail = 1,
    GardenFloor = 2,
    GardenModelhouse = 3,
    HouseOutsideWall = 4,
    HouseRoof = 5,
    RoomFloor = 6,
    RoomWall = 7,
}

/// Where a flying-garden furniture piece stands (persisted as `fgarden_furniture.place`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FgFurniturePlace {
    #[default]
    Garden = 0,
    Room = 1,
}

/// A flying garden.
#[derive(Debug, Clone)]
pub struct FGarden {
    pub fgarden_id: u32,
    pub map_id: u32,
    pub room_map_id: u32,
    /// Item id per [`FGardenSlot`], 0 = empty.
    pub equipments: [u32; 8],
    pub fuel: u32,
    /// 1 or 2.
    pub garden_no: u8,
    pub storage_cap: u16,
    /// Furniture lists, indexed by [`FgFurniturePlace`] (GARDEN, ROOM), list order kept.
    pub furnitures: [Vec<ActorFurniture>; 2],
    // The owner and the rope actor are runtime state kept by the map server.
}

impl Default for FGarden {
    fn default() -> Self {
        Self { fgarden_id: 0, map_id: 0, room_map_id: 0, equipments: [0; 8], fuel: 0, garden_no: 1, storage_cap: 100, furnitures: Default::default() }
    }
}

impl ActorFurniture {
    /// One `ff_furniture` / `fgarden_furniture` row.
    pub fn from_row(f: FurnitureRow) -> Self {
        let mut a = Self { item_id: f.item_id, z: f.z, x_axis: f.xaxis, y_axis: f.yaxis, z_axis: f.zaxis, motion: f.motion, ..Self::default() };
        (a.name, a.pict_id, a.x, a.y) = (f.name, f.pict_id, f.x, f.y);
        a
    }
}

impl FurnitureRow {
    pub fn of(place: u8, a: &ActorFurniture) -> Self {
        Self {
            place,
            item_id: a.item_id,
            pict_id: a.pict_id,
            x: a.x,
            y: a.y,
            z: a.z,
            xaxis: a.x_axis,
            yaxis: a.y_axis,
            zaxis: a.z_axis,
            motion: a.motion,
            name: a.name.clone(),
        }
    }
}

impl CropPlot {
    /// One crop plot row; the `ff_id` is the castle's, not the row's.
    pub fn from_row(ff_id: u32, r: CropPlotRow) -> Self {
        Self {
            plot_id: r.plot_id,
            ff_id,
            planter_char_id: r.planter_char_id,
            farm_actor_id: r.farm_actor_id,
            furrow: r.furrow,
            slot: r.slot,
            seed_item_id: r.seed_item_id,
            product_item_id: r.product_item_id,
            product_count: r.product_count,
            planted_time: r.planted_time,
            growth_seconds: r.growth_seconds,
            stages: r.stages,
            growth_rate: r.growth_rate,
            love_rate: r.love_rate,
            harvested: r.harvested,
            ..Self::default()
        }
    }

    pub fn row(&self) -> CropPlotRow {
        CropPlotRow {
            plot_id: self.plot_id,
            ff_id: self.ff_id,
            planter_char_id: self.planter_char_id,
            farm_actor_id: self.farm_actor_id,
            furrow: self.furrow,
            slot: self.slot,
            seed_item_id: self.seed_item_id,
            product_item_id: self.product_item_id,
            product_count: self.product_count,
            planted_time: self.planted_time,
            growth_seconds: self.growth_seconds,
            stages: self.stages,
            growth_rate: self.growth_rate,
            love_rate: self.love_rate,
            harvested: self.harvested,
        }
    }
}
