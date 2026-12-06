//! `SlotDict`: a map that iterates in entry-slot order. The order reaches the client (skill lists 0x0226 / 0x022E,
//! player shop items): `remove` frees the slot onto a LIFO free list and the next insert reuses the most recently
//! freed slot.

use std::borrow::Borrow;

/// Lookups are linear: the maps that need slot order hold at most a few hundred entries.
#[derive(Debug, Clone)]
pub struct SlotDict<K, V> {
    slots: Vec<Option<(K, V)>>,
    free: Vec<usize>,
}

impl<K, V> Default for SlotDict<K, V> {
    fn default() -> Self {
        Self { slots: Vec::new(), free: Vec::new() }
    }
}

impl<K: PartialEq, V> SlotDict<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    fn pos<Q: PartialEq + ?Sized>(&self, k: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        self.slots.iter().position(|s| s.as_ref().is_some_and(|(sk, _)| sk.borrow() == k))
    }

    pub fn get<Q: PartialEq + ?Sized>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.iter().find(|(sk, _)| (*sk).borrow() == k).map(|(_, v)| v)
    }

    pub fn get_mut<Q: PartialEq + ?Sized>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.iter_mut().find(|(sk, _)| (*sk).borrow() == k).map(|(_, v)| v)
    }

    pub fn contains_key<Q: PartialEq + ?Sized>(&self, k: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.pos(k).is_some()
    }

    /// Inserts or overwrites: an existing key keeps its slot; returns the old value.
    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        if let Some(i) = self.pos(&k) {
            return self.slots[i].replace((k, v)).map(|(_, old)| old);
        }
        match self.free.pop() {
            Some(i) => self.slots[i] = Some((k, v)),
            None => self.slots.push(Some((k, v))),
        }
        None
    }

    pub fn remove<Q: PartialEq + ?Sized>(&mut self, k: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let i = self.pos(k)?;
        self.free.push(i);
        self.slots[i].take().map(|(_, v)| v)
    }
}

impl<K, V> SlotDict<K, V> {
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        self.slots.clear();
        self.free.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().flatten().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.slots.iter_mut().flatten().map(|(k, v)| (&*k, v))
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.iter_mut().map(|(_, v)| v)
    }
}

impl<K: PartialEq, V> FromIterator<(K, V)> for SlotDict<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(it: I) -> Self {
        let mut d = Self::new();
        for (k, v) in it {
            d.insert(k, v);
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::SlotDict;

    #[test]
    fn freed_slot_is_reused_lifo() {
        let mut d: SlotDict<u32, ()> = [3, 1, 2, 5].into_iter().map(|k| (k, ())).collect();
        d.remove(&1);
        d.remove(&5);
        d.insert(9, ());
        d.insert(7, ());
        d.insert(4, ());
        d.insert(3, ());
        assert_eq!(d.keys().copied().collect::<Vec<_>>(), [3, 7, 2, 9, 4]);
        assert_eq!(d.len(), 5);
        d.clear();
        d.insert(8, ());
        assert_eq!((d.keys().copied().collect::<Vec<_>>(), d.remove(&0)), (vec![8], None));
    }
}
