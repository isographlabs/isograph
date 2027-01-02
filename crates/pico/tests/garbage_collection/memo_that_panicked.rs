use std::panic::{AssertUnwindSafe, catch_unwind};

use pico::{Database, Storage};
use pico_macros::{Db, memo};

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn collection_succeeds_after_a_memo_panicked() {
    let mut db = TestDatabase::default();
    catch_unwind(AssertUnwindSafe(|| {
        panics(&db);
    }))
    .expect_err("the memo panics");

    db.run_garbage_collection();
}

#[memo]
fn panics(_db: &TestDatabase) -> u32 {
    panic!("this memo has no result")
}
