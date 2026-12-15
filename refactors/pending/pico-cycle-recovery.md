# pico: a read of a memo call in progress panics, and verification records nothing on the caller

pico keeps one stack of every memo call in progress, whether the memo's function is running or its stored dependencies are being checked. A read of a memo that is on that stack panics with today's message. A dependency that is checked on behalf of a callee is no longer recorded on the caller.

This fixes two bugs. A stored memo on a cycle returns a value where a memo that is not stored panics. A function records a read that the check of its callee made, so the function is re-invoked when nothing that it reads has changed. Together the two bugs give a wrong value in a program that has no cycle.

The opt-in that returns `Result<&T, CycleError>` from a memo on a cycle is not planned. It has no reader: the planner supports recursion through a `to` field with a table of record plans (`refactors/pending/recursive-record-plans.md`) and finds a cycle on one record in its own walk.

## What the user sees

Nothing changes for a project whose memos do not form a cycle, except that the unneeded re-invocations and the wrong value below no longer occur. A cycle between memos panics on every path. Today it panics only when every memo on the cycle is being created.

## Upstream

Upstream pico has the same code: `../isograph/crates/pico/src/dependency.rs:95` (`assert_no_cycles`) and `../isograph/crates/pico/src/execute_memoized_function.rs:84` (the early `verify_derived_node`). `crates/pico` and `crates/pico_macros` are the same on `i2` and on `main`, byte for byte, so this change is one PR against each branch with the same content. The deviation from upstream is the bug fix itself.

## What pico does today

Only an invocation pushes a frame, and `enter` panics when the node is already on the stack.

```rust
// from crates/pico/src/dependency.rs
    pub fn enter(&self, derived_node_id: DerivedNodeId) -> DependencyStackGuard<'_> {
        self.assert_no_cycles(derived_node_id);

        self.0
            .borrow_mut()
            .push(TrackedDependencies::new(derived_node_id));
        DependencyStackGuard {
            stack: self,
            released: false,
        }
    }
```

`execute_memoized_function` marks a stored node as verified in the current epoch before it checks the node's dependencies and before it re-invokes the node's function.

```rust
// from crates/pico/src/execute_memoized_function.rs
        } else {
            db.get_storage()
                .internal
                .verify_derived_node(derived_node_id);
            if any_dependency_changed(db, derived_node_id) {
                let _recalc_span = trace_span!("recalculating_due_to_dependency_change").entered();
                update_derived_node(db, derived_node_id, derived_node.value.as_ref(), inner_fn)
            } else {
                event!(Level::TRACE, "dependencies up-to-date");
                (DidRecalculate::ReusedMemoizedValue, revision.time_updated)
            }
        }
```

A read of that node from inside the check, or from inside the re-invocation, takes the `node_verified_in_current_epoch` branch and receives the value stored in an earlier epoch.

`execute_memoized_function` ends by recording the node as a dependency of whichever function is on top of the stack. The check of a stored node pushes no frame. So when function `B` calls stored memo `P`, and the check of `P` executes `P`'s dependency `D`, `D` is recorded as a dependency of `B`, ahead of `P`.

```rust
// from crates/pico/src/dependency.rs
    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch) {
        if let Some(entry) = self.0.borrow_mut().last_mut() {
            entry.push(dependency, time_updated);
        } else {
            // If the dependency stack is empty, this function call is the outermost invocation
            // (i.e., the user directly called the memoized function). So, there's no parent
            // memoized function call where this call must be registered as a dependency.
        }
    }
```

### Bug 1: a stored memo on a cycle returns a value

`crates/pico/tests/stored_memo_that_calls_itself.rs`. One memo calls itself while a source flag is true.

- A database that has not stored the memo panics with "Cyclic dependency detected."
- A database that stored the memo while the flag was false, with the value `1`, does not panic after the flag becomes true. The call returns `2`. The memo is marked verified before its function is re-invoked, so its read of itself returns the stored `1`.

### Bug 2: a function records a read that the check of its callee made

`crates/pico/tests/memo_checked_while_its_caller_runs.rs`. `outer` reads a source and calls `middle`. `middle` calls `inner`. `inner` reads a second source.

1. A call of `outer` runs all three functions. The dependencies are `outer: [outer input, middle]`, `middle: [inner]`, `inner: [inner input]`.
2. The outer input changes. A call of `outer` re-invokes `outer`, which calls `middle`. The check of `middle` checks `inner`, and `inner` is recorded on `outer`. Now `outer: [outer input, inner, middle]`, although `outer` never reads `inner`.
3. The inner input changes so that `inner` changes and `middle` does not. A call of `outer` re-invokes `outer`, because `inner` is in its list. `outer` has run 3 times where 2 is correct.

### Both bugs together: a wrong value with no cycle at any time

Measured on `main` at `0355fb889`. `first` returns a source number plus `second`. `second` returns `10` while a flag is true and `third` otherwise. `third` returns `first` while the flag is true and `0` otherwise. Neither value of the flag gives a cycle.

1. Flag false, number `1`. A call of `first` returns `1`. The dependencies are `first: [number, second]`, `second: [flag, third]`, `third: [flag]`.
2. The number becomes `2`. A call of `first` re-invokes `first`, which calls `second`. The check of `second` checks `third`, and `third` is recorded on `first`. Now `first: [number, third, second]`.
3. The flag becomes true. A call of `first` marks `first` verified and checks `third` as if `first` read it. `third` is re-invoked and reads `first`, which is marked verified, so `third` receives `2`, the value of step 2, and stores it. Then `first` is re-invoked and returns `12`.

The result is `first = 12`, `third = 2`. The consistent value of `third` is `12`. `third` recorded its read of `first` in the current epoch, so no later check finds it stale until the flag changes.

## What is built

```rust
// from crates/pico/src/dependency.rs
/// One memo call that has started and has not finished.
#[derive(Debug)]
enum Frame {
    /// The memo's function is running. Its reads are recorded here.
    Invoking(TrackedDependencies),
    /// The stored dependencies of the memo are being checked for changes.
    Verifying(DerivedNodeId),
}

impl Frame {
    fn derived_node_id(&self) -> DerivedNodeId {
        match self {
            Frame::Invoking(tracked) => tracked.derived_node_id,
            Frame::Verifying(derived_node_id) => derived_node_id.dereference(),
        }
    }
}

#[derive(Debug, Default)]
pub struct DependencyStack(RefCell<Vec<Frame>>);

impl DependencyStack {
    pub fn new() -> Self;

    /// Runs `function` while the memo is on the stack as a memo whose function is running.
    /// Returns what `function` returned and what it read.
    pub fn with_invoking_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        function: impl FnOnce() -> T,
    ) -> (T, TrackedDependencies);

    /// Runs `check` while the memo is on the stack as a memo whose stored dependencies are
    /// being checked.
    pub fn with_verifying_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        check: impl FnOnce() -> T,
    ) -> T;

    /// Records `dependency` when the top frame is an invoking frame.
    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch);

    pub fn is_empty(&self) -> bool;
}
```

`TrackedDependencies`, `Dependency` and `NodeKind` are unchanged. A caller cannot push a frame without popping it, because the two `with_` functions are the only public way to push one. `Frame`, `enter`, `leave`, the guard and `release_invocation` are private to the `dependency` module. The guard and its `Drop` stay, so that a panic that unwinds through a frame still removes the frame. `assert_no_cycles` compares against `frame.derived_node_id()` for every frame and keeps its message.

```rust
// from crates/pico/src/dependency.rs
    pub fn with_invoking_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        function: impl FnOnce() -> T,
    ) -> (T, TrackedDependencies) {
        let guard = self.enter(Frame::Invoking(TrackedDependencies::new(derived_node_id)));
        let result = function();
        (result, guard.release_invocation())
    }

    pub fn with_verifying_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        check: impl FnOnce() -> T,
    ) -> T {
        let _guard = self.enter(Frame::Verifying(derived_node_id));
        check()
    }

    fn enter(&self, frame: Frame) -> DependencyStackGuard<'_> {
        self.assert_no_cycles(frame.derived_node_id());
        self.0.borrow_mut().push(frame);
        DependencyStackGuard {
            stack: self,
            released: false,
        }
    }

    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch) {
        if let Some(Frame::Invoking(tracked)) = self.0.borrow_mut().last_mut() {
            tracked.push(dependency, time_updated);
        }
    }

    fn release_invocation(mut self) -> TrackedDependencies {
        let frame = self.stack.leave();
        self.released = true;
        match frame {
            Frame::Invoking(tracked) => tracked,
            Frame::Verifying(_) => panic!(
                "Expected the frame of an invocation to be an invoking frame. \
                This is indicative of a bug in Pico."
            ),
        }
    }
```

The check of a stored node runs inside a verifying frame, and the node is marked verified after the check, not before.

```rust
// from crates/pico/src/execute_memoized_function.rs
        } else {
            let changed = db
                .get_storage()
                .dependency_stack
                .with_verifying_frame(derived_node_id, || {
                    any_dependency_changed(db, derived_node_id)
                });
            if changed {
                let _recalc_span = trace_span!("recalculating_due_to_dependency_change").entered();
                update_derived_node(db, derived_node_id, derived_node.value.as_ref(), inner_fn)
            } else {
                event!(Level::TRACE, "dependencies up-to-date");
                db.get_storage()
                    .internal
                    .verify_derived_node(derived_node_id);
                (DidRecalculate::ReusedMemoizedValue, revision.time_updated)
            }
        }
```

`update_derived_node` sets the mark itself, since the early mark is gone. In its `Some` arm:

```rust
// from crates/pico/src/execute_memoized_function.rs
            let rev = occupied.get_mut();
            rev.dependency_index = dependency_index;
            rev.time_verified = db.get_storage().internal.current_epoch;
```

and its `None` arm, which is a memo whose parameter is no longer stored, keeps today's mark:

```rust
// from crates/pico/src/execute_memoized_function.rs
        None => {
            db.get_storage()
                .internal
                .verify_derived_node(derived_node_id);
            (DidRecalculate::Error, Epoch::new())
        }
```

`invoke_with_dependency_tracking` runs the memo's function inside an invoking frame:

```rust
// from crates/pico/src/execute_memoized_function.rs
    let (result, dependencies) = db
        .get_storage()
        .dependency_stack
        .with_invoking_frame(derived_node_id, || inner_fn.0(db, derived_node_id));
    (result?, dependencies).wrap_some()
```

### Why the panic is never wrong after this change

Dependencies are checked in the order the function read them, and the check stops at the first changed one. With this change every recorded dependency of a function is one the function read. So the check of `P` reaches dependency `D` only when every earlier dependency of `P` is unchanged, in which case the function of `P` would read `D` again. A read of `P` from under that check is therefore a read from something `P` depends on, which is a cycle.

Today that argument fails, because a function also records dependencies it never read. The case with both bugs is the example: `first` checks `third`, which `first` does not read. Both halves of the change are needed together. Frames for verification without the narrower recording would panic in step 3 of that case, in a program that has no cycle.

## Landed

- `main`: the two tests as `e31fd8a11` (PR 1124), the change as `d33db6c3d` (PR 1127), and the two `with_` functions as `7c79aa501`.
- `i2`: the same three commits as `f09956975`, `05656c827` and `d6b256e07`. `crates/pico` and `crates/pico_macros` are the same on both branches.

Measured at those commits:

- Bug 1: the stored memo that calls itself panics with "Cyclic dependency detected."
- Bug 2: `outer` runs 2 times.
- `cargo test -p pico`: 64 pass. `crates/pico/tests/cyclic_dependency_panic.rs` passes unchanged.
- `cargo test --workspace`: 232 pass on `main`, and 1,285 pass on `i2`. No test that counts re-invocations changed, other than the test of bug 2.
- `cargo clippy --workspace --all-targets -- -D warnings` is clean on both.

Measured with PR 1127 before the two `with_` functions: in the case with both bugs, `first = 12`, `second = 10`, `third = 12`, after calls of the three memos in each of the six orders.

## Properties this changes

- A read of a stored memo whose check or re-invocation is in progress panics. Today it returns the value of an earlier epoch.
- A node is marked verified in the current epoch when its check or its re-invocation ends. Today it is marked before either starts.
- A function records the dependencies that it reads. Today it also records each dependency that was executed during the check of a stored memo it called. A function's `max_time_updated` is therefore the maximum over what it reads. That is still an upper bound on when its value last changed, because its value is a function of what it reads.
- `DependencyStack::is_empty` is false during the check of a stored node. Today it is true when no function is running. `execute_memoized_function` reads it to decide whether a call is a top-level call, so a dependency executed during the check of a top-level memo is no longer listed in `top_level_calls`. Garbage collection then keeps it because the top-level memo reaches it, and no longer because it is in the list of recent top-level calls.
- `Storage::set`, `remove` and `run_garbage_collection` assert that the stack is empty. They take `&mut self`, so no check can be in progress when they run, and the assertion still holds.
- `DependencyStack::enter` and the guard are private, and `enter` takes a `Frame`. The public way to push a frame is `with_invoking_frame` or `with_verifying_frame`, and each removes the frame before it returns. `release` is `release_invocation`, and it and `leave` are private.

## Decisions the user made

The user approved PR 1127 ("second PR also looks good to land") and asked for the two `with_` functions ("A with function seems a little bit better than relying on discipline to pop from the vector").

- `panic!` in `release_invocation` when the popped frame is a verifying frame. The invariant is that frames are popped in the reverse of the order they were pushed, and `with_invoking_frame` pushes and pops its own frame. `leave` already relies on that order with an `expect` for an empty stack. The alternative is a second list for verifying frames, and then the stack cannot tell whether a check or a function is innermost, which the narrower recording needs.
- The cycle panic itself is the one pico had, with the same message. It now also fires for stored memos.
- `let changed = ..` binds the `bool` that the existing function `any_dependency_changed` returns, so that the verifying frame is removed before the re-invocation.
- The rename `release` to `release_invocation`.

## Cost

Each check of a stored node gains one scan of the stack, one push and one pop. An invocation already pays the same scan today.

## Tests

In `crates/pico/tests`, each written against today's behavior in PR 1124 and changed by PR 1127:

- `stored_memo_that_calls_itself.rs`: the stored memo returns `2` today. With the change it panics, as the memo that is not stored does.
- `memo_checked_while_its_caller_runs.rs`: `outer` runs 3 times today. With the change it runs 2 times.

## Changes in order

All three have landed.

1. PR 1124: the two tests, on `main` and on `i2` with the same content.
2. PR 1127 and the two `with_` functions: the change above, on `main` and on `i2` with the same content.
3. `docs-website/docs/design-docs/pico.md` on `i2` (`e0e1c6af6`): the paragraph on what a memo's body records gained one sentence. A memo records what its own body reads, and nothing that pico executes while it checks a stored memo that the body called.

## Upstreaming

Tracked in `../pico/plan-iso/pico/upstreaming.md`. Both bugs reproduce on upstream's code, which is identical.
