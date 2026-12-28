# Steps that a plugin adds to a plan

A plugin adds a step to the plan of each `fn` by naming a field that it declares, a constant that it computes from the plan, and the arguments of the field. Core prints that field as the last step of the plan, and no reader reads its value. Nothing of this doc is built.

## What the author of a plugin writes

```rust
// crates/log_plugin/src/lib.rs, whole
pub const LOG: Plugin = Plugin {
    name: PluginName("log"), library: LibraryName("@isograph/log"), files: |_| Vec::new().wrap_ok(),
    declarations: |_, _, _| ProvidedDeclarations { entities: Vec::new(), fields: vec![field("silly", serde_json::Value::Null.wrap_some()), field("logPlan", None)], errors: Vec::new() },
    steps: |_, _, records| AddedStep { field: (ParentKey::bare("Root".intern().to()), "logPlan".intern().to()), constant: names(records).into(), arguments: Vec::new() }.wrap_vec(),
};
fn field(name: &'static str, constant: Option<serde_json::Value>) -> ProvidedField {
    ProvidedField { parent: root_type(), name: name.intern().to(), parameters: Vec::new(), target: None, function: LibraryFunction(name), constant, description: None }
}
fn names(records: &PlanRecords) -> Vec<String> {
    records.0.iter().flat_map(|record| record.fields.iter().map(|selection| selection.field.to_string())).collect()
}
```
```ts
// libs/isograph-log/src/index.ts, whole
export const silly = (_: null) => () => 'silly';
export const logPlan = (fields: readonly string[]) => () => console.log(fields.join(' '));
```

## What the app sees

- The config gets `"plugins": { "log": null }`. An author can select `silly` on `Root`. Each `fn` prints the names of the fields of its plan when it runs. The author and the app write nothing else.
- An author cannot select `logPlan`. Its declaration has no constant (`ProvidedField.constant` in `graphql-plugin.md`), so the generator has nothing to call its function with, and core reports the selection.
- A step field declares a global like any field, for example `logPlan(logger: Logger @global)`. Then TypeScript requires `logger` where the app starts a page. The globals of the text of a `fn` also have the globals of the field of each added step, of its own plan and of the plan of each `fn` that its plan reaches, because a `fn` in a selection set receives the globals of the page.

## The types

```rust
// in crates/iso_value_check/src/plugin.rs. `ArgumentValue` is in that crate, which uses `common_lang_types`, so `Plugin` and its types move there from `common_lang_types`, and `PlanVariable` and `LocalOrGlobal` from `isograph_compiler`. `Plugin` gets one member:
/// Returns the steps that the plugin adds to the plan of one `fn`.
pub steps: fn(&serde_json::Value, &[PluginFile<'_>], &PlanRecords) -> Vec<AddedStep>,
/// What the plan of one `fn` constructs, with one record for each record plan: the fields of the author and of every plugin, and no added step. The first record is the record of the `fn`.
pub struct PlanRecords(pub Vec<PlanRecord>);
pub struct PlanRecord { pub fields: Vec<PlanSelection>, pub variants: BTreeMap<(EntityName, VariantName), PlanRecordIndex> }
/// A position in `PlanRecords`.
pub struct PlanRecordIndex(pub usize);
pub struct PlanSelection {
    pub parent: ParentKey, pub field: SelectableName,
    /// One value for each parameter of the field that is not a global, in order. A variable is a variable of the `fn`, by its position, or a global.
    pub arguments: Vec<ArgumentValue<LocalOrGlobal>>,
    /// `None` if the plan constructs nothing on the value of the field.
    pub record: Option<PlanRecordIndex>,
}
/// A field that the plugin declares without a constant. The function of the step is the function of the field, called with `constant`. `arguments` are like those of a `PlanSelection`.
pub struct AddedStep { pub field: (ParentKey, SelectableName), pub constant: serde_json::Value, pub arguments: Vec<ArgumentValue<LocalOrGlobal>> }
// in crates/isograph_compiler/src/added_steps.rs. `Err` is an error of the plan.
#[memo]
pub fn added_steps<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, key: LoadablePlanKey) -> DiagnosticResult<Vec<(ExecutionPlanStep, serde_json::Value)>>
```

- The key of the memo is the key of the plan. The memo reads `nested_record_plan` of that key and of each key that it reaches through a field or a variant, each key once, and the section and the files of each plugin. `nested_record_plan` does not change. The plan of a `fn` therefore has the same key and the same file name with and without plugins, and every plugin receives the same `PlanRecords`, which hold no added step.
- `parent` is a `ParentKey`, because a field on `T` has no entity, and the name `Option` does not tell `Option<User>.x` from `Option<Number>.x`. The arguments tell `user("1")` from `user("2")`, which are two selections.
- An added step is an `ExecutionPlanStep` whose `self_key` and `data` are `None` and whose target is `Opaque`. The generator prints it as it prints the step of a selection, with the function called with the constant. The step has the import of a provided field, an existing kind of step, and `args` as a list with one pair for each parameter of the field, also for a global. Core checks the number of the arguments and not their types.
- The generator prints the added steps after the steps of the plan, in the order of the names of the plugins, which is the order of the map `plugins` of the config. Their values are the last values of the plan, so no value index in the plan changes, and the plan gets no new member.
- `execute` in `executionPlan.ts` returns the last value of the plan today, which would be the value of an added step. It changes in one way. It receives the `NestedPlan` of the `fn` instead of its steps, and returns the value that the reader in `selectionSets` reads under `value`. The plan of a `fn` already prints that reader, and nothing reads it today. Its two callers, the generated call of a `fn` and `constructLoadable`, pass the plan.
- A `fn` in a selection set has a plan of its own, so `steps` is called for it with the records of that plan only, and the `PlanRecords` of the enclosing `fn` do not hold them. Its variables are the variables that it captures and then its parameters. A `fn` in a field that a plugin declares is planned like any other and gets the steps of every plugin.
- Two texts with other names for their variables share one plan, so a plan has no names of variables. A constant that refers to a variable, such as the text of a request, refers to a position.
- An added step is not a selection in the text of the `fn`. Its constant depends on the plan, and the arguments of a selection are part of the key of the plan. An added step runs after the steps of the fields, and no field reads its value.

## One generated plan

```ts
// record_plans/b733b17ed1298c2a.ts in demos/presidents, the plan of the `fn` that loads `LineagePage`, after the steps of `term` and `LineagePage`. `execute` returns value 1, the value of `LineagePage`, and the value of the added step is value 2.
import { logPlan as Root__logPlan__resolver } from '@isograph/log';
    { kind: 'ConstructOpaqueField', field: Root__logPlan__resolver(['term', 'LineagePage', /* and each field under `term` */]), selfKey: null, args: [], data: null },
  ],
  selectionSets: [readFields([{ alias: 'value' as SelectionName, valueIndex: 1 as ValueIndex }])],
```

## Open

- A plan can reach itself. With `field<T> Box<T>.List { next { List } }`, the plan of the record of `next` is the plan that holds the step of `next`, so a tree of records has no end. Answer: `PlanRecords` is a list with one `PlanRecord` for each record plan, and a selection or a variant names its record by position. Cost: one more type and an index, and a plugin that walks from the first record must remember the records that it has visited. The GraphQL plugin finds there the selection that has no finite text.
- `mental-model.md` says that the step of a hoisted request runs before the steps of the fields whose data it fetches, and that these fields read its value. Here the step runs after them and the fields read the store. A step before them would move every value index of the plan. Answer: the step runs last, and the section "Hoisting" of `mental-model.md` changes in the same pull request.
- The plan of `fn() => x` and the plan of a selection set `{ value: x }` have the same key, because `value` is the alias of what a `fn` loads. The step would also run for each record of that selection set. Answer: `loadable_plan` uses an alias that an author cannot write, and the key gets no new member.
- A `fn` on a record other than `Root` gets the step, and the field of the step is declared on `Root`. Answer: the generator prints `selfKey: null` and `data: null` for an added step and core rejects a step field with a selection set, so the function reads nothing of the record and the step is valid on every record.
