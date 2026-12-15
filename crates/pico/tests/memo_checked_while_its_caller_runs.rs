use std::sync::atomic::{AtomicUsize, Ordering};

use pico::{Database, Storage};
use pico_macros::{Db, Singleton, memo};

static OUTER_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[derive(Db, Default)]
struct TestDatabase {
    storage: Storage<Self>,
}

#[derive(Debug, Clone, PartialEq, Eq, Singleton)]
struct OuterInput(u32);

#[derive(Debug, Clone, PartialEq, Eq, Singleton)]
struct InnerInput(u32);

#[memo]
fn outer(db: &TestDatabase) -> u32 {
    OUTER_COUNTER.fetch_add(1, Ordering::SeqCst);
    let outer_input = db
        .get_singleton::<OuterInput>()
        .expect("Expected the outer input to have been assigned");
    outer_input.0 + *middle(db)
}

#[memo]
fn middle(db: &TestDatabase) -> u32 {
    if *inner(db) > 0 { 1 } else { 0 }
}

#[memo]
fn inner(db: &TestDatabase) -> u32 {
    db.get_singleton::<InnerInput>()
        .expect("Expected the inner input to have been assigned")
        .0
}

// For each memo, pico stores the value, the list of what the function read,
// and the epoch in which pico last verified the value. Every write to a
// source advances the epoch.
//
// pico answers a call of a memo in one of three ways.
// - Nothing is stored for the memo. pico runs the function.
// - The memo was verified in the current epoch. pico returns the stored
//   value.
// - Otherwise pico checks the memo. It goes through the list of what the
//   function read, in order. If an entry changed, pico runs the function
//   again. If no entry changed, pico keeps the stored value.
//
// pico keeps a stack of the memos that it is working on. A memo is on the
// stack while its function runs, and while pico checks it. pico panics when
// it is about to run or check a memo that is on the stack. pico marks a memo
// as verified in the current epoch after its check or its function has
// finished.
//
// pico fills the list of what a function read as follows. When pico has
// answered a call of a memo, in any of the three ways, it looks at the top of
// the stack. If the memo there is running its function, pico appends the
// answered memo to the list of that function. If the memo there is being
// checked, pico appends nothing, because no function made the call.
#[test]
fn memo_is_not_run_again_when_a_memo_that_it_does_not_call_changes() {
    let mut db = TestDatabase::default();
    db.set(OuterInput(1));
    db.set(InnerInput(1));
    assert_eq!(*outer(&db), 2);
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 1);
    // Nothing was stored, so pico ran all three functions. pico stores:
    //   outer  = 2, read [outer input, middle]
    //   middle = 1, read [inner]
    //   inner  = 1, read [inner input]

    db.set(OuterInput(2));
    assert_eq!(*outer(&db), 3);
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 2);
    // `outer` was stored and was not verified in the current epoch.
    //   stack [outer: checked]
    //     The list of `outer` was [outer input, middle]. The outer input
    //     changed, so pico ran `outer`.
    //   stack [outer: running]
    //     `outer` read the outer input and called `middle`.
    //   stack [outer: running, middle: checked]
    //     `middle` was stored, so pico checked it and did not run it. Its
    //     list was [inner].
    //   stack [outer: running, middle: checked, inner: checked]
    //     For the entry `inner`, the check of `middle` called `inner`. pico
    //     checked `inner`. The inner input did not change, so `inner` kept
    //     1.
    //   stack [outer: running, middle: checked]
    //     pico had answered the call of `inner`. The top of the stack was
    //     `middle`, which was being checked, so pico appended nothing.
    //   stack [outer: running]
    //     The check of `middle` found no change. The top of the stack was
    //     `outer`, which was running, so pico appended `middle` to the list
    //     of `outer`. `outer` returned 3.
    //
    // pico stores:
    //   outer  = 3, read [outer input, middle]
    //   middle = 1, read [inner]
    //   inner  = 1, read [inner input]

    db.set(InnerInput(2));
    assert_eq!(*outer(&db), 3);
    // `outer` was stored and was not verified in the current epoch.
    //   stack [outer: checked]
    //     The list of `outer` was [outer input, middle]. The outer input did
    //     not change.
    //   stack [outer: checked, middle: checked]
    //     For the entry `middle`, pico checked `middle`. Its list was
    //     [inner].
    //   stack [outer: checked, middle: checked, inner: checked]
    //     pico checked `inner`. The inner input changed, so pico ran `inner`.
    //   stack [outer: checked, middle: checked, inner: running]
    //     `inner` returned 2.
    //   stack [outer: checked, middle: checked]
    //     `inner` changed, so pico ran `middle`.
    //   stack [outer: checked, middle: running]
    //     `middle` called `inner` and returned 1, as before.
    //   stack [outer: checked]
    //     `middle` did not change, so pico did not run `outer`.
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 2);
}
