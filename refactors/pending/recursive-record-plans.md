# A step refers to a record plan by index, and a field can select itself through a field with `to`

The plan of an entrypoint becomes the steps on the entrypoint's record plus a table of record plans. A step of a field with `to` holds the index of the record plan that runs on the records the field points to. It no longer holds that plan by value. A record plan can therefore refer to itself, or to a plan that refers back to it, and the planner accepts a field whose selection set selects the field again under a field with `to`.

```text
// from src/Page.tsx, a file of the user's project: the literal of `Card`
field User.Card {
  name
  friend {
    Card
  }
}
```

`Card` for a user reads `Card` for the user's friend. At run time the plan for a `User` record runs once on each record that `friend` passes to `constructRecord`, and the recursion ends on the record whose `friend` passes none.

A field that needs its own value on the same record stays an error. `field User.a { b }` with `field User.b { a }` has no step order. The walk that orders the fields of one record reports it.

The planner does not use pico cycle detection. No memo in this design calls itself, directly or through another memo, and the planner's own walk reports the same-record cycle.

The before-snippets were read at the refs below, and every `// from` path is a path at the ref named for its file.

- `crates/isograph_compiler/src/execution_plan.rs` at `origin/epg/04b-planner` (`1639a4e5b`, PR 1087).
- `crates/typescript_artifacts/src/execution_plan.rs` at `origin/epg/04-execution-plan-model` (`46242e2b3`, PR 1039).
- `libs/isograph-runtime/src/executionPlan.ts` and `libs/isograph-runtime/test/executionPlan.test.ts` at `origin/sweep/selection-set-names` (`336566ce2`, the top of the stack). `libs/isograph-runtime` is the same at that ref and on `origin/i2` (`66753792d`), and no PR of the stack changes it.

"Changes in order" has the four changes that this doc lands as. The first is a PR against `i2`. Open question 8 asks whether the second amends PR 1087 and PR 1039 or follows them.

## The algorithm

The compiler plans one record at a time, and it never plans a record from inside the plan of another record. Two memos do the work. `nested_record_plan` plans one record that a field with `to` leads to. `entrypoint_execution_plan` plans the entrypoint's record and builds the table.

1. Planning one record. The input is an entity and the list of selection sets that are read on a record of that entity. The walk visits each selected field in order. Before the walk adds a field, it visits the fields that the field's own selection set selects on the same record. Each field therefore gets one step, and a field's step comes after the steps whose values the field reads. A field that the walk reaches again while the walk is still inside that field's own selection set needs its own value on the same record, and that is an error. The detail is in [The walk reports a field that needs its own value on the same record](#the-walk-reports-a-field-that-needs-its-own-value-on-the-same-record).
2. Each value that a step appends gets a position. Every selection set, a field's own and each reader's, becomes a list of pairs of an alias and a position. The detail is in [One record's plan names the plans below it](#one-records-plan-names-the-plans-below-it).
3. A step for a field with `to` does not plan the records below it. The step records the key of the plan below, which is the target entity and the distinct selection sets that readers wrote under the field. The detail is in [One record's plan names the plans below it](#one-records-plan-names-the-plans-below-it).
4. Building the table for an entrypoint. The compiler plans the entrypoint's record. It then takes each key that a planned record names. A key that already has an index keeps that index. A new key gets the next index, and its record is planned in turn, which can name more keys. Sharing and recursion are the same case here. A key that is met again, including by its own plan, reuses its index. The loop ends because the literals contain a finite number of selection sets. The detail is in [The table](#the-table).
5. Each key in a step is replaced by the key's index when the step's plan is put into the table. The result is the entrypoint's steps and the table, and it holds no keys. The detail is in [The plan model](#the-plan-model).
6. At run time the steps run in order on one record. A step for a field with `to` calls the field once. The field calls `constructRecord` for each record that it leads to, and each call runs the record plan at the step's index in `recordPlans` on that record. Recursion ends when a field does not call `constructRecord`. The detail is in [The executor](#the-executor).

### What is constructed once

- A field has one step in the plan of a record. A field that several readers select, or that another field's selection set selects, is therefore constructed once on that record.
- A step for a field with `to` refers to one record plan, which covers every reader of the field. That record plan has one selection-set entry for each distinct selection set that readers wrote under the field.
- The table of an entrypoint has one entry for each distinct key.
- At run time nothing that is constructed is shared between two records, or between two paths that lead to the same record. Each run of a record plan on a record constructs its own values.

### The steps on the example program

The program in "What the user sees" has `field Query.Page { me { Card } }` and `field User.Card { name, friend { Card } }`.

1. The entrypoint's record is planned. The walk visits `Page` and, before it adds `Page`, visits `me`, which `Page` selects. The steps are `me` and `Page`.
2. The step of `me` appends one value, for the selection set `{ Card }`, at position 0. The step of `Page` appends its value at position 1. The selection set of `Page` becomes `me` at position 0.
3. The step of `me` records the key (`User`, `{ Card }`).
4. That key is new and gets index 0, and its record is planned. The walk visits `Card`, and before it adds `Card` it visits `name` and `friend`. The steps are `name`, `friend` and `Card`, at positions 0, 1 and 2. The selection set of `Card` becomes `name` at 0 and `friend` at 1, and the reader's `{ Card }` becomes `Card` at 2. The step of `friend` records the key (`User`, `{ Card }`), which already has index 0. No key is left to plan.
5. The steps of `me` and of `friend` both hold index 0. The result is the two steps of the entrypoint and a table with one record plan.

## What the user sees

The user writes a field that selects itself under a field with `to`.

```ts
// from src/Page.tsx, a file of the user's project
type UserRecord = { readonly name: string; readonly friend: UserRecord | null };
type CardValue = { readonly name: string; readonly friend: CardValue | null };

export const Query = iso(`entity Query`)<{ readonly me: UserRecord }>();
export const User = iso(`entity User`)<UserRecord>();

export const me = iso(`field Query.me to User`)(({ self }) =>
  applyDirectly(self.me, self.me),
);

export const name = iso(`field User.name`)(({ self }) => self.name);

export const friend = iso(`field User.friend to User`)(({ self }) => ({
  noSelectionSet: () => self.friend != null,
  mergedSelectionSet: <C,>(
    constructRecord: (record: UserRecord) => ItemCleanupPair<C>,
  ): ItemCleanupPair<C | null> =>
    self.friend == null ? [null, () => {}] : constructRecord(self.friend),
  readerSelectionSet: <C, T extends object>(
    constructed: C | null,
    read: (constructedRecord: C) => T,
  ): T | null => (constructed == null ? null : read(constructed)),
}));

export const Card = iso(`
  field User.Card {
    name
    friend {
      Card
    }
  }
`)(
  ({ data }): CardValue => ({
    name: data.name,
    friend: data.friend == null ? null : data.friend.Card,
  }),
);

export const Page = iso(`field Query.Page { me { Card } }`)(
  ({ data }) => data.me.Card,
);

iso(`entrypoint Query.Page`);
```

- The compile succeeds and writes `Query/Page/execution_plan.ts`. Today the entrypoint has the diagnostic "`User.Card` selects itself, directly or through other fields." and no `execution_plan.ts`.
- With `me` set to Alice, whose friend is Bob, whose friend is `null`, the entrypoint returns `{ name: 'Alice', friend: { name: 'Bob', friend: null } }`. `Card` is constructed once on Bob and once on Alice, in that order.
- The function of `Card` has a return type annotation (`: CardValue`). TypeScript needs it because the type of the function's return expression depends on `User__Card__output_type`, which is `ReturnType<typeof Card>`. A field's output type stays derived from its function. Without the annotation TypeScript reports TS7022 and TS7024 on `Card`, TS2456 on the alias `User__Card__output_type` and TS2502 on `friend` in `User__Card__param`. With `strict` off it reports only TS2456 and TS2502, and both are in generated files. With the annotation the program type-checks.
- A field that selects itself needs the annotation only when the type of one of its return expressions depends on its own value. A function that returns only `data.name` type-checks without an annotation, and so does a function that reads `data.friend.Card` in a statement and returns only `data.name`. A function that returns a number computed from `data.friend.Card` needs the annotation, and so does a function that returns `data.friend` whole. On a cycle through two fields (`A` selects `friend { B }` and `B` selects `friend { A }`, each returning the other's value) an annotation on either field is enough.
- Only `tsc` reports a missing annotation. The compiler, the Babel plugin and the SWC plugin do not check for one. `docs-website/docs/design-docs/mental-model.md` states the requirement.
- Those results were measured with TypeScript 5.6.3 and the demo's `tsconfig.json`. The artifacts are the ones the compiler at `origin/sweep/swc-call-order` (`907974235`) generates for the program with `friend { name }` in place of `friend { Card }`, with `User/Card/param_type.ts` edited by hand to read `readonly Card: User__Card__output_type`. The generated `param_type.ts` and `output_type.ts` do not change. The printer of `param_type.ts` refers to the output type of `Card` by name and does not expand it, so it terminates on this program.
- `field User.a { b }` with `field User.b { a }`, reached by an entrypoint through a selection of `a`, gives that entrypoint the diagnostic "`User.a` selects itself, directly or through other fields." and no `execution_plan.ts`, as today.
- Every generated `execution_plan.ts` changes its text. The default export returns `{ steps, recordPlans }`, and `nested` is a number or `null`.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs: Query/Page/execution_plan.ts of the program above, without its resolver imports
import type { EntrypointExecutionPlan, SelectionName } from '@isograph/runtime';

let executionPlan: EntrypointExecutionPlan | null = null;
export default (): EntrypointExecutionPlan => (executionPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Query__me__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: 0,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Query__Page__resolver,
      args: [],
      data: [
        {
          alias: 'me' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
  ],
  recordPlans: [
    {
      steps: [
        {
          kind: 'ConstructOpaqueField',
          field: User__name__resolver,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructField',
          field: User__friend__resolver,
          args: [],
          data: null,
          selectedWithoutSelectionSet: false,
          nested: 0,
        },
        {
          kind: 'ConstructOpaqueField',
          field: User__Card__resolver,
          args: [],
          data: [
            {
              alias: 'name' as SelectionName,
              valueIndex: 0,
            },
            {
              alias: 'friend' as SelectionName,
              valueIndex: 1,
            },
          ],
        },
      ],
      selectionSets: [
        [
          {
            alias: 'Card' as SelectionName,
            valueIndex: 2,
          },
        ],
      ],
    },
  ],
});
```

The selection set `{ Card }` under `me` in `Page` and the selection set `{ Card }` under `friend` in `Card` are equal, and both are read on a `User` record. They are one record plan, at index 0. The step of `friend` inside that plan holds index 0.

In the construction demo, `bestFriend` and `friends` both point to `User` records and both have the one selection set `{ name }` under them. Today the plan for those records is printed twice. After this change `recordPlans` has four entries and both steps hold index 2.

### A field that a reader and another field both select

```text
// from src/Page.tsx, a file of the user's project: the literals of `Card` and `Page`, with `field Query.user to User`, `field User.bestFriend to User` and `field User.foo` declared
field User.Card {
  foo
}

field Query.Page {
  user {
    foo
    bestFriend {
      Card
      foo
    }
  }
}
```

`foo` is constructed once on the user's record and once on the best friend's record. It is not constructed twice on the best friend's record, although the reader selects `foo` there and the selection set of `Card` selects it too. The record plan for the best friend's record has one `foo` step. The data of `Card` and the reader's selection set `{ Card, foo }` both read the position that this step fills.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs: the entry of `recordPlans` for the best friend's record
{
  steps: [
    {
      kind: 'ConstructOpaqueField',
      field: User__foo__resolver,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: User__Card__resolver,
      args: [],
      data: [
        {
          alias: 'foo' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Card' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'foo' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
},
```

The plan model has this property today, with the record plan written inline in the step of `bestFriend`, and the table keeps it.

### Data that has a cycle

When Alice's friend is Bob and Bob's friend is Alice, `Card` for Alice needs `Card` for Bob, which needs `Card` for Alice. The runtime does not detect this. With `friend` as written above, which passes the record synchronously, the call stack overflows and the entrypoint throws a `RangeError`. With a `friend` that passes each record after a promise resolves, construction continues without end. The author of `friend` ends the recursion by not calling `constructRecord`. "Open questions" has the options and their costs.

Recursion over data that has no cycle uses call stack in proportion to the depth of the data when every field passes its record synchronously.

## Upstream

Upstream has no execution plan. The three decisions below have these upstream counterparts.

- Upstream does not support a field that selects itself through a linked field. It merges the selections of every client field under an entrypoint into one query text and one normalization AST. `create_merged_selection_map_for_field_and_insert_into_global_map` (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:469`) records a client field in `encountered_client_type_map` after it has walked the field's selection set, and its comment at line 493 says of recursion "That probably stack overflows right now." Upstream has no check. The merged selection is a finite tree, so such a field cannot be merged. This doc deviates because i2 has no merged selection. A record plan runs on one record at a time at run time, so a plan that refers to itself is a finite value, and the user decided to support the recursion ("lets do that instead").
- For a field that selects itself on the same record, upstream reaches the same function and has no check. i2 reports a diagnostic today and keeps reporting it.
- Upstream already uses a reference in place of an embedded copy in one place. Its reader AST refers to the reader of a selected client field by its imported artifact (`readerArtifact: {reader_artifact_import_name}`, `../isograph/crates/artifact_content/src/reader_ast.rs:490`) and does not embed that field's reader AST. The table of record plans is the same choice inside one module, with an index in place of an import.

## The plan model

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The plan of an entrypoint. `steps` run on the entrypoint's record. A step that holds a
/// `RecordPlanIndex` refers to the entry of `record_plans` at that index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrypointExecutionPlan {
    pub steps: ExecutionPlan,
    pub record_plans: Vec<NestedPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan<TNested = RecordPlanIndex> {
    pub steps: ExecutionPlan<TNested>,
    pub selection_sets: Vec<PlanSelectionSet>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan<TNested = RecordPlanIndex>(pub Vec<ExecutionPlanStep<TNested>>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep<TNested = RecordPlanIndex> {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget<TNested>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget<TNested = RecordPlanIndex> {
    Opaque,
    To(ToStep<TNested>),
}

/// The planner never builds a `ToStep` whose `selected_without_selection_set` is `false` and
/// whose `nested` is `None`. It makes a step for a field only when some selection reads the
/// field. If such a step were built, the runtime would call the field's function and append
/// no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep<TNested = RecordPlanIndex> {
    pub selected_without_selection_set: bool,
    pub nested: Option<TNested>,
}

/// The position of a record plan in `EntrypointExecutionPlan::record_plans`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanIndex(pub usize);

/// The arguments of one `nested_record_plan` call, apart from the client.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct RecordPlanKey {
    entity: EntityName,
    nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
}
```

Today the code is as follows.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<ExecutionPlanStep>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget {
    Opaque,
    To(ToStep),
}

/// The planner never builds a `ToStep` whose `selected_without_selection_set` is `false` and
/// whose `nested` is `None`. It makes a step for a field only when some selection reads the
/// field. If such a step were built, the runtime would call the field's function and append
/// no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep {
    pub selected_without_selection_set: bool,
    pub nested: Option<NestedPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanSelectionSet>,
}
```

`PlanSelectionSet`, `PlanSelection`, `ValueIndex`, `DeclaredField` and `DeclaredFieldTarget` do not change.

`TNested` is what a step holds for the records its field points to. It has two instantiations.

- The value that `nested_record_plan` returns uses `RecordPlanKey`. One record's plan names the plans below it by the arguments of their `nested_record_plan` calls.
- `EntrypointExecutionPlan` uses `RecordPlanIndex`. It is the default, so the printer writes `ToStep`, `NestedPlan`, `ExecutionPlanStep` and `ExecutionPlan` with no type argument, as it does today.

`RecordPlanKey` is private to `execution_plan.rs`. Its fields have the names of the parameters of `nested_record_plan`. `crates/isograph_compiler/src/lib.rs` exports `EntrypointExecutionPlan` and `RecordPlanIndex` next to the names it exports today.

A step cannot hold the key in the finished plan with the table as a map from key to plan. The printer would then look each key up to get its index, and that lookup returns an `Option` that is always `Some`. Converting keys to indices where the table is built needs no lookup that can fail.

## The planner

### The memos

Two memos build plans, `nested_record_plan` and `entrypoint_execution_plan`, as today. Neither calls itself. The memo `declared_field` does not change.

- `nested_record_plan(db, client, entity, nested_selection_sets)` plans one record. It is keyed as it is today. It returns `NestedPlan<RecordPlanKey>` and does not call `nested_record_plan`. Its dependencies are `declared_field`, `field_declaration` and `selectable_reader_selection_set` of the fields that have a step on that record.
- `entrypoint_execution_plan(db, client, entity, selectable)` plans the entrypoint's record, then calls `nested_record_plan` once for each key that the entrypoint reaches and writes the results into the table with keys converted to indices.

`docs-website/docs/design-docs/pico.md` ("Memos are keyed by the narrowest input that determines the result") decides this. The plan of one record is determined by the entity and the selection sets read on the record, so that is the key. Two entrypoints that reach the same entity with the same selection sets read one `nested_record_plan` node. An edit that changes the plan of one record changes the value of that `nested_record_plan` node. Today pico then re-invokes every `nested_record_plan` above it, because each embeds the plans below it. After this change a `nested_record_plan` does not read the record plans below it, so that edit does not re-invoke it. Each `entrypoint_execution_plan` that holds the changed record plan is re-invoked, and its work is one copy of each record plan it holds.

The memo `nested_record_plan` cannot be on a pico cycle, because none of the three memos it reads calls `nested_record_plan`. `entrypoint_execution_plan` calls `nested_record_plan` from a loop in its own body, one call after another.

`RecordPlanKey.nested_selection_sets` holds `MemoRef`s that `pico::intern_ref` returned inside a `nested_record_plan` call. They are part of that call's result, and `entrypoint_execution_plan` passes them to a later `nested_record_plan` call, which reads them with `lookup`. Today such a `MemoRef` exists only as an argument. pico's own test `crates/pico/tests/intern_ref_chain.rs` has this shape: the memo `get_economist_by_name` returns a `MemoRef` from `intern_ref`, and another memo looks it up. The identity of a `MemoRef` from `intern_ref` is the hash of the value, so two equal selection sets written in two literals are one key.

### The table

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Returns the plan of `entrypoint entity.selectable`. The last value of `steps` is the value
/// of the entrypoint's field.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<EntrypointExecutionPlan> {
    let mut step_order = IndexMap::new();
    insert_selection(
        db,
        client,
        &mut step_order,
        &mut HashSet::new(),
        SelectableKey { entity, selectable },
        None,
    )?;
    let positions = ValuePositions::of(step_order.reference());
    let mut keys = IndexSet::new();
    let steps = steps(db, step_order, positions.reference()).with_indices(&mut keys);
    EntrypointExecutionPlan {
        steps,
        record_plans: record_plans(db, client, keys)?,
    }
    .wrap_ok()
}

/// Returns the record plan of each key in `keys` and of each key that those plans refer to.
/// The plan at index `i` of the result is the plan of the key that is at index `i` of `keys`
/// when the function returns.
fn record_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    mut keys: IndexSet<RecordPlanKey>,
) -> DiagnosticResult<Vec<NestedPlan>> {
    let mut record_plans = Vec::new();
    while let Some(key) = keys.get_index(record_plans.len()).cloned() {
        let nested_plan =
            nested_record_plan(db, client, key.entity, key.nested_selection_sets).clone_err()?;
        record_plans.push(nested_plan.with_indices(&mut keys));
    }
    record_plans.wrap_ok()
}

/// Returns the index of `key` in `keys`. A key that `keys` does not hold is added after the
/// keys it holds.
fn record_plan_index(keys: &mut IndexSet<RecordPlanKey>, key: &RecordPlanKey) -> RecordPlanIndex {
    RecordPlanIndex(
        keys.get_index_of(key)
            .unwrap_or_else(|| keys.insert_full(key.clone()).0),
    )
}

impl NestedPlan<RecordPlanKey> {
    /// Returns the plan with each key replaced by the index of that key in `keys`. A key that
    /// `keys` does not hold is added after the keys it holds.
    fn with_indices(&self, keys: &mut IndexSet<RecordPlanKey>) -> NestedPlan {
        NestedPlan {
            steps: self.steps.with_indices(keys),
            selection_sets: self.selection_sets.clone(),
        }
    }
}

impl ExecutionPlan<RecordPlanKey> {
    fn with_indices(&self, keys: &mut IndexSet<RecordPlanKey>) -> ExecutionPlan {
        ExecutionPlan(
            self.0
                .iter()
                .map(|step| step.with_indices(keys))
                .collect::<Vec<_>>(),
        )
    }
}

impl ExecutionPlanStep<RecordPlanKey> {
    fn with_indices(&self, keys: &mut IndexSet<RecordPlanKey>) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field: self.field,
            directive_set: self.directive_set,
            data: self.data.clone(),
            target: self.target.with_indices(keys),
        }
    }
}

impl ExecutionPlanStepTarget<RecordPlanKey> {
    fn with_indices(&self, keys: &mut IndexSet<RecordPlanKey>) -> ExecutionPlanStepTarget {
        match self {
            ExecutionPlanStepTarget::Opaque => ExecutionPlanStepTarget::Opaque,
            ExecutionPlanStepTarget::To(to) => ExecutionPlanStepTarget::To(to.with_indices(keys)),
        }
    }
}

impl ToStep<RecordPlanKey> {
    fn with_indices(&self, keys: &mut IndexSet<RecordPlanKey>) -> ToStep {
        ToStep {
            selected_without_selection_set: self.selected_without_selection_set,
            nested: self.nested.as_ref().map(|key| record_plan_index(keys, key)),
        }
    }
}
```

Today the code is as follows.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// Returns the plan of `entrypoint entity.selectable`. The last value of the plan is the value
/// of the entrypoint's field.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<ExecutionPlan> {
    let mut step_order = IndexMap::new();
    insert_selection(
        db,
        client,
        &mut step_order,
        SelectableKey { entity, selectable },
        None,
    )?;
    let positions = ValuePositions::of(step_order.reference());
    steps(db, client, step_order, positions.reference())
}
```

`record_plans` is new and `entrypoint_execution_plan` calls it. `record_plans` is a loop because it is a worklist. Converting one plan adds keys to the set that the loop is walking. `record_plan_index` and the five `with_indices` methods are new. `NestedPlan::with_indices` is called by `record_plans`, and `ExecutionPlan::with_indices` by `entrypoint_execution_plan` and `NestedPlan::with_indices`. `step_order` is a map that `insert_selection` fills, as today. `entrypoint_execution_plan` passes a new, empty `HashSet` as `entered`, which "The walk reports a field that needs its own value on the same record" describes.

A key gets its index when a step that refers to it is converted, whether or not the key's plan has been made. A plan that refers to its own key, or to a key that is being converted, therefore gets an index that already exists. `record_plans` plans each key once, in index order, so the plan it pushes at position `i` belongs to the key at index `i`.

The loop ends. A key is an entity and a list, without duplicates, of nested selection sets that are written under selections in the literals the entrypoint reaches. Those literals contain a finite number of selection sets, so the number of keys is finite, and each key is planned once. For a program that has a plan today, the table has no more entries than today's plan has nested plans, because every key in the table is the key of at least one nested plan that today's planner makes.

### One record's plan names the plans below it

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step_order: IndexMap<SelectableKey, StepField<'_>>,
    positions: &ValuePositions<'_>,
) -> ExecutionPlan<RecordPlanKey> {
    ExecutionPlan(
        step_order
            .into_iter()
            .map(|(key, field)| ExecutionPlanStep {
                field: key,
                directive_set: field.directive_set,
                data: field
                    .declaration_selection_set
                    .map(|declaration_selection_set| {
                        positions.plan_selection_set(key.entity, declaration_selection_set)
                    }),
                target: step_target(db, field.selected),
            })
            .collect::<Vec<_>>(),
    )
}

fn step_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    selected: Selected<'_>,
) -> ExecutionPlanStepTarget<RecordPlanKey> {
    match selected {
        Selected::Opaque => ExecutionPlanStepTarget::Opaque,
        Selected::To(to) => ExecutionPlanStepTarget::To(to_step(db, to)),
    }
}

fn to_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    to: ToSelected<'_>,
) -> ToStep<RecordPlanKey> {
    let nested = if to.nested_selection_sets.is_empty() {
        None
    } else {
        RecordPlanKey {
            entity: to.target,
            nested_selection_sets: to
                .nested_selection_sets
                .iter()
                .map(|nested_selection_set| {
                    pico::intern_ref(db, nested_selection_set.dereference())
                })
                .collect::<Vec<_>>(),
        }
        .wrap_some()
    };
    ToStep {
        selected_without_selection_set: to.selected_without_selection_set,
        nested,
    }
}

/// Returns the plan for one record of `entity`, and each of `nested_selection_sets` with its
/// selections converted to indices into the values of that plan.
#[memo]
fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
) -> DiagnosticResult<NestedPlan<RecordPlanKey>> {
    let nested_selection_sets = nested_selection_sets
        .iter()
        .map(|nested_selection_set| nested_selection_set.lookup(db))
        .collect::<Vec<_>>();
    let mut step_order = IndexMap::new();
    let mut entered = HashSet::new();
    nested_selection_sets
        .iter()
        .copied()
        .try_for_each(|nested_selection_set| {
            insert_selection_set(
                db,
                client,
                &mut step_order,
                &mut entered,
                entity,
                nested_selection_set,
            )
        })?;
    let positions = ValuePositions::of(step_order.reference());
    NestedPlan {
        steps: steps(db, step_order, positions.reference()),
        selection_sets: nested_selection_sets
            .iter()
            .map(|nested_selection_set| positions.plan_selection_set(entity, nested_selection_set))
            .collect::<Vec<_>>(),
    }
    .wrap_ok()
}
```

Today the code is as follows.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step_order: IndexMap<SelectableKey, StepField<'_>>,
    positions: &ValuePositions<'_>,
) -> DiagnosticResult<ExecutionPlan> {
    step_order
        .into_iter()
        .map(|(key, field)| {
            ExecutionPlanStep {
                field: key,
                directive_set: field.directive_set,
                data: field
                    .declaration_selection_set
                    .map(|declaration_selection_set| {
                        positions.plan_selection_set(key.entity, declaration_selection_set)
                    }),
                target: step_target(db, client, field.selected)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(ExecutionPlan)
}

fn step_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: Selected<'_>,
) -> DiagnosticResult<ExecutionPlanStepTarget> {
    match selected {
        Selected::Opaque => ExecutionPlanStepTarget::Opaque.wrap_ok(),
        Selected::To(to) => to_step(db, client, to).map(ExecutionPlanStepTarget::To),
    }
}

fn to_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    to: ToSelected<'_>,
) -> DiagnosticResult<ToStep> {
    let nested = if to.nested_selection_sets.is_empty() {
        None
    } else {
        nested_record_plan(
            db,
            client,
            to.target,
            to.nested_selection_sets
                .iter()
                .map(|nested_selection_set| {
                    pico::intern_ref(db, nested_selection_set.dereference())
                })
                .collect(),
        )
        .clone_err()?
        .clone()
        .wrap_some()
    };
    ToStep {
        selected_without_selection_set: to.selected_without_selection_set,
        nested,
    }
    .wrap_ok()
}

/// Returns the plan for one record of `entity`, and each of `nested_selection_sets` with its
/// selections converted to indices into the values of that plan.
#[memo]
fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
) -> DiagnosticResult<NestedPlan> {
    let nested_selection_sets = nested_selection_sets
        .iter()
        .map(|nested_selection_set| nested_selection_set.lookup(db))
        .collect::<Vec<_>>();
    let mut step_order = IndexMap::new();
    nested_selection_sets
        .iter()
        .copied()
        .try_for_each(|nested_selection_set| {
            insert_selection_set(db, client, &mut step_order, entity, nested_selection_set)
        })?;
    let positions = ValuePositions::of(step_order.reference());
    NestedPlan {
        steps: steps(db, client, step_order, positions.reference())?,
        selection_sets: nested_selection_sets
            .iter()
            .map(|nested_selection_set| positions.plan_selection_set(entity, nested_selection_set))
            .collect(),
    }
    .wrap_ok()
}
```

`to_step` writes the arguments of the `nested_record_plan` call into the step and does not make the call. `to_step`, `step_target` and `steps` therefore cannot fail and do not take `client`. Every error of one record's plan comes from the walk. `nested_record_plan` makes one `HashSet` and passes it as `entered` to each `insert_selection_set` call. `StepField`, `Selected`, `ToSelected`, `SelectedValue`, `ValuePositions`, `declared_field_without_variables`, `declared_field` and `without_nested_selection_set` do not change.

### The walk reports a field that needs its own value on the same record

`insert_selection` inserts a field into `step_order` after the fields that its declaration selection set selects on the same record. When those selections lead back to the field before it is inserted, the field needs its own value, and no order of steps exists. The walk keeps the set of fields that it has started to insert. A field that is in that set and not yet in `step_order` is one whose declaration selection set is being walked.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Inserts `key` into `step_order` after the fields that its declaration selection set selects,
/// so that their steps run first. When `step_order` already has `key`, adds this selection to
/// its entry. `entered` holds each field that the walk of this record has started to insert.
/// Returns `Err` when `entered` holds `key` and `step_order` does not. The declaration
/// selection set of `key` then selects `key` on the same record, directly or through the
/// declaration selection sets of other fields.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    entered: &mut HashSet<SelectableKey>,
    key: SelectableKey,
    nested_selection_set: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<()> {
    if let Some(field) = step_order.get_mut(key.reference()) {
        return field.selected.add_selection(key, nested_selection_set);
    }
    if !entered.insert(key) {
        return Diagnostic::new(
            format!("`{key}` selects itself, directly or through other fields."),
            None,
        )
        .wrap_err();
    }
    let declared = declared_field_without_variables(db, client, key)?;
    let declaration_selection_set =
        selectable_reader_selection_set(db, client, key.entity, key.selectable)
            .clone_err()?
            .as_ref();
    if let Some(declaration_selection_set) = declaration_selection_set {
        insert_selection_set(
            db,
            client,
            step_order,
            entered,
            key.entity,
            declaration_selection_set,
        )?;
    }
    step_order.insert(
        key,
        StepField {
            directive_set: declared.directive_set,
            declaration_selection_set,
            selected: Selected::first_selection(key, declared.target, nested_selection_set)?,
        },
    );
    ().wrap_ok()
}

/// Inserts each selection of `selection_set`, a selection set on `entity`, into `step_order` in
/// order.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    entered: &mut HashSet<SelectableKey>,
    entity: EntityName,
    selection_set: &'db ReaderSelectionSet,
) -> DiagnosticResult<()> {
    selection_set.0.iter().try_for_each(|selection| {
        let key = SelectableKey {
            entity,
            selectable: selection.name,
        };
        if !selection.arguments.is_empty() {
            return Diagnostic::new(
                format!(
                    "A selection of `{key}` passes arguments, which execution plans do not support yet."
                ),
                None,
            )
            .wrap_err();
        }
        insert_selection(db, client, step_order, entered, key, selection.selection_set.as_ref())
    })
}
```

Today the code is as follows.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// Inserts `key` into `step_order` after the fields that its declaration selection set selects,
/// so that their steps run first. When `step_order` already has `key`, adds this selection to
/// its entry.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    key: SelectableKey,
    nested_selection_set: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<()> {
    if let Some(field) = step_order.get_mut(key.reference()) {
        return field.selected.add_selection(key, nested_selection_set);
    }
    let declared = declared_field_without_variables(db, client, key)?;
    let declaration_selection_set =
        selectable_reader_selection_set(db, client, key.entity, key.selectable)
            .clone_err()?
            .as_ref();
    field_does_not_select_itself(db, client, key.entity, key.selectable).clone_err()?;
    if let Some(declaration_selection_set) = declaration_selection_set {
        insert_selection_set(
            db,
            client,
            step_order,
            key.entity,
            declaration_selection_set,
        )?;
    }
    step_order.insert(
        key,
        StepField {
            directive_set: declared.directive_set,
            declaration_selection_set,
            selected: Selected::first_selection(key, declared.target, nested_selection_set)?,
        },
    );
    ().wrap_ok()
}

/// Inserts each selection of `selection_set`, a selection set on `entity`, into `step_order` in
/// order.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    entity: EntityName,
    selection_set: &'db ReaderSelectionSet,
) -> DiagnosticResult<()> {
    selection_set.0.iter().try_for_each(|selection| {
        let key = SelectableKey {
            entity,
            selectable: selection.name,
        };
        if !selection.arguments.is_empty() {
            return Diagnostic::new(
                format!(
                    "A selection of `{key}` passes arguments, which execution plans do not support yet."
                ),
                None,
            )
            .wrap_err();
        }
        insert_selection(db, client, step_order, key, selection.selection_set.as_ref())
    })
}
```

`insert_selection` gains the parameter `entered` and the check of it, passes `entered` on, and no longer calls `field_does_not_select_itself`. `insert_selection_set` changes only by the `entered` parameter and by passing it on.

`insert_selection` returns before the check when `step_order` holds `key`, because a second selection of a field that already has a step is not a cycle. The check therefore runs only for a field that `step_order` does not hold, and `entered.insert(key)` returns `false` exactly when `key` was entered and is not yet in `step_order`. Nothing is removed from `entered`. `nested_record_plan` and `entrypoint_execution_plan` each make one set, so the check covers one record. A nested selection set, which is written under a field with `to`, is not walked here. It is read on another record, by another `nested_record_plan` call, with that call's own set.

The message is today's text. It names the field that the walk reaches again. For `field Query.Page { A }`, `field Query.A { B, C }`, `field Query.B { D }`, `field Query.D { B }`, `field Query.C { A }`, today's check names `Query.A`, the first field in step order whose selections reach it again. The walk names `Query.B`, because it enters `B`, then `D`, and then reaches `B` again before it reaches `C`.

### Deleted

`field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted. Nothing still needs them. Their only callers are each other and `insert_selection`. The file's `use` of `indexmap::IndexSet` stays, because `record_plans` reads it, and `std::collections::HashSet` joins `HashMap`.

`selection_set_target` in `schema.rs` loses the call from `push_selected_fields`, and `execution_plan.rs` no longer imports it. Its other caller is in `crates/typescript_artifacts/src/param_type.rs`, which PR 1091 adds. On `origin/i2` it has no caller outside the tests of `schema.rs`, and in PR 1087, PR 1039 and PR 1090 its only other caller is `push_selected_fields`. If the deletion lands below PR 1091, `selection_set_target` again has no caller outside those tests until PR 1091 lands, as on `origin/i2` today.

## The printer

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
fn plan_type(imports: &mut ModuleImports) -> TypeScriptType {
    imports.add(ImportedName::RuntimeType(
        RuntimeTypeName::EntrypointExecutionPlan,
    ));
    TypeScriptType::reference(RuntimeTypeName::EntrypointExecutionPlan.as_str())
}

/// `{ steps: [<step>, ...], recordPlans: [<record plan>, ...] }`
fn entrypoint_plan_expression(
    plan: &EntrypointExecutionPlan,
    imports: &mut ModuleImports,
) -> Expression {
    Expression::Object(vec![
        property("steps", plan_expression(plan.steps.reference(), imports)),
        property(
            "recordPlans",
            Expression::Array(
                plan.record_plans
                    .iter()
                    .map(|record_plan| nested_expression(record_plan, imports))
                    .collect::<Vec<_>>(),
            ),
        ),
    ])
}

fn to_properties(to: &ToStep) -> impl Iterator<Item = ObjectProperty> + use<> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = to
        .nested
        .map_or(Expression::Null, |index| Expression::Number(index.0));
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
        property("nested", nested),
    ]
    .into_iter()
}
```

Today the code is as follows.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
fn plan_type(imports: &mut ModuleImports) -> TypeScriptType {
    imports.add(ImportedName::RuntimeType(RuntimeTypeName::ExecutionPlan));
    TypeScriptType::reference(RuntimeTypeName::ExecutionPlan.as_str())
}

fn to_properties(
    to: &ToStep,
    imports: &mut ModuleImports,
) -> impl Iterator<Item = ObjectProperty> + use<> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = to.nested.as_ref().map_or(Expression::Null, |nested| {
        nested_expression(nested, imports)
    });
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
        property("nested", nested),
    ]
    .into_iter()
}
```

In `execution_plan_module`, `value: plan_expression(plan, &mut imports)` becomes `value: entrypoint_plan_expression(plan, &mut imports)`. In `step_expression`, `to_properties(to, imports).wrap_some()` becomes `to_properties(to).wrap_some()`. The file's `use isograph_compiler::{...}` gains `EntrypointExecutionPlan`. `plan_expression`, `step_expression` otherwise, `selection_set_expression` and `nested_expression` do not change. `nested_expression` is called once for each entry of the table, by `entrypoint_plan_expression`, and no longer from `to_properties`.

In `crates/typescript_artifacts/src/imports.rs`, the variant `RuntimeTypeName::ExecutionPlan` becomes `RuntimeTypeName::EntrypointExecutionPlan`, placed after `Entity`, with `as_str` returning `"EntrypointExecutionPlan"`. Nothing reads the old variant after this change.

The generated module keeps its form, which is one `let` and a default export that builds the plan on the first call. "What the user sees" has the text for one program.

## The runtime

This section is change 1 of "Changes in order". `libs/isograph-runtime` is the same on `origin/i2` and at the top of the stack, so the section applies to `i2` as written.

### Types

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * The plan of an entrypoint. `steps` run on the entrypoint's record. `recordPlans` holds the plan for each kind of
 * record that a step points to, and a step refers to one by its index in this array.
 */
export type EntrypointExecutionPlan = {
  readonly steps: ExecutionPlan;
  readonly recordPlans: ReadonlyArray<NestedPlan>;
};

/**
 * Steps that run in order on one record. Each step appends its results to one array of values, which
 * `Selection.valueIndex` indexes.
 */
type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

/**
 * Calls the function of a field declared with `to` and without `@disposable`. The function returns a
 * `ConstructedField`.
 *
 * When `selectedWithoutSelectionSet` is true, the step appends the result of `noSelectionSet`. When `nested` is not
 * null, it is the index of a record plan in the entrypoint's `recordPlans`. The step calls `mergedSelectionSet` once,
 * with a `constructRecord` that runs the steps of that record plan on one record. The step then calls
 * `readerSelectionSet` once for each entry of that record plan's `selectionSets` and appends each result in order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: number | null;
};

/**
 * A `ConstructField` step for a field declared with `@disposable`. The field's function returns the `ConstructedField`
 * in a pair with a cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: number | null;
};

/**
 * `steps` runs on each record that a field declared with `to` points to. `selectionSets` has one entry for each
 * distinct selection set that readers wrote under the field, and each entry reads the values of `steps`. A step in
 * `steps` can hold the index of this record plan.
 */
type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<SelectionSet>;
};
```

Today the code is as follows.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
/**
 * Steps that run in order on one record. Each step appends its results to one array of values, which
 * `Selection.valueIndex` indexes.
 */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

/**
 * Calls the function of a field declared with `to` and without `@disposable`. The function returns a
 * `ConstructedField`.
 *
 * When `selectedWithoutSelectionSet` is true, the step appends the result of `noSelectionSet`. When `nested` is not
 * null, the step calls `mergedSelectionSet` once, with a `constructRecord` that runs `nested.steps` on one record. The
 * step then calls `readerSelectionSet` once for each entry of `nested.selectionSets` and appends each result in order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};

/**
 * A `ConstructField` step for a field declared with `@disposable`. The field's function returns the `ConstructedField`
 * in a pair with a cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};


/**
 * `steps` runs on each record that a field declared with `to` points to. `selectionSets` has one entry for each
 * distinct selection set that readers wrote under the field, and each entry reads the values of `steps`.
 */
type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<SelectionSet>;
```

`NestedPlan` keeps its two properties. `libs/isograph-runtime/src/index.ts` exports `type EntrypointExecutionPlan` in place of `type ExecutionPlan`, which has no reader outside `executionPlan.ts` after this change. `nested` is a `number`, as `valueIndex` is.

### The executor

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
export function executeEntrypoint(
  plan: EntrypointExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [values, dispose] = runPlan(
    plan.steps,
    plan.recordPlans,
    variables,
    record,
  );
  return [values[values.length - 1], dispose];
}

/**
 * Runs each step of `steps` on `record`. Returns the values of the steps in a pair with a cleanup that disposes, in
 * reverse order, everything the steps constructed. `recordPlans` is the array that each step's `nested` indexes.
 */
function runPlan(
  steps: ExecutionPlan,
  recordPlans: ReadonlyArray<NestedPlan>,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  for (const step of steps) {
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables),
      self: record,
    };
    switch (step.kind) {
      case 'ConstructField': {
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          input,
        );
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              recordPlans,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(input);
        cleanups.push(cleanup);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              recordPlans,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructOpaqueField': {
        values.push((step.field as OpaqueFieldFn<FieldInput>)(input));
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(input);
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
    }
  }
  return [
    values,
    function dispose() {
      disposeInReverse(cleanups);
    },
  ];
}

/**
 * Calls `mergedSelectionSet`, which constructs the selected fields on each record that the field points to, and appends
 * one result per selection set to `mutableValues`. `nested` is the index in `recordPlans` of the plan that runs on each
 * of those records. Returns the cleanup of the constructed fields.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  nested: number,
  recordPlans: ReadonlyArray<NestedPlan>,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = recordPlans[nested]!;
  const [constructed, disposeConstructed] = constructedField.mergedSelectionSet(
    (record) => runPlan(steps, recordPlans, variables, record),
  );
  for (const selectionSet of selectionSets) {
    mutableValues.push(
      constructedField.readerSelectionSet(
        constructed,
        function read(nestedValues: ReadonlyArray<unknown>) {
          return selectionData(selectionSet, nestedValues);
        },
      ),
    );
  }
  return disposeConstructed;
}
```

Today the code is as follows.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
export function executeEntrypoint(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [values, dispose] = runPlan(plan, variables, record);
  return [values[values.length - 1], dispose];
}

/**
 * Runs each step of `plan` on `record`. Returns the plan's values in a pair with a cleanup that disposes, in reverse
 * order, everything the steps constructed.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  for (const step of plan) {
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables),
      self: record,
    };
    switch (step.kind) {
      case 'ConstructField': {
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          input,
        );
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(input);
        cleanups.push(cleanup);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructOpaqueField': {
        values.push((step.field as OpaqueFieldFn<FieldInput>)(input));
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(input);
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
    }
  }
  return [
    values,
    function dispose() {
      disposeInReverse(cleanups);
    },
  ];
}

/**
 * Calls `mergedSelectionSet`, which constructs the selected fields on each record that the field points to, and appends
 * one result per selection set to `mutableValues`. Returns the cleanup of the constructed fields.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  nested: NestedPlan,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = nested;
  const [constructed, disposeConstructed] = constructedField.mergedSelectionSet(
    (record) => runPlan(steps, variables, record),
  );
  for (const selectionSet of selectionSets) {
    mutableValues.push(
      constructedField.readerSelectionSet(
        constructed,
        function read(nestedValues: ReadonlyArray<unknown>) {
          return selectionData(selectionSet, nestedValues);
        },
      ),
    );
  }
  return disposeConstructed;
}
```

`selectionData`, `substitute`, `argumentValue`, `disposeInReverse`, `ConstructedField`, `applyDirectly` and the two opaque step types do not change.

The executor follows a reference when a field calls `constructRecord`, and only then. `mergedSelectionSet` belongs to the field. It calls `constructRecord` once for each record the field points to, at the time the field chooses, and `constructRecord` runs the record plan on that one record. A step whose record plan is its own plan is therefore run again only when its field passes another record. The plan is never expanded ahead of the data.

Two steps that hold the same index run the same record plan on their own records. A record plan is immutable data, and each `runPlan` call has its own `values` and `cleanups`.

The generated `entrypoint.ts` does not change. It passes `executionPlan()` to `executeEntrypoint`.

## What a later layer may add

The core plans a field that selects itself through a field with `to`, for every source of entities and selectables. The user wants a check for recursion that does not end "only on graphql", later. A GraphQL layer that builds one query from the selections under a step needs those selections to be a finite tree, and it may reject, in its own validation, a selection that recurses through a field its query would have to expand. That check belongs to that layer. The core has no network protocol and no rule about which selections can be fetched (`AGENTS.md`, "Invariants"). This doc does not design the check.

## A planner split into phases

The user may approve a split of the planner into traverse, collect and reduce phases (`../pico/plan-iso/i2/IN_PROGRESS.md`). This doc does not depend on that split and does not make it. It states its changes against the functions as they are named at `origin/epg/04b-planner`, and each change follows its function into whichever phase the split puts that function.

- `entered` belongs to the functions that walk the selections of one record, which are `insert_selection` and `insert_selection_set`.
- The key in place of the `nested_record_plan` call belongs to the function that makes a step from a selected field with `to`, which is `to_step`.
- `record_plans`, `record_plan_index` and `with_indices` are new. They run after `nested_record_plan` returns, so no phase of one record's plan contains them.

After this change `ValuePositions::of`, `ValuePositions::plan_selection_set`, `steps`, `step_target` and `to_step` cannot fail. Every error of one record's plan comes from `insert_selection` and `insert_selection_set`, and an error of a record below reaches the entrypoint through `record_plans`.

## Properties this changes

### The plan model

- `entrypoint_execution_plan` returns `EntrypointExecutionPlan`. Today it returns `ExecutionPlan`.
- `ToStep.nested` holds a `RecordPlanIndex` in the finished plan. Today it holds a `NestedPlan`. The plan of an entrypoint is a list of steps and a flat table. Today it is a tree.
- `ExecutionPlan`, `ExecutionPlanStep`, `ExecutionPlanStepTarget`, `ToStep` and `NestedPlan` have a type parameter `TNested` that defaults to `RecordPlanIndex`. Today they have none.
- Two fields whose records have the same entity and the same list of nested selection sets share one record plan. Today each step has its own copy.
- The record plans are in the order in which the steps first refer to them. The steps on the entrypoint's record come first, in order, then the steps of record plan 0, in order, and so on.

### The memos

- `nested_record_plan` returns `NestedPlan<RecordPlanKey>` and does not call `nested_record_plan`. It no longer depends on the record plans below it.
- The result of `nested_record_plan` holds `MemoRef`s from `pico::intern_ref`.
- `steps`, `step_target` and `to_step` do not take `client` and do not return a `Result`.
- `insert_selection` and `insert_selection_set` take the parameter `entered`, a `&mut HashSet<SelectableKey>`.
- `field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted.

### Errors

- A field that selects itself only through a field with `to` has a plan. Today it is an error.
- The message for a field that selects itself on the same record names the field that the walk reaches again. Today it names the first field in step order whose selections reach it again. The two differ when two cycles share a record, as in the example above.
- When more than one record plan has an error, the entrypoint's error is the error of the first of them in table order. Today it is the first in depth-first step order.

### The generated file and the runtime

- The default export of `execution_plan.ts` returns `{ steps, recordPlans }`. Today it returns an array of steps.
- `nested` is a number or `null`. Today it is a nested plan or `null`.
- The runtime exports `EntrypointExecutionPlan` and no longer exports `ExecutionPlan`.
- `runPlan` and `pushSelectionSetResults` take `recordPlans`, and the first parameter of `runPlan` is named `steps`. Today it is named `plan`.

## Decisions that need a yes

- The executor reads `recordPlans[nested]!` with a non-null assertion. The invariant is that every `nested` number in a plan is an index of that plan's `recordPlans`. The printer writes both from one `EntrypointExecutionPlan`, whose indices are positions in the `IndexSet` that the table is built from. Between change 1 and change 2 of "Changes in order", every plan that the runtime runs is written by hand, in the runtime's test file and in the demo. TypeScript cannot express that a number is within the bounds of a particular array, and `noUncheckedIndexedAccess` gives the read the type `NestedPlan | undefined`. The executor already asserts in `cleanups[index]!()`. The alternative without an assertion is a step that holds a function returning its record plan (`nested: () => recordPlan0`). It needs one `const` for each record plan inside the function that builds the plan, so the printer's module model would gain statements in a function body.
- `if !entered.insert(key)` reads the `bool` that `HashSet::insert` returns. The design adds no `bool` field, parameter or return type.
- Five existing types gain the type parameter `TNested`, with a default. The alternative is the single-memo design in "Open questions", which needs no type parameter.
- The plan of an entrypoint gets the new type name `EntrypointExecutionPlan`. `refactors/pending/execution-plan-runtime-types.md` plans a type of the same name, with the same meaning, as `{ steps, entrypoint }`. The two compose. Whichever lands second adds its field to the type that the first introduced.

The Rust in this doc has no `panic!`, `expect`, `unwrap`, `unreachable!` or indexing, no shared-state primitive and no trait.

## Tests

### `crates/isograph_compiler/src/execution_plan.rs`

The helpers change as follows. `plan_of`, `page_plan`, `demo_plan`, `page_plan_with_user` and `page_plan_with_readers` return an `EntrypointExecutionPlan`, with or without the `DiagnosticResult` they have today. `selection_sets_under_user` takes a `&EntrypointExecutionPlan`. `step` and `fields` keep the parameter `&ExecutionPlan`, and a test passes the `steps` of the entrypoint's plan or of a record plan. `nested_under` takes the plan as well as the step and returns the entry of `record_plans` at the step's index. `with_selection_sets` and `with_and_without_selection_sets` take a `RecordPlanIndex` in place of a `NestedPlan`.

Existing assertions about steps, positions and selection sets keep their expected values, read through `nested_under`. A test that compares a step's target with a nested plan written inline compares the target with the index and the entry of `record_plans` with the plan. Those tests are `a_nested_selection_set_inside_a_nested_selection_set_has_a_nested_plan_at_each_depth` and the two tests that use `opaque_user_name`. `selection_sets_under_best_friend` and `a_record_plan_has_one_selection_set_for_each_reader` call `nested_record_plan` directly. `selection_sets_under_best_friend` reads the key that the step of `bestFriend` holds and calls `nested_record_plan` with that key's fields to get the selection sets under `bestFriend`.

The new and changed tests follow.

- `field User.Card { bestFriend { Card } }` under `field Query.Page { user { Card } }` has a plan with one record plan. The step of `user` holds index 0, and the step of `bestFriend` in record plan 0 holds index 0. This replaces `a_field_that_reaches_itself_is_a_cycle`.
- With `field Query.Page { user { Card, name } }`, the plan has two record plans. The step of `bestFriend` in record plan 0 holds index 1, and the step of `bestFriend` in record plan 1 holds index 1.
- `field User.A { bestFriend { B } }` with `field User.B { bestFriend { A } }` under `user { A }` has two record plans, and each one's `bestFriend` step holds the other's index.
- `field User.a { b }` with `field User.b { a }` is an error that names `User.a` when `user { a }` is selected. `field Query.a { b }` with `field Query.b { a }` is an error that names `Query.a` when the entrypoint's field selects `a`, which is the same cycle on the entrypoint's record.
- `field User.Card { Card, bestFriend { Card } }` is an error that names `User.Card`.
- `field User.bestFriend to User { bestFriend { name } }` is an error that names `User.bestFriend`.
- `a_cycle_names_the_first_field_in_step_order_that_selects_itself` keeps its first case and expects `Query.B` in its second. Its name changes to say that the error names the field the walk reaches again.
- In the demo plan, the steps of `bestFriend` and `friends` hold the same index, and that record plan has the one step `User.name`. This replaces the loop in `one_field_selected_on_two_records_has_a_step_in_each_nested_plan`.
- Every index that a step holds, in the entrypoint's steps and in every record plan, is less than the length of `record_plans`. The test checks the demo plan and each recursive fixture.
- A plan in which no selection has a nested selection set has an empty `record_plans`, and so does the plan of an entrypoint on a field with `to`. These are the degenerate cases.
- Two entrypoints that reach `User` with equal nested selection sets have equal record plans for it.
- In one database, a same-record cycle is an error, and after an edit that removes it the plan derives. In one database, a field that selects itself through `bestFriend` has a plan, and after an edit that makes it select itself on the same record the plan is an error.
- An error in a record plan two levels down (a nested selection set under a field without `to`, as in `a_nested_selection_set_under_a_field_without_to_is_an_error`) is the entrypoint's error.

### `crates/typescript_artifacts/tests/generate_artifacts.rs`

- The plan of the recursive program contains `recordPlans: [` and, inside the record plan, `nested: 0`.
- `a_step_of_a_field_with_to_says_how_the_field_is_selected` expects `nested: 0` where it expects `nested: {` today.
- A plan in which no selection has a nested selection set contains `recordPlans: []`.
- `a_plan_without_a_selection_does_not_import_selection_name` expects `import type { EntrypointExecutionPlan } from '@isograph/runtime';`.
- Two fields with equal nested selection sets under them print the same index.

### `libs/isograph-runtime/test/executionPlan.test.ts`

The file imports `type EntrypointExecutionPlan` in place of `type ExecutionPlan`. Every plan literal becomes `{ steps, recordPlans }`, and each inline nested plan moves into `recordPlans`. The assertions do not change. The new tests follow.

- A record plan whose step holds its own index, run on a chain of three records that ends at `null`, constructs the field once on each record, deepest first, and returns the nested value.
- A record plan whose step holds its own index through a field that points to a list runs on a tree of records and ends at the records with an empty list.
- A record plan whose step holds its own index through a record that arrives later constructs nothing on the next record before that record's promise resolves, and the recursion ends at `null`.
- Two record plans that hold each other's index alternate along a chain.
- Two steps that hold one index each run the record plan on their own record.
- The plan of `user { foo, bestFriend { Card, foo } }`, where the selection set of `Card` selects `foo`, has a record plan for the user's record with a `foo` step and a `bestFriend` step, and a record plan for the best friend's record with one `foo` step and a `Card` step. The data of `Card` and the reader's selection set both read the position of that `foo` step. `foo` is constructed once on the user's record and once on the best friend's record, and `Card` and the reader receive the one value that was constructed on the best friend's record.
- The cleanup disposes what was constructed on every record of the chain, in reverse order.
- For data with a cycle, a field that stops calling `constructRecord` for a record it has passed before ends the recursion, and each record is constructed once. The fixture's records carry the set of records passed so far.
- A plan with `recordPlans: []` runs steps that have no `nested`, and a record plan with no steps and one empty selection set gives each reader an empty object. These are the degenerate cases.

### The demo

`demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` is written by hand on `origin/i2`. Change 1 rewrites it by hand in the table form, and change 2 replaces it with the text the printer writes. The test "the construction demo's plan" in `executionPlan.test.ts` holds its own plan literal, which change 1 rewrites. The demo runs as before.

## The requirement in `docs-website/docs/design-docs/mental-model.md`

"SelectionSet" gains two paragraphs after its last paragraph. The rest of the file does not change.

```md
// from docs-website/docs/design-docs/mental-model.md, added at the end of "SelectionSet"
The selection set of a selectable declaration may select that selectable under a selectable with a target. `User.Card` may select `friend { Card }`, where `User.friend` has the target `User`. It may not select that selectable on the same record, directly or through other selectables.

In TypeScript, the function of a field that selects itself needs a return type annotation when the type of one of its return expressions depends on the field's own value. Without the annotation `tsc` reports TS7024 on the function, because TypeScript infers a field's output type from its function. On a cycle through several fields, an annotation on one of the functions is enough.
```

## Changes in order

1. The runtime and the hand-written demo plan take the table form. This is one PR against `i2`, and it is in neither PR 1087 nor PR 1039. In `libs/isograph-runtime/src/executionPlan.ts` the plan types and the executor become the code in "The runtime", and `libs/isograph-runtime/src/index.ts` exports `EntrypointExecutionPlan`. Every plan literal in `libs/isograph-runtime/test/executionPlan.test.ts` is rewritten, and the new runtime tests in "Tests" land. The hand-written `demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` on `i2` is rewritten in the table form. The change contains no planner change and no printer change. It is separable because `libs/isograph-runtime` is the same on `origin/i2` and at the top of the stack, and because nothing on `i2` prints a plan. It is about 37 lines added and 16 removed in the runtime source. It rewrites the plans in the 1,338-line runtime test file and the 193-line demo plan, and most of the change is those plan literals.
2. The planner and the printer produce the table, with the check `field_does_not_select_itself` still in place. The change contains the plan model, `nested_record_plan` returning keys, `entrypoint_execution_plan` and `record_plans`, the printer with `RuntimeTypeName::EntrypointExecutionPlan`, the planner tests and artifact tests that are not about recursion, and the regenerated demo plan. No program that has a plan today loses it, and no program gains one, which is why it is separable from change 3. It needs change 1, because the text the printer writes must type-check against the runtime. The printer reads the plan model, so wherever both exist they change together. It is about 140 lines added and 45 removed in the planner outside tests, and about 30 added and 13 removed in the printer and `imports.rs`. It rewrites the nested plans in the planner's tests and regenerates the 201-line demo plan. Under the option that open question 8 holds, the planner part amends PR 1087, and the printer part, the artifact tests and the regenerated demo plan amend PR 1039.
3. A field can select itself through a field with `to`. `insert_selection` and `insert_selection_set` take `entered`, and `field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted. The planner tests about recursion and about the same-record error land with it, and so do the artifact test of the recursive program and the addition to `docs-website/docs/design-docs/mental-model.md` above. It is separable because it is the only change that alters which programs have a plan and which message a same-record cycle gets. It is about 27 lines added and 93 removed in the planner outside tests. It is a PR after change 2 under either option of open question 8. Its planner part needs PR 1087, and its artifact test needs PR 1039.
4. The docs in the next section are amended. The change contains no code.

The runtime change is first because the runtime's types are the contract that the printer writes to. It can land alone because the demo plan on `i2` is written by hand. `entered` cannot land before change 2. Until the planner makes the table, `field_does_not_select_itself` must stay to keep `nested_record_plan` from calling itself, and it reports every same-record cycle before the walk would.

## Docs this doc amends

- `refactors/pending/execution-plan-generation/04-execution-plan-model.md`, `10-artifact-memos.md` (its sections "The cycle check" and "`record_plan`", which is the name that doc has for `nested_record_plan`) and `overview.md` state the plan as a tree and state the cycle rule.
- `refactors/pending/execution-plan-runtime-types.md` plans `EntrypointExecutionPlan`, which gains `recordPlans`, and its `entrypoint_execution_plan` calls `field_does_not_select_itself`.
- `refactors/pending/execution-plan-arguments.md` is written against `field_does_not_select_itself`.
- `../pico/plan-iso/i2/contracts.md` and `../pico/plan-iso/i2/construction-and-selection.md` state the plan format.

These docs are idle, and each is updated when work on it starts.

## Open questions

1. What the runtime does with data that has a cycle. The options are (a) the runtime does nothing, and a field ends the recursion by not calling `constructRecord`, (b) the runtime keeps, for each `runPlan` call, the chain of records and record plan indices it is nested in, and `constructRecord` throws when its record is `Object.is`-equal to one in the chain with the same index, (c) the runtime throws past a fixed depth, and (d) `mergedSelectionSet` receives the chain so that the field can compare by its own identity. Option (a) costs nothing at run time. A cycle without a guard overflows the stack when records are passed synchronously and runs without end when they arrive later, and nothing names the field. The author can guard today, because the record's type is the author's, so `friend` can pass a record that carries the ids passed so far. Option (b) can only use reference identity, because the runtime knows nothing about the values fields return. It misses a cycle whose records are distinct objects, which is every record parsed from a response, as the demo's `bestFriend` records are. It reports two different records as one when their backing values are equal primitives, as the demo's `Name` and `String` records are. It adds a chain node and a chain walk to every `constructRecord` call, and it puts a rule about records into the runtime, against the invariant that the framework is dumb. Option (c) has no right constant and fails deep data that has no cycle. Option (d) changes the type that every field with `to` returns. This doc holds (a).
2. Whether there is one memo or two. The options are (a) `nested_record_plan` per key, with `entrypoint_execution_plan` building the table, as above, and (b) `nested_record_plan` as a plain function, with `entrypoint_execution_plan` building every record plan itself and writing indices directly. Option (b) needs no `TNested`, no `RecordPlanKey` in a result and no `with_indices`. It loses the node shared between entrypoints, and an edit to any field re-plans every record of each entrypoint that reaches the field. This doc holds (a), because it keeps the memo and the key that PR 1087 has.
3. The name of the plan of an entrypoint. The options are (a) the new type `EntrypointExecutionPlan { steps, record_plans }`, with `ExecutionPlan` unchanged, and (b) `ExecutionPlan` becoming `{ steps, record_plans }` and no longer being the type of `NestedPlan.steps`. Option (b) adds no name and keeps the runtime's exported name, and it changes what `ExecutionPlan` means. This doc holds (a).
4. Which error is reported when several record plans have errors. The options are (a) the first in table order, as above, and (b) the first in depth-first step order, as today, which needs the table filled out of index order (`Vec<Option<NestedPlan>>` or a second pass). This doc holds (a).
5. Which field a same-record error names. The options are (a) the field that the walk reaches again while it is still walking that field's declaration selection set and (b) the first field in step order on a cycle, as today, which needs a second walk over the fields entered. This doc holds (a).
6. The type of `nested` in the runtime. The options are (a) `number`, as `valueIndex` is, and (b) a branded `RecordPlanIndex`, which the generated file writes as `0 as RecordPlanIndex`. This doc holds (a).
7. The text of the same-record message. It says "selects itself, directly or through other fields", and after this change a field may select itself through a field with `to`. The options are (a) to keep the text and (b) to say "on the same record". This doc holds (a), so that the message does not change in the same PR as the rule.
8. How change 2 of "Changes in order" is made. Change 1 is a PR against `i2` under both options, and change 3 follows change 2 under both. The options are (a) to amend PR 1087 with the planner part and PR 1039 with the printer part, the artifact tests and the regenerated demo plan, and (b) to leave both PRs in the inline form and make change 2 as a stack after them. With (a), the nested plans in the planner's tests and the plan assertions in `generate_artifacts.rs` are written once, in the table form, and the demo plan is regenerated once. Its cost is that PR 1087 cannot land until the questions in this doc are settled. With (b), PR 1087 can land as it is. The inline form then lands in the planner and the printer first, and change 2 rewrites every nested plan in the planner's tests, changes the assertions in `generate_artifacts.rs` and regenerates the demo plan a second time. The plan literals in the runtime test file are on `i2` already, and change 1 rewrites them under both options. Once change 1 is on `i2`, the `execution_plan.ts` that the printer in PR 1039 writes does not type-check against the runtime, because it imports `ExecutionPlan`, which the runtime no longer exports, and it holds nested plans inline. PR 1039 therefore cannot land unchanged under either option. Under (b) it lands only before change 1, or with a printer that already writes the table, which is option (a) for PR 1039. Only PR 1087 and PR 1039 hold nested plans. PRs 1090, 1091, 1092, 1093 and 1040 do not mention them: the diff of each against its base contains no `NestedPlan`, `ToStep`, `nested:`, `selectionSets` or `selection_sets`. PR 1092 and PR 1040 name the plan only as a whole, in the import of `execution_plan.ts` and the call of `executeEntrypoint`. This doc holds (a).
