use std::collections::btree_map::{Entry, VacantEntry};
use std::collections::{BTreeMap, BTreeSet};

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

/// Inserts `key` into `set` when `set` does not hold `key`.
pub fn insert_into_set_if_unique<K: Ord>(
    set: &mut BTreeSet<K>,
    key: K,
) -> Result<(), DuplicateKey<K>> {
    if set.contains(key.reference()) {
        DuplicateKey(key).wrap_err()
    } else {
        set.insert(key);
        ().wrap_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::btree_map::VacantEntry;
    use std::collections::{BTreeMap, BTreeSet};

    use super::{DuplicateKey, insert_into_set_if_unique, vacant_entry_if_unique};
    use crate::Postfix;

    #[test]
    fn a_held_key_has_no_vacant_entry_and_a_new_key_has_one() {
        let mut map = BTreeMap::from([(1, 'a')]);
        assert_eq!(
            vacant_entry_if_unique(&mut map, 1).map(VacantEntry::into_key),
            DuplicateKey(1).wrap_err()
        );
        assert_eq!(
            vacant_entry_if_unique(&mut map, 2).map(VacantEntry::into_key),
            2.wrap_ok()
        );
        assert_eq!(map, BTreeMap::from([(1, 'a')]));
    }

    #[test]
    fn a_second_insert_of_a_key_into_a_set_is_an_error() {
        let mut set = BTreeSet::new();
        assert_eq!(insert_into_set_if_unique(&mut set, 1), ().wrap_ok());
        assert_eq!(
            insert_into_set_if_unique(&mut set, 1),
            DuplicateKey(1).wrap_err()
        );
        assert_eq!(set, BTreeSet::from([1]));
    }
}
