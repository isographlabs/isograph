use std::collections::BTreeSet;

use crate::Postfix;

/// A key that the set already holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DuplicateKey<K>(pub K);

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
    use std::collections::BTreeSet;

    use super::{DuplicateKey, insert_into_set_if_unique};
    use crate::Postfix;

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
