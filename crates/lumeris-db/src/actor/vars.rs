//! Script variable holders. `BTreeMap` keeps the var blobs deterministic.

use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

use chrono::NaiveDateTime;

use crate::bitmask::BitMask;
use crate::global::DATETIME_MIN;

/// Value a holder returns for a missing key.
pub trait VarNull: Clone + 'static {
    const NULL: &'static Self;
}

impl VarNull for i32 {
    const NULL: &'static i32 = &0;
}

impl VarNull for i64 {
    const NULL: &'static i64 = &0;
}

impl VarNull for String {
    const NULL: &'static String = &String::new();
}

/// Timestamp vars read as `DATETIME_MIN` when absent. They are not persisted and every reader treats
/// `DATETIME_MIN` as "absent", so a read need not insert.
impl VarNull for NaiveDateTime {
    const NULL: &'static NaiveDateTime = &DATETIME_MIN;
}

/// String-keyed variable holder. `h["k"]` reads without inserting; `h["k"] += n` inserts, even for
/// `n == 0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarHolder<T>(pub BTreeMap<String, T>);

impl<T> Default for VarHolder<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T: VarNull> VarHolder<T> {
    pub fn contains_key(&self, k: &str) -> bool {
        self.0.contains_key(k)
    }

    pub fn remove(&mut self, k: &str) -> bool {
        self.0.remove(k).is_some()
    }
}

impl<T: VarNull> Index<&str> for VarHolder<T> {
    type Output = T;
    fn index(&self, k: &str) -> &T {
        self.0.get(k).unwrap_or(T::NULL)
    }
}

impl<T: VarNull> IndexMut<&str> for VarHolder<T> {
    fn index_mut(&mut self, k: &str) -> &mut T {
        self.0.entry(k.to_owned()).or_insert_with(|| T::NULL.clone())
    }
}

/// Mask variables (`a_mask`, `c_mask`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaskVars(pub BTreeMap<String, BitMask>);

/// A typed view of one mask variable; the script flag enums implement it.
pub trait MaskFlags: Copy {
    const KEY: &'static str;
    fn bits(self) -> i32;
}

impl MaskVars {
    /// Reads never insert, so reading a missing key does not create a zero mask that would then be saved.
    pub fn get(&self, k: &str) -> BitMask {
        self.0.get(k).copied().unwrap_or_default()
    }

    /// Write access; inserts a zero mask for a missing key.
    pub fn get_mut(&mut self, k: &str) -> &mut BitMask {
        self.0.entry(k.to_owned()).or_default()
    }

    pub fn test(&self, k: &str, mask: i32) -> bool {
        self.get(k).test(mask)
    }

    /// Sets or clears `mask` under `k`, including the multi-bit XOR quirk of [`BitMask::set_value`].
    pub fn set_value(&mut self, k: &str, mask: i32, on: bool) {
        self.get_mut(k).set_value(mask, on);
    }

    pub fn test_flag<F: MaskFlags>(&self, f: F) -> bool {
        self.test(F::KEY, f.bits())
    }

    pub fn set_flag<F: MaskFlags>(&mut self, f: F, on: bool) {
        self.set_value(F::KEY, f.bits(), on);
    }
}

/// Nested-map variable holder (`a_dict`, `ci_dict`): `get_mut` inserts a default value for a missing
/// key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarHolderA<K, T>(pub BTreeMap<K, T>);

impl<K, T> Default for VarHolderA<K, T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<K: Ord, T: Default> VarHolderA<K, T> {
    /// Entry for `k`, inserting a default one when missing.
    pub fn get_mut(&mut self, k: K) -> &mut T {
        self.0.entry(k).or_default()
    }

    pub fn peek(&self, k: &K) -> Option<&T> {
        self.0.get(k)
    }
}
