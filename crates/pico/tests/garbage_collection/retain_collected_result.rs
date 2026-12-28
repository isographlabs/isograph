use pico::{Database, Storage, retain};
use pico_macros::{Db, memo};

#[derive(Db)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn retain_returns_none_if_the_result_was_collected() {
    let mut db = TestDatabase {
        storage: Storage::new_with_capacity(1.try_into().unwrap()),
    };
    let collected = memoized_a(&db);
    memoized_b(&db);
    db.run_garbage_collection();

    assert!(retain(&db, collected).is_none());
}

#[memo(raw)]
fn memoized_a(_db: &TestDatabase) -> char {
    'a'
}

#[memo]
fn memoized_b(_db: &TestDatabase) -> char {
    'b'
}
