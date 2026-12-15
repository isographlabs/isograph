# pico: a read of a memo call in progress panics, and verification records nothing on the caller

pico keeps one stack of every memo call in progress, whether the memo's function is running or its stored dependencies are being checked. A read of a memo that is on that stack panics with today's message. A dependency that is checked on behalf of a callee is no longer recorded on the caller.

This fixes two cases in which pico returns a wrong value today without any error. The first needs a dependency cycle. The second does not.

The opt-in that returns `Result<&T, CycleError>` from a memo on a cycle is not planned. It has no reader: the planner supports recursion through a `to` field with a table of record plans (`refactors/pending/recursive-record-plans.md`) and finds a cycle on one record in its own walk.

## What the user sees

Nothing changes for a project whose memos do not form a cycle, except that the two wrong values below no longer occur. A cycle between memos panics on every path. Today it panics only when every memo on the cycle is being created.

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

### Wrong value 1: a cycle between stored memos

Measured on `i2` at `aa233ec2d`. `p` returns `d + 1`. `d` returns `p + 100` when a source flag is set and `1` otherwise.

- A fresh database with the flag set panics with "Cyclic dependency detected."
- A database that computed `p` with the flag clear (`p = 2`, `d = 1`) and then has the flag set does not panic. A call of `p` returns `103` and leaves `d = 102`. A call of `d` first returns `102` and leaves `p = 2`. No assignment satisfies both functions, and the stored values depend on which memo was called first.

### Wrong value 2: no cycle at any time

Measured on `i2` at `732aedf4c`. `b` returns a source number plus `p`. `p` returns `d + 10` when flag 1 is set and `5` otherwise. `d` returns `b + 1000` when flag 2 is set and `1` otherwise.

1. Flag 1 set, flag 2 clear, number `0`. A call of `b` returns `11`. The dependencies are `b: [number, p]`, `p: [flag 1, d]`, `d: [flag 2]`.
2. The number becomes `1`. A call of `b` re-invokes `b`, which calls `p`. The check of `p` executes `d`, and `d` is recorded on `b`. Now `b: [number, d, p]`, although `b` never reads `d`.
3. Flag 1 is cleared and flag 2 is set. The graph is now `d` reads `b`, `b` reads `p`, and `p` reads neither. It has no cycle.
4. A call of `b` marks `b` verified and checks `d` as if `b` read it. `d` is re-invoked and reads `b`, which is marked verified, so `d` receives `12`, the value of step 2, and stores `1012`. Then `b` is re-invoked and returns `6`.

The result is `b = 6`, `p = 5`, `d = 1012`. The consistent value of `d` is `1006`. `d` recorded its read of `b` in the current epoch, so no later check finds it stale until one of its own sources changes.

## What is built

```rust
// from crates/pico/src/dependency.rs
/// One memo call that has started and has not finished.
#[derive(Debug)]
pub enum Frame {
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

    /// Pushes `frame`. Panics when the frame's node is already on the stack.
    pub fn enter(&self, frame: Frame) -> DependencyStackGuard<'_>;

    /// Records `dependency` when the top frame is an invoking frame.
    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch);

    pub fn is_empty(&self) -> bool;
}

impl DependencyStackGuard<'_> {
    /// Pops the frame of an invocation and returns what the function read.
    pub fn release_invocation(self) -> TrackedDependencies;
}
```

`TrackedDependencies`, `Dependency`, `NodeKind`, the guard's fields and its `Drop` are unchanged. `leave` becomes private and returns `Frame`. `release` is renamed `release_invocation` because a guard now exists for a verification too, and that guard is dropped and never released. `assert_no_cycles` compares against `frame.derived_node_id()` for every frame and keeps its message.

```rust
// from crates/pico/src/dependency.rs
    pub fn enter(&self, frame: Frame) -> DependencyStackGuard<'_> {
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

    pub fn release_invocation(mut self) -> TrackedDependencies {
        let frame = self.stack.leave();
        self.released = true;
        match frame {
            Frame::Invoking(tracked) => tracked,
            Frame::Verifying(_) => panic!("The frame of an invocation is an invoking frame."),
        }
    }
```

The check of a stored node runs inside a verifying frame, and the node is marked verified after the check, not before.

```rust
// from crates/pico/src/execute_memoized_function.rs
        } else {
            let guard = db
                .get_storage()
                .dependency_stack
                .enter(Frame::Verifying(derived_node_id));
            let changed = any_dependency_changed(db, derived_node_id);
            drop(guard);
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

`invoke_with_dependency_tracking` enters with `Frame::Invoking(TrackedDependencies::new(derived_node_id))` and calls `release_invocation`.

### Why the panic is never wrong after this change

Dependencies are checked in the order the function read them, and the check stops at the first changed one. With this change every recorded dependency of a function is one the function read. So the check of `P` reaches dependency `D` only when every earlier dependency of `P` is unchanged, in which case the function of `P` would read `D` again. A read of `P` from under that check is therefore a read from something `P` depends on, which is a cycle.

Today that argument fails, because a function also records dependencies it never read. Wrong value 2 is the case: `b` checks `d`, which `b` does not read. Both halves of the change are needed together. Frames for verification without the narrower recording would panic in step 4 of wrong value 2, in a program that has no cycle.

## Measured with the change

A local prototype of exactly the code above, on `i2` at `732aedf4c`:

- Wrong value 1: a call of `p` panics with "Cyclic dependency detected." and so does a call of `d`.
- Wrong value 2: `b = 6`, `d = 1006`, `p = 5`.
- `cargo test -p pico`: 64 pass, including the three cases above. `crates/pico/tests/cyclic_dependency_panic.rs` passes unchanged.
- `cargo test --workspace`: 1,285 pass and none fail. No test that counts re-invocations changes.
- `cargo clippy -p pico --all-targets -- -D warnings` is clean.

The prototype is not committed to this repository. Its diff and the three tests are in the planning repository: `../pico/plan-iso/pico/results/rust-pico-verification-frames/prototype.patch` and `prototype-tests.rs`.

## Properties this changes

- A read of a stored memo whose check or re-invocation is in progress panics. Today it returns the value of an earlier epoch.
- A node is marked verified in the current epoch when its check or its re-invocation ends. Today it is marked before either starts.
- A function records the dependencies that it reads. Today it also records each dependency that was executed during the check of a stored memo it called. A function's `max_time_updated` is therefore the maximum over what it reads. That is still an upper bound on when its value last changed, because its value is a function of what it reads.
- `DependencyStack::is_empty` is false during the check of a stored node. Today it is true when no function is running. `execute_memoized_function` reads it to decide whether a call is a top-level call, so a dependency executed during the check of a top-level memo is no longer listed in `top_level_calls`. Garbage collection then keeps it because the top-level memo reaches it, and no longer because it is in the list of recent top-level calls.
- `Storage::set`, `remove` and `run_garbage_collection` assert that the stack is empty. They take `&mut self`, so no check can be in progress when they run, and the assertion still holds.
- `DependencyStack::enter` takes a `Frame`. `leave` is private. `release` is `release_invocation`. The only callers are in `crates/pico`.

## Decisions that need a yes

- `panic!` in `release_invocation` when the popped frame is a verifying frame. The invariant is that frames are popped in the reverse of the order they were pushed. `leave` already relies on it with an `expect` for an empty stack. The alternative is a second list for verifying frames, and then the stack cannot tell whether a check or a function is innermost, which the narrower recording needs.
- The cycle panic itself is today's, with today's message. It now also fires for stored memos.
- `let changed = any_dependency_changed(..)` binds the `bool` that the existing function returns.
- The rename `release` to `release_invocation`, and `leave` becoming private. Both are inside `crates/pico`.

## Cost

Each check of a stored node gains one scan of the stack, one push and one pop. An invocation already pays the same scan today. The implementation PR measures a chain of 1,000 memos that is re-checked after an unrelated source change, before and after, and reports both times.

## Tests

In `crates/pico/tests`:

- Wrong value 1 as two tests: after the flag is set, a call of `p` panics, and a call of `d` panics.
- Wrong value 2: after step 3, `b`, `d` and `p` are `6`, `1006` and `5`, called in each of the six orders.
- A function that calls a stored memo records that memo and not the memo's dependencies: after a change to a source that only the inner dependency reads, where the inner dependency's value does not change, the outer function is not re-invoked. This holds today and stays.
- Degenerate: a memo with no dependencies that is checked; a memo that calls itself directly after having been stored.

## Changes in order

1. The change above, as one PR against `i2` and one against `main` with the same content.
2. `docs-website/docs/design-docs/pico.md`: "Cycles panic." stays true and needs no edit. The paragraph on what a memo's body records gains one sentence: a memo records what its own body reads, and nothing that a callee's check executes.

## Upstreaming

Tracked in `../pico/plan-iso/pico/upstreaming.md`. Both wrong values reproduce on upstream's code, which is identical.
