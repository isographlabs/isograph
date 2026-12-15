# Each record plan is its own generated file, and a field can select itself through a field with `to`

The plan of an entrypoint stays the steps on the entrypoint's record. The plan for the records that a field with `to` points to moves out of the step and into its own generated file, `__isograph/<Entity>/record_plans/<hash>.ts`. The artifacts of a field are in `__isograph/<Entity>/fields/<field>/`, so no field shares a folder with the record plan files. The step holds the default export of that file, which is a function that returns the record plan. Two steps that read equal selection sets on records of the same entity import the same file, whether they are in one entrypoint or in two. A record plan file can import itself, so the planner accepts a field whose selection set selects the field again under a field with `to`.

A field that needs its own value on the same record stays an error. `field User.a { b }` with `field User.b { a }` has no step order. The walk that orders the fields of one record reports it. The planner does not use pico cycle detection, because no memo in this design calls itself.

The code was read at the refs below, and every `// from` path is a path at the ref named for its file. A change to code that exists is a diff against that ref, and new code is written in full.

- `crates/isograph_compiler/src/execution_plan.rs` at `origin/epg/04b-planner` (`1639a4e5b`, PR 1087).
- `crates/typescript_artifacts/src` at `origin/epg/04-execution-plan-model` (`46242e2b3`, PR 1039).
- `libs/isograph-runtime` and `demos/construction` at `origin/i2` (`edc6e97b4`). PR 1126 has both in the form this doc describes.

Every path of a generated file in this doc is the path after change 1 of "Changes in order", which moves the artifacts of a field into `fields/`.

## The algorithm

The compiler plans one record at a time. A plan is a list of steps that run in order on one record, and each step appends its values to one array.

1. The input of one record's plan is an entity and the selection sets that are read on a record of that entity. The walk visits each selected field in order. Before the walk adds a field, it visits the fields that the field's own selection set selects on the same record. Every field that any selection set needs on the record therefore gets exactly one step, and the step comes after the steps whose values the field reads.
2. Each value that a step appends gets a position. Every selection set, a field's own and each reader's, becomes a list of pairs of an alias and a position. The function of a field receives `data`, the object that the runtime builds from the values at those positions.
3. A step for a field with `to` does not contain the plan of the records below it. The step holds a key, which is the target entity and the distinct selection sets that readers wrote under the field, in the order of their text.
4. Each key is one generated file, named by a hash of the key's text. The default export of the file is a function that builds the record plan on the first call and returns the same plan on every later call. The step's `nested` is that function, imported.
5. The compiler writes one `execution_plan.ts` for each entrypoint and one record plan file for each key that any entrypoint reaches, through any number of record plans. A key that is reached more than once is written once.
6. At run time a step for a field with `to` calls the field once and calls `nested()` to get the record plan. The field calls `constructRecord` for each record that it leads to, and each call runs the steps of the record plan on that record. Recursion ends when a field does not call `constructRecord`.

### A field that two selection sets select on one record

```text
// from src/Page.tsx, a file of the user's project: the literals of `Page` and `Card`, with `field Query.foo` declared
field Query.Page {
  Card
  foo
}

field Query.Card {
  foo
}
```

The plan of `entrypoint Query.Page` has three steps: `foo` at position 0, `Card` at position 1 and `Page` at position 2. The `data` of `Card` is `foo` at 0. The `data` of `Page` is `Card` at 1 and `foo` at 0. `foo` is constructed once, and `Card` receives that constructed value in `data`. Nothing is cached at run time, because the plan has only one `foo` step. The same holds on a record below a field with `to`. For `user { foo bestFriend { Card foo } }`, the record plan of the best friend's record has one `foo` step.

### Two steps that share a record plan file

In the construction demo, `HomePage` selects `bestFriend { name }` and `friends { name }` on the user's record. Both fields point to `User` records, and one selection set, `{ name }`, is read on those records. Both steps hold the key whose text is the two lines `User` and `{name}`, and both import `User/record_plans/a45218fe3a513961.ts`. A second entrypoint that selects `user { name }` imports the same file.

### A record plan that refers to itself

```text
// from src/Page.tsx, a file of the user's project: the literals of `Card` and `Page`
field User.Card {
  name
  friend {
    Card
  }
}

field Query.Page {
  me {
    Card
  }
}
```

The step of `me` holds the key (`User`, `{Card}`), whose file is `User/record_plans/308d49d5e609b69b.ts`. The plan in that file has the steps `name`, `friend` and `Card`. The step of `friend` holds the key (`User`, `{Card}`) too, so the file imports its own default export. At run time the plan runs once on each record that `friend` passes to `constructRecord`.

## What the user sees

```ts
// from src/Page.tsx, a file of the user's project
type CardValue = { readonly name: string; readonly friend: CardValue | null };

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

The file also declares `field Query.me to User`, `field User.name` and `field User.friend to User`. The function of `friend` calls `constructRecord` with the friend's record, and does not call it when the user has no friend.

- The compile succeeds and writes `Query/fields/Page/execution_plan.ts` and `User/record_plans/308d49d5e609b69b.ts`. Today `generate_artifacts` returns the diagnostic "`User.Card` selects itself, directly or through other fields." and nothing is written.
- With `me` set to Alice, whose friend is Bob, whose friend is `null`, the entrypoint returns `{ name: 'Alice', friend: { name: 'Bob', friend: null } }`. `Card` is constructed once on Bob and once on Alice, in that order.
- The function of `Card` has a return type annotation (`: CardValue`). TypeScript needs it because the type of the function's return expression depends on `User__Card__output_type`, which is `ReturnType<typeof Card>`. Without the annotation TypeScript reports TS7022 and TS7024 on `Card`, TS2456 on the alias `User__Card__output_type` and TS2502 on `friend` in `User__Card__param`. A field that selects itself needs the annotation only when the type of one of its return expressions depends on its own value. On a cycle through two fields, an annotation on either field is enough. Only `tsc` reports a missing annotation. The generated `param_type.ts` and `output_type.ts` do not change. These results were measured with TypeScript 5.6.3 and the demo's `tsconfig.json`.
- `field User.a { b }` with `field User.b { a }`, reached by an entrypoint through a selection of `a`, gives the diagnostic "`User.a` selects itself, directly or through other fields." and nothing is written, as today.
- The `execution_plan.ts` of an entrypoint changes its text when one of its steps has a nested selection set. `nested` is then an imported identifier, where today it is an object.
- A record plan file that no entrypoint reaches any more is deleted, like every artifact that is no longer generated (`ArtifactFiles::replace` in `crates/isograph_cli/src/compile.rs`).

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs: User/record_plans/308d49d5e609b69b.ts of the program above
import type { NestedPlan, SelectionName } from '@isograph/runtime';
import {
  Card as User__Card__resolver,
  friend as User__friend__resolver,
  name as User__name__resolver,
} from '../../../Page';
import User__record_plan__308d49d5e609b69b from '../../User/record_plans/308d49d5e609b69b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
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
      nested: User__record_plan__308d49d5e609b69b,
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
});
```

`Query/fields/Page/execution_plan.ts` keeps today's form. It has the steps `me` and `Page`, and the step of `me` has the same `nested` as the step of `friend` above. The file is one folder deeper than the record plan file, so it imports the record plan file from `'../../../User/record_plans/308d49d5e609b69b'`.

The record plan file imports its own default export. The import is read when the function is called, which is after the module has been evaluated. A module that imports its own default export, and two modules that import each other's, type-check with TypeScript 5.6.3 and run under Node as ES modules.

### Data that has a cycle

When Alice's friend is Bob and Bob's friend is Alice, `Card` for Alice needs `Card` for Bob, which needs `Card` for Alice. The runtime does not detect this. With a `friend` that passes the record synchronously, the call stack overflows and the entrypoint throws a `RangeError`. With a `friend` that passes each record after a promise resolves, construction continues without end. The author of `friend` ends the recursion by not calling `constructRecord`. Open question 1 has the options.

## Upstream

Upstream has no execution plan. The decisions below have these upstream counterparts.

- Upstream does not support a field that selects itself through a linked field. It merges the selections of every client field under an entrypoint into one query text and one normalization AST, which is a finite tree (`create_merged_selection_map_for_field_and_insert_into_global_map`, `../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:469`). The comment at line 493 says of recursion "That probably stack overflows right now." This doc deviates because i2 has no merged selection. A record plan runs on one record at a time at run time, so a plan that refers to itself is a finite value.
- For a field that selects itself on the same record, upstream reaches the same function and has no check. i2 reports a diagnostic today and keeps reporting it.
- Upstream refers to a shared part by import. Its reader AST refers to the reader of a selected client field by the imported artifact of that field (`readerArtifact: {reader_artifact_import_name}`, `../isograph/crates/artifact_content/src/reader_ast.rs:490`) and does not embed that field's reader AST. A record plan file is the same choice.
- Upstream writes the artifacts of a field to `<Entity>/<field>/<kind>.ts` (`new_server_object_path.join(new_selectable)`, `../isograph/crates/artifact_content/src/file_system_state.rs:39`) and imports them by that path (`../isograph/crates/common_lang_types/src/entity_and_selectable_name.rs:26`). This doc deviates with `<Entity>/fields/<field>/<kind>.ts`. The folder of an entity now holds two kinds of children, the folders of its fields and its record plan files. A field name is any identifier, so a folder with a fixed name beside the folders of the fields could be the folder of a field. With `fields/`, the folder `record_plans` is beside `fields` and not beside the folder of any field.
- Upstream names an artifact by its entity and field. It uses a SHA-256 in hex for the id of a persisted document (`../isograph/crates/artifact_content/src/operation_text.rs:74`). A record plan belongs to an entity and a list of selection sets, which has no name in the source, so its file is named by a hash.

## The plan model

```diff
// from crates/isograph_compiler/src/execution_plan.rs: `ToStep`
 pub struct ToStep {
     pub selected_without_selection_set: bool,
-    pub nested: Option<NestedPlan>,
+    pub nested: Option<RecordPlanKey>,
 }
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, new
/// The entity of a record and each distinct selection set that is read on the record. Two
/// steps with equal keys have the same record plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey {
    entity: EntityName,
    /// In the order of their texts.
    nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
}

impl RecordPlanKey {
    pub fn entity(&self) -> EntityName {
        self.entity
    }

    /// The name of the entity, then one line for each selection set. The lines are joined
    /// with `\n`, and the text does not end with `\n`. Two keys that are not equal have
    /// different texts.
    pub fn text<TProfile: CompilationProfile>(&self, db: &IsographDb<TProfile>) -> String {
        let mut text = self.entity.to_string();
        self.nested_selection_sets
            .iter()
            .for_each(|nested_selection_set| {
                text.push('\n');
                push_selection_set_text(&mut text, nested_selection_set.lookup(db));
            });
        text
    }
}

/// Returns `selection_set` as the text that `push_selection_set_text` appends.
fn selection_set_text(selection_set: &ReaderSelectionSet) -> String {
    let mut text = String::new();
    push_selection_set_text(&mut text, selection_set);
    text
}

/// Appends `selection_set` to `out` as `{email friend:bestFriend(first after){name}}`. The
/// selections are in written order, with one space between two selections. An alias and its
/// `:` are written only when the alias differs from the name. The parentheses hold the names
/// of the arguments and are written only when the selection passes arguments. Two selection
/// sets that are not equal have different texts.
fn push_selection_set_text(out: &mut String, selection_set: &ReaderSelectionSet) {
    out.push('{');
    selection_set
        .0
        .iter()
        .enumerate()
        .for_each(|(index, selection)| {
            if index > 0 {
                out.push(' ');
            }
            if selection.alias.lookup() != selection.name.lookup() {
                out.push_str(selection.alias.lookup());
                out.push(':');
            }
            out.push_str(selection.name.lookup());
            if !selection.arguments.is_empty() {
                out.push('(');
                selection
                    .arguments
                    .iter()
                    .enumerate()
                    .for_each(|(index, argument)| {
                        if index > 0 {
                            out.push(' ');
                        }
                        out.push_str(argument.lookup());
                    });
                out.push(')');
            }
            if let Some(nested_selection_set) = selection.selection_set.as_ref() {
                push_selection_set_text(out, nested_selection_set);
            }
        });
    out.push('}');
}
```

`ExecutionPlan`, `ExecutionPlanStep`, `ExecutionPlanStepTarget`, `NestedPlan`, `PlanSelectionSet`, `PlanSelection`, `ValueIndex`, `DeclaredField` and `DeclaredFieldTarget` do not change. `NestedPlan` is no longer the type of a field of `ToStep`. It is the value that `nested_record_plan` returns.

The fields of `RecordPlanKey` are private, so only `execution_plan.rs` builds a key, and it builds each one from a map that is ordered by text. A `MemoRef` from `pico::intern_ref` has the identity of the hash of its value, so two equal selection sets written in two literals are one `MemoRef` and one key. `crates/isograph_compiler/src/lib.rs` exports `RecordPlanKey`, `nested_record_plan` and `record_plan_keys` next to the names it exports today. `execution_plan.rs` gains `use intern::Lookup;` and `std::collections::BTreeMap`.

The text is the input of the file name, and it is the order of the selection sets of a key. The order cannot be the order of first selection, because two fields whose readers wrote the same selection sets in a different order would then have two keys and two files. The order cannot be a derived `Ord` or the `MemoRef`, because both depend on the order in which names were interned in one process, and the generated files are checked in. The key text of PR 1126's demo files is this text.

## The planner

### The memos

- `nested_record_plan(db, client, key)` plans one record. It becomes `pub`, takes a `RecordPlanKey` in place of `entity` and `nested_selection_sets`, and does not call itself. It no longer reads the record plans below it.
- `entrypoint_execution_plan(db, client, entity, selectable)` plans the entrypoint's record and returns `DiagnosticResult<ExecutionPlan>`, as today.
- `record_plan_keys(db, client)` is new. It returns each key that any entrypoint reaches. The printer calls it and `nested_record_plan`.
- `declared_field` does not change.

Today an edit that changes the plan of one record re-invokes every `nested_record_plan` and `entrypoint_execution_plan` above it, because each embeds the plans below it. After this change the edit re-invokes the `nested_record_plan` of that key, `record_plan_keys`, and the printer memo of that key's file. The files of the plans above it are not printed again.

```diff
// from crates/isograph_compiler/src/execution_plan.rs: `nested_record_plan` and the end of `entrypoint_execution_plan`
-/// Returns the plan for one record of `entity`, and each of `nested_selection_sets` with its
-/// selections converted to indices into the values of that plan.
+/// Returns the plan for one record of the entity of `key`, and each selection set of `key`
+/// with its selections converted to indices into the values of that plan.
 #[memo]
-fn nested_record_plan<TProfile: CompilationProfile>(
+pub fn nested_record_plan<TProfile: CompilationProfile>(
     db: &IsographDb<TProfile>,
     client: ClientId,
-    entity: EntityName,
-    nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
+    key: RecordPlanKey,
 ) -> DiagnosticResult<NestedPlan> {
-    let nested_selection_sets = nested_selection_sets
+    let nested_selection_sets = key
+        .nested_selection_sets
         .iter()

         .try_for_each(|nested_selection_set| {
-            insert_selection_set(db, client, &mut step_order, entity, nested_selection_set)
+            insert_selection_set(db, client, &mut step_order, key.entity, nested_selection_set)
         })?;
     let positions = ValuePositions::of(step_order.reference());
     NestedPlan {
-        steps: steps(db, client, step_order, positions.reference())?,
+        steps: steps(db, step_order, positions.reference()),
         selection_sets: nested_selection_sets
             .iter()
-            .map(|nested_selection_set| positions.plan_selection_set(entity, nested_selection_set))
+            .map(|nested_selection_set| {
+                positions.plan_selection_set(key.entity, nested_selection_set)
+            })
             .collect(),

     // the last expression of `entrypoint_execution_plan`
-    steps(db, client, step_order, positions.reference())
+    steps(db, step_order, positions.reference()).wrap_ok()
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, new
/// Returns the key of each record plan that the plan of an entrypoint of `client` reaches,
/// through any number of record plans. The keys have no duplicates and are in the order in
/// which they are first reached. Returns `Err` when the plan of an entrypoint or a reached
/// record plan is `Err`.
#[memo]
pub fn record_plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<RecordPlanKey>> {
    let mut keys = IndexSet::new();
    entrypoint_keys(db, client).iter().try_for_each(|entrypoint| {
        let plan =
            entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable)
                .clone_err()?;
        keys.extend(plan.nested_keys().cloned());
        ().wrap_ok::<Diagnostic>()
    })?;
    let mut planned = 0;
    while let Some(key) = keys.get_index(planned).cloned() {
        let record_plan = nested_record_plan(db, client, key).clone_err()?;
        keys.extend(record_plan.steps.nested_keys().cloned());
        planned += 1;
    }
    keys.into_iter().collect::<Vec<_>>().wrap_ok()
}

impl ExecutionPlan {
    /// The key that each step of a field with a nested selection set holds, in step order.
    fn nested_keys(&self) -> impl Iterator<Item = &RecordPlanKey> {
        self.0
            .iter()
            .filter_map(|step| match step.target.reference() {
                ExecutionPlanStepTarget::Opaque => None,
                ExecutionPlanStepTarget::To(to) => to.nested.as_ref(),
            })
    }
}
```

`record_plan_keys` has a loop because it is a worklist. Reading one record plan adds keys to the set that the loop is walking. The loop ends, because a key is an entity and a list of selection sets that are written in the literals, and the literals contain a finite number of selection sets. A key that a plan reaches again, including its own key, is already in the set.

### A step holds the key of the plan below it

```diff
// from crates/isograph_compiler/src/execution_plan.rs: `steps`, `step_target` and `to_step`
 fn steps<TProfile: CompilationProfile>(
     db: &IsographDb<TProfile>,
-    client: ClientId,
     step_order: IndexMap<SelectableKey, StepField<'_>>,
     positions: &ValuePositions<'_>,
-) -> DiagnosticResult<ExecutionPlan> {
-    step_order
-        .into_iter()
-        .map(|(key, field)| {
-            ExecutionPlanStep {
+) -> ExecutionPlan {
+    ExecutionPlan(
+        step_order
+            .into_iter()
+            .map(|(key, field)| ExecutionPlanStep {
                 field: key,
                 directive_set: field.directive_set,
                 data: field
                     .declaration_selection_set
                     .map(|declaration_selection_set| {
                         positions.plan_selection_set(key.entity, declaration_selection_set)
                     }),
-                target: step_target(db, client, field.selected)?,
-            }
-            .wrap_ok()
-        })
-        .collect::<DiagnosticResult<Vec<_>>>()
-        .map(ExecutionPlan)
+                target: step_target(db, field.selected),
+            })
+            .collect::<Vec<_>>(),
+    )
 }

 fn step_target<TProfile: CompilationProfile>(
     db: &IsographDb<TProfile>,
-    client: ClientId,
     selected: Selected<'_>,
-) -> DiagnosticResult<ExecutionPlanStepTarget> {
+) -> ExecutionPlanStepTarget {
     match selected {
-        Selected::Opaque => ExecutionPlanStepTarget::Opaque.wrap_ok(),
-        Selected::To(to) => to_step(db, client, to).map(ExecutionPlanStepTarget::To),
+        Selected::Opaque => ExecutionPlanStepTarget::Opaque,
+        Selected::To(to) => ExecutionPlanStepTarget::To(to_step(db, to)),
     }
 }

-fn to_step<TProfile: CompilationProfile>(
-    db: &IsographDb<TProfile>,
-    client: ClientId,
-    to: ToSelected<'_>,
-) -> DiagnosticResult<ToStep> {
+fn to_step<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, to: ToSelected<'_>) -> ToStep {
     let nested = if to.nested_selection_sets.is_empty() {
         None
     } else {
-        nested_record_plan(
-            db,
-            client,
-            to.target,
-            to.nested_selection_sets
-                .iter()
+        RecordPlanKey {
+            entity: to.target,
+            nested_selection_sets: to
+                .nested_selection_sets
+                .values()
                 .map(|nested_selection_set| {
                     pico::intern_ref(db, nested_selection_set.dereference())
                 })
-                .collect(),
-        )
-        .clone_err()?
-        .clone()
+                .collect::<Vec<_>>(),
+        }
         .wrap_some()
     };
     ToStep {
         selected_without_selection_set: to.selected_without_selection_set,
         nested,
     }
-    .wrap_ok()
 }
```

`to_step` writes the key into the step and does not call `nested_record_plan`. It therefore cannot fail and does not take `client`, and `steps` and `step_target` change for that reason only. Every error of one record's plan comes from the walk.

### The selection sets under a field are in the order of their text

```diff
// from crates/isograph_compiler/src/execution_plan.rs: `ToSelected`, `ToSelected::add_selection`, `Selected::first_selection` and `Selected::values`
 struct ToSelected<'db> {
     target: EntityName,
     selected_without_selection_set: bool,
-    nested_selection_sets: Vec<&'db ReaderSelectionSet>,
+    /// Each distinct nested selection set, by the text that `selection_set_text` returns.
+    nested_selection_sets: BTreeMap<String, &'db ReaderSelectionSet>,
 }

             Some(nested_selection_set) => {
-                if !self.nested_selection_sets.contains(&nested_selection_set) {
-                    self.nested_selection_sets.push(nested_selection_set);
-                }
+                self.nested_selection_sets
+                    .entry(selection_set_text(nested_selection_set))
+                    .or_insert(nested_selection_set);
             }

             DeclaredFieldTarget::To(target) => Selected::To(ToSelected {
                 target,
                 selected_without_selection_set: nested_selection_set.is_none(),
-                nested_selection_sets: nested_selection_set.into_iter().collect(),
+                nested_selection_sets: nested_selection_set
+                    .into_iter()
+                    .map(|nested_selection_set| {
+                        (selection_set_text(nested_selection_set), nested_selection_set)
+                    })
+                    .collect::<BTreeMap<_, _>>(),
             })

     fn values(&self) -> impl Iterator<Item = Option<&'db ReaderSelectionSet>> + '_ {
-        let (without_selection_set, nested_selection_sets) = match self {
-            Selected::Opaque => (None.wrap_some(), [].as_slice()),
+        let (without_selection_set, to) = match self {
+            Selected::Opaque => (None.wrap_some(), None),
             Selected::To(to) => (
                 if to.selected_without_selection_set {
                     None.wrap_some()
                 } else {
                     None
                 },
-                to.nested_selection_sets.as_slice(),
+                to.wrap_some(),
             ),
         };
         without_selection_set.into_iter().chain(
-            nested_selection_sets
-                .iter()
+            to.into_iter()
+                .flat_map(|to| to.nested_selection_sets.values())
                 .map(|nested_selection_set| nested_selection_set.dereference().wrap_some()),
         )
     }
```

A step of a field with `to` appends the value of the field without a selection set first, as today, and then one value for each nested selection set in the order of the map. `ValuePositions::of` reads `values`, and `to_step` reads the same map, so the positions in the plan above and the `selection_sets` of the record plan are in one order.

### The walk reports a field that needs its own value on the same record

`insert_selection` inserts a field into `step_order` after the fields that its declaration selection set selects on the same record. When those selections lead back to the field before it is inserted, the field needs its own value, and no order of steps exists. The walk keeps the set of fields that it has started to insert. A field that is in that set and not yet in `step_order` is one whose declaration selection set is being walked.

```diff
// from crates/isograph_compiler/src/execution_plan.rs: `insert_selection`, `insert_selection_set` and their two callers
 /// Inserts `key` into `step_order` after the fields that its declaration selection set selects,
 /// so that their steps run first. When `step_order` already has `key`, adds this selection to
-/// its entry.
+/// its entry. `entered` holds each field that the walk of this record has started to insert.
+/// Returns `Err` when `entered` holds `key` and `step_order` does not. The declaration
+/// selection set of `key` then selects `key` on the same record, directly or through the
+/// declaration selection sets of other fields.
 fn insert_selection<'db, TProfile: CompilationProfile>(
     db: &'db IsographDb<TProfile>,
     client: ClientId,
     step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
+    entered: &mut HashSet<SelectableKey>,
     key: SelectableKey,
     nested_selection_set: Option<&'db ReaderSelectionSet>,
 ) -> DiagnosticResult<()> {
     if let Some(field) = step_order.get_mut(key.reference()) {
         return field.selected.add_selection(key, nested_selection_set);
     }
+    if !entered.insert(key) {
+        return Diagnostic::new(
+            format!("`{key}` selects itself, directly or through other fields."),
+            None,
+        )
+        .wrap_err();
+    }
     let declared = declared_field_without_variables(db, client, key)?;
     let declaration_selection_set =
         selectable_reader_selection_set(db, client, key.entity, key.selectable)
             .clone_err()?
             .as_ref();
-    field_does_not_select_itself(db, client, key.entity, key.selectable).clone_err()?;
     if let Some(declaration_selection_set) = declaration_selection_set {
         insert_selection_set(
             db,
             client,
             step_order,
+            entered,
             key.entity,
             declaration_selection_set,
         )?;
     }

 fn insert_selection_set<'db, TProfile: CompilationProfile>(
     db: &'db IsographDb<TProfile>,
     client: ClientId,
     step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
+    entered: &mut HashSet<SelectableKey>,
     entity: EntityName,
     selection_set: &'db ReaderSelectionSet,
 ) -> DiagnosticResult<()> {

-        insert_selection(db, client, step_order, key, selection.selection_set.as_ref())
+        insert_selection(db, client, step_order, entered, key, selection.selection_set.as_ref())

     // in `nested_record_plan`
     let mut step_order = IndexMap::new();
+    let mut entered = HashSet::new();
     nested_selection_sets
         .iter()
         .copied()
         .try_for_each(|nested_selection_set| {
-            insert_selection_set(db, client, &mut step_order, key.entity, nested_selection_set)
+            insert_selection_set(
+                db,
+                client,
+                &mut step_order,
+                &mut entered,
+                key.entity,
+                nested_selection_set,
+            )
         })?;

     // in `entrypoint_execution_plan`
     insert_selection(
         db,
         client,
         &mut step_order,
+        &mut HashSet::new(),
         SelectableKey { entity, selectable },
         None,
     )?;
```

`insert_selection` returns before the check when `step_order` holds `key`, because a second selection of a field that already has a step is not a cycle. `entered.insert(key)` therefore returns `false` exactly when `key` was entered and is not yet in `step_order`. Nothing is removed from `entered`. `nested_record_plan` and `entrypoint_execution_plan` each make one set, so the check covers one record. A nested selection set is not walked here. It is read on another record, by the `nested_record_plan` of another key, with that call's own set.

The message is today's text. It names the field that the walk reaches again. For `field Query.Page { A }`, `field Query.A { B, C }`, `field Query.B { D }`, `field Query.D { B }`, `field Query.C { A }`, today's check names `Query.A`, and the walk names `Query.B`, because it enters `B`, then `D`, and then reaches `B` again before it reaches `C`.

`field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted. Their only callers are each other and `insert_selection`. `execution_plan.rs` no longer imports `selection_set_target`, whose other caller is `crates/typescript_artifacts/src/param_type.rs` in PR 1091.

## The printer

### The folder of a field

```diff
// from crates/typescript_artifacts/src/names.rs: `field_folder`
 pub(crate) fn field_folder(key: SelectableKey) -> String {
-    format!("{}/{}", key.entity, key.selectable)
+    format!("{}/fields/{}", key.entity, key.selectable)
 }
```

`artifact_path` takes the folder from `field_folder`, and `relative_module` counts the folders of the importer's path, so no other line of the printer changes for `fields/`. PR 1039 adds `field_folder`, and the line above is part of PR 1039. The printer on `origin/i2` writes `iso.ts` and `tsconfig.json`, which are not artifacts of a field.

### The file of a record plan

```rust
// from crates/typescript_artifacts/src/names.rs, new
pub(crate) const RECORD_PLAN: &str = "recordPlan";

/// The file of one record plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RecordPlanFile {
    pub entity: EntityName,
    /// The first 8 bytes of the SHA-256 of the text of the key, most significant byte first.
    pub hash: u64,
}

pub(crate) fn record_plan_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &RecordPlanKey,
) -> RecordPlanFile {
    RecordPlanFile {
        entity: key.entity(),
        hash: Sha256::digest(key.text(db))
            .iter()
            .take(8)
            .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>()),
    }
}

/// The path is relative to the artifact folder and has no `.ts` extension. The name of the
/// file is the hash as 16 hexadecimal digits.
pub(crate) fn record_plan_module_path(file: RecordPlanFile) -> String {
    format!("{}/record_plans/{:016x}", file.entity, file.hash)
}

pub(crate) fn record_plan_alias(file: RecordPlanFile) -> String {
    format!("{}__record_plan__{:016x}", file.entity, file.hash)
}
```

`crates/typescript_artifacts/Cargo.toml` gains `sha2 = { workspace = true }`. The workspace `Cargo.toml` already lists `sha2 = "0.10.8"`, and no crate of i2 reads it today. The key of the demo's `{ name }` plan has the text `User\n{name}`, whose SHA-256 starts with `a45218fe3a513961`, which is the name PR 1126 gives that file.

The name must be the same in every process and on every machine, because the generated files are checked in. `std::hash::DefaultHasher` does not promise the same result across Rust releases, and the identity of a `MemoRef` depends on the order in which names were interned.

### The modules

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, new
#[memo]
pub(crate) fn record_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: RecordPlanKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(record_plan_module(db, client, key.reference())?)
}

/// Builds the module `<E>/record_plans/<hash>.ts`. Its default export builds the record plan
/// of `key` on the first call and returns the same plan on every later call.
pub(crate) fn record_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: &RecordPlanKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let record_plan = nested_record_plan(db, client, key.clone()).clone_err()?;
    let mut imports = ModuleImports::default();
    let value = nested_expression(db, record_plan, &mut imports);
    built_on_first_call_module(
        db,
        client,
        ArtifactPath(format!(
            "{}.ts",
            record_plan_module_path(record_plan_file(db, key))
        )),
        RECORD_PLAN,
        RuntimeTypeName::NestedPlan,
        imports,
        value,
    )
}

/// Builds the module at `path` with these two items:
/// `let <name>: <type_name> | null = null;` and
/// `export default (): <type_name> => (<name> ??= <value>);`
fn built_on_first_call_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: ArtifactPath,
    name: &str,
    type_name: RuntimeTypeName,
    mut imports: ModuleImports,
    value: Expression,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    imports.add(ImportedName::RuntimeType(type_name));
    let type_ = TypeScriptType::reference(type_name.as_str());
    let items = vec![
        TypeScriptItem::NullInitializedLet(TypedName {
            name: name.to_owned(),
            type_: TypeScriptType::Union(vec![
                type_.clone(),
                TypeScriptType::Keyword(TypeScriptKeyword::Null),
            ]),
        }),
        TypeScriptItem::ExportDefault(Expression::Arrow(
            ArrowFunction {
                params: Vec::new(),
                return_type: type_.wrap_some(),
                body: Expression::NullishAssign(
                    NullishAssign {
                        target: name.to_owned(),
                        value,
                    }
                    .boxed(),
                ),
            }
            .boxed(),
        )),
    ];
    TypeScriptModule {
        imports: import_statements(db, client, path.reference(), imports)?,
        path,
        items,
    }
    .wrap_ok()
}
```

```diff
// from crates/typescript_artifacts/src/execution_plan.rs: the body of `execution_plan_module`, `plan_type` and `to_properties`
     let plan = entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable)
         .clone_err()?;
     let mut imports = ModuleImports::default();
-    let items = vec![
-        TypeScriptItem::NullInitializedLet(TypedName {
-            name: EXECUTION_PLAN.to_owned(),
-            type_: TypeScriptType::Union(vec![
-                plan_type(&mut imports),
-                TypeScriptType::Keyword(TypeScriptKeyword::Null),
-            ]),
-        }),
-        TypeScriptItem::ExportDefault(Expression::Arrow(
-            ArrowFunction {
-                params: Vec::new(),
-                return_type: plan_type(&mut imports).wrap_some(),
-                body: Expression::NullishAssign(
-                    NullishAssign {
-                        target: EXECUTION_PLAN.to_owned(),
-                        value: plan_expression(plan, &mut imports),
-                    }
-                    .boxed(),
-                ),
-            }
-            .boxed(),
-        )),
-    ];
-    let path = ArtifactPath(artifact_path(entrypoint, EXECUTION_PLAN_FILE));
-    TypeScriptModule {
-        imports: import_statements(db, client, path.reference(), imports)?,
-        path,
-        items,
-    }
-    .wrap_ok()
+    let value = plan_expression(db, plan, &mut imports);
+    built_on_first_call_module(
+        db,
+        client,
+        ArtifactPath(artifact_path(entrypoint, EXECUTION_PLAN_FILE)),
+        EXECUTION_PLAN,
+        RuntimeTypeName::ExecutionPlan,
+        imports,
+        value,
+    )
 }

-fn plan_type(imports: &mut ModuleImports) -> TypeScriptType {
-    imports.add(ImportedName::RuntimeType(RuntimeTypeName::ExecutionPlan));
-    TypeScriptType::reference(RuntimeTypeName::ExecutionPlan.as_str())
-}

-fn to_properties(
+fn to_properties<TProfile: CompilationProfile>(
+    db: &IsographDb<TProfile>,
     to: &ToStep,
     imports: &mut ModuleImports,
-) -> impl Iterator<Item = ObjectProperty> + use<> {
+) -> impl Iterator<Item = ObjectProperty> + use<TProfile> {
     let selected_without_selection_set = if to.selected_without_selection_set {
         BooleanLiteral::True
     } else {
         BooleanLiteral::False
     };
-    let nested = to.nested.as_ref().map_or(Expression::Null, |nested| {
-        nested_expression(nested, imports)
+    let nested = to.nested.as_ref().map_or(Expression::Null, |key| {
+        let file = record_plan_file(db, key);
+        imports.add(ImportedName::RecordPlan(file));
+        Expression::Identifier(record_plan_alias(file))
     });
```

`built_on_first_call_module` is the item list and the module construction of today's `execution_plan_module`, moved, with the name and the runtime type as parameters. `to_properties` writes the imported name of the record plan file where today it writes the plan, and it needs `db` to compute the file of a key. `plan_expression`, `step_expression` and `nested_expression` each gain the first parameter `db: &IsographDb<TProfile>` and the type parameter `TProfile: CompilationProfile`, and each passes `db` to the function it calls. Nothing else in the three changes. `nested_expression` is called once for each record plan file, by `record_plan_module`, and no longer from `to_properties`.

### The import of a record plan file

```diff
// from crates/typescript_artifacts/src/imports.rs: `ImportedName`, `RuntimeTypeName` and the `match name` in `imported_binding`
     RuntimeType(RuntimeTypeName),
     Resolver(SelectableKey),
+    /// `import <E>__record_plan__<hash> from '<path to E/record_plans/hash>'`
+    RecordPlan(RecordPlanFile),
 }

     ExecutionPlan,
+    NestedPlan,
     SelectionName,
 }

             RuntimeTypeName::ExecutionPlan => "ExecutionPlan",
+            RuntimeTypeName::NestedPlan => "NestedPlan",
             RuntimeTypeName::SelectionName => "SelectionName",

+        ImportedName::RecordPlan(file) => ImportedBinding {
+            from: relative_module(importer, record_plan_module_path(file).as_str()),
+            kind: ImportKind::Value,
+            binding: Binding::Default(record_plan_alias(file)),
+        }
+        .wrap_ok(),
```

The new arm is a default import. PR 1039 has no default import. PR 1092 (`origin/epg/05d-entrypoint`) adds `Binding::Default` and `Bindings` to `imports.rs`, `ImportClause` to `module.rs`, and the printing of an `ImportClause` to `swc.rs`, for the import of `execution_plan.ts` in `entrypoint.ts`. That support moves into the PR that prints record plan files, unchanged.

`relative_module` writes one `..` for each folder between the artifact folder and the importer, followed by the path from the artifact folder. A record plan file, `User/record_plans/<hash>.ts`, is two folders below the artifact folder, so it imports a record plan file of its own entity as `../../User/record_plans/<hash>`. An `execution_plan.ts`, `Query/fields/Page/execution_plan.ts`, is three folders below, so it imports that file as `../../../User/record_plans/<hash>`.

### The list of artifacts

```diff
// from crates/typescript_artifacts/src/lib.rs: `generate_artifacts`
 /// Returns the path and text of every artifact, in this order: `iso.ts`, the execution plan of
-/// each entrypoint, and `tsconfig.json`. Each entry is a reference into the result of the memo
-/// that made the artifact. Returns `Err` when any artifact cannot be made.
+/// each entrypoint, each record plan, and `tsconfig.json`. Each entry is a reference into the
+/// result of the memo that made the artifact. Returns `Err` when any artifact cannot be made.

     let entrypoints = entrypoint_keys(db, client)
         .iter()
         .map(|key| execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable));
+    let record_plans = record_plan_keys(db, client)
+        .clone_err()?
+        .iter()
+        .map(|key| execution_plan::record_plan_artifact(db, client, key.clone()));
     std::iter::once(iso::iso_artifact(db))
         .chain(entrypoints)
+        .chain(record_plans)
         .map(|artifact| artifact.clone_err())
```

`generate_artifacts` returns `Err` when any record plan has an error, so an `execution_plan.ts` is never written with an import of a file that does not exist. It returns the error of `record_plan_keys` before the error of any artifact. The PRs above PR 1039 add the artifacts of each field and `entrypoint.ts` to this function, and the record plans stay after the entrypoints.

## The runtime

PR 1126 has this section and the next one.

```diff
// from libs/isograph-runtime/src/executionPlan.ts: `ConstructFieldStep`, `ConstructDisposableFieldStep`, `NestedPlan` and `pushSelectionSetResults`
  * When `selectedWithoutSelectionSet` is true, the step appends the result of `noSelectionSet`. When `nested` is not
- * null, the step calls `mergedSelectionSet` once, with a `constructRecord` that runs `nested.steps` on one record. The
- * step then calls `readerSelectionSet` once for each entry of `nested.selectionSets` and appends each result in order.
+ * null, it returns the plan of the records that the field points to. The step calls `mergedSelectionSet` once, with a
+ * `constructRecord` that runs that plan's `steps` on one record. The step then calls `readerSelectionSet` once for each
+ * entry of that plan's `selectionSets` and appends each result in order.
  */

   // in `ConstructFieldStep` and in `ConstructDisposableFieldStep`
   readonly selectedWithoutSelectionSet: boolean;
-  readonly nested: NestedPlan | null;
+  readonly nested: (() => NestedPlan) | null;
 };

  * `steps` runs on each record that a field declared with `to` points to. `selectionSets` has one entry for each
  * distinct selection set that readers wrote under the field, and each entry reads the values of `steps`.
+ *
+ * A step holds a function that returns the `NestedPlan`, so that a step of a `NestedPlan` can hold that same
+ * `NestedPlan`.
  */
-type NestedPlan = {
+export type NestedPlan = {
   readonly steps: ExecutionPlan;
   readonly selectionSets: ReadonlyArray<SelectionSet>;
 };

 function pushSelectionSetResults(
   mutableValues: Array<unknown>,
   constructedField: ConstructedField<unknown, unknown>,
-  nested: NestedPlan,
+  nested: () => NestedPlan,
   variables: Variables,
 ): CleanupFn {
-  const { steps, selectionSets } = nested;
+  const { steps, selectionSets } = nested();
   const [constructed, disposeConstructed] = constructedField.mergedSelectionSet(
     (record) => runPlan(steps, variables, record),
   );
```

`libs/isograph-runtime/src/index.ts` exports `type NestedPlan`. `ExecutionPlan`, `executeEntrypoint`, `runPlan`, the two opaque step types and every other function do not change. The generated `entrypoint.ts` does not change. It passes `executionPlan()` to `executeEntrypoint`.

The step calls `nested()` when the step runs. The first call builds the record plan object, and that object holds the functions of the plans below it without calling them. A plan that holds itself is therefore built once. `mergedSelectionSet` belongs to the field. It calls `constructRecord` once for each record the field points to, at the time the field chooses, so a step whose record plan is its own plan runs again only when its field passes another record.

Two steps that hold the same function run the same record plan on their own records. A record plan is immutable data, and each `runPlan` call has its own `values` and `cleanups`.

## The demo plan in PR 1126

The `execution_plan.ts` of the demo is written by hand. After change 1 it is `demos/construction/src/__isograph/Query/fields/HomePage/execution_plan.ts`, with every nested plan inline. PR 1126 writes it and four record plan files by hand, in the form the printer will write.

- `Query/fields/HomePage/execution_plan.ts` has the steps `user`, `Header` and `HomePage`. The step of `user` imports the first file below.
- `User/record_plans/7353b83e90436c07.ts` has the key `User`, `{email name{asString{uppercase}}}`, `{name bestFriend{name} friends{name}}`. It is the plan of the user's record for the two readers of `user`, `Header` and `HomePage`.
- `Name/record_plans/38e06ebe44aad386.ts` has the key `Name`, `{asString{uppercase}}`.
- `String/record_plans/8422564c4e44ff90.ts` has the key `String`, `{uppercase}`.
- `User/record_plans/a45218fe3a513961.ts` has the key `User`, `{name}`. The steps of `bestFriend` and `friends` both import it.

PR 1040 replaces the hand-written files with the generated ones.

## Properties this changes

- `ToStep.nested` holds a `RecordPlanKey`. Today it holds a `NestedPlan`. The plan of an entrypoint is the steps of one record. Today it is a tree.
- A step of a field with `to` appends the values of its nested selection sets in the order of their text. Today it appends them in the order in which they are first selected.
- `nested_record_plan` is `pub`, takes a `RecordPlanKey`, and does not call itself. `steps`, `step_target` and `to_step` do not take `client` and do not return a `Result`.
- `ToSelected.nested_selection_sets` is a `BTreeMap` from text to selection set. Today it is a `Vec`.
- `insert_selection` and `insert_selection_set` take `entered`. `field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted.
- A field that selects itself only through a field with `to` has a plan. Today it is an error.
- The message for a field that selects itself on the same record names the field that the walk reaches again. Today it names the first field in step order whose selections reach it again.
- `entrypoint_execution_plan` returns `Ok` when a record plan below the entrypoint has an error. `record_plan_keys` and `generate_artifacts` return that error. Today `entrypoint_execution_plan` returns it.
- The artifacts of a field are in `<Entity>/fields/<field>/`. Today they are in `<Entity>/<field>/`.
- The compiler writes a file for each record plan under `<Entity>/record_plans/`. In an `execution_plan.ts`, `nested` is an imported identifier or `null`. Today it is an object or `null`.
- In the runtime, `nested` is `(() => NestedPlan) | null`, and `NestedPlan` is exported.
- `typescript_artifacts` depends on `sha2`.

## Decisions that need a yes

- The default export of a record plan file is a function that returns the plan, built on the first call and kept, which is the form `execution_plan.ts` has. `nested` holds that function or `null`. A direct reference to the plan object would be read while the importing module is evaluated, and it fails when a file imports itself or two files import each other.
- The name of a record plan file is the first 16 hexadecimal digits of the SHA-256 of the key's text, so the file is `<Entity>/record_plans/<hash>.ts`. It cannot sit under one field, because two readers that select under the same field on one record share one plan, and two fields share a file.
- `typescript_artifacts` gains the dependency `sha2`, which the workspace already lists and upstream uses.
- `if !entered.insert(key)` reads the `bool` that `HashSet::insert` returns. The design adds no `bool` field, parameter or return type.

The Rust in this doc has no `panic!`, `expect`, `unwrap`, `unreachable!` or indexing, no shared-state primitive and no trait. The TypeScript has no non-null assertion.

## Tests

### `crates/isograph_compiler/src/execution_plan.rs`

A test that compares a step's target with a nested plan written inline compares the plan that `nested_record_plan` returns for the step's key. `nested_under` takes the database and returns that plan. The new and changed tests follow.

- In the demo plan, the steps of `bestFriend` and `friends` hold equal keys, and the plan of that key has the one step `User.name`.
- Two fields whose readers wrote the same two selection sets in the opposite order hold equal keys.
- `field User.Card { bestFriend { Card } }` under `field Query.Page { user { Card } }` has a plan. The step of `bestFriend` in the plan of the key that `user` holds, holds that same key. This replaces `a_field_that_reaches_itself_is_a_cycle`.
- `field User.A { bestFriend { B } }` with `field User.B { bestFriend { A } }` under `user { A }` has two keys, and the `bestFriend` step of each plan holds the other key.
- `field User.a { b }` with `field User.b { a }` is an error that names `User.a` when `user { a }` is selected.
- `field User.Card { Card, bestFriend { Card } }` is an error that names `User.Card`.
- `a_cycle_names_the_first_field_in_step_order_that_selects_itself` expects `Query.B` in its second case, and its name changes to say that the error names the field the walk reaches again.
- `record_plan_keys` returns each key once when two entrypoints reach it. It returns no key when no selection has a nested selection set. It returns the error of a record plan two levels below an entrypoint.
- The text of a selection set with an alias, with arguments, with a nested selection set and with no selection is `{a:name}`, `{name(first after)}`, `{bestFriend{name}}` and `{}`.

### `crates/typescript_artifacts/tests/generate_artifacts.rs`

- The artifacts of the recursive program contain `User/record_plans/308d49d5e609b69b.ts`. That file and `Query/fields/Page/execution_plan.ts` both import it.
- Two entrypoints that select `user { name }` produce one record plan file.
- `a_step_of_a_field_with_to_says_how_the_field_is_selected` expects `nested: User__record_plan__` followed by the hash where it expects `nested: {` today.
- A program in which no selection has a nested selection set produces no record plan file.

### `libs/isograph-runtime/test/executionPlan.test.ts`

PR 1126 has these. Every plan literal holds functions. Its new tests cover two steps that hold one record plan, the `foo` case of "The algorithm" under a field with `to`, a record plan with no steps, and a record plan that refers to itself: along a chain, under a list, under a record that arrives later, two plans that refer to each other, disposal in reverse order, and data with a cycle that the field ends.

## The requirement in `docs-website/docs/design-docs/mental-model.md`

"SelectionSet" gains two paragraphs after its last paragraph.

```md
// from docs-website/docs/design-docs/mental-model.md, added at the end of "SelectionSet"
The selection set of a selectable declaration may select that selectable under a selectable with a target. `User.Card` may select `friend { Card }`, where `User.friend` has the target `User`. It may not select that selectable on the same record, directly or through other selectables.

In TypeScript, the function of a field that selects itself needs a return type annotation when the type of one of its return expressions depends on the field's own value. Without the annotation `tsc` reports TS7024 on the function, because TypeScript infers a field's output type from its function. On a cycle through several fields, an annotation on one of the functions is enough.
```

## Changes in order

1. The artifacts of a field move from `__isograph/<Entity>/<field>/<kind>.ts` to `__isograph/<Entity>/fields/<field>/<kind>.ts`, in one PR against `i2` that lands before PR 1126. It moves the artifacts under `demos/construction/src/__isograph/`, and the relative imports in the moved files follow. The Babel plugin (`artifactDirToArtifact` in `libs/isograph-babel-plugin/compileTag.js`) and the swc plugin (`file_to_artifact` in `crates/swc_isograph_plugin/src/lib.rs`) import `entrypoint.ts` from the new folder. `iso.ts` stays at `__isograph/iso.ts` and imports each `param_type` from the new folder. `field_folder` in PR 1039 gains `fields/`, as "The folder of a field" states. The change adds no record plan file.
2. PR 1126, against `i2`. The runtime takes a function in `nested`, and the hand-written demo plan becomes five files. It contains no planner change and no printer change. It is separable because nothing on `i2` prints a plan.
3. The planner writes keys and the printer writes record plan files, with the check `field_does_not_select_itself` still in place. The change contains `RecordPlanKey` and its text, the ordered map in `ToSelected`, `to_step`, `nested_record_plan`, `record_plan_keys`, the printer, the default-import support from PR 1092, and the tests that are not about recursion. No program gains or loses a plan. It needs change 2, because the text the printer writes must type-check against the runtime. Under the option that open question 7 holds, the planner part amends PR 1087 and the printer part amends PR 1039.
4. A field can select itself through a field with `to`. `insert_selection` and `insert_selection_set` take `entered`, and `field_does_not_select_itself`, `fields_selected_by` and `push_selected_fields` are deleted. The tests about recursion and the addition to `mental-model.md` land with it. It is the only change that alters which programs have a plan.
5. The docs in the next section are amended.

`entered` cannot replace `field_does_not_select_itself` before change 3. Until a step holds a key, `nested_record_plan` calls itself for a field that selects itself through a field with `to`.

Once change 2 is on `i2`, the `execution_plan.ts` that the printer of PR 1039 writes today does not type-check against the runtime, because it holds nested plans inline. PR 1039 lands with the printer of change 3 or before change 2.

## Docs this doc amends

- `refactors/pending/execution-plan-generation/04-execution-plan-model.md`, `10-artifact-memos.md` and `overview.md` state a nested plan as a part of its step, and state the cycle rule.
- `refactors/pending/execution-plan-runtime-types.md` and `refactors/pending/execution-plan-arguments.md` are written against `field_does_not_select_itself` and the inline `nested`. When `ReaderSelection` gains the values of arguments, `push_selection_set_text` writes them.
- `../pico/plan-iso/i2/contracts.md` and `../pico/plan-iso/i2/construction-and-selection.md` state the plan format.

These docs are idle, and each is updated when work on it starts.

## Open questions

1. What the runtime does with data that has a cycle. The options are (a) the runtime does nothing, and a field ends the recursion by not calling `constructRecord`, (b) the runtime throws when `constructRecord` receives a record that is `Object.is`-equal to one it is already nested in for the same record plan, (c) the runtime throws past a fixed depth, and (d) `mergedSelectionSet` receives the chain of records. Option (b) misses every cycle whose records are distinct objects, which is every record parsed from a response, and it puts a rule about records into the runtime. Option (c) fails deep data that has no cycle. Option (d) changes the type that every field with `to` returns. This doc holds (a).
2. Whether `Card` needs anything more than `data` to receive the constructed `foo`. The user wrote "dependency injection? maybe not needed". This doc holds that nothing more is needed. The plan has one `foo` step, and the `data` of `Card` reads its position.
3. The order of the selection sets of a key. The options are (a) the order of their text and (b) the order of first selection. Option (b) keeps today's order of a step's values, and two fields whose readers wrote the same selection sets in a different order then get two files with the same steps. This doc holds (a), which PR 1126 has.
4. The text of a selection with an alias or with arguments. PR 1126 states the text only for a selection that has neither. This doc holds `alias:name` and `name(first after)`.
5. The length of the hash in the file name. The options are (a) 16 hexadecimal digits and (b) all 64. With (a), two keys of one entity that share the 16 digits would be written to one path, and nothing reports it. For 100,000 keys the probability is about 3 in 10 billion. This doc holds (a), which PR 1126 has, and adds no check.
6. Which error is reported when several plans have errors. This doc holds the first error that `record_plan_keys` meets: the entrypoints in the order of `entrypoint_keys`, then the record plans in the order in which they are first reached. Today it is the first in depth-first step order of one entrypoint.
7. How change 3 is made. The options are (a) to amend PR 1087 with the planner part and PR 1039 with the printer part and (b) to leave both PRs in the inline form and make change 3 after them. With (b) the inline form lands first, and change 3 then rewrites every nested plan in the planner's tests and the assertions in `generate_artifacts.rs`. PR 1039 cannot land unchanged after change 2 under either option. This doc holds (a).
8. Which field a same-record error names, and its text. The options for the field are (a) the field that the walk reaches again and (b) the first field in step order on a cycle, as today, which needs a second walk. The text says "selects itself, directly or through other fields", and after change 4 a field may select itself through a field with `to`. This doc holds (a) and keeps the text.
