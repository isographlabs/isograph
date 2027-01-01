# The braces of a field are on its named type

not behavior-preserving

Change 1, in which `readMatch` takes the arm of the `kind` of the record, can land alone first as a behavior-preserving refactor. Nothing else lands alone.

## What

The braces of a selection are on the named type of the field, whatever enum layers are around it, and the reader gets the declared type with the object of the braces in place of the named type. Today the braces are on the declared type with all of its layers, so an author writes one `match` for each layer to reach the record. A `match` stays on the type with its layers, and a selection without braces still gives the whole value. This PR builds the section "The type of a selection set" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc. Nothing in this file is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`, and the type of a field that this file writes as `IsoType` is the `FieldType` that [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md) has added to `i2` after that commit.

```rust
// crates/isograph_compiler/src/type_layers.rs, of pr-entry-validation.md
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)] // Hash, PartialOrd and Ord are new
pub(crate) enum Layer<TEnum = EntityName, TCell = ()> { /* the variants as they are */ }
/// The enum layers at the outside of `type_`, and the type inside them.
pub(crate) fn layers_of_braces<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &'a IsoType) -> (Vec<Layer>, &'a IsoType);

// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    pub name: SelectableKey,
    pub type_arguments: TTypeArguments,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    /// The layers that the braces go through, from the outside in. Empty
    /// without braces and for a `match`.
    pub layers: Vec<Layer>, // new
    pub target: SelectedTarget<TVariable, TTypeArguments, TRecord>,
}
pub struct ReaderMatch<V, A = Vec<IsoType>, R = IsoType> {
    pub entity: EntityName,
    /// `None` is the reader of the whole payload.
    pub arms: BTreeMap<VariantName, Option<NestedSelectionSet<V, A, R>>>, // was BTreeMap<VariantName, NestedSelectionSet<V, A, R>>
}
impl<V, A, R> ReaderSelection<V, A, R> {
    /// The body that the author wrote, inside one `ReaderMatch` for each of `layers`.
    pub fn written_body(&self) -> Option<&NestedSelectionSet<V, A, R>>;
}

// crates/typescript_artifacts/src/param_type.rs
fn layered_type(layers: &[Layer], named: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>;
```

```ts
// libs/isograph-runtime/src/executionPlan.ts. The signature stays.
export function readMatch(arms: ReadonlyArray<MatchArm>): Reader;
```

- `layers_of_braces` walks `type_` as `type_layers` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) does, and ends at the first type that is not an enum with exactly one type argument. It therefore ends at an `Array` and at a `Cell` too. `reader_selection` calls it with what `selected_target` returns for braces. For a field with a function, that is the type inside the `Cell` layers at the outside, as [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) says. The function of the field handles those `Cell` layers, with a `ConstructedField`, and it keeps doing so. For a member of a struct, it is the type inside the `Array` and `Cell` layers at the outside once [pr-member-braces-go-through-cells-and-lists.md](./pr-member-braces-go-through-cells-and-lists.md) is built, and `selectMember` of that PR handles those layers.
- `reader_selection` resolves the braces on the type that `layers_of_braces` returns. Around their `ReaderSelectionSet`, it builds one `ReaderMatch` for each layer, from the inside out. In the `ReaderMatch` of a layer `E<X>`, the arm of each variant whose payload is `X` holds the body inside, and every other arm is `None`. This is the `ReaderMatch` that the author writes today, except that an arm without the payload reads the whole payload and not `{}`.
- The plan gets nothing new. A `ReaderMatch` becomes one nested plan with a `selectVariant` step for each variant and a `readMatch`, as today. The nested plan of an arm that is `None` is `wholeRecord()`, whose reader returns the payload.
- `readMatch` returns `{ kind, value }` for the arm whose `kind` is the `kind` of the record, with the value at the `valueIndex` of that arm. Today it takes the first arm whose value is not `null`. The payload of `Pending`, `Err` and `None` is `null`, so with `wholeRecord()` no arm has a value there, and today's `readMatch` throws.
- `layered_type` writes one application of each enum of `layers` around `named`, the first one outside, as `Async<Result<Option<…>>>`. `selected_type` of `param_type.rs` calls it with the type of `written_body()`. The function of the field is still what TypeScript computes the type of the reader from, through `ReturnType<typeof …__read<…>>`.
- The output type of a field does not change.
- A `fn` needs nothing of its own. The item after its `=>` goes through `reader_item`, so a field with braces there, as in `loadMoreTerms` below, and a field in a block there get the same `ReaderMatch`es.
- A field that is declared on a layered type, such as `field Option<Owner>.Profile`, can no longer be selected in the braces of a field of the type `Option<Owner>`. `owner { when Some { phone } }` gets the message that `when` has today on a struct, because the braces of `owner` are on `Owner`. Both follow from the rule, and the section "`when`" of the main doc states them.

One example from start to end is `PetPage` of `demos/pets`. The first literal is the one of today, and the second is the one after this PR.

```tsx
// Root.pet: Cell<Async<Result<Option<Pet>>>>, after pr-field-types-start-with-cell.md
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            loadDetails: fn() => PetDetails
          }
        }
      }
    }
  }
`)(({ data }) => …);

export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => …);
```

1. The declared type of `Root.pet` is `Cell<Async<Result<Option<Pet>>>>`, and `selected_target` returns `Async<Result<Option<Pet>>>` for the braces of `pet(id)`. `layers_of_braces` returns the layers `Async`, `Result` and `Option`, and the type `Pet`. `reader_selection` resolves `PetCard` and `loadDetails` on `Pet`.
2. The `target` of the `ReaderSelection` is a `ReaderMatch` of `Async` with the arms `Pending: None` and `Ready`. `Ready` holds a `ReaderMatch` of `Result` with `Err: None` and `Ok`, which holds one of `Option` with `None: None` and `Some`, which holds the selection set of the braces.
3. `param_type.ts` of `PetPage` has the first `pet` below in its `data` before this PR and the second after it. `Type0__Record` is `Record<PropertyKey, never>`. The `Cell*` does not act before [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), so `pet` is still the cell that the function of `Root.pet` returns.

```ts
readonly pet: ReturnType<
  typeof Root__pet__read<
    | { readonly kind: 'Async.Pending'; readonly value: Type0__Record }
    | { readonly kind: 'Async.Ready'; readonly value: /* the unions of Result and of Option */ }
  >
>;

readonly pet: ReturnType<
  typeof Root__pet__read<
    Async<Result<Option<{ readonly loadDetails: /* as today */; readonly PetCard: /* as today */ }>>>
  >
>;
```

4. The nested plan of `pet(id)` is the one of today ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts#L121-L226)), except for the step of each variant without the payload. It is shown without arguments and casts, and the compiler has not written it.

```ts
// before: emptyPlan is { steps: [], selectionSets: [readFields([])] }
{ kind: 'ConstructField', field: selectVariant('Async.Pending'), data: null, nested: emptyPlan },
// after
{ kind: 'ConstructField', field: selectVariant('Async.Pending'), data: null, nested: wholeRecord },
```

5. At construction, the cell of `Root.pet` holds `Pending`. The function of the field runs the nested plan on that value, as today. The step of `Async.Pending` is active, and its reader returns the payload `null`. `readMatch` reads the `kind` of the record and returns `{ kind: 'Async.Pending', value: null }`, which the reader gets through the cell of `pet`.
6. The store sets the cell to `Ready(Ok(Some(pet)))`. The function runs the nested plan on the new value and cleans up the run before it. The steps of `Async.Ready`, `Result.Ok` and `Option.Some` are active, the plan of the braces runs on the record of the pet, and the cell holds `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { kind: 'Option.Some', value: { loadDetails, PetCard } } } }`.

## Why

Every field of the GraphQL plugin is an `Async<Result<…>>`, so a reader that does not handle a layer still writes a `match` with an empty arm for each one. A block of the main doc removes a layer from a field that is selected in braces, and it can do so only if the braces reach the record through the layers. This PR changes what braces are on and nothing else, so [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) only has to remove layers.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L261-L271): `readMatch` takes `record` from its input, finds the arm whose `kind` is `record.kind`, and returns `{ kind, value: values[valueIndex] }`. It throws the error of today if no arm has that `kind`. In [executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts#L824), the call passes a record with a `kind`, because `record` is `null` there.
2. `crates/isograph_compiler/src/type_layers.rs` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md): `Layer` derives `Hash`, `PartialOrd` and `Ord`, because `ReaderSelection` derives them. The file gets `layers_of_braces`.
3. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L148-L156): `ReaderSelection` gets `layers` before `target`, and gets `written_body`, which follows the arm that is `Some` once for each layer. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L183-L187): the arms of `ReaderMatch` become an `Option`. In `reader_body` (lines 540 to 604), each arm of a written `match` is `Some`.
4. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L797): in `reader_selection`, the arm `(Some(record), Some(nested))` splits by the body. For `SelectionBody::Match` it is the code of today with empty `layers`. For `SelectionBody::Fields` it calls `layers_of_braces` with what `selected_target` returns, calls `reader_body` with the type that it returns, and builds the `ReaderMatch` of each layer. The variants of a layer and their payloads come from `enum_variants` and `resolve_variant`, as in lines 552 to 598, and an arm holds the body if the payload of its variant is equal to the type argument of the layer.
5. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L261-L337): `compose_selection` copies `layers`, and `compose_nested` maps the `Option` of each arm. The readers of a variant become a `BTreeSet<Option<Reader<'db>>>`, in which `None` is the whole payload, as in `StepTo.readers` (lines 117 to 121). The places are `StepOrder.variants` (line 92), `insert_selection_set` (lines 526 to 533), `steps` (lines 697 to 707), `nested_record_plan` (lines 912 to 922), `ReaderItem::Variant` (line 973), `match_projection` (lines 996 to 1013) and `plan_selection_set` (lines 1035 to 1038). Each test of the file that builds a `ReaderSelection` or a `ReaderMatch` gets the new field and the `Some`.
6. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1083-L1113): `validate_selection` passes the type that `layers_of_braces` returns as the `ParentType` of a `SelectionBody::Fields`, and the target of today for a `match`.
7. [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L275-L303): in `body_record`, the arm `SelectionBodyParent::Field` returns the type that `layers_of_braces` returns if the body is a `SelectionBody::Fields`, so hover, completion and go to definition resolve a selection in the braces on the named type. [missing_field.rs](../../../crates/isograph_compiler/src/validation/missing_field.rs#L44-L60): `fields_with_targets` compares with that type too.
8. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L205-L230): the file gets `layered_type`. In `selected_type`, a selection with `layers` gets `layered_type(layers, nested_type(written_body))` as the type on the record, and `read_type` (lines 234 to 259) wraps it as today. In `nested_type` (lines 187 to 202), an arm that is `None` cannot occur, because only the `ReaderMatch` of a layer has one, and `selected_type` does not pass it. It is an `expect` with that sentence.
9. Both demos. Each `match` on a field whose arms without the payload are all `{}` becomes braces, at the lines that "Tests and demo" lists. A declaration keeps the `Cell*` that [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) gave it. The only function of a component that changes is `loadPage` of `TimelinePage`, as "Tests and demo" says. Then `target/debug/isograph compile --config demos/pets/isograph.config.json` and `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` write `src/__isograph` again, and `./scripts/regenerate-demo-graphs.sh` writes the two graphs.
10. Fixtures. Five cases under [compile](../../../crates/isograph_cli/tests/fixtures/compile) select `when` with a variant of a layer in the braces of a field, which becomes an error: `graphql-aliases`, `graphql-component-on-an-option`, `graphql-fn-around-when`, `graphql-mistakes-in-selections` and `graphql-when-and-match`. In each, the `when` becomes a `match` with the same arm and `{}` for every other variant, unless the comment of the case says that it shows an error. The PR adds the case `graphql-braces-through-layers`, with the second `PetPage` above as `Page` and a `server.ts`, as [README.md](../../../crates/isograph_cli/tests/fixtures/README.md) describes. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files, and `pnpm --filter pets-demo test -u` writes each `run.expected`. Which other cases change is known only after that run.
11. Docs under `docs-website/docs`. The `match` with empty arms becomes braces in [quickstart.md](../../../docs-website/docs/quickstart.md#L81), [pagination.md](../../../docs-website/docs/pagination.md#L153) (lines 153 and 171), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L102) (lines 102, 114 and 170), [introduction.md](../../../docs-website/docs/plugins/introduction.md#L47) (lines 47 and 59) and [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L85), with the component code below each. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L37-L44) describes `match fetch`, `match term(termId)` and `match presidents(ids)` in its lines 37 to 44, and gets the braces there. [match.md](../../../docs-website/docs/match.md#L14) gets two sentences in the section "`match`": the braces of a field are on its named type, and a `match` is for a reader that handles a variant at the field. Its section "`when`" (line 131) says that `when` is for an enum that is the named type. [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L374) loses the item about a nested `fn` around `when Ready`. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1995) does not change, because `RecordPlanReader` keeps its three variants.
12. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- A test in `executionPlan.test.ts` asserts that `readMatch` returns `{ kind: 'Option.None', value: null }` for a record of that `kind` whose arm has the value `null`.
- A test in `crates/isograph_compiler/src/iso_type_tests/fields.rs` asserts no error for `owner { phone }` with `owner` of the type `Async<Result<Option<Owner>>>`, and a second one asserts the error of today for `owner { when Some { phone } }`.
- A test in `param_type.rs`, which has none today, asserts the second `data` type of the example. Its project is built as the tests of [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L742) build theirs.
- The case `graphql-braces-through-layers` shows the generated plan with `wholeRecord` and, in `run.expected`, the page with `Async.Pending` before the response and the pet after it.

In `demos/pets`, `PetPage` changes as in the example, and `HomePage` gets six selections of the form `makayla: pet("pet-1") { PetCard }` ([HomePage.tsx](../../../demos/pets/src/HomePage.tsx#L7-L78)). In `demos/presidents`, the `match` becomes braces at these places: `fetch` in [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L13), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L11), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L13) (also `facts`, line 18), [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L19), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L21) and [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx#L20); `predecessor` in [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L15); `neighbor` in [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx#L11) (lines 11 and 23) and in `GalleryPage.tsx` (lines 38 and 50); `term` in `LineagePage.tsx` (line 11), `GalleryPage.tsx` (line 13) and [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L11) (lines 11, 23, 35 and 47); `presidents` in `FavoritesPage.tsx` (line 13); and `presidentsConnection` in [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L16) (lines 16 and 34). The `match` on `termEnd` and on `reason` in `Nameplate.tsx` stays, because its arms select fields.

The nested `fn` of line 34 loses the block that [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) put around its `match`, because braces need no `Cell*`. It becomes `loadMoreTerms: fn(after: Option<Cursor>) => presidentsConnection(pageSize, after) { edges { … } pageInfo { … } }`. A call returns the cell of the page again, which `useConnectionSpecPagination` takes, and `loadPage` returns `loadMoreTerms(after)`, as on `i2` today.

Each component reads the same keys as before. `PetPage` still calls `useCell(useCell(data).pet)`, and `pet.value` is `null` in place of `{}` while `pet.kind` is `Async.Pending`. No component reads that `{}` today.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), for `Layer` and the walk of `type_layers`. It is not on `i2`: no file `type_layers.rs` exists.
- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) stands before this PR in [enum-block-prs.md](./enum-block-prs.md), and the example is written for the code after it. This PR calls `selected_target` as it finds it and reads nothing else of that PR. If this PR lands first, the example has no `Cell*`, `Root.pet` has no `Cell`, `loadMoreTerms` has no block to lose, and that PR writes `Cell*` only where a `match` on such a field or an entry is left.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes what an author writes in a selection set and the generated type of `data`. It changes no core library: `libs/isograph-runtime` is not in the list of `AGENTS.md`.

## Decisions needed before the build

The owner decides:

- What are the braces of an arm of a `match` on if the payload of the variant has layers, as in `match pet(id) { Pending => {} Ready => { PetCard } }`? This blocks changes 3 and 4.
  - They are on the payload, as today. This file is written with this option. `Ready => { PetCard }` is then an error, because `PetCard` is not a field of `Result<Option<Pet>>`, and the author writes a nested `match` or braces on the field.
  - They are on the named type, as the braces of a field. Then `reader_body` calls `layers_of_braces` for the braces of each arm, an arm of `ReaderMatch` holds its `layers` next to its body, and `nested_type` calls `layered_type` for it.
- How does a step say that its nested plan runs on a variant? This blocks change 5.
  - `selectVariant` stays a function that returns a `ConstructedField`, and the step stays a `ConstructField`. This file is written with this option, which adds nothing to the plan.
  - The plan gets a kind of step for a variant. Then change 1 falls away if that step reads the `kind` itself, and `generated_plan.rs` and `plugin-api.md` change.
- What do braces do at an `Array` that is not the outermost layer of a struct member, as in `Async<Result<Array<Pet>>>`? The owner has put lists aside.
  - The layers of the braces end there, and the braces are on `Array<Pet>`, as today. This file is written with this option, and it adds nothing for a list.
  - The braces go through the list. Then the PR depends on the commit "A variant with a list as payload has its selection set on each item" (dce049aea7 in the worktree `list-variant`, which is not on `i2`), the arm of the variant around the list gets its `VariantFunction::SelectListVariant`, and `layers_of_braces` returns `Layer::List` for it.
- What does an arm get whose variant has a payload that contains the type parameter without being it, as `Left(Pair<T>)` of an enum `Either<T>`? The type `Either<{ … }>` that `layered_type` writes has the object of the braces in that payload, and the value does not.
  - The arm reads the whole payload. This file is written with this option.
  - Such an enum is no layer: `type_layers` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) and `layers_of_braces` end at it, and the author writes a `match`.

Built as written:

- The layers become `ReaderMatch`es in `reader_selection`, so the plan builder and `RecordPlanKey` get no notion of a layer. The other place is the plan builder, with a fourth variant of `RecordPlanReader`, which is in the API for plugins.
- An arm that reads the whole payload is `None` in `ReaderMatch.arms`, as `None` is the reader of the whole record in `StepTo.readers`.
- The braces end at a `Cell` inside an enum layer, as in `Async<Cell<Pet>>`, because no function runs the nested plan on the values of that cell. The fourth question of "The owner decides" in [pr-member-braces-go-through-cells-and-lists.md](./pr-member-braces-go-through-cells-and-lists.md#decisions-needed-before-the-build) asks whether the braces go through such a `Cell`.
- `loadMoreTerms` has no block after this PR, because `useConnectionSpecPagination` takes the cell of one page.
- The names `layers_of_braces`, `written_body` and `graphql-braces-through-layers`.
- The compile cases with a `match` on a field keep their `match`, and only the demos and the docs change to braces.
