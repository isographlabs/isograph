# pico: a memo on a dependency cycle returns an error

A memo that opts in with `#[memo(cycle_result)]` returns `Result<&T, CycleError>`. The call returns `Err(CycleError)` exactly when the memo's own node is on a dependency cycle. A memo that did not opt in panics on a cycle, as it does today, and it now panics for every cycle, including the ones pico misses today.

The first reader is the execution planner. A user's iso literals can make `record_plan` call itself with the same key, and the daemon must report that as a diagnostic.

## What the user sees

- `field User.card { friend { card } }` with `field User.friend to User`: the entrypoint that reaches `User.card` has a diagnostic and no `execution_plan.ts`. The editor shows "`User.card` selects itself, directly or through other fields." on the name `card` in the declaration.
- `field User.a { b }` and `field User.b { a }`: the same, on both names.
- Fixing the literal removes the diagnostics and writes the plan on the next compile. No restart is needed.
- The daemon never panics on either input, on a first compile or after any sequence of edits.

## Upstream

Upstream pico panics on a cycle and has no recovery: `../isograph/crates/pico/src/dependency.rs:95` (`assert_no_cycles`). `dependency.rs` and `execute_memoized_function.rs` are identical in upstream and in i2. Upstream's compiler has no memo that recurses along user-written selections, so upstream never needed more.

This doc deviates for two reasons. The planner's recursion follows what the user wrote, so a user's program decides whether a memo cycle exists, and a daemon does not panic on user input. Second, the panic is incomplete, as the next section shows, and an incomplete check cannot be relied on by a guard either.

## What pico does today

`DependencyStack::enter` panics when the node being invoked is already on the stack. Only an invocation pushes a frame. Verification does not.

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

`execute_memoized_function` marks a stored node as verified in the current epoch before it checks the node's dependencies, and before it re-invokes the node's function.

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

A read of that node from inside the check or from inside the re-invocation takes the `node_verified_in_current_epoch` branch and receives the value stored in an earlier epoch. So pico detects a cycle only when every node on it is being created. A cycle that an edit introduces between stored nodes is not detected.

Measured on `i2` at `aa233ec2d` with two memos, `p` returning `d + 1` and `d` returning `p + 100` when a source flag is set and `1` otherwise:

- A fresh database with the flag set panics with "Cyclic dependency detected."
- A database that computed `p` with the flag clear (`p = 2`, `d = 1`), then has the flag set, does not panic. A call of `p` returns `103` and leaves `d = 102`. A call of `d` first returns `102` and leaves `p = 2`. No assignment satisfies both functions, and the stored values depend on which memo was called first.

One property of the existing check order makes the fix exact. Dependencies are checked in the order the function read them, and the check stops at the first changed one. The check therefore reaches dependency `D` of node `P` only when every earlier dependency of `P` is unchanged, in which case the function of `P` would read `D` again. A read of a node whose check is in progress is always a real cycle.

## What is built

### The stack holds every memo call in progress

```rust
// from crates/pico/src/dependency.rs
/// One memo call that has started and has not finished.
#[derive(Debug)]
pub struct Frame {
    pub work: FrameWork,
    pub cycle: FrameCycle,
}

#[derive(Debug)]
pub enum FrameWork {
    /// The memo's function is running. Its reads are recorded here.
    Invoking(TrackedDependencies),
    /// The stored dependencies of the memo are being checked for changes.
    Verifying(DerivedNodeId),
}

/// Whether a read made while this frame was on the stack reached a node at or below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameCycle {
    NotFound,
    Found,
}

/// A memo call reached a node whose call has not finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("Cyclic dependency detected.")]
pub struct CycleError;

#[derive(Debug, Default)]
pub struct DependencyStack(RefCell<Vec<Frame>>);

impl DependencyStack {
    /// Pushes a frame for `work`. `Err` when the node of `work` is already on the stack.
    /// Every frame from that node's frame to the top is then `FrameCycle::Found`, and
    /// nothing is pushed.
    pub fn enter(&self, work: FrameWork) -> Result<DependencyStackGuard<'_>, CycleError>;

    pub fn leave(&self) -> Frame;

    /// Records `dependency` in the innermost invoking frame.
    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch);

    pub fn is_empty(&self) -> bool;
}

impl DependencyStackGuard<'_> {
    pub fn release(self) -> Frame;
}
```

`TrackedDependencies` is unchanged. `assert_no_cycles` is deleted. `DependencyStack::new` and the guard's `Drop` are unchanged.

```rust
// from crates/pico/src/dependency.rs
    pub fn enter(&self, work: FrameWork) -> Result<DependencyStackGuard<'_>, CycleError> {
        let mut frames = self.0.borrow_mut();
        let derived_node_id = work.derived_node_id();
        match frames
            .iter()
            .position(|frame| frame.work.derived_node_id() == derived_node_id)
        {
            Some(first) => {
                frames[first..]
                    .iter_mut()
                    .for_each(|frame| frame.cycle = FrameCycle::Found);
                CycleError.wrap_err()
            }
            None => {
                frames.push(Frame {
                    work,
                    cycle: FrameCycle::NotFound,
                });
                DependencyStackGuard {
                    stack: self,
                    released: false,
                }
                .wrap_ok()
            }
        }
    }

    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch) {
        if let Some(tracked) =
            self.0
                .borrow_mut()
                .iter_mut()
                .rev()
                .find_map(|frame| match &mut frame.work {
                    FrameWork::Invoking(tracked) => tracked.wrap_some(),
                    FrameWork::Verifying(_) => None,
                })
        {
            tracked.push(dependency, time_updated);
        }
    }
```

`push_if_not_empty` pushes to the innermost invoking frame so that each function records exactly the dependencies it records today. Today a dependency that is re-checked under a function's callee is also recorded on that function, because the check pushes no frame. That stays.

### A frame on a cycle stores nothing

When `enter` finds the node on the stack, every frame from the node's first frame to the top belongs to a memo that is on the cycle. For each of those frames, when it ends:

- pico stores no node for it. If a revision exists from an earlier epoch, pico removes it.
- If the frame was invoking, the value its function returned is dropped.
- If the frame was verifying, pico does not invoke the function.
- `execute_memoized_function` returns `DidRecalculate::Cycle`.

The nested call that found the node on the stack returns `DidRecalculate::Cycle` at once and pushes nothing.

```rust
// from crates/pico/src/execute_memoized_function.rs
pub enum DidRecalculate {
    ReusedMemoizedValue,
    Recalculated,
    Error,
    /// The memo is on a dependency cycle. No node is stored for it.
    Cycle,
}

/// What invoking a memo's function produced.
enum Invocation {
    Returned(ReturnedValue),
    /// A parameter of the memo is no longer stored.
    MissingParam,
    OnCycle,
}

struct ReturnedValue {
    value: Box<dyn DynEq>,
    dependencies: TrackedDependencies,
}
```

`Invocation` replaces the `Option<(Box<dyn DynEq>, TrackedDependencies)>` that `invoke_with_dependency_tracking` returns today. `None` there means a missing parameter, which is `MissingParam`.

```rust
// from crates/pico/src/execute_memoized_function.rs
pub fn execute_memoized_function<Db: Database>(
    db: &Db,
    derived_node_id: DerivedNodeId,
    inner_fn: InnerFn<Db>,
) -> DidRecalculate {
    if db.get_storage().dependency_stack.is_empty() {
        db.get_storage().top_level_calls.push(derived_node_id);
    }

    let (did_recalculate, time_updated) = if let Some((derived_node, revision)) = db
        .get_storage()
        .internal
        .get_derived_node_and_revision(derived_node_id)
    {
        if db
            .get_storage()
            .internal
            .node_verified_in_current_epoch(derived_node_id)
        {
            event!(Level::TRACE, "epoch not changed");
            (DidRecalculate::ReusedMemoizedValue, revision.time_updated)
        } else {
            verify_or_update_derived_node(
                db,
                derived_node_id,
                derived_node.value.as_ref(),
                revision.time_updated,
                inner_fn,
            )
        }
    } else {
        let _create_span = debug_span!("creating_new_derived_node").entered();
        create_derived_node(db, derived_node_id, inner_fn)
    };
    db.get_storage().register_dependency_in_parent_memoized_fn(
        NodeKind::Derived(derived_node_id),
        time_updated,
    );
    did_recalculate
}

/// Checks the stored dependencies of a node that was last verified in an earlier epoch, and
/// re-invokes its function when one of them changed.
fn verify_or_update_derived_node<Db: Database>(
    db: &Db,
    derived_node_id: DerivedNodeId,
    prev_value: &dyn DynEq,
    time_updated: Epoch,
    inner_fn: InnerFn<Db>,
) -> (DidRecalculate, Epoch) {
    let storage = db.get_storage();
    let Ok(guard) = storage
        .dependency_stack
        .enter(FrameWork::Verifying(derived_node_id))
    else {
        return (DidRecalculate::Cycle, storage.internal.current_epoch);
    };
    let changed = any_dependency_changed(db, derived_node_id);
    match (guard.release().cycle, changed) {
        (FrameCycle::Found, _) => {
            storage.internal.remove_derived_node_revision(derived_node_id);
            (DidRecalculate::Cycle, storage.internal.current_epoch)
        }
        (FrameCycle::NotFound, true) => {
            let _recalc_span = trace_span!("recalculating_due_to_dependency_change").entered();
            update_derived_node(db, derived_node_id, prev_value, inner_fn)
        }
        (FrameCycle::NotFound, false) => {
            event!(Level::TRACE, "dependencies up-to-date");
            storage.internal.verify_derived_node(derived_node_id);
            (DidRecalculate::ReusedMemoizedValue, time_updated)
        }
    }
}

fn invoke_with_dependency_tracking<Db: Database>(
    db: &Db,
    derived_node_id: DerivedNodeId,
    inner_fn: InnerFn<Db>,
) -> Invocation {
    let Ok(guard) = db
        .get_storage()
        .dependency_stack
        .enter(FrameWork::Invoking(TrackedDependencies::new(
            derived_node_id,
        )))
    else {
        return Invocation::OnCycle;
    };
    let result = inner_fn.0(db, derived_node_id);
    let (dependencies, cycle) = guard.release_invocation();
    match (cycle, result) {
        (FrameCycle::Found, _) => Invocation::OnCycle,
        (FrameCycle::NotFound, None) => Invocation::MissingParam,
        (FrameCycle::NotFound, Some(value)) => Invocation::Returned(ReturnedValue {
            value,
            dependencies,
        }),
    }
}
```

`release_invocation` is `release` for a guard that `enter` made for `FrameWork::Invoking`. It returns `(TrackedDependencies, FrameCycle)`. It panics when the frame it pops is a verifying frame. See "Decisions that need a yes".

`create_derived_node` matches `Invocation`. `Returned` stores the node as today. `MissingParam` keeps today's `expect` message. `OnCycle` returns `(DidRecalculate::Cycle, current_epoch)`.

`update_derived_node` matches `Invocation`. `Returned` does what the `Some` arm does today and also sets `rev.time_verified` to the current epoch. `MissingParam` calls `verify_derived_node` and returns `(DidRecalculate::Error, Epoch::new())`, which keeps today's result and today's `time_verified`. `OnCycle` calls `remove_derived_node_revision` and returns `(DidRecalculate::Cycle, current_epoch)`.

`derived_node_changed_since` treats `DidRecalculate::Cycle` as changed:

```rust
// from crates/pico/src/execute_memoized_function.rs
    matches!(
        did_recalculate,
        DidRecalculate::Recalculated | DidRecalculate::Error | DidRecalculate::Cycle
    )
```

```rust
// from crates/pico/src/database.rs
    pub(crate) fn remove_derived_node_revision(&self, derived_node_id: DerivedNodeId) {
        self.derived_node_id_to_revision.remove(&derived_node_id);
    }
```

The value of a removed revision stays in `derived_nodes` until garbage collection, so a `&T` that an earlier call returned stays valid.

### A memo that reads a memo on a cycle

A memo `O` that is not on the cycle and calls a memo `X` that is on it:

- The function of `O` receives `Err(CycleError)` from the call of `X` and returns its own value, which pico stores as usual.
- `O` records a dependency on `X` with `time_updated` equal to the current epoch.
- `X` has no stored node. `derived_node_changed_since` already returns `true` for a dependency with no stored node (`execute_memoized_function.rs:229`). So in each later epoch in which `O` is verified, `O` is re-invoked, and it calls `X` again. If the cycle is gone, `O` receives the value. If the value of `O` is unchanged, it is backdated as usual and the dependents of `O` do not re-invoke.

Nothing about a cycle is stored, so no stored fact about a cycle can go stale. Storing the error on each memo of the cycle would be unsound: such a memo would store an error with the dependencies it had read up to the point of detection, and an edit that breaks the cycle through a memo it had not read yet would leave the stored error valid.

### Garbage collection skips a node that is not stored

A stored node can now depend on a node with no revision, and a top-level call can be of a memo on a cycle. `run_garbage_collection` skips those identifiers.

```rust
// from crates/pico/src/garbage_collection.rs
            let old_derived_node_revision = self
                .derived_node_id_to_revision
                .get(&derived_node_id)
                .expect("Expected revision to be present. This is indicative of a bug in Pico.");
```

becomes

```rust
// from crates/pico/src/garbage_collection.rs
            let Some(old_derived_node_revision) =
                self.derived_node_id_to_revision.get(&derived_node_id)
            else {
                continue 'derived_node_id_queue;
            };
```

### The macro

`#[memo]` takes `raw` today. It gains `cycle_result`. The two are mutually exclusive, and writing both is a compile error at the attribute. `raw` returns a `MemoRef<T>`, and a `MemoRef` to a node that pico later removes would panic in `lookup`. Nothing in i2 uses `raw`.

```rust
// from crates/pico_macros/src/memo_macro.rs
#[derive(Default, deluxe::ParseMetaItem)]
#[deluxe(default)]
struct LegacyMemoArgs {
    #[deluxe(default)]
    raw: bool,
    #[deluxe(default)]
    cycle_result: bool,
}

/// What the function that `#[memo]` generates returns, for a function written to return `T`.
enum MemoReturn {
    /// `&'db T`. Panics when the memo is on a dependency cycle.
    Reference,
    /// `MemoRef<T>`. Panics when the memo is on a dependency cycle.
    MemoRef,
    /// `Result<&'db T, CycleError>`.
    CycleResult,
}
```

The two `bool` fields are the shape `deluxe` parses. `memo_macro` converts them to `MemoReturn` on the next line and reads only the enum after that.

The end of the generated function, for each `MemoReturn`:

```text
// generated by crates/pico_macros/src/memo_macro.rs, MemoReturn::Reference
let memo_ref = ::pico::MemoRef::new(derived_node_id);
if matches!(did_recalculate, ::pico::DidRecalculate::Cycle) {
    panic!("Cyclic dependency detected. This is not supported in pico.");
}
memo_ref.lookup(db)

// generated by crates/pico_macros/src/memo_macro.rs, MemoReturn::CycleResult
let memo_ref = ::pico::MemoRef::new(derived_node_id);
match did_recalculate {
    ::pico::DidRecalculate::Cycle => ::core::result::Result::Err(::pico::CycleError),
    _ => ::core::result::Result::Ok(memo_ref.lookup(db)),
}
```

`MemoReturn::MemoRef` has the same `if` as `Reference` and then returns `memo_ref`. The panic message is today's.

Use:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[memo(cycle_result)]
fn record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    readers: NonEmpty<MemoRef<ReaderSelectionSet>>,
) -> DiagnosticResult<NestedPlan> {
```

The generated signature returns `Result<&'db DiagnosticResult<NestedPlan>, CycleError>`.

### What a caller can rely on

- A call of an opted-in memo returns `Err(CycleError)` exactly when that memo's node is on a cycle that the current evaluation ran into. A memo that only depends on such a memo returns `Ok`.
- No stored value was computed by a function whose frame was on a cycle. Every stored node's dependencies are sources, stored nodes, or nodes that are not stored.
- Whether a call returns `Err(CycleError)` or a value does not depend on which memo was called first in the epoch. This is the claim the measurement above shows to be false today. The argument for it: a node on the stack is never read as stored, and a node on a cycle is never stored, so a function can only be handed a value that some complete, cycle-free evaluation produced. I have checked it by hand on three-node graphs, with functions that return at the first error and functions that continue. It is not proved for every graph, and the tests below enumerate small graphs to check it.

A function that receives `Err(CycleError)` and returns early may leave other cycles through it unexplored. That affects which of several cycles is reported first, and never a stored value.

### Cost

- Verification gains one push, one pop and one scan of the stack per verified node. Invocation already pays the same scan today. The implementation PR measures a deep chain (10,000 memos) re-verified after an unrelated source change, before and after.
- While a cycle exists, each memo outside it that calls into it re-runs the functions on the cycle once per epoch in which it is verified, and again for each such caller. A set of the nodes found on a cycle in the current epoch would remove the repeats. It is not built until a workload needs it.

## Readers in i2

### The planner

Today `with_selection` calls `field_does_not_select_itself` before it walks a field's own braces, and that memo walks `fields_selected_by` with a worklist. Both exist to stop two different recursions:

- `record_plan` calling `record_plan` with the same key, through a field with `to` and braces. This is a memo cycle. `record_plan` opts in, and pico reports it.
- `with_selection` calling itself for the same field through fields on the same record (`field User.a { b }`, `field User.b { a }`). This is a plain function calling itself inside one memo. pico never observes it. The walk is a depth-first topological sort of the record's fields, and the sort reports the cycle itself: a field that is entered and not yet finished is on a cycle when the walk reaches it again.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// `fields` after one selection of `key` with `braces`. When `fields` has `key`, the
/// selection is added to how `key` is selected. Otherwise `key` is added after the fields
/// that its own braces select. `entered` are the fields whose own braces the walk has
/// started on. `Err` when `key` is entered and not yet in `fields`.
fn with_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    mut fields: IndexMap<SelectableKey, StepField<'db>>,
    entered: &mut HashSet<SelectableKey>,
    key: SelectableKey,
    braces: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<IndexMap<SelectableKey, StepField<'db>>> {
    if let Some(field) = fields.get_mut(key.reference()) {
        field.selected.select(key, braces)?;
        return fields.wrap_ok();
    }
    if !entered.insert(key) {
        return Diagnostic::new(FieldSelectsItselfError(key).to_string(), None).wrap_err();
    }
    let declared = declared_field(db, client, key.entity, key.selectable).clone_err()?;
    without_variables(key, declared.variables)?;
    let data = selectable_reader_selection_set(db, client, key.entity, key.selectable)
        .clone_err()?
        .as_ref();
    let mut fields = match data {
        Some(data) => with_selection_set(db, client, key.entity, fields, entered, data)?,
        None => fields,
    };
```

The rest of the function is unchanged. `with_selection_set` takes `entered` and passes it on. `record_plan` and `entrypoint_execution_plan` each create one empty `HashSet` for their walk. `fields_selected_by`, `push_selected_fields` and `field_does_not_select_itself` are deleted from `execution_plan.rs`.

The nested call in `to_step`:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
        record_plan(
            db,
            client,
            to.target,
            written.map(|braces| pico::intern_ref(db, braces)),
        )
        .clone()
```

becomes

```rust
// from crates/isograph_compiler/src/execution_plan.rs
        record_plan(
            db,
            client,
            to.target,
            written.map(|braces| pico::intern_ref(db, braces)),
        )
        .map_err(|CycleError| {
            Diagnostic::new(SelectionSetSelectsItselfError(to.target).to_string(), None)
        })
        .and_then(Clone::clone)
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The braces of this field select the field, directly or through the braces of the fields
/// they select.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` selects itself, directly or through other fields.")]
pub struct FieldSelectsItselfError(pub SelectableKey);

/// A selection set on this entity is selected again under the fields it selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A selection set on `{0}` selects itself through the fields it selects, so it has no execution plan.")]
pub struct SelectionSetSelectsItselfError(pub EntityName);
```

The first message is today's text. The second is new. It names the entity because `to_step` has the target and not the field. The declaration that causes it gets the first message from validation, below.

### Validation reports the field at its declaration

Validation today says nothing about a field that selects itself. `selectable_declaration_errors` gains one more error, on the span of the name in the declaration.

```rust
// from crates/isograph_compiler/src/validation.rs
/// Calls itself for each field that the braces of `field entity.selectable` select at any
/// depth. A call returns `Err(CycleError)` when the field selects itself, directly or
/// through the braces of the fields it selects.
#[memo(cycle_result)]
fn field_selections_end<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<()> {
    let mut selected = IndexSet::new();
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .try_for_each(|selection_set| {
            push_selected_fields(db, client, entity, selection_set, &mut selected)
        })?;
    selected.into_iter().for_each(|field| {
        let _on_another_cycle = field_selections_end(db, client, field.entity, field.selectable);
    });
    ().wrap_ok()
}
```

`push_selected_fields` moves here from `execution_plan.rs` unchanged. The function ignores what each nested call returns: a selected field that is on a cycle of its own is reported at its own declaration. The function does not return early, so that every cycle through the field is walked and the field's own frame is marked when one exists.

In `selectable_declaration_errors`, next to `duplicate`:

```rust
// from crates/isograph_compiler/src/validation.rs
            let selects_itself = field_selections_end(db, client, key.entity, key.selectable)
                .err()
                .map(|CycleError| {
                    ValidationError::FieldSelectsItself(FieldSelectsItselfError(key))
                        .with_span(declaration.name.location)
                });
```

and `selects_itself` is chained after `duplicate`. `ValidationError` gains `#[error("{0}")] FieldSelectsItself(FieldSelectsItselfError)`. `FieldSelectsItselfError` is the struct above, and it moves to wherever `SelectionSetOnFieldWithoutTargetError` lives so that both files read one definition.

The memo's value is `DiagnosticResult<()>`. Its result is whether the call returns `Err(CycleError)`. The alternative is the worklist that `field_does_not_select_itself` has today, moved to `validation.rs`: two memos and about 50 lines, with no dependence on pico's cycle result. I hold the recursive memo because the planner needs the pico change either way, and with it this check is 15 lines.

## Properties this changes

pico:

- A cycle between stored nodes panics (not opted in) or returns `Err` (opted in). Today it returns stale values silently.
- A node is marked verified in the current epoch after its check or re-invocation ends. Today it is marked before.
- `DependencyStack` holds a frame for a verification. Today it holds frames for invocations only. Recorded dependencies are the same.
- A stored node may depend on a node that has no revision. Today every dependency of a stored node is stored until garbage collection.
- `run_garbage_collection` skips an identifier with no revision. Today it panics.
- `DidRecalculate` has a fourth variant. It is `pub`, and the generated code is its only reader.
- `invoke_with_dependency_tracking` returns `Invocation`. Today it returns an `Option` of a pair.
- `crates/pico/tests/cyclic_dependency_panic.rs` passes unchanged.

i2:

- `record_plan` returns `Result<&DiagnosticResult<NestedPlan>, CycleError>`.
- `with_selection` and `with_selection_set` take `entered: &mut HashSet<SelectableKey>`.
- `fields_selected_by` and `field_does_not_select_itself` are deleted. No test's expected plan changes.
- A field that selects itself has a validation error. Today it has none, and only the entrypoint's plan fails.
- `docs-website/docs/design-docs/pico.md` says "Cycles panic." That sentence becomes "A cycle panics unless every memo on it is `#[memo(cycle_result)]`, in which case each of them returns `Err(CycleError)`."

## Decisions that need a yes

- The attribute name `cycle_result`. Salsa calls the feature "cycle recovery". The name here says what the return type becomes.
- `panic!` in the generated code for a memo that did not opt in. This is today's panic, moved from `assert_no_cycles` to the generated function. The invariant is that no memo on a cycle lacks the opt-in. The type system cannot express it, because which memos call which is not in any type.
- `expect` in `release_invocation` when the popped frame is a verifying frame. The invariant is that frames are popped in the reverse of the order they were pushed, which `leave` already relies on with its own `expect`. The alternative is two stacks, and then the order between an invoking frame and a verifying frame, which the cycle marking needs, is lost.
- `raw: bool` and `cycle_result: bool` on the `deluxe` args struct. They exist only at the parse, and `MemoReturn` replaces them.
- `let changed = any_dependency_changed(..)` binds the `bool` that the existing function returns.
- `CycleError` carries nothing. Naming the memos on the cycle would need the parameters of each node rendered by the caller, and no reader needs it: validation names the field from its own key.
- The planner reports the same-record cycle from its own walk and does not ask pico. The alternative makes the same-record walk a memo per field so that pico reports both kinds. That changes the order in which fields are first met, which changes value positions in existing plans.

## Tests

In `crates/pico/tests`:

- The measurement above as two tests: after the flag is set, a call of `p` and a call of `d` each panic (not opted in), and with both opted in each returns `Err(CycleError)` from either entry.
- After the flag is cleared again, `p` and `d` return `2` and `1`, and each function ran once more.
- A memo outside the cycle receives the `Err`, is stored, and is re-invoked in the next epoch even when no source it read changed. When its value is unchanged, its own dependent is not re-invoked.
- Every graph of three opted-in memos in which each memo reads an ordered subset of the others, with functions that return at the first error and functions that continue: for each graph, entering at each memo first gives the same set of memos that return `Err`.
- A cycle through one memo that did not opt in panics with today's message.
- `run_garbage_collection` after a top-level call of a memo on a cycle does not panic, and a later call still returns `Err`.
- Degenerate: a memo that calls itself directly; a cycle found during verification with no function invoked.

In `crates/isograph_compiler`:

- Existing planner tests for a field that selects itself keep their assertions, compared on the typed error.
- `field User.a { b }` with `field User.b { a }`; `field User.card { friend { card } }`; each then fixed by an edit in the same database, after which the plan is produced.
- Validation reports `FieldSelectsItself` on each field of the cycle and not on a field that only selects one of them.

## Changes in order

1. pico: `Frame`, `FrameWork`, frames for verification, the verified mark moved to the end, and a panic for every cycle. No opt-in yet. `enter` returns `DependencyStackGuard` and panics as today. This fixes the silent stale values on its own.
2. pico: `FrameCycle`, `CycleError`, `DidRecalculate::Cycle`, `Invocation`, the removal of a revision, the garbage collection skip, `#[memo(cycle_result)]`, and the planner change in the same PR, since the planner is the attribute's first reader.
3. i2: validation reports `FieldSelectsItself`.
4. The sentence in `docs-website/docs/design-docs/pico.md`.

Changes 2 and 3 are written against the planner as it is in PR 1039 and land after it.

## Upstreaming

Change 1 is a bug fix that applies to upstream pico unchanged. Change 2 is additive for every memo that does not opt in. Both are tracked in `../pico/plan-iso/pico/upstreaming.md`.
