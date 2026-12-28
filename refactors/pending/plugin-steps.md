# Steps that a plugin adds to a plan

A plugin adds a step to the plan of each `fn` by naming a field that it declares and a constant that it computes from the plan. Core prints that field as the last step of the plan, and no reader reads its value. Nothing of this doc is built.

## What the author of a plugin writes

```rust
// crates/log_plugin/src/lib.rs, whole. `declarations` returns iso text until it returns Rust values.
pub const LOG: Plugin = Plugin {
    name: PluginName("log"), library: LibraryName("@isograph/log"), files: |_| Vec::new().wrap_ok(),
    declarations: |_, _, _| ProvidedDeclarations {
        iso_text: "field Root.silly @provided @readonly\nfield Root.logPlan @provided @readonly\n".to_owned(),
        functions: [("silly", "silly"), ("logPlan", "logPlan")].into_iter().map(|(field, function)| (("Root".intern().to(), field.intern().to()), LibraryFunction(function))).collect(),
        errors: Vec::new(),
    },
    steps: |_, _, records| AddedStep { field: ("Root".intern().to(), "logPlan".intern().to()), constant: names(records).into() }.wrap_vec(),
};
fn names(records: &PlanRecords) -> Vec<String> {
    let fields = records.fields.iter().flat_map(|selection| std::iter::once(format!("{}.{}", selection.parent, selection.field)).chain(names(selection.records.reference())));
    fields.chain(records.variants.values().flat_map(names)).collect()
}
```
```ts
// libs/isograph-log/src/index.ts, whole
export const silly = () => 'silly';
export const logPlan = (fields: readonly string[]) => () => console.log(fields.join(' '));
```

## What the app sees

- The config gets `"plugins": { "log": null }`. An author can select `silly` on `Root`. Each `fn` prints the fields of its plan when it runs. The author and the app write nothing else.
- A step field declares a global like any field, for example `field Root.logPlan(logger: Logger @global)`. Then TypeScript requires `logger` where the app starts a `fn`, because `reachable_globals` of the text of a `fn` also has the globals of the field of each added step of its plan.

## The types

```rust
// in crates/common_lang_types/src/plugin.rs. `Plugin` gets one member:
/// Returns the steps that the plugin adds to the plan of one `fn`.
pub steps: fn(&serde_json::Value, &[PluginFile<'_>], &PlanRecords) -> Vec<AddedStep>,
/// What the plan of one `fn` constructs on one record: the fields of the author and of every plugin, and no added step.
pub struct PlanRecords { pub fields: Vec<PlanSelection>, pub variants: BTreeMap<(EntityName, VariantName), PlanRecords> }
pub struct PlanSelection { pub parent: EntityName, pub field: SelectableName, pub records: PlanRecords }
/// A field that the plugin declares. The function of the step is the function of the field, called with `constant`.
pub struct AddedStep { pub field: (EntityName, SelectableName), pub constant: serde_json::Value }
// in crates/isograph_compiler/src/added_steps.rs. `Err` is an error of the plan.
#[memo]
pub fn added_steps<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, key: LoadablePlanKey) -> DiagnosticResult<Vec<(SelectableKey, serde_json::Value)>>
```

- The key of the memo is the key of the plan. The memo reads `nested_record_plan` of that key and of each key below it, and the section of each plugin in the config. `nested_record_plan` does not change. The plan of a `fn` therefore has the same key and the same file name with and without plugins, and every plugin receives the same `PlanRecords`, which hold no added step.
- The generator prints the added steps after the steps of the plan, in the order of the plugins, with the import of a provided field and with an existing kind of step. Their values are the last values of the plan, so no value index in the plan changes, and the plan gets no new member.
- `execute` in `executionPlan.ts` returns the last value of the plan today, which would be the value of an added step. It changes in one way. It receives the `NestedPlan` of the `fn` instead of its steps, and returns the value that the reader in `selectionSets` reads under `value`. The plan of a `fn` already prints that reader, and nothing reads it today. Its two callers, the generated call of a `fn` and `constructLoadable`, pass the plan.
- A `fn` in a selection set has a plan of its own, so `steps` is called for it with the fields of that plan only, and the `PlanRecords` of the enclosing `fn` do not hold them. A `fn` in a field that a plugin declares is planned like any other and gets the steps of every plugin. An added step is not a selection in the text of the `fn`. Its constant depends on the plan, and the arguments of a selection are part of the key of the plan. An added step runs after the steps of the fields, and no field reads its value.

## One generated plan

```ts
// record_plans/b733b17ed1298c2a.ts, the plan of the `fn` that loads `LineagePage`, after the steps of `term` and `LineagePage`. `execute` returns value 1, the value of `LineagePage`, and the value of the added step is value 2.
import { logPlan as Root__logPlan__resolver } from '@isograph/log';
    { kind: 'ConstructOpaqueField', field: Root__logPlan__resolver(['Root.term', 'Root.LineagePage']), selfKey: null, args: {}, data: null },
  ],
  selectionSets: [readFields([{ alias: 'value' as SelectionName, valueIndex: 1 as ValueIndex }])],
```

## Open

- `mental-model.md` says that the step of a hoisted request runs before the steps of the fields whose data it fetches, and that these fields read its value. Here the step runs after them and the fields read the store. A step before them would move every value index of the plan. Answer: the step runs last, and the section "Hoisting" of `mental-model.md` changes in the same pull request.
- The plan of `fn() => x` and the plan of a selection set `{ value: x }` have the same key, because `value` is the alias of what a `fn` loads. The step would also run for each record of that selection set. Answer: `loadable_plan` uses an alias that an author cannot write, and the key gets no new member.
- A `fn` on a record other than `Root` gets the step, and the field of the step is declared on `Root`. Answer: the generator prints `selfKey: null` and `data: null` for an added step and core rejects a step field with a selection set, so the function reads nothing of the record and the step is valid on every record.
- An author can select the field of a step, and that selection has no constant of a plan. Answer: the field has the constant of its declaration, as every provided field does once `declarations` returns Rust values. The selection is valid, and no rule is added.
- `PlanSelection` has no arguments, and `AddedStep` gives no value to a parameter without `@global`. The GraphQL step needs both for the variables of its request. Answer: both types get `arguments` in the pull request of the GraphQL step, which has the reader. `log` reads neither.
