//! `Table<K, V>`: rows in insertion order plus a key index. Iteration order is the file order of first insertion.

use std::collections::HashMap;
use std::hash::Hash;

/// Duplicate-key policy of a table loader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dup {
    /// The first row for a key is kept; later duplicates are dropped.
    FirstWins,
    /// A later duplicate replaces the value in place, so the key keeps its first position in iteration order.
    LastWins,
}

#[derive(Debug, Clone)]
pub struct Table<K, V> {
    rows: Vec<V>,
    index: HashMap<K, u32>,
}

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self { rows: Vec::new(), index: HashMap::new() }
    }
}

impl<K: Hash + Eq, V> Table<K, V> {
    /// Returns false when `key` already existed (a duplicate, whichever row won).
    pub fn insert(&mut self, key: K, value: V, dup: Dup) -> bool {
        if let Some(&i) = self.index.get(&key) {
            if dup == Dup::LastWins {
                self.rows[i as usize] = value;
            }
            return false;
        }
        // Unreachable: input files are capped at 64 MiB.
        let Ok(i) = u32::try_from(self.rows.len()) else { return false };
        self.rows.push(value);
        self.index.insert(key, i);
        true
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.rows[i as usize])
    }

    /// For load-time post-passes only; `GameData` is immutable once installed.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.index.get(key).map(|&i| &mut self.rows[i as usize])
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// The value for `key`, inserted as `V::default()` if absent; used for per-key lists: each row pushes onto the
    /// list of its key.
    pub fn entry_or_default(&mut self, key: K) -> &mut V
    where
        V: Default,
    {
        let i = match self.index.get(&key) {
            Some(&i) => i,
            None => {
                self.rows.push(V::default());
                let i = (self.rows.len() - 1) as u32; // see `insert`
                self.index.insert(key, i);
                i
            }
        };
        &mut self.rows[i as usize]
    }
}

impl<K, V> Table<K, V> {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Values in insertion order.
    pub fn iter(&self) -> std::slice::Iter<'_, V> {
        self.rows.iter()
    }

    pub fn rows(&self) -> &[V] {
        &self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dup_policies_keep_slot() {
        let mut t = Table::default();
        assert!(t.insert(1, "a", Dup::FirstWins));
        assert!(t.insert(2, "b", Dup::FirstWins));
        assert!(!t.insert(1, "c", Dup::FirstWins));
        assert_eq!(t.get(&1), Some(&"a"));
        assert!(!t.insert(1, "d", Dup::LastWins));
        assert_eq!(t.iter().copied().collect::<Vec<_>>(), ["d", "b"]);
        let mut l: Table<u32, Vec<u8>> = Table::default();
        l.entry_or_default(5).push(1);
        l.entry_or_default(5).push(2);
        assert_eq!(l.get(&5), Some(&vec![1, 2]));
    }
}
