use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::{AtomicBool, Ordering},
};

use pico::{Database, SourceId, Storage};
use pico_macros::{Db, Source, memo};

static HAS_COMPARED: AtomicBool = AtomicBool::new(false);

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn memo_is_invoked_again_after_its_comparison_panicked() {
    let mut db = TestDatabase::default();
    let id = db.set(Input {
        key: "key",
        value: 1,
    });
    value(&db, id);

    db.set(Input {
        key: "key",
        value: 2,
    });
    catch_unwind(AssertUnwindSafe(|| {
        value(&db, id);
    }))
    .expect_err("the first comparison panics");

    assert_eq!(value(&db, id).0, 2);
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct Input {
    #[key]
    key: &'static str,
    value: u32,
}

struct PanicsInFirstComparison(u32);

impl PartialEq for PanicsInFirstComparison {
    fn eq(&self, other: &Self) -> bool {
        assert!(HAS_COMPARED.swap(true, Ordering::SeqCst));
        self.0 == other.0
    }
}

#[memo]
fn value(db: &TestDatabase, id: SourceId<Input>) -> PanicsInFirstComparison {
    PanicsInFirstComparison(db.get(id).value)
}
