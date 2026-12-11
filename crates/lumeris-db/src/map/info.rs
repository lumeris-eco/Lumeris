//! `MapInfo`, `MapFlags`, `NoSpawnZone`.

use std::collections::HashMap;

use crate::global::{Element, ElementArray};

/// Map flag bits. Unknown bits are kept (the raw parsed i32).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapFlags(pub i32);

impl MapFlags {
    pub const HEALING: MapFlags = MapFlags(0x01);
    pub const COLD: MapFlags = MapFlags(0x02);
    pub const HOT: MapFlags = MapFlags(0x04);
    pub const WET: MapFlags = MapFlags(0x08);
    pub const WRP: MapFlags = MapFlags(0x10);
    pub const DOMINION: MapFlags = MapFlags(0x20);
    pub const FGARDEN: MapFlags = MapFlags(0x40);

    /// Any bit of `m` set.
    pub fn test(self, m: MapFlags) -> bool {
        self.0 & m.0 != 0
    }
}

/// A circle where mobs do not spawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoSpawnZone {
    pub x: u8,
    pub y: u8,
    pub radius: u8,
}

/// One element grid. 98 % of the shipped planes hold a single value, so they stay `Uniform`.
/// A plane becomes `Grid` on its first runtime write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementPlane {
    Uniform(u8),
    /// Row-major, `y * width + x`.
    Grid(Box<[u8]>),
}

impl Default for ElementPlane {
    fn default() -> Self {
        Self::Uniform(0)
    }
}

impl ElementPlane {
    /// `None` outside the grid.
    pub fn get(&self, width: u16, x: u8, y: u8) -> Option<u8> {
        match self {
            Self::Uniform(v) => Some(*v),
            Self::Grid(g) => g.get(usize::from(y) * usize::from(width) + usize::from(x)).copied(),
        }
    }
}

/// Static data of one map. The unknown header fields are not kept.
#[derive(Debug, Default, Clone)]
pub struct MapInfo {
    /// From the zip entry file name, not the header.
    pub id: u32,
    /// Header name, overwritten by `mapname.csv`.
    pub name: String,
    /// Invariant: `1..=256`.
    pub width: u16,
    /// Invariant: `1..=256`.
    pub height: u16,
    /// Fishing grid, sparse: key `y * width + x`, non-zero values only.
    pub fish: HashMap<u16, u32>,
    /// Row-major. 0 impassable, 2 passable, 4 cannot see past.
    pub walkable: Box<[u8]>,
    /// Cells passable in the map file that an object footprint (`MapObjects.dat`) made impassable in `walkable`.
    pub object_cells: std::collections::HashSet<u16>,
    /// One grid per element.
    pub elements: ElementArray<ElementPlane>,
    /// File order.
    pub no_spawn_zones: Vec<NoSpawnZone>,
    /// Index = gather type ordinal, minutes, 0 = absent.
    pub gather_interval: [u16; 8],
    /// Event id → tiles carrying it, in scan order.
    pub events: HashMap<u32, Vec<(u8, u8)>>,
    pub flags: MapFlags,
}

impl MapInfo {
    fn cell(&self, x: u8, y: u8) -> Option<usize> {
        (u16::from(x) < self.width && u16::from(y) < self.height)
            .then(|| usize::from(y) * usize::from(self.width) + usize::from(x))
    }

    /// `canfish[x, y]`: 0 when unset or out of range.
    pub fn canfish(&self, x: u8, y: u8) -> u32 {
        self.cell(x, y).and_then(|i| self.fish.get(&(i as u16)).copied()).unwrap_or(0)
    }

    /// `walkable[x, y]`; `None` out of range.
    pub fn walkable_at(&self, x: u8, y: u8) -> Option<u8> {
        self.cell(x, y).and_then(|i| self.walkable.get(i).copied())
    }

    /// Passable in the map file itself (the client's tile grid), object footprints ignored; `None` out of range.
    pub fn tile_passable_at(&self, x: u8, y: u8) -> Option<bool> {
        let i = self.cell(x, y)?;
        Some(self.walkable.get(i).is_some_and(|&c| c != 0) || self.object_cells.contains(&(i as u16)))
    }

    /// Field element of a tile; `None` out of range.
    pub fn element_at(&self, e: Element, x: u8, y: u8) -> Option<u8> {
        self.cell(x, y)?;
        self.elements[e].get(self.width, x, y)
    }

    /// True when `(x, y)` lies in a no-spawn zone: inclusive circle test in i32.
    pub fn is_in_no_spawn_zone(&self, x: u8, y: u8) -> bool {
        self.no_spawn_zones.iter().any(|z| {
            let (dx, dy, r) = (i32::from(x) - i32::from(z.x), i32::from(y) - i32::from(z.y), i32::from(z.radius));
            dx * dx + dy * dy <= r * r
        })
    }
}
