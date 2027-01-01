# Everything the compiler writes is a function of sorted selection sets

The user's requirement, in the user's words: "nothing should be in source order but rather alphabetic", "foo { b a } should canonically be foo { a b }", "auto format should not chagne order in iso literal", "but in generated files everythin should be as if sorted".

The iso literal keeps the order in which its author wrote it. The parser's `SelectionSet`, the formatter, hover, semantic tokens, go-to-definition and the spans of validation errors read the parsed literal, and none of them changes. `ReaderSelectionSet`, which is what the planner and the printer read, becomes a sorted set. Every generated file and every generated file name is then a function of the sorted form, and reordering the selections of a literal changes no generated file.

Sorted means the derived `Ord` of the Rust types. For a name that is byte order of its text, because `StringKey` derives `Ord` over `StringId` (`relay-crates/intern/src/string_key.rs:29`), `StringId` compares `as_str()` (`relay-crates/intern/src/string.rs:136`), and `string_key_newtype` derives `Ord` on each name type (`crates/string_key_newtype/src/lib.rs:7`). `Header` sorts before `email`, because every uppercase ASCII letter is less than every lowercase one. The printer's import statements are already in this order (`crates/typescript_artifacts/src/imports.rs:168`). No selection set is serialized in order to compare it.

The base is `i2` at `adccbbe84`. Every `// from` path below is a path at that commit.

## What the user writes and sees

```text
// from src/Page.tsx, a file of the user's project
field Query.A {
  user {
    name
    email
  }
}

field Query.B {
  user {
    email
    name
  }
}

field Query.Page {
  A
  B
}
```

Today the step of `Query.user` appends two values, the record plan of the user's record has two entries in `selectionSets`, and the runtime calls the `readerSelectionSet` of `user` twice. After this change the two selection sets under `user` are one `ReaderSelectionSet`. The step appends one value, the record plan has one entry, `readerSelectionSet` is called once, and `A` and `B` receive the same object.

The user sees four differences in what their code receives and in the generated files:

- The keys of the `data` object that a field's function receives, and of the object that a reader receives through `readerSelectionSet`, are in sorted order. The runtime inserts them in the order of the plan's pairs (`libs/isograph-runtime/src/executionPlan.ts:320`). The object that the runtime builds for the record under `user` above has the keys `email`, `name` in that order, for `A` and for `B`.
- The members of `data` in `param_type.ts` are in sorted order.
- The fields of a record are constructed in the order that "The order of steps" below states, so the order in which two fields of one record start their requests can change.
- Moving a selection within its selection set changes no generated file. The formatter does not move it back or sort it.

## Upstream

- Upstream's parsed selection set is a `Vec` in written order (`../isograph/crates/isograph_lang_types/src/declarations/client_selectable_declaration.rs:62`).
- Upstream's reader AST is in written order. `generate_reader_ast_with_path` iterates `selection_set.item.selections` (`../isograph/crates/artifact_content/src/reader_ast.rs:712`), and so does the param type (`../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:39`).
- Upstream's normalization AST and query text are sorted. `MergedSelectionMap` is `BTreeMap<NormalizationKey, MergedServerSelection>` (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:33`), and `NormalizationKey` derives `Ord` (`create_merged_selection_set.rs:176`).
- Upstream sorts the overloads of `iso.ts` with `sort_field_name` (`../isograph/crates/artifact_content/src/iso_overload_file.rs:446`), which `overload_order` in i2 matches.

i2 deviates from upstream on the reader side. Upstream has two outputs for one selection set, a reader AST in written order and a merged map in sorted order, so two readers that wrote the same selections in a different order still share one merged selection. i2 has one plan, and `ReaderSelectionSet` equality decides whether two readers share a value, a `selectionSets` entry and a record plan file. In written order, two readers that differ only in order get two of each.

## The order of everything the compiler writes, today

Each item states its order at `adccbbe84` and where the order comes from.

- `entrypoint_keys`, `declared_field_keys` and `declared_entity_names` are sorted. Each collects into a `BTreeSet` (`crates/isograph_compiler/src/schema.rs:200`, `:220`, `:236`). The file order and the literal order of `source_iso_literal_items` (`schema.rs:379`) do not reach them.
- A definition is found with `unique_definition` (`schema.rs:74`), which returns the one definition or an error. The order of files and of literals in a file does not reach it.
- The overloads of `iso.ts` are sorted by `overload_order` (`crates/typescript_artifacts/src/iso.rs:65`).
- Import statements and their specifiers are sorted. `ModuleImports` is a `BTreeSet`, and `statements` groups into a `BTreeMap` (`crates/typescript_artifacts/src/imports.rs:23`, `:185`).
- `output_type.ts` and `entrypoint.ts` contain no list.
- The members of `data` in `param_type.ts` are in the written order of the field's selection set. `object_type` iterates `selection_set.0` (`crates/typescript_artifacts/src/param_type.rs:85`).
- The pairs of a `data` array and of a `selectionSets` entry are in written order. `plan_selection_set` iterates `selection_set.0` (`crates/isograph_compiler/src/execution_plan.rs:585`).
- The steps of `execution_plan.ts` and of a record plan file are in the order in which the walk first reads each field, and the walk reads each selection set in written order (`insert_selection_set`, `execution_plan.rs:315`).
- The values that a step of a field with `to` appends, the `selectionSets` entries of a record plan, and `RecordPlanKey.nested_selection_sets` are in the order in which the walk first meets each selection set under the field (`ToSelected::add_selection`, `execution_plan.rs:509`).
- The name of a record plan file is a hash of `text_for_hash`, which writes the selection sets of the key in the key's order and the selections of each in written order (`crates/typescript_artifacts/src/generated_names.rs:82`, `:99`).
- `record_plan_keys` is in the order in which the keys are first reached (`execution_plan.rs:431`). It decides the order of the list that `generate_artifacts` returns (`crates/typescript_artifacts/src/lib.rs:46`) and nothing else. `ArtifactFiles::replace` sorts the writes by path (`crates/isograph_cli/src/compile.rs:103`), so the order of that list reaches no file's text and no file's name.
- `ReaderSelection.arguments` is in written order (`crates/isograph_compiler/src/field_declaration.rs:129`). It reaches no generated file, because `insert_selection_set` returns an error for a selection that passes arguments (`execution_plan.rs:320`) and `param_type.rs` does not read arguments.
- The variables that a field declares are in written order in the parsed declaration. They reach no generated file, because `declared_field_without_variables` returns an error for a field that declares variables (`execution_plan.rs:155`) and `param_type.ts` writes `parameters` as an empty record.

Four items depend on written order or on the order of first meeting. They are the members of `param_type.ts`, the pairs, the steps, and the selection sets under a field with `to`, with the file names that are derived from them. All four read `ReaderSelectionSet`. Nothing that reaches a generated file depends on file order or on the order of literals in a file.

## The design

### A `ReaderSelectionSet` holds a sorted set

`reader_selection_set` is the one function that builds a `ReaderSelectionSet`. `selectable_reader_selection_set` calls it for a declaration's selection set, and `reader_selection` calls it for a nested one. It collects into a `BTreeSet`, so every reader of a `ReaderSelectionSet` iterates the selections in sorted order and no reader sorts.

Before:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// The selections are in the order the reader wrote them. Their names have not been checked
/// against the schema.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelection {
    /// The reader reads the value under this name, which is the selection's alias or else its
    /// name.
    pub alias: SelectionName,
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    pub selection_set: Option<ReaderSelectionSet>,
}
```

After:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// The names of the selections have not been checked against the schema.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet(pub BTreeSet<ReaderSelection>);

/// Two selections are compared field by field, in the order in which the fields are declared
/// here, so a selection set is sorted by alias first. A change of that order changes the
/// generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection {
    /// The reader reads the value under this name, which is the selection's alias or else its
    /// name.
    pub alias: SelectionName,
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    pub selection_set: Option<ReaderSelectionSet>,
}
```

Before:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn reader_selection_set(
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet, &UnparsedChunkItems> {
    selection_set
        .0
        .iter()
        .map(|slot| reader_selection(slot.item.as_ref()?.item.item.reference()))
        .collect::<Result<Vec<_>, _>>()
        .map(ReaderSelectionSet)
}
```

After:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn reader_selection_set(
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet, &UnparsedChunkItems> {
    selection_set
        .0
        .iter()
        .map(|slot| reader_selection(slot.item.as_ref()?.item.item.reference()))
        .collect::<Result<BTreeSet<_>, _>>()
        .map(ReaderSelectionSet)
}
```

`field_declaration.rs` gains `use std::collections::BTreeSet;`. `reader_selection` does not change.

The sort key is the derived `Ord` of `ReaderSelection`. It compares `alias`, then `name`, then `arguments`, then `selection_set`, where `None` is less than `Some`. The alias is first because the alias is the key under which the reader reads the value, and no two selections of a valid selection set have the same alias. Two selections that have one alias are both in the set when they differ in name, arguments or nested selection set, and they are ordered by those fields. Validation reports them as `DuplicateResponseName` from the parsed literal (`crates/isograph_compiler/src/validation.rs:345`), and compile writes nothing while a validation error exists.

A selection that is written twice with the same alias, name, arguments and nested selection set is one selection of the `ReaderSelectionSet`. Validation reports the second one as `DuplicateResponseName` from the parsed literal, as it does today.

The five functions that read the selections compile unchanged, because each calls `.0.iter()` or `.0.is_empty()`, which `BTreeSet` has. They are `push_selected_fields` (`execution_plan.rs:282`), `insert_selection_set` (`:315`), `plan_selection_set` (`:585`), `push_selection_set_text` (`names.rs:102`) and `object_type` (`param_type.rs:80`, `:85`). `pico::intern_ref` needs `Clone + Hash`, which `BTreeSet` has.

### The selection sets under a field with `to` are a sorted set

`ToSelected` holds the distinct selection sets that readers wrote under one field. It becomes a `BTreeSet`, which holds each selection set once and iterates in the order of `ReaderSelectionSet`'s `Ord`. `ToSelected::values`, `to_step` and `Selected::first_selection` iterate or collect it and do not change. `RecordPlanKey.nested_selection_sets` therefore has the same order whatever order the walk met the selection sets in, and so do the values that the step appends and the `selectionSets` of the record plan. The value of the field without a selection set stays first, which matches `None` being less than `Some`.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct ToSelected<'db> {
    target: EntityName,
    selected_without_selection_set: bool,
    nested_selection_sets: Vec<&'db ReaderSelectionSet>,
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct ToSelected<'db> {
    target: EntityName,
    selected_without_selection_set: bool,
    nested_selection_sets: BTreeSet<&'db ReaderSelectionSet>,
}
```

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
impl<'db> ToSelected<'db> {
    fn add_selection(&mut self, nested_selection_set: Option<&'db ReaderSelectionSet>) {
        match nested_selection_set {
            None => self.selected_without_selection_set = true,
            Some(nested_selection_set) => {
                if !self.nested_selection_sets.contains(&nested_selection_set) {
                    self.nested_selection_sets.push(nested_selection_set);
                }
            }
        }
    }
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
impl<'db> ToSelected<'db> {
    fn add_selection(&mut self, nested_selection_set: Option<&'db ReaderSelectionSet>) {
        match nested_selection_set {
            None => self.selected_without_selection_set = true,
            Some(nested_selection_set) => {
                self.nested_selection_sets.insert(nested_selection_set);
            }
        }
    }
```

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
pub struct RecordPlanKey {
    pub entity: EntityName,
    /// Each once, in the order in which the walk first meets them under the field.
    pub nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
pub struct RecordPlanKey {
    pub entity: EntityName,
    /// Each once, in the order of `ReaderSelectionSet`'s `Ord`.
    pub nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
}
```

`execution_plan.rs` imports `std::collections::{BTreeSet, HashMap}` where it imports `std::collections::HashMap` today. The field of `RecordPlanKey` stays a `Vec<MemoRef<ReaderSelectionSet>>`. A `BTreeSet<MemoRef<ReaderSelectionSet>>` is not possible, because `MemoRef` has no `Ord` (`crates/pico/src/memo_ref.rs:11`), and an order of `MemoRef`s would be an order of hashes and not of the selection sets.

### The order of steps

The walk does not change. Its inputs are sorted, so its result is a function of the sorted form:

1. `entrypoint_execution_plan` inserts the entrypoint's field. `nested_record_plan` inserts the selections of each selection set of its key, the selection sets in the key's order.
2. `insert_selection_set` inserts the selections of one selection set in sorted order.
3. `insert_selection` inserts a field after the fields that the field's own selection set selects, and does nothing but add the selection when the field already has a step.

The steps of a record are therefore in the order in which this walk first reads each field. That order is not the sorted order of the fields' names, and it cannot be, because a field's step must come after the steps of the fields that the field's own selection set selects. In the demo, the steps of the user's record become `bestFriendId`, `bestFriend`, `friends`, `name`, `email`. `bestFriendId` comes before `bestFriend` because `bestFriend` reads it, and `email` is last because the selection set that selects it is the second of the key.

### The text that is hashed for a file name

`text_for_hash` and `push_selection_set_text` do not change. They write the selection sets of the key in the key's order and the selections of each in the order in which the set iterates them, and both orders are now sorted. Only the comment changes.

Before:

```rust
// from crates/typescript_artifacts/src/generated_names.rs
/// Appends `selection_set` as `{email friend:bestFriend(first after){name}}`: the selections in
/// written order, an alias only when it differs from the name, and the names of the arguments
/// only when there are any.
```

After:

```rust
// from crates/typescript_artifacts/src/generated_names.rs
/// Appends `selection_set` as `{email friend:bestFriend(first after){name}}`: an alias only when
/// it differs from the name, and the names of the arguments only when there are any.
```

### The mental model

Before:

```text
// from docs-website/docs/design-docs/mental-model.md
A selection set is a list of selections.
```

After:

```text
// from docs-website/docs/design-docs/mental-model.md
A selection set is a set of selections. The order in which a literal writes its selections has no meaning, and `{ b, a }` and `{ a, b }` are the same selection set. The parsed literal keeps the written order for the formatter and for positions in the text. Everything that the compiler writes is a function of the selections in sorted order.
```

The `struct SelectionSet` snippet under that sentence changes `selections: Vec<Selection>` to `selections: BTreeSet<Selection>`.

## Hash collections become ordered collections

The user's rule, in the user's words: "we should use BTreeSet pretty much everywhere, or BTreeMap". This section lists every `HashMap`, `HashSet`, `IndexMap` and `IndexSet` in the production code of `crates/isograph_compiler`, `crates/typescript_artifacts`, `crates/isograph_cli`, `crates/isograph_lsp` and `crates/isograph_extract_typescript`. The line numbers are those of the code after change 2. `crates/typescript_artifacts`, `crates/isograph_lsp` and `crates/isograph_extract_typescript` have none. Outside these five crates, `crates/pico` and `crates/resolve_position_macros` have hash collections, and this section does not cover them. `crates/pico` is the same on `i2` and on `main`, so a change to it is a change to both branches.

A collection stays when the code reads its order of insertion. Every key type below already derives `Ord`: `RelativePathToSourceFile` through `string_key_newtype`, `EditorBufferKey` and `ClientId` (`crates/isograph_compiler/src/isograph_database.rs:14`, `:66`), `SelectableKey` (`crates/isograph_compiler/src/validation.rs:113`), `ReaderSelectionSet` since change 1, and `lsp_server::RequestId` (`lsp-server` 0.7.8, `src/msg.rs:37`). pico does not dictate the type of a tracked map. `View<'a, Db, T, C>` and `MutView<'a, Db, T, C>` are generic over the field's type `T` with no bound on it (`crates/pico/src/view.rs:12`, `:50`).

These become ordered collections:

- `crates/isograph_compiler/src/isograph_database.rs:43`, `DiskFileMap(pub HashMap<RelativePathToSourceFile, SourceId<DiskFile>>)`, becomes a `BTreeMap`.
- `crates/isograph_compiler/src/isograph_database.rs:64`, `EditorBufferMap(pub HashMap<EditorBufferKey, SourceId<EditorBuffer>>)`, becomes a `BTreeMap`.
- `crates/isograph_compiler/src/execution_plan.rs:539`, `FieldPositions::To(HashMap<Option<&'db ReaderSelectionSet>, ValueIndex>)`, becomes a `BTreeMap`, and the `collect` at `:563` follows.
- `crates/isograph_compiler/src/execution_plan.rs:542`, `ValuePositions<'db>(HashMap<SelectableKey, FieldPositions<'db>>)`, becomes a `BTreeMap`.
- `crates/isograph_cli/src/diagnostics.rs:19`, `PublishedDiagnostics(pub HashMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>)`, becomes a `BTreeMap`. The return type of `client_diagnostics` (`:103`) and the parameter `current` of `changed_diagnostics` (`:125`) follow.
- `crates/isograph_cli/src/event.rs:47`, `LiveSession.outstanding: HashSet<lsp_server::RequestId>`, becomes a `BTreeSet`, and the construction at `crates/isograph_cli/src/lsp_socket.rs:282` follows.
- `crates/isograph_cli/src/event.rs:51`, `LiveSessions(pub HashMap<ClientId, LiveSession>)`, becomes a `BTreeMap`.

These stay:

- `step_order`, an `IndexMap<SelectableKey, StepField<'db>>` (`crates/isograph_compiler/src/execution_plan.rs:101`, `:119`, `:311`, `:335`, `:400`, `:545`), stays. The order of insertion is the order of the steps.
- `keys`, an `IndexSet<RecordPlanKey>` in `record_plan_keys` (`execution_plan.rs:435`), stays. The loop reads the keys by index while it adds keys, and the result is in the order in which the keys are first reached. `RecordPlanKey` also has no `Ord`, because `MemoRef` has none.
- `reached`, an `IndexSet<SelectableKey>` in `field_does_not_select_itself` (`execution_plan.rs:235`), stays. The loop reads the fields by index while it adds fields.
- `selected`, an `IndexSet<SelectableKey>` in `fields_selected_by` and `push_selected_fields` (`execution_plan.rs:265`, `:280`), stays. Nothing reads the order of its result, so the three listed reasons do not apply to it. It stays because `refactors/pending/recursive-record-plans.md` deletes both functions, and a replacement here would only conflict with that deletion.

Before:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
#[derive(Debug, Default)]
pub struct DiskFileMap(pub HashMap<RelativePathToSourceFile, SourceId<DiskFile>>);
```

After:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
#[derive(Debug, Default)]
pub struct DiskFileMap(pub BTreeMap<RelativePathToSourceFile, SourceId<DiskFile>>);
```

Before:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
#[derive(Debug, Default)]
pub struct EditorBufferMap(pub HashMap<EditorBufferKey, SourceId<EditorBuffer>>);
```

After:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
#[derive(Debug, Default)]
pub struct EditorBufferMap(pub BTreeMap<EditorBufferKey, SourceId<EditorBuffer>>);
```

`BTreeMap::extract_if` takes a range of keys before the predicate, where `HashMap::extract_if` takes only the predicate. The two calls pass the full range.

Before:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
            .extract_if(|key, _| is_client(key))
```

After:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
            .extract_if(.., |key, _| is_client(key))
```

Before:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
            .extract_if(|key, _| in_folder(key))
```

After:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
            .extract_if(.., |key, _| in_folder(key))
```

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The positions of the values that the step of one field appends.
enum FieldPositions<'db> {
    Opaque(ValueIndex),
    /// `None` is the key of the value of the field without a selection set.
    To(HashMap<Option<&'db ReaderSelectionSet>, ValueIndex>),
}

struct ValuePositions<'db>(HashMap<SelectableKey, FieldPositions<'db>>);
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The positions of the values that the step of one field appends.
enum FieldPositions<'db> {
    Opaque(ValueIndex),
    /// `None` is the key of the value of the field without a selection set.
    To(BTreeMap<Option<&'db ReaderSelectionSet>, ValueIndex>),
}

struct ValuePositions<'db>(BTreeMap<SelectableKey, FieldPositions<'db>>);
```

`ValuePositions::of` collects the positions of one field with `.collect::<BTreeMap<_, _>>()` where it collects with `.collect::<HashMap<_, _>>()` today. `execution_plan.rs` imports `std::collections::{BTreeMap, BTreeSet}`, and `database.rs` imports the same two.

Before:

```rust
// from crates/isograph_cli/src/diagnostics.rs
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PublishedDiagnostics(pub HashMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>);
```

After:

```rust
// from crates/isograph_cli/src/diagnostics.rs
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PublishedDiagnostics(
    pub BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>,
);
```

`client_diagnostics` returns `BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>`, and `changed_diagnostics` takes `current: &'a BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>`. Their bodies do not change.

Before:

```rust
// from crates/isograph_cli/src/event.rs
    pub outstanding: std::collections::HashSet<lsp_server::RequestId>,
}

#[derive(Debug, Default)]
pub struct LiveSessions(pub std::collections::HashMap<ClientId, LiveSession>);
```

After:

```rust
// from crates/isograph_cli/src/event.rs
    pub outstanding: std::collections::BTreeSet<lsp_server::RequestId>,
}

#[derive(Debug, Default)]
pub struct LiveSessions(pub std::collections::BTreeMap<ClientId, LiveSession>);
```

Two orders that were the order of a hash table become sorted orders. `publish_diagnostics` returns its effects in the order of `ClientId`, and `changed_diagnostics` returns the changed paths in the order of the paths, followed by the cleared paths in the order of the paths. No generated file changes.

The tests change only where the types require it. The test module of `diagnostics.rs` builds its maps with `BTreeMap`, because it passes them to `changed_diagnostics` and to `PublishedDiagnostics` and compares the result with them. One test fixture in `crates/isograph_cli/src/state.rs` builds `outstanding` with `BTreeSet::new()`. The tests that collect into a `HashSet` or a `HashMap` to compare without order (`database.rs`, `state.rs`) keep them.

## Properties this changes

1. Two selection sets that hold the same selections in a different written order are equal as `ReaderSelectionSet`. Today they are not equal. Two readers that wrote them under one field share one value of the field's step, one `selectionSets` entry and one call of the field's `readerSelectionSet`.
2. A selection written twice in one selection set is one selection of the `ReaderSelectionSet`. Today it is two.
3. The steps of a record are in the order in which the walk over sorted selection sets first reads each field. Today the walk reads each selection set in written order. This is the order in which the fields of one record are constructed at run time, and so the order in which their requests start.
4. The pairs of a `data` array and of a `selectionSets` entry are sorted by alias. The keys of the object that a field's function or a reader receives are inserted in that order.
5. The members of `data` in `param_type.ts` are sorted by alias.
6. The values that a step of a field with `to` appends, after the value without a selection set, are in the order of `ReaderSelectionSet`'s `Ord`. Today they are in the order of first meeting. The `selectionSets` of a record plan and `RecordPlanKey.nested_selection_sets` have the same new order. The `valueIndex` numbers change with it.
7. Two fields under which readers wrote the same selection sets, met in a different order, hold equal keys and share one record plan file. Today they hold two keys and get two files with the same steps in a different order.
8. The name of a record plan file changes whenever the sorted form of its key's text differs from the written form.
9. When several selections of one selection set have an error that the planner reports, the planner reports the error of the first one in sorted order. Today it reports the first one in written order.
10. `mental-model.md` says that a selection set is a set. Today it says a list.

## The demo

The list below was computed by applying both changes to the code at `98f71524d` and generating from the source files of `demos/construction/src` with the compiler.

- `User/record_plans/7353b83e90436c07.ts` is deleted and `User/record_plans/88dce0d1e0d7ad61.ts` is written. It is the record plan under `user` in `Query.HomePage`. The hashed text was `User`, `{email name{asString{uppercase}}}`, `{name bestFriend{name} friends{name}}` on three lines. It becomes `User`, `{bestFriend{name} friends{name} name}`, `{email name{asString{uppercase}}}`.
- In that file the steps are `bestFriendId`, `bestFriend`, `friends`, `name`, `email`, where they were `email`, `name`, `bestFriendId`, `bestFriend`, `friends`. The `data` of `bestFriend` reads `bestFriendId` at 0. The first `selectionSets` entry is `bestFriend` at 1, `friends` at 2, `name` at 3. The second is `email` at 5, `name` at 4.
- `Query/fields/HomePage/execution_plan.ts` imports the renamed file. The `data` of `Header` reads `user` at 1, where it read 0. The `data` of `HomePage` reads `user` at 0, where it read 1. The steps stay `user`, `Header`, `HomePage`.
- `Query/fields/HomePage/param_type.ts` has the members under `user` in the order `bestFriend`, `friends`, `name`, where they were `name`, `bestFriend`, `friends`.
- `User/record_plans/13baa8426a2e3175.ts` is deleted and `User/record_plans/0b4eee6a8edb47fe.ts` is written. It is the record plan under `user` in `Query.ProfilePage`. Its steps are `bestFriendId`, `bestFriend`, `email`, `name`, where they were `email`, `name`, `bestFriendId`, `bestFriend`. Its first `selectionSets` entry is the one of `ProfilePage`, `bestFriend` at 2, `email` at 3, `fullName` at 4, `hasBestFriend` at 1, `shouted` at 5, and its second is the one of `Header`, `email` at 3, `name` at 5.
- `User/record_plans/34a6702b6fe5ebca.ts` is deleted and `User/record_plans/c6b7e37ca88f375a.ts` is written. It is the record plan under `bestFriend` in `Query.ProfilePage`. Its steps are `email`, `name`, where they were `name`, `email`.
- `Query/fields/ProfilePage/execution_plan.ts` imports the renamed file. The `data` of `Header` reads `user` at 1, where it read 0, and the `data` of `ProfilePage` reads `user` at 0, where it read 1.
- `Query/fields/ProfilePage/param_type.ts` has the members under `user` in the order `bestFriend`, `email`, `fullName`, `hasBestFriend`, `shouted`, where they were `email`, `fullName`, `shouted`, `hasBestFriend`, `bestFriend`. The members under `bestFriend` are `email`, `name`, where they were `name`, `email`.
- `User/record_plans/a143fa46a4aac2a5.ts` is deleted and `User/record_plans/fda9388c7c88fc7f.ts` is written. It is the record plan under `friends` in `Query.FriendsPage`. Its steps are `bestFriendId`, `bestFriend`, `email`, `name`, where they were `name`, `email`, `bestFriendId`, `bestFriend`.
- `User/record_plans/811de25d374d49e8.ts` is deleted and `User/record_plans/2e24e41122aa8706.ts` is written. It is the record plan under `user` in `Query.FriendsPage`. Its steps stay `email`, `name`, `friends`, and it imports the renamed file of `friends`.
- `Query/fields/FriendsPage/execution_plan.ts` imports the renamed file, and nothing else in it changes.
- `Query/fields/FriendsPage/param_type.ts` has the members under `friends` in the order `bestFriend`, `email`, `name`, where they were `name`, `email`, `bestFriend`.
- No other file changes. `User/record_plans/a45218fe3a513961.ts`, `Name/record_plans/38e06ebe44aad386.ts` and `String/record_plans/8422564c4e44ff90.ts` keep their names and contents.

At run time the log lines of the Home tab for the user's record change order. `constructing bestFriendId` comes first, then the requests of `bestFriend` and `friends` start, then `constructing name`, `constructing asString`, `constructing uppercase` and `constructing email`. This order is read from the generated record plan. The demo was not run with the regenerated files.

With only change 1 of "Changes in order", two files of the demo at `98f71524d` change. The two selection sets under `user` in the plan of `Query.ProfilePage` are the one that `Query.Header` wrote and the one that `Query.ProfilePage` wrote. The walk meets the one of `Header` first, and in the order of `Ord` the one of `ProfilePage` is first, because its second selection has the alias `fullName` and the second selection of the other has the alias `name`.

- `User/record_plans/13baa8426a2e3175.ts` is deleted and `User/record_plans/d318b1365ddf0c5b.ts` is written. Its steps are the same, and its two `selectionSets` entries are in the other order. Change 2 renames this file again, to `0b4eee6a8edb47fe.ts`.
- `Query/fields/ProfilePage/execution_plan.ts` imports the renamed file. The `data` of `Header` reads `user` at 1, where it read 0, and the `data` of `ProfilePage` reads `user` at 0, where it read 1.

## Tests

No test in `crates/typescript_artifacts/tests/generate_artifacts.rs` or in `crates/isograph_cli` changes. Both changes were applied to a copy of the code, and the three crates' tests pass with the expectations below.

### `crates/isograph_compiler/src/field_declaration.rs`

Change 2 changes these tests and adds the new ones.

- `a_field_with_an_empty_selection_set_has_an_empty_reader_selection_set` builds its expected value with `BTreeSet::new()`.
- `an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection` builds its expected value with `BTreeSet::from([..])`.
- `selections_written_in_another_order_are_equal_reader_selection_sets` is new. `field Query.A { b, a { d, c } }` and `field Query.B { a { c, d }, b }` have equal reader selection sets.
- `selections_are_sorted_by_alias_before_name` is new. The selections of `field Query.A { z: a, y: b }` iterate as alias `y` with name `b`, then alias `z` with name `a`.
- `two_selections_of_one_field_that_differ_only_in_alias_are_two_selections` is new. The selections of `field Query.A { x: a, a }` iterate as alias `a`, then alias `x`, both with name `a`.
- `a_selection_written_twice_is_one_selection` is new. `field Query.A { a, a }` has one selection.

### `crates/isograph_compiler/src/execution_plan.rs`

Change 1 changes these tests.

- `selection_sets_of_a_reader_and_of_a_field_under_one_field_are_in_the_order_the_walk_meets` is deleted. `the_selection_sets_under_one_field_are_sorted_when_the_walk_meets_them_in_another_order` replaces it. With `field Query.Reader { A: bestFriend { name }, Card }` and `field User.Card { bestFriend { email } }`, the walk meets `{ name }` before `{ email }`, and the record plan under `bestFriend` has the selection sets `email` at 0, then `name` at 1.
- `two_readers_with_the_same_selections_in_another_order_get_two_selection_sets` keeps its name and expects the two selection sets in the other order. The first is `email` at 0 with `name` at 1, and the second is `name` at 1 with `email` at 0. The `data` of `A` reads `user` at 1 and the `data` of `B` reads `user` at 0.

Change 2 changes these tests.

- `two_readers_with_the_same_selections_in_another_order_get_two_selection_sets` is deleted. `two_readers_with_the_same_selections_in_another_order_share_one_selection_set` replaces it. The record plan under `user` has one selection set, `email` at 0 with `name` at 1, and the `data` of `A` and of `B` both read `user` at 0.
- `the_steps_of_a_record_are_in_the_order_in_which_its_fields_are_first_read` expects the steps of the user's record as `bestFriendId`, `bestFriend`, `friends`, `name`, `email`.
- `a_selection_reads_the_position_that_its_fields_step_fills` expects the values that "The demo" lists.
- `a_field_with_to_selected_only_without_a_selection_set_fills_one_position` expects the `data` of `Page` as `other` at 0, `user` at 1.
- `a_field_selected_with_and_without_a_selection_set_fills_the_position_without_one_first` keeps one case, `field Query.Page { me: user { name }, user }`, and expects `me` at 1, `user` at 0. Its other case, `{ user, me: user { name } }`, is the same reader selection set and is removed.
- `a_record_plan_has_one_selection_set_for_each_reader` passes the selection sets of its key in sorted order, `Second` then `First`, and expects `email` at 0, then `email` at 0 with `name` at 1.

## Docs this doc amends

These docs are idle, and each is updated when work on it starts.

- `refactors/pending/execution-plan-generation/overview.md` decision 7 says that the walk visits the selections in written order and that the values of a step are in the order of first meeting.
- `refactors/pending/execution-plan-generation/04-execution-plan-model.md` says the same at its lines 179, 208, 232 and 902.
- `refactors/pending/execution-plan-generation/05-typescript-artifacts.md` line 197 says that the object type has its members in written order.
- `refactors/pending/execution-plan-generation/10-artifact-memos.md` writes `ReaderSelectionSet` as a `Vec`.
- `refactors/pending/execution-plan-arguments.md` writes `ReaderSelectionSet<TArguments>` as a `Vec` "in written order" (line 180), and its decision 4 holds the order of a step's arguments as the order in which the selected field declares its variables. Open question 4 below covers that decision.
- `refactors/pending/recursive-record-plans.md` states the order of a key's selection sets as it is on `i2`.
- `refactors/pending/language/load-plan-generation.md` holds its selection sets "in written order" (lines 114 and 155).

## Changes in order

1. The selection sets under a field with `to` are a sorted set. `ReaderSelectionSet` and `ReaderSelection` gain `PartialOrd, Ord` in their derives. `ReaderSelection` gains the comment "Two selections are compared field by field, in the order in which the fields are declared here. A change of that order changes the names of the generated record plan files.", and `ToSelected`, `ToSelected::add_selection` and the comment of `RecordPlanKey.nested_selection_sets` change as "The selection sets under a field with `to` are a sorted set" shows. While `ReaderSelectionSet` still holds a `Vec`, its `Ord` compares the selections in written order. Property 7 holds from this change on, and property 6 holds with that order. Two demo files change, which "The demo" lists.
2. A `ReaderSelectionSet` holds a sorted set. `ReaderSelectionSet` holds a `BTreeSet`, `reader_selection_set` collects into it, the comments of `ReaderSelectionSet`, `ReaderSelection` and `push_selection_set_text` change, `mental-model.md` changes, and the demo files that "The demo" lists are regenerated by the compiler and checked in. Every other property holds from this change on.
3. Hash collections become ordered collections. The replacements that "Hash collections become ordered collections" lists are made, with the test changes that the types require. No generated file and no demo file changes.

## Open questions

1. Which type makes a `ReaderSelectionSet` sorted? The options are (a) `pub Vec<ReaderSelection>` that `reader_selection_set` sorts, (b) a private `Vec` with a constructor that sorts and a method that returns the selections, and (c) `pub BTreeSet<ReaderSelection>`. Under (a) nothing stops another function from building an unsorted value, and AGENTS.md says not to rely on discipline where a type can enforce the rule. Option (b) adds two methods and changes the five functions that read `.0`. Option (c) needs no method, and every function that reads `.0` compiles unchanged. Option (c) also makes a selection that is written twice one selection, which is property 2. This doc holds (c), because `BTreeSet` is the std type whose invariant is the rule, and because no generated file can contain the second copy: validation reports it and compile then writes nothing.
2. Does a type enforce that `RecordPlanKey.nested_selection_sets` is sorted? The options are (a) the `pub Vec` as it is, which `to_step` fills from the `BTreeSet` of `ToSelected`, and (b) a private field with a constructor and a method. Under (a) a `RecordPlanKey` that some other code builds with the selection sets in another order is a different key with a different file. `to_step` is the only function outside tests that builds one (`execution_plan.rs:369`). The user decided on 2026-12-15 that `RecordPlanKey` has `pub` fields and no methods. This doc holds (a) for that reason.
3. What is the order of steps? The options are (a) the order in which the unchanged walk first reads each field, over sorted selection sets, and (b) a topological order of the fields of a record, in which a field comes after the fields that its own selection set selects and ties are broken by `SelectableKey`. Both are functions of the sorted form. Under (a) the position of a field depends on which selection set first selects it, so adding a reader can move the steps of other fields. Under (b) adding a reader inserts steps and leaves the relative order of the other steps as it was, which makes smaller diffs in generated files. Option (b) replaces the insertion order of `step_order` in `entrypoint_execution_plan` and `nested_record_plan` with a second pass, and it has to be reconciled with the walk that `refactors/pending/recursive-record-plans.md` changes. This doc holds (a), because it meets the requirement with no new code.
4. Do the two changes sort arguments and variables? `ReaderSelection.arguments` is in written order, and the variables that a field declares are in written order. Neither reaches a generated file today. `refactors/pending/execution-plan-arguments.md` makes both reach the plan, and its decision 4 holds the order of a step's arguments as the order in which the field declares its variables, which is a written order. The options are (a) to leave both as they are in this doc's two changes and to amend the arguments doc, when work on it starts, so that a step's arguments and the members of the parameters type are sorted by variable name, and (b) to make `ReaderSelection.arguments` a `BTreeSet<ArgumentName>` in change 2. Option (b) sorts a value that nothing reads the order of, and the arguments doc replaces the type of that field. This doc holds (a).
5. Is `record_plan_keys` sorted? Its order, and the order of the list that `generate_artifacts` returns, is the order in which the keys are first reached, which after change 2 is a function of the sorted form. It reaches no file's text and no file's name. The options are (a) to leave it and (b) to sort the keys by entity and by the `Ord` of their selection sets. Option (b) needs a comparison of `MemoRef`s through `lookup`, for an order that nothing reads. This doc holds (a).
