use std::collections::BTreeMap;
use std::collections::btree_map::{Entry, VacantEntry};

use crate::Postfix;

/// A key that the map already holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DuplicateKey<K>(pub K);

/// The vacant entry for `key`, when `map` does not hold `key`.
pub fn vacant_entry_if_unique<K: Ord + Clone, V>(
    map: &mut BTreeMap<K, V>,
    key: K,
) -> Result<VacantEntry<'_, K, V>, DuplicateKey<K>> {
    match map.entry(key) {
        Entry::Vacant(vacant) => vacant.wrap_ok(),
        Entry::Occupied(occupied) => DuplicateKey(occupied.key().clone()).wrap_err(),
    }
}

/// Inserts `value` under `key` when `map` does not hold `key`. A key that the
/// map holds keeps its value.
pub fn insert_if_unique<K: Ord + Clone, V>(
    map: &mut BTreeMap<K, V>,
    key: K,
    value: V,
) -> Result<&mut V, DuplicateKey<K>> {
    vacant_entry_if_unique(map, key).map(|entry| entry.insert(value))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{DuplicateKey, insert_if_unique, vacant_entry_if_unique};
    use crate::Postfix;

    #[test]
    fn a_second_insert_of_a_key_is_an_error_and_keeps_the_first_value() {
        let mut map = BTreeMap::new();
        assert_eq!(insert_if_unique(&mut map, 1, 'a'), (&mut 'a').wrap_ok());
        assert_eq!(
            insert_if_unique(&mut map, 1, 'b'),
            DuplicateKey(1).wrap_err()
        );
        assert_eq!(map, BTreeMap::from([(1, 'a')]));
    }

    #[test]
    fn a_held_key_has_no_vacant_entry_and_a_new_key_has_one() {
        let mut map = BTreeMap::from([(1, 'a')]);
        assert_eq!(
            vacant_entry_if_unique(&mut map, 1).map(|entry| entry.into_key()),
            DuplicateKey(1).wrap_err()
        );
        assert_eq!(
            vacant_entry_if_unique(&mut map, 2).map(|entry| entry.into_key()),
            2.wrap_ok()
        );
        assert_eq!(map, BTreeMap::from([(1, 'a')]));
    }
}
