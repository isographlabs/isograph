use pico::{Database, Storage};
use pico_macros::{Db, Singleton, memo};

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[derive(Debug, Clone, PartialEq, Eq, Singleton)]
struct Flag(bool);

#[memo]
fn calls_itself_while_flag_is_true(db: &TestDatabase) -> u32 {
    let flag = db
        .get_singleton::<Flag>()
        .expect("Expected flag to have been assigned");
    if flag.0 {
        *calls_itself_while_flag_is_true(db) + 1
    } else {
        1
    }
}

#[test]
#[should_panic(expected = "Cyclic dependency detected")]
fn memo_that_calls_itself_panics_when_it_is_not_stored() {
    let mut db = TestDatabase::default();
    db.set(Flag(true));

    calls_itself_while_flag_is_true(&db);
}

#[test]
#[should_panic(expected = "Cyclic dependency detected")]
fn memo_that_calls_itself_panics_when_it_is_stored() {
    let mut db = TestDatabase::default();
    db.set(Flag(false));
    assert_eq!(*calls_itself_while_flag_is_true(&db), 1);

    db.set(Flag(true));
    calls_itself_while_flag_is_true(&db);
}
