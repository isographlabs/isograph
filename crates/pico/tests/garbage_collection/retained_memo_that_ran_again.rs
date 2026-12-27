use pico::{Database, SourceId, Storage, retain};
use pico_macros::{Db, Source, memo};

#[derive(Db)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn retained_result_survives_a_new_run_of_its_memo() {
    let mut db = TestDatabase {
        storage: Storage::new_with_capacity(1.try_into().unwrap()),
    };
    let id = db.set(Input {
        key: "key",
        value: 1,
    });
    let result = value(&db, id);
    retain(&db, result)
        .expect("the result is stored")
        .never_garbage_collect();

    db.set(Input {
        key: "key",
        value: 2,
    });
    value(&db, id);
    most_recent_call(&db);
    db.run_garbage_collection();

    assert_eq!(*result.lookup(&db), 2);
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct Input {
    #[key]
    key: &'static str,
    value: u32,
}

#[memo(raw)]
fn value(db: &TestDatabase, id: SourceId<Input>) -> u32 {
    db.get(id).value
}

#[memo]
fn most_recent_call(_db: &TestDatabase) -> char {
    'a'
}
