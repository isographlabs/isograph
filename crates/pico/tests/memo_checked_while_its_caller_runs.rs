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

// This test passes because of a bug in pico.
//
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
// pico keeps a stack of the memos whose functions are running. A memo that
// pico checks is not on the stack. pico panics when it is about to run a
// function that is on the stack.
//
// pico fills the list of what a function read as follows. When pico has
// answered a call of a memo, in any of the three ways, it appends that memo
// to the list of the function at the top of the stack.
#[test]
fn memo_is_run_again_when_a_memo_that_it_does_not_call_changes() {
    let mut db = TestDatabase::default();
    db.set(OuterInput(1));
    db.set(InnerInput(1));
    assert_eq!(*outer(&db), 2);
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 1);
    // Nothing was stored, so pico ran all three functions. pico stores:
    //   outer  = 2, read [outer input, middle]
    //   middle = 1, read [inner]
    //   inner  = 1, read [inner input]
    // Everything up to here is correct. Each list holds what that function
    // read, and nothing else.

    db.set(OuterInput(2));
    assert_eq!(*outer(&db), 3);
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 2);
    // `outer` was stored and was not verified in the current epoch.
    //   stack []
    //     The list of `outer` was [outer input, middle]. The outer input
    //     changed, so pico ran `outer`.
    //   stack [outer: running]
    //     `outer` read the outer input and called `middle`.
    //   stack [outer: running]
    //     `middle` was stored, so pico checked it and did not run it.
    //     `middle` did not go on the stack. Its list was [inner].
    //   stack [outer: running]
    //     For the entry `inner`, the check of `middle` called `inner`. pico
    //     checked `inner`. The inner input did not change, so `inner` kept
    //     1.
    //   stack [outer: running]
    //     pico had answered the call of `inner`. The top of the stack was
    //     `outer`, so pico appended `inner` to the list of `outer`. This is
    //     the mistake. The function of `outer` did not call `inner`. The
    //     check of `middle` did.
    //   stack [outer: running]
    //     The check of `middle` found no change. pico appended `middle` to
    //     the list of `outer`. `outer` returned 3.
    //
    // pico stores:
    //   outer  = 3, read [outer input, inner, middle]
    //   middle = 1, read [inner]
    //   inner  = 1, read [inner input]

    db.set(InnerInput(2));
    assert_eq!(*outer(&db), 3);
    // `inner` is now 2. `middle` is 1, as before. Nothing that the function of
    // `outer` reads has changed.
    //   stack []
    //     The list of `outer` was [outer input, inner, middle]. The outer
    //     input did not change.
    //   stack []
    //     For the entry `inner`, pico checked `inner`. The inner input
    //     changed, so pico ran `inner`, which returned 2.
    //   stack []
    //     `inner` changed, so pico ran `outer`.
    //   stack [outer: running]
    //     `outer` read the outer input and called `middle`. pico checked
    //     `middle`. `inner` changed, so pico ran `middle`, which returned 1.
    //     `outer` returned 3.

    // Received: 3 runs of `outer`.
    // Correct: 2 runs, because the outer input and `middle` did not change
    // after the second run.
    assert_eq!(OUTER_COUNTER.load(Ordering::SeqCst), 3);
}
