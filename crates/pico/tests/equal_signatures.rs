use std::any::type_name;

use pico::Storage;
use pico_macros::{Db, memo};

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

mod first {
    use super::{TestDatabase, memo};

    #[memo]
    pub fn answer(_db: &TestDatabase) -> u32 {
        1
    }
}

mod second {
    use super::{TestDatabase, memo};

    #[memo]
    pub fn answer(_db: &TestDatabase) -> u32 {
        2
    }
}

#[memo]
fn name_of<T>(_db: &TestDatabase) -> &'static str {
    type_name::<T>()
}

#[test]
fn memos_with_equal_signatures_have_separate_results() {
    let db = TestDatabase::default();

    assert_eq!(*first::answer(&db), 1);
    assert_eq!(*second::answer(&db), 2);

    assert_eq!(*name_of::<u8>(&db), "u8");
    assert_eq!(*name_of::<u16>(&db), "u16");
}
