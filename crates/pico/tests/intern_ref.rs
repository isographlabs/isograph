use std::rc::Rc;

use pico::{Database, MemoRef, MemoRefPostfix, SourceId, Storage, clear_retain, retain};
use pico_macros::{Db, Singleton, Source, memo};
use prelude::Postfix;
use thiserror::Error;

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[test]
fn intern_ref() {
    let mut db = TestDatabase::default();

    let id = db.set(Input {
        key: "key",
        value: "asdf".to_string(),
    });

    let memoized_result = process_input(&db, id);
    let memo_ref = *memoized_result.as_ref().unwrap();
    assert_eq!(*memo_ref.lookup(&db), 'a');
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct Input {
    #[key]
    pub key: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
enum FirstLetterError {
    #[error("empty string")]
    EmptyString,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
enum ProcessInputError {
    #[error("cannot process input")]
    ReadError(#[from] FirstLetterError),
}

#[memo(raw)]
fn first_letter(db: &TestDatabase, input_id: SourceId<Input>) -> Result<char, FirstLetterError> {
    db.get(input_id)
        .value
        .chars()
        .next()
        .ok_or(FirstLetterError::EmptyString)
}

#[memo]
fn process_input(
    db: &TestDatabase,
    input_id: SourceId<Input>,
) -> Result<MemoRef<char>, ProcessInputError> {
    let result = first_letter(db, input_id).try_lookup(db)?;
    pico::intern_ref(db, result).wrap_ok()
}

#[memo]
fn tracked_length(db: &TestDatabase, handle: MemoRef<String>) -> usize {
    handle.lookup_tracked(db).len()
}

#[test]
fn a_memo_can_read_an_interned_reference_passed_as_a_parameter() {
    let db = TestDatabase::default();
    let value = String::from("memo");
    let handle = db.intern_ref(&value);
    assert_eq!(*tracked_length(&db, handle), 4);
}

#[test]
fn the_interned_value_outlives_a_local_owner() {
    let db = TestDatabase::default();
    let value = Rc::new(String::from("local"));
    let witness = Rc::downgrade(&value);
    let handle = value.interned_ref(&db);
    drop(value);
    assert!(witness.upgrade().is_some());
    assert_eq!(handle.lookup(&db).as_str(), "local");
}

#[derive(PartialEq, Eq, Singleton)]
struct Name(Rc<str>);

#[test]
fn replacing_a_source_preserves_the_value_of_an_interned_field() {
    let mut db = TestDatabase::default();
    let id = db.set(Name(Rc::from("first")));
    let name = db.get(id).0.reference();
    let witness = Rc::downgrade(name);
    let handle = db.intern_ref(name);

    db.set(Name(Rc::from("second")));

    assert!(witness.upgrade().is_some());
    assert_eq!(handle.lookup_tracked(&db).as_ref(), "first");
}

#[test]
fn a_retained_projection_survives_collection_of_its_parent() {
    let mut db = TestDatabase::default();
    let parent = db.intern_value((Rc::new(7),));
    let field = parent.lookup(&db).0.reference();
    let witness = Rc::downgrade(field);
    let handle = db.intern_ref(field);
    let retained = retain(&db, handle).expect("the result is stored");

    db.run_garbage_collection();
    clear_retain(&db, retained);

    assert!(witness.upgrade().is_some());
    assert_eq!(**handle.lookup(&db), 7);
    db.run_garbage_collection();
    assert!(witness.upgrade().is_none());
}

#[test]
fn an_equal_value_in_a_later_epoch_cannot_redirect_a_handle_to_a_local() {
    let mut db = TestDatabase::default();
    let first = String::from("same");
    let handle = db.intern_ref(&first);
    db.set(Name(Rc::from("new epoch")));
    let local = String::from("same");
    assert_eq!(handle, db.intern_ref(&local));
    assert!(!std::ptr::eq(handle.lookup(&db), &local));
}

#[test]
fn an_equal_value_in_the_same_epoch_can_outlive_the_first_owner() {
    let db = TestDatabase::default();
    let first = Rc::new(1);
    let second = Rc::new(1);
    let handle = db.intern_ref(&first);
    let equal = db.intern_ref(&second);
    assert_eq!(handle, equal);
    let witness = Rc::downgrade(equal.lookup(&db));
    drop(first);

    assert!(witness.upgrade().is_some());
    assert_eq!(**equal.lookup(&db), 1);
}

#[test]
fn a_handle_round_tripped_through_a_memo_parameter_keeps_its_hash() {
    let db = TestDatabase::default();
    let value = String::from("parameter");
    let original = db.intern_ref(&value);
    let restored = MemoRef::new(pico::ParamId::from(original).to());
    assert_eq!(original, restored);
    assert_eq!(
        pico::macro_fns::hash(&original),
        pico::macro_fns::hash(&restored),
    );
}
