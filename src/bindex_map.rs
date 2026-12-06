//! A map with two independent key indexes.
//!
//! Each [`BindexMap`] entry stores one value under two keys. Each key must be
//! unique within its own index, and either key can be used to look up or remove
//! the entry.
//!
//! Available with the `bindex_map` Cargo feature.

use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, RandomState};

use slab::Slab;

type SlabKey = usize;

#[derive(Debug, Clone)]
struct SlotEntry<K1, K2, V> {
    key1: K1,
    key2: K2,
    value: V,
}

#[derive(Debug, Clone)]
pub struct BindexMap<K1, K2, V, H = RandomState> {
    slab: Slab<SlotEntry<K1, K2, V>>,
    index1: HashMap<K1, SlabKey, H>,
    index2: HashMap<K2, SlabKey, H>,
}

impl<K1, K2, V> BindexMap<K1, K2, V, RandomState> {
    /// Creates an empty map with the default hash builder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slab: Slab::new(),
            index1: HashMap::new(),
            index2: HashMap::new(),
        }
    }

    /// Creates an empty map with the default hash builder and room for at least
    /// `capacity` entries without reallocating.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            slab: Slab::with_capacity(capacity),
            index1: HashMap::with_capacity(capacity),
            index2: HashMap::with_capacity(capacity),
        }
    }
}

impl<K1, K2, V, H> BindexMap<K1, K2, V, H> {
    /// Creates an empty map with the supplied hash builder.
    #[must_use]
    pub fn with_hasher(hasher: H) -> Self
    where
        H: BuildHasher + Clone,
    {
        Self {
            slab: Slab::new(),
            index1: HashMap::with_hasher(hasher.clone()),
            index2: HashMap::with_hasher(hasher),
        }
    }

    /// Creates an empty map with the supplied hash builder and room for at least
    /// `capacity` entries without reallocating.
    #[must_use]
    pub fn with_capacity_and_hasher(capacity: usize, hasher: H) -> Self
    where
        H: BuildHasher + Clone,
    {
        Self {
            slab: Slab::with_capacity(capacity),
            index1: HashMap::with_capacity_and_hasher(capacity, hasher.clone()),
            index2: HashMap::with_capacity_and_hasher(capacity, hasher),
        }
    }

    /// Returns the number of entries in the map.
    pub fn len(&self) -> usize {
        self.slab.len()
    }

    /// Returns `true` if the map contains no entries.
    pub fn is_empty(&self) -> bool {
        self.slab.is_empty()
    }

    /// Removes all entries from the map while retaining its allocated capacity.
    pub fn clear(&mut self) {
        self.slab.clear();
        self.index1.clear();
        self.index2.clear();
    }

    /// Iterates over both keys and the value of each entry in arbitrary order.
    pub fn iter(&self) -> impl Iterator<Item = (&K1, &K2, &V)> {
        self.slab
            .iter()
            .map(|(_, entry)| (&entry.key1, &entry.key2, &entry.value))
    }

    /// Iterates over both keys and a mutable reference to the value of each entry
    /// in arbitrary order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K1, &K2, &mut V)> {
        self.slab
            .iter_mut()
            .map(|(_, entry)| (&entry.key1, &entry.key2, &mut entry.value))
    }
}

impl<K1, K2, V, H> BindexMap<K1, K2, V, H>
where
    K1: Eq + Hash,
    K2: Eq + Hash,
    H: BuildHasher,
{
    /// Inserts a value under two keys. Each key must be unique in its own index.
    ///
    /// # Errors
    ///
    /// If either key is already present in its index, returns the supplied
    /// `(k1, k2, value)` and leaves the map unchanged.
    pub fn insert(&mut self, k1: K1, k2: K2, value: V) -> Result<(), (K1, K2, V)>
    where
        K1: Clone,
        K2: Clone,
    {
        if self.index1.contains_key(&k1) || self.index2.contains_key(&k2) {
            return Err((k1, k2, value));
        }

        let entry = SlotEntry {
            key1: k1.clone(),
            key2: k2.clone(),
            value,
        };

        let idx = self.slab.insert(entry);
        self.index1.insert(k1, idx);
        self.index2.insert(k2, idx);

        Ok(())
    }

    /// Reserves room for at least `additional` more entries without reallocating.
    ///
    /// # Panics
    ///
    /// Panics if the new capacity exceeds `isize::MAX` bytes.
    pub fn reserve(&mut self, additional: usize) {
        self.slab.reserve(additional);
        self.index1.reserve(additional);
        self.index2.reserve(additional);
    }

    /// Returns `true` if the first index contains `k1`.
    pub fn contains_k1<Q>(&self, k1: &Q) -> bool
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.index1.contains_key(k1)
    }

    /// Returns `true` if the second index contains `k2`.
    pub fn contains_k2<Q>(&self, k2: &Q) -> bool
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.index2.contains_key(k2)
    }

    /// Returns a reference to the value for `k1`, or `None` if the first key is absent.
    pub fn get_by_k1<Q>(&self, k1: &Q) -> Option<&V>
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry(&self.slab, &self.index1, k1).map(|e| &e.value)
    }

    /// Returns a reference to the value for `k2`, or `None` if the second key is absent.
    pub fn get_by_k2<Q>(&self, k2: &Q) -> Option<&V>
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry(&self.slab, &self.index2, k2).map(|e| &e.value)
    }

    /// Returns a mutable reference to the value for `k1`, or `None` if the first key is absent.
    pub fn get_mut_by_k1<Q>(&mut self, k1: &Q) -> Option<&mut V>
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry_mut(&mut self.slab, &self.index1, k1).map(|e| &mut e.value)
    }

    /// Returns a mutable reference to the value for `k2`, or `None` if the second key is absent.
    pub fn get_mut_by_k2<Q>(&mut self, k2: &Q) -> Option<&mut V>
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry_mut(&mut self.slab, &self.index2, k2).map(|e| &mut e.value)
    }

    /// Returns references to both keys and the value for `k1`, or `None` if the first key is absent.
    pub fn get_entry_by_k1<Q>(&self, k1: &Q) -> Option<(&K1, &K2, &V)>
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry(&self.slab, &self.index1, k1).map(|e| (&e.key1, &e.key2, &e.value))
    }

    /// Returns references to both keys and the value for `k2`, or `None` if the second key is absent.
    pub fn get_entry_by_k2<Q>(&self, k2: &Q) -> Option<(&K1, &K2, &V)>
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry(&self.slab, &self.index2, k2).map(|e| (&e.key1, &e.key2, &e.value))
    }

    /// Returns both keys and a mutable reference to the value for `k1`,
    /// or `None` if the first key is absent.
    pub fn get_mut_entry_by_k1<Q>(&mut self, k1: &Q) -> Option<(&K1, &K2, &mut V)>
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry_mut(&mut self.slab, &self.index1, k1)
            .map(|e| (&e.key1, &e.key2, &mut e.value))
    }

    /// Returns both keys and a mutable reference to the value for `k2`,
    /// or `None` if the second key is absent.
    pub fn get_mut_entry_by_k2<Q>(&mut self, k2: &Q) -> Option<(&K1, &K2, &mut V)>
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        Self::find_entry_mut(&mut self.slab, &self.index2, k2)
            .map(|e| (&e.key1, &e.key2, &mut e.value))
    }

    /// Removes the entry for `k1` from both indices and returns its keys and value.
    /// Returns `None` if the first key is absent.
    pub fn remove_by_k1<Q>(&mut self, k1: &Q) -> Option<(K1, K2, V)>
    where
        K1: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let idx = self.index1.remove(k1)?;
        let entry = self.slab.remove(idx);
        self.index2.remove(&entry.key2).unwrap();
        Some((entry.key1, entry.key2, entry.value))
    }

    /// Removes the entry for `k2` from both indices and returns its keys and value.
    /// Returns `None` if the second key is absent.
    pub fn remove_by_k2<Q>(&mut self, k2: &Q) -> Option<(K1, K2, V)>
    where
        K2: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let idx = self.index2.remove(k2)?;
        let entry = self.slab.remove(idx);
        self.index1.remove(&entry.key1).unwrap();
        Some((entry.key1, entry.key2, entry.value))
    }

    fn find_entry<'a, K, Q>(
        slab: &'a Slab<SlotEntry<K1, K2, V>>,
        index: &HashMap<K, SlabKey, H>,
        key: &Q,
    ) -> Option<&'a SlotEntry<K1, K2, V>>
    where
        K: Eq + Hash + Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let &idx = index.get(key)?;
        Some(slab.get(idx).unwrap())
    }

    fn find_entry_mut<'a, K, Q>(
        slab: &'a mut Slab<SlotEntry<K1, K2, V>>,
        index: &HashMap<K, SlabKey, H>,
        key: &Q,
    ) -> Option<&'a mut SlotEntry<K1, K2, V>>
    where
        K: Eq + Hash + Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let &idx = index.get(key)?;
        Some(slab.get_mut(idx).unwrap())
    }
}

impl<K1, K2, V> Default for BindexMap<K1, K2, V, RandomState> {
    /// Creates an empty map with the default hash builder.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasherDefault, DefaultHasher};

    #[test]
    fn looks_up_entries_by_either_borrowed_key() {
        let mut map = BindexMap::new();
        map.insert(String::from("alpha"), String::from("one"), 10)
            .unwrap();
        map.insert(String::from("beta"), String::from("two"), 20)
            .unwrap();

        assert_eq!(map.len(), 2);
        assert!(!map.is_empty());
        assert!(map.contains_k1("alpha"));
        assert!(map.contains_k2("two"));
        assert!(!map.contains_k1("one"));
        assert!(!map.contains_k2("beta"));
        assert_eq!(map.get_by_k1("alpha"), Some(&10));
        assert_eq!(map.get_by_k2("two"), Some(&20));
        assert_eq!(map.get_by_k1("missing"), None);
        assert_eq!(map.get_by_k2("missing"), None);

        let (key1, key2, value) = map.get_entry_by_k1("beta").unwrap();
        assert_eq!((key1.as_str(), key2.as_str(), *value), ("beta", "two", 20));
        let (key1, key2, value) = map.get_entry_by_k2("one").unwrap();
        assert_eq!((key1.as_str(), key2.as_str(), *value), ("alpha", "one", 10));
        assert_eq!(map.get_entry_by_k1("missing"), None);
        assert_eq!(map.get_entry_by_k2("missing"), None);

        let (key1, key2, value) = map.get_mut_entry_by_k1("alpha").unwrap();
        assert_eq!((key1.as_str(), key2.as_str()), ("alpha", "one"));
        *value += 1;

        let (key1, key2, value) = map.get_mut_entry_by_k2("one").unwrap();
        assert_eq!((key1.as_str(), key2.as_str(), *value), ("alpha", "one", 11));
        *value += 2;

        assert_eq!(map.get_by_k1("alpha"), Some(&13));
        assert_eq!(map.get_mut_entry_by_k1("missing"), None);
        assert_eq!(map.get_mut_entry_by_k2("missing"), None);
    }

    #[test]
    fn rejects_duplicate_keys_in_either_index() {
        let mut map = BindexMap::new();
        map.insert(1, 2, "first").unwrap();
        map.insert(2, 1, "second").unwrap();

        assert_eq!(map.insert(1, 3, "duplicate"), Err((1, 3, "duplicate")));
        assert_eq!(map.insert(3, 2, "duplicate"), Err((3, 2, "duplicate")));
        assert_eq!(map.insert(1, 1, "duplicate"), Err((1, 1, "duplicate")));

        assert_eq!(map.len(), 2);
        assert_eq!(map.get_entry_by_k1(&1), Some((&1, &2, &"first")));
        assert_eq!(map.get_entry_by_k1(&2), Some((&2, &1, &"second")));
        assert_eq!(map.get_entry_by_k2(&2), Some((&1, &2, &"first")));
        assert_eq!(map.get_entry_by_k2(&1), Some((&2, &1, &"second")));
        assert!(!map.contains_k1(&3));
        assert!(!map.contains_k2(&3));
    }

    #[test]
    fn mutations_are_visible_through_both_indices_and_iteration() {
        let mut map = BindexMap::with_capacity(2);
        map.insert(1, "one", 10).unwrap();
        map.insert(2, "two", 20).unwrap();

        *map.get_mut_by_k1(&1).unwrap() += 1;
        assert_eq!(map.get_by_k2("one"), Some(&11));
        *map.get_mut_by_k2("two").unwrap() += 2;
        assert_eq!(map.get_by_k1(&2), Some(&22));
        assert_eq!(map.get_mut_by_k1(&3), None);
        assert_eq!(map.get_mut_by_k2("missing"), None);

        for (&key1, _, value) in map.iter_mut() {
            *value += key1;
        }

        let mut entries: Vec<_> = map
            .iter()
            .map(|(&k1, &k2, &value)| (k1, k2, value))
            .collect();
        entries.sort_unstable();
        assert_eq!(entries, [(1, "one", 12), (2, "two", 24)]);
        assert_eq!(map.get_by_k1(&1), Some(&12));
        assert_eq!(map.get_by_k2("two"), Some(&24));
    }

    #[test]
    fn removing_by_either_key_clears_both_indices() {
        let mut map = BindexMap::new();
        map.insert(String::from("alpha"), String::from("one"), 10)
            .unwrap();
        map.insert(String::from("beta"), String::from("two"), 20)
            .unwrap();

        assert_eq!(map.remove_by_k1("missing"), None);
        assert_eq!(map.remove_by_k2("missing"), None);
        assert_eq!(
            map.remove_by_k1("alpha"),
            Some(("alpha".into(), "one".into(), 10))
        );
        assert_eq!(map.len(), 1);
        assert_eq!(map.get_by_k1("beta"), Some(&20));
        assert_eq!(
            map.remove_by_k2("two"),
            Some(("beta".into(), "two".into(), 20))
        );
        assert!(map.is_empty());

        map.insert(String::from("gamma"), String::from("three"), 30)
            .unwrap();
        assert!(!map.contains_k1("alpha"));
        assert!(!map.contains_k2("one"));
        assert!(!map.contains_k1("beta"));
        assert!(!map.contains_k2("two"));
        map.insert(String::from("alpha"), String::from("two"), 40)
            .unwrap();
        assert_eq!(map.get_by_k1("alpha"), Some(&40));
        assert_eq!(map.get_by_k2("two"), Some(&40));
    }

    #[test]
    fn clear_empties_the_map_and_releases_keys_for_reuse() {
        let mut map = BindexMap::default();
        assert!(map.is_empty());
        map.insert(1, "one", 10).unwrap();
        map.insert(2, "two", 20).unwrap();
        map.remove_by_k1(&1).unwrap();

        map.clear();

        assert!(map.is_empty());
        assert_eq!(map.len(), 0);
        assert_eq!(map.iter().next(), None);
        assert!(!map.contains_k1(&2));
        assert!(!map.contains_k2("two"));
        map.insert(2, "two", 30).unwrap();
        assert_eq!(map.get_by_k1(&2), Some(&30));
        assert_eq!(map.get_by_k2("two"), Some(&30));
    }

    #[test]
    fn reserve_preserves_entries_in_both_indices() {
        type TestHasher = BuildHasherDefault<DefaultHasher>;

        let maps = [
            BindexMap::with_hasher(TestHasher::default()),
            BindexMap::with_capacity_and_hasher(1, TestHasher::default()),
        ];

        for mut map in maps {
            map.insert(1, "one", 10).unwrap();
            map.reserve(32);
            map.insert(2, "two", 20).unwrap();

            assert_eq!(map.len(), 2);
            assert_eq!(map.get_by_k1(&1), Some(&10));
            assert_eq!(map.get_by_k2("one"), Some(&10));
            assert_eq!(map.get_by_k1(&2), Some(&20));
            assert_eq!(map.get_by_k2("two"), Some(&20));
        }
    }
}
