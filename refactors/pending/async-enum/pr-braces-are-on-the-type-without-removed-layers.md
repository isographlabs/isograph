# Braces and a `match` after a field are on its type without the layers that a type in front of a selection set removes

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from `i2` at commit 1c352cc77d, which has [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) (PR 2520), [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) (PR 2521), [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md) (PR 2524) and the `readMatch` of [pr-read-match-takes-the-arm-of-the-kind.md](../../past/async-enum/pr-read-match-takes-the-arm-of-the-kind.md).

```text
// Root.pet(id: String): Cell<Async<Result<Option<Pet>>>>
// Pet.name: Cell<Async<Result<String>>>

=> Cell* Async* Result* Option* { pet(id) { name } }
It is an error before this PR, and valid after it. The braces are on `Pet`.

=> Cell* Async* { match pet(id) { Err => {} Ok => {} } }
It is an error before this PR, and valid after it. The `match` is on `Result<Option<Pet>>`.

=> Cell* Async* { match pet(id) { Pending => {} Ready => {} } }
It is valid before this PR. After it, the `match` has four errors:
`Result<Option<Pet>>` declares no variant `Pending`.
`Result<Option<Pet>>` declares no variant `Ready`.
This match needs an arm for `Err`.
This match needs an arm for `Ok`.

=> Cell* { match pet(id) { Pending => {} Ready => {} } }
It is valid before and after. The `match` is on `Async<Result<Option<Pet>>>`.

=> { match pet(id) { Pending => {} Ready => {} } }
It is valid before this PR. After it, the `match` is on the `Cell`:
`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is an opaque entity, so it has no variants to match.

=> Cell* { pet(id) { name } }
It is this error before and after: Field `Async<Result<Option<Pet>>>.name` is not defined.
```

Each message is one that the compiler has today. The PR adds no check and no message.

```ts
// => Cell* Async* Result* Option* { pet(id) { name } }
// `data.pet` is a ReadonlyCell of this union, which is written without
// `readonly`. `name` is the cell of `Pet.name`.
type ValueInCell =
  | { kind: 'Async.Pending'; value: null }
  | {
      kind: 'Async.Ready';
      value:
        | { kind: 'Result.Err'; value: null }
        | {
            kind: 'Result.Ok';
            value:
              | { kind: 'Option.None'; value: null }
              | {
                  kind: 'Option.Some';
                  value: { name: ReadonlyCell<Async<Result<string>>> };
                };
          };
    };
```

The types in front do not change `data` yet. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) takes the removed layers out of it.

## What

### The rule

Braces and a `match` after a field are on the declared type of the field without each layer that a type in front of a selection set removes. [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#which-layer-an-entry-is-for) says which type removes which layer, for a `Cell` and for an enum alike. What follows:

- Without a `Cell` in front, braces and a `match` after a field whose type starts with `Cell` are on the `Cell`. With `Root.favoritePet: Cell<Pet>`, `=> { favoritePet { name } }` is the error ``Field `Cell<Pet>.name` is not defined.``, and `=> Cell* { favoritePet { name } }` is valid.
- A member of a struct and a field with a function follow the same rule.
- No type in front is in scope inside a nested `fn`, so `=> Cell* { load: fn() => match pet(id) { Pending => {} Ready => {} } }` has the error of the fifth literal above.
- An entry acts as a star does. `=> Cell* Async(*await) Result* { match *_ pet(id) { Pending => {} Ready => match { None => {} Some => { name } } } }` is valid: the `Async` stays, and the payload of `Ready` is `Option<Pet>`.
- A selection without braces and without a `match` does not change.
- The body of a `when` follows the rule as the arm of a `match` does. With `Pet.chart: Cell<Async<Result<Chart>>>` and `Chart.weight: Number`, `=> Cell* Result* { chart { when Ready { weight } } }` is valid after this PR. The braces after `chart` are on `Async<Chart>`, and the braces of `when Ready` are on `Chart`. Before this PR, it is the error ``Field `Result<Chart>.weight` is not defined.``

```ts
// => Cell* Result* { chart { when Ready { weight } } }
// `data.chart` is a ReadonlyCell of this object. The key `Ready` is `null`
// while the `Async` is `Pending`.
type ChartInCell = {
  Ready:
    | { kind: 'Result.Err'; value: null }
    | { kind: 'Result.Ok'; value: { weight: number } }
    | null;
};
```

### The types and the signatures

```rust
// crates/isograph_compiler/src/entry_layers.rs
/// What braces and a `match` after one selection of a field are on.
pub(crate) struct TargetAtSelection { // new
    /// `target` without each layer that a type in front removes.
    pub type_: FieldType,
    /// The enum layers inside the `Cell` layers at the outside of `target`,
    /// from the outside in. Empty if one of those `Cell` layers stays.
    pub enum_layers: Vec<EnumLayer>,
}

pub(crate) struct EnumLayer { // new
    /// The declared type from this layer inwards.
    pub type_: EntityType<FieldType>,
    pub removed: bool,
}

/// `target` is the result of `selected_target` for a selection of `field`.
pub(crate) fn target_at_selection<TProfile: CompilationProfile>( // new
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    target: &FieldType,
    enclosing: &[EnclosingType],
    entries: &[WithSpan<LayerEntry>],
) -> TargetAtSelection;

// crates/isograph_compiler/src/selectable_definition.rs
// The signature stays. For `Attached` and `Plugin`, it returns the declared
// type, as for `SelectMember`. It returned `inside_cells()` of that type.
#[memo]
pub fn field_target<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> Option<DiagnosticResult<FieldType>>;

// crates/isograph_compiler/src/check_value.rs
pub(crate) struct Scope<'a> {
    /// The types in front that are in scope, those of the nearest selection
    /// set first. Empty at the start of a `fn`.
    pub(crate) enclosing_types: &'a [EnclosingType], // new
    // The four fields of today stay.
}

// crates/isograph_compiler/src/enclosing_types.rs
/// The types in front of one selection set, with `block: 0`.
pub(crate) fn types_of_block<'a>(types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>) -> Vec<EnclosingType>; // new

// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderMatch<V, A = Vec<FieldType>, R = FieldType> {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ReaderArm<V, A, R>>, // was BTreeMap<VariantName, NestedSelectionSet<V, A, R>>
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderArm<V, A = Vec<FieldType>, R = FieldType> { // new
    /// The reader gets the payload of the variant as it is.
    WholePayload(R),
    Body(NestedSelectionSet<V, A, R>),
}

pub struct ReaderVariant<V, A = Vec<FieldType>, R = FieldType> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub selection_set: NestedSelectionSet<V, A, R>, // was ReaderSelectionSet<V, A, R>
}

// `enum_layers` is new in the four. It has the enum layers of the value that
// the function selects on, and is empty for a value without one.
fn reader_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, scope: Scope<'_>, parent: ParentType<'_>, enum_layers: &[EnumLayer], selection_set: &SelectionSet) -> DiagnosticResult<ReaderSelectionSet<VariableName>>;
fn reader_item<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, scope: Scope<'_>, parent: ParentType<'_>, enum_layers: &[EnumLayer], item: &SelectionItem) -> DiagnosticResult<ReaderSelectionItem<VariableName>>;
fn reader_body<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, scope: Scope<'_>, target: ParentType<'_>, enum_layers: &[EnumLayer], body: &SelectionBody) -> DiagnosticResult<NestedSelectionSet<VariableName>>;
pub(crate) fn reader_loadable<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, scope: Scope<'_>, parent: ParentType<'_>, enum_layers: &[EnumLayer], loadable: &LoadableDeclaration) -> DiagnosticResult<ReaderLoadable<VariableName>>;

/// One `ReaderMatch` for each removed layer at the start of `enum_layers`.
/// The innermost arm of a type argument holds what `body` returns for the
/// layers after them.
fn inside_removed_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, enum_layers: &[EnumLayer], body: &dyn Fn(&[EnumLayer]) -> DiagnosticResult<NestedSelectionSet<VariableName>>) -> DiagnosticResult<NestedSelectionSet<VariableName>>; // new
```

`target_at_selection` replaces the arm of `field_target` for braces and a `match`. It asks `entry_layers` with `target`, `enclosing` and `entries`, and follows `target` and the layers from the outside in.

1. It takes off each `Cell` at the outside that has a `removed_by`. At a `Cell` that stays, it ends, and `enum_layers` is empty.
2. Each enum layer after these cells becomes an `EnumLayer`. It takes off the layer if it has a `removed_by`.
3. It ends at the first type that is no enum layer, which is the named type, an `Array`, or a `Cell` inside an enum.

For `SelectableFunction::SelectListMember`, whose target is the item of an `Array`, it takes off nothing.

Three places ask for it, each for a selection with braces or a `match`.

- `validate_selection` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs)) asks with `resolved.record`, `scope.enclosing_types` and `selection.entries`, and passes `type_` to `validate_body`. Each error comes from the code that reports it today.
- `reader_selection` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs)) asks with the same three values, and passes `type_` and `enum_layers` to `reader_body`.
- `target_record` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs)) asks with `enclosing_types_of_item` of the selection and returns `type_`. Hover, completion, go to definition and rename in a body get it through `body_record`.

The reader puts the plan of a body inside each removed enum layer, because the value still has that layer.

- `inside_removed_layers` returns a `ReaderMatch` of the enum of each removed layer at the start of `enum_layers`. The arm of each variant whose declared payload is the type parameter is `Body`, with the `ReaderMatch` of the next removed layer or with what `body` returns. Each other arm is `WholePayload` with the type of its payload, from `variant_payload`.
- `reader_body` calls it with its braces or its `match`. Behind the removed layers, braces are resolved on `target` as today, and `reader_selection_set` gets the layers that are left. A written `match` is built as today, and the arm of the variant whose declared payload is the type parameter of the first layer gets the layers after it.
- `reader_item` passes its layers on to an aliased selection set, to a block and to a nested `fn`, because they select on the same value. For a `when` of the variant whose declared payload is the type parameter of the first layer, it calls `inside_removed_layers` with the layers after that one and with the selection set of the `when`. A `when` of another variant gets no layers, and a field selection gets its own from `target_at_selection`.

For `chart { when Ready { weight } }` below `Cell* Result*`, the layers are the `Async`, which stays, and the `Result`, which is removed. The `ReaderVariant` of `Ready` has a `ReaderMatch` of `Result` as its `selection_set`, with `Err: WholePayload(Unit)` and `Ok: Body` of the selection set with `weight`.

The plan gets nothing new. A `ReaderMatch` becomes one `selectVariant` step for each variant and a `readMatch`, as a written `match` does today. The reader of a `WholePayload` arm is `None`, as the reader of a selection without braces is in `StepTo.readers`, so the nested plan of its step is `wholeRecord`.

The generated type follows the reader. `nested_type` ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs)) writes the TypeScript type of the payload for a `WholePayload` arm, and `item_type` writes `nested_type` of the `selection_set` of a `when`, which was `object_type`. For a selection without braces of a field with a function, `selected_type` of that file passes `inside_cells()` of the record to `read_type`, because `__read` writes one `ReadonlyCell` for each `Cell` at the outside. `field_target` took these cells off before.

No memo is new. The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md): `field_target` still returns one fact for one field, and each caller uses all of it. `target_at_selection` asks `field_function` for one field and compares the whole answer. `inside_removed_layers` asks for the variants of one removed layer, with `enum_variants`, and for the payload of each, with `declared_variant_payload`, and builds one arm from each variant. None of them fails because another part of a definition is broken.

### From the literal to the value

For `field Root.PetPage(id: String) => Cell* Async* Result* Option* { pet(id) { name } }`:

1. `selectable_reader_selection_set` puts the four types into `Scope.enclosing_types`, with `block: 0` and the `index` 0 to 3.
2. `resolve_selection` returns the record `Cell<Async<Result<Option<Pet>>>>` for `pet(id)`. `target_at_selection` returns the `type_` `Pet` and three removed layers, `Async`, `Result` and `Option`.
3. `reader_body` returns a `ReaderMatch` of `Async` with `Pending: WholePayload(Unit)` and `Ready: Body(…)`. Inside it are the `ReaderMatch` of `Result`, the one of `Option`, and in its arm `Some` the selection set with `name`, which is resolved on `Pet`.
4. The nested plan of `pet(id)` is the one that `PetPage` of `demos/pets` has today for its written `match` ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts)), with `nested: wholeRecord` in the steps of `Async.Pending`, `Result.Err` and `Option.None`. `param_type.ts` has the union of the first section as the type argument of `Root__pet__read`.
5. At run time, `constructOnCellValue` runs that plan on each value of the cell of `Root.pet`. `data.pet` is a cell. It holds `{ kind: 'Async.Pending', value: null }` first, and `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { kind: 'Option.Some', value: { name: N } } } }` after the response, where N is the cell of `Pet.name`.

## Why

The owner decided that no layer is hidden from the author of a selection set, and that a `Cell` follows the same rule as an enum. On `i2`, braces and a `match` go through each `Cell` at the outside of a field with nothing written, and they cannot go through an enum layer that a type in front removes.

## Changes

1. [entry_layers.rs](../../../crates/isograph_compiler/src/entry_layers.rs) gets `TargetAtSelection`, `EnumLayer` and `target_at_selection`. `field_target` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs)) has one arm for `SelectMember`, `Attached` and `Plugin`.
2. `Scope` ([check_value.rs](../../../crates/isograph_compiler/src/check_value.rs)) gets `enclosing_types`, and [enclosing_types.rs](../../../crates/isograph_compiler/src/enclosing_types.rs) gets `types_of_block`, which `enclosing_types_of_item` calls for each selection set around its item. `EnclosingType` derives `Clone`. `selectable_reader_selection_set` and `selectable_declaration_errors` build their `Scope` with `types_of_block` of the types in front of the declaration. `anonymous_field`, `loadable_errors`, `reader_loadable` and `validate_loadable` build theirs with an empty slice. The arm for a block in `reader_item` and in `validate_item` passes the types of the block first, and then the ones that it received with 1 added to each `block`.
3. `validate_selection`, `reader_selection`, `target_record`, the four reader functions with `enum_layers` and `inside_removed_layers`, as above. `reader_selection` passes the layers of `target_at_selection` to `reader_body`, and every other caller outside of the four passes an empty slice.
4. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs) gets `ReaderArm` and the `selection_set` of `ReaderVariant`, and `variables_in_body` and `variables_in_item` follow. In [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs), `compose_nested` maps each arm, `compose_item` composes the `selection_set` of a `when` with `compose_nested`, and the readers of a variant become a `BTreeSet<Option<Reader<'db>>>` in `StepOrder.variants`, `insert_selection_set`, `steps`, `nested_record_plan`, `ReaderItem::Variant`, `match_projection` and `plan_selection_set`. Each test that builds a `ReaderMatch` gets `ReaderArm::Body`.
5. `nested_type`, `item_type` and `selected_type` of [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs), as above.
6. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx): the nested `fn` `loadMoreTerms` has a `match` on a field whose type starts with `Cell` and no `Cell` in front, so it gets `Cell*`. A type in front needs braces, so a call returns an object with the cell, and `loadPage` reads the key.

   ```tsx
   // before
   // loadMoreTerms: fn(after: Option<Cursor>) => match presidentsConnection(pageSize, after) {
   //   Pending => {}
   //   Ready => match { … }
   // }
   (_first: number, after: Option<Cursor>) => loadMoreTerms(after),

   // after
   // loadMoreTerms: fn(after: Option<Cursor>) => Cell* {
   //   match presidentsConnection(pageSize, after) {
   //     Pending => {}
   //     Ready => match { … }
   //   }
   // }
   (_first: number, after: Option<Cursor>) => {
     const [page, cleanup] = loadMoreTerms(after);
     return [page.presidentsConnection, cleanup] as const;
   },
   ```

   [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts) reads the key `presidentsConnection` of the object that `loadMoreTerms` returns.

7. Fixtures. Each compile case under [compile](../../../crates/isograph_cli/tests/fixtures/compile) with braces or a `match` on a field whose type starts with `Cell` gets `Cell*` in front of the selection set around it, unless its comment says that it shows an error. A `fn` with such a `match` after its `=>` gets a block, as `loadMoreTerms` does. These are `entries-before-a-field` and 37 cases `graphql-*`. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files.
8. Docs under `docs-website/docs`. Each literal with braces or a `match` on such a field gets `Cell*`, in [pagination.md](../../../docs-website/docs/pagination.md), [graphql.md](../../../docs-website/docs/plugins/graphql.md), [introduction.md](../../../docs-website/docs/plugins/introduction.md), [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md) and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md). [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) and [match.md](../../../docs-website/docs/match.md) get the rule, and `isograph-rules.md` loses the sentence that these forms change nothing yet.
9. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line for each of the first three items of "Built as written".

## Tests and demo

- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` asserts the errors that each of the six literals of the first section has.
- A second test there asserts the message for `=> { favoritePet { name } }`, and no error with `Cell*`, for a field with a function and for a member of the type `Cell<Pet>`.
- A third test asserts the message for the literal with a nested `fn`.
- A test in [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs) asserts the type of `data.pet` and `nested: wholeRecord` in the step of `Async.Pending`, for the first literal.
- A second test there asserts the type of `data.chart` for `=> Cell* Result* { chart { when Ready { weight } } }`.
- The compile case `graphql-braces-after-removed-layers` has the first literal as `Page` and a `server.ts`, as [README.md](../../../crates/isograph_cli/tests/fixtures/README.md) describes. Its `run.expected` shows the page with `Async.Pending` before the response and with the pet after it. A second top-level `fn` of the case selects a component with `=> Cell* Result* Option* { pet(id) { when Ready { name } } }`, and `run.expected` shows `Ready: null` before the response, and `Result.Ok` and `Option.Some` around the object with `name` after it.

`loadMoreTerms` of `TimelinePage` is the one reader of `demos/pets/src` and `demos/presidents/src` whose result changes. Every other reader with braces or a `match` on a field whose type starts with `Cell` has `Cell*` in front on `i2`. No reader has braces or a `match` on a field below an enum type in front: `PetCard`, `PetDetails` and `loadFacts` of `RevealFunFact` select their fields without braces. So the compile case shows that part.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
pnpm --filter pets-demo test -u graphqlFixtures
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), for `EnclosingType`, `entry_layers` and `enclosing_types_of_item`.
- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) and [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md), after which a field declares its `Cell` and the plan has `constructOnCellValue` for it.
- [pr-read-match-takes-the-arm-of-the-kind.md](../../past/async-enum/pr-read-match-takes-the-arm-of-the-kind.md), without which `readMatch` throws for a record of a variant with a `WholePayload` arm.

The `Cell` and the enum layers are one change. A PR for `Cell` alone has a function that takes off only cells, and the PR for the enums replaces it.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts and the generated type of `data`. It changes no core library, and the API for plugins does not change: `RecordPlanReader` keeps its three variants.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- A field that is declared on every type or on `Cell<T>` can be selected in braces on a cell that stays. At run time it is still constructed on the value in the cell, because `constructOnCellValue` is around the function of the field for every reader. The owner has said that a reader can only remove a `Cell` for now, and fields on `Cell<T>` are a postponed idea.
- A field that is declared on `Async<Chart>` can be selected in the braces after `chart` below `Cell* Result*`, which are on `Async<Chart>`. Its function gets the value in the cell, which is an `Async<Result<Chart>>`, because no step of a plan takes a layer out of the value that a field is constructed on.
- A `Cell` inside an enum layer, as in `Option<Cell<Kennel>>`, is not taken off, because no step of a plan constructs on the value of such a cell. The braces after the arm `Some` are on `Cell<Kennel>`, with and without `Cell*`, as today.
- A layer inside an `Array` is not removed.
- Braces below `Cell*` after a member of a struct whose type starts with `Cell` compile with this PR, and the plan runs them on the cell until [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) puts `constructOnCellValue` around `selectMember`. No member of a demo or of a fixture has such a type.
- The quick fix that wraps a selection in another field compares with the declared type of that field, because `fields_with_targets` is a memo for one record and has no types in front. It is offered for a field without a layer only.
- No reader of a demo gets braces below an enum type in front. The compile case `graphql-braces-after-removed-layers` runs them against a server.
- `loadMoreTerms` selects its `match` without an alias, so the key of the object is `presidentsConnection`.
- The names `TargetAtSelection`, `EnumLayer`, `target_at_selection`, `ReaderArm`, `inside_removed_layers` and `graphql-braces-after-removed-layers` are proposals.
