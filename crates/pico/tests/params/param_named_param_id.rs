use pico::Storage;
use pico_macros::{Db, memo};

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn param_named_param_id() {
    let db = TestDatabase::default();

    assert_eq!(*second_param(&db, 0, 1), 1);
}

#[memo]
fn second_param(_db: &TestDatabase, _first: u32, param_id: u32) -> u32 {
    param_id
}
