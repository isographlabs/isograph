# The `data` of a field is a cell only if its selection set has a `Cell`

This change makes the `data` of a field a `ReadonlyCell` of the object of its selection set only if a `Cell` is written in the tree of that selection set, and the plain object if none is. It is a follow-up to [data-as-one-cell.md](./data-as-one-cell.md) and is built after the PRs of that doc. It adds one memo to `isograph_compiler` and one key to the steps of the plan, and it changes the type of `data` that `typescript_artifacts` writes and what `runPlan` passes. Nothing here is built, and no part of it has run.

## The code today

- `FieldInput.data` is `ReadonlyCell<SelectionData> | null`, and `runPlan` puts a constant cell around the object of a step's `data` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L151-L156), [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L353)).
- `param_type_module` writes `ReadonlyCell<{ … }>` as the type of `data` for every field with a selection set, and `null` for a field without one ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59)). `useCell` takes a `ReadonlyCell<T>` ([index.ts](../../../libs/isograph-react/src/index.ts#L12-L26)).
- `selectable_reader_selection_set` returns the selection set of one field with the type arguments of each selection ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L400-L428)). `field_type` returns the declared type of one field, and `None` for a field without `to` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L641-L655)).
- The compiler has no type `Cell` and no `_`. [declared-type-of-a-field.md](./declared-type-of-a-field.md) adds both, and [data-as-one-cell.md](./data-as-one-cell.md) makes `data` a cell that holds a new object after a change. This doc starts from the state after both, and "before" means that state.

## The rule

`data` is `ReadonlyCell<{ … }>` if a `Cell` is written in the tree of the field's selection set, and `{ … }` if none is. Without a selection set it is `null`, as today. The tree is the type of the selection set. It is the object of the selection set, in which each selection has the declared type of its field, with the object of the selection's braces in place of the named type ([enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#the-type-of-a-selection-set)).

The rule follows from one statement. A `Cell` behaves like a starred enum that stands in front of the selection set of every field without being written. A starred enum removes every layer of its kind from the tree of its selection set and puts one such layer around the value of the selection set. The `Cell` in front of a selection set puts its layer there only if it removes one.

- A field whose type has a `Cell` outside any `_` makes `data` a cell, at any position of the type: `Cell<Option<Pet>>`, `Option<Cell<Number>>` and `Array<Cell<Option<Pet>>>`. A starred enum removes its layers at any depth of a type and goes through every other enum and every list.
- A field whose type has no `Cell` does not make `data` a cell, such as the member `Pet.id` and a field of the type `Option<Pet>` without braces.
- A field with the type `_` does not make `data` a cell, also if its function returns a cell. That cell is not written, so the executor passes it on, and the removal of a starred enum ends at an opaque value. The object of `data` holds the cell, and the reader calls `useCell` on it. A component has the type `_`, so a `Cell` in the selection set of a selected component is in the tree of that component only.
- The braces of a field belong to the tree. With `Root.launchPet` of the type `Option<Pet>`, `launchPet { name }` makes `data` a cell, because `Pet.name` has a `Cell`.
- The arms of a `match` and the selections under a `when` belong to the tree. A `Cell` in one arm makes `data` a cell, also while the record has another variant.
- An aliased selection set and a block after an alias belong to the tree, because their selections are on the current record. The value at the alias is a plain object inside the object of `data`. No `Cell` is written in a selection set, so no block has a cell of its own.
- A nested `fn` does not make `data` a cell. Its value in `data` is a function, and the removal of a starred enum ends at a nested `fn`.
- A list is a layer like an enum. `pets { name }` on a field of the type `Array<Pet>` makes `data` a cell, also while the list is empty.
- A parameter and a global are in `parameters` and not in the tree, so neither makes `data` a cell.

## How the compiler knows, and what it generates

```rust
#[memo]
pub fn field_selects_cell<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<bool>;
```

The memo is in `isograph_compiler` and has the form of `field_has_parameters` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L599-L607)). It reads `selectable_reader_selection_set(db, client, field)` and walks the braces of each selection, each arm, the selections under each `when` and each aliased selection set, and no nested `fn`. For each selected field it reads `field_type(db, client, selection.name)`, puts the type arguments of the record and of the selection in, and returns `true` at the first `Cell` outside a `_`. It returns `false` for a field without a selection set. It never reads the selection set of a selected field, so `Term.Lineage`, which selects `Lineage`, is no cycle. `param_type_module` asks the memo and writes `ReadonlyCell<{ … }>` for `true` and `{ … }` for `false`, and the comments in the examples below give both types. The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) have these answers.

- Does the caller use everything that it gets? `param_type_module` and the step of the plan get one `bool` and use it. The memo itself gets the aliases and the arguments of the selection set and does not use them. It runs again after an edit of one of them and returns an equal result, so its readers do not run again.
- Does the caller need one item? It asks about one field, and the memo asks `field_type` about one selected field at a time.
- If another part of the definition is broken, does the caller still get its answer? An error in the description, the parameters, the type after `to` or the function of the field does not change the answer. An error in one selection gives no answer, because `selectable_reader_selection_set` gives none. `param_type_module` has the same dependency today, and no file is written while the project has an error.

## The plan and the executor

This section is written with the first option of the first item of [Not decided](#not-decided). The plan grows with it, so the owner approves it before anything is built.

```ts
type ConstructOpaqueFieldStep = {
  // kind, field, selfKey, args and data stay
  readonly dataIsCell: boolean;
};

type FieldInput = {
  readonly data: ReadonlyCell<SelectionData> | SelectionData | null;
  // parameters and self stay
};
```

- Every kind of step with `data` gets `dataIsCell`. The compiler writes the result of `field_selects_cell` there, and `false` next to `data: null` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L409-L425)).
- For `true`, `runPlan` passes `selectionData(step.data, values, cells)`, as data-as-one-cell.md says. For `false`, it passes the object that this cell holds and reads it once. No listed value has a written `Cell` below it, so every cell that `selectionData` reads is constant, and that object is the object of the whole run.
- The step of an aliased selection set has a `data` and the function `returnData` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L250-L254)). The walk of the memo gives its `dataIsCell`, `returnData` returns `data` as it is, and its entry is in `cells` for `true`.

## What an author writes

```tsx
// Pet.id: String. Pet.name and Pet.tagline: Cell<Async<Result<String>>>. Pet.age: Cell<Async<Result<Number>>>
// data, before and after: ReadonlyCell<{ id: string; name: Async<Result<string>>; age: Async<Result<number>>; tagline: Async<Result<string>> }>
export const PetCard = iso(`
  field Pet.PetCard => { id, name, age, tagline }
`)(({ data }) => {
  return function PetCardComponent() {
    const { id, name, age, tagline } = useCell(data);
    …
  };
});

// President.isFavorite: _, and its function returns a Cell<string>
// data, before: ReadonlyCell<{ isFavorite: Cell<string> }>, and after: { isFavorite: Cell<string> }
export const NameplateControls = iso(`
  field President.NameplateControls => { isFavorite }
`)(({ data: { isFavorite } }) => {
  return function NameplateControlsComponent() {
    const favorite = useCell(isFavorite) === 'true';
    …
  };
});
```

Both are components of the demos, shortened ([PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L11-L16), [NameplateControls.tsx](../../../demos/presidents/src/application/components/NameplateControls.tsx#L11-L15)). `NameplateControls` loses `useCell(data)` and keeps `useCell(isFavorite)`. A function that computes from `data` returns `mapCell(data, …)` for a cell and runs plain code for an object:

```ts
// Root.favoritePet: Cell<Option<Pet>>
// data: ReadonlyCell<{ favoritePet: Option<Pet> }>
export const hasFavorite = iso(`
  field Root.hasFavorite to Cell<Boolean> => { favoritePet }
`)(({ data }) =>
  mapCell(data, ({ favoritePet }) => favoritePet.kind === 'Option.Some'),
);

// Term.start: Year. Term.end: Year
// data, before: ReadonlyCell<{ start: Year; end: Year }>, and after: { start: Year; end: Year }
export const yearsInOffice = iso(`
  field Term.yearsInOffice to String => { start, end }
`)(({ data: { start, end } }) =>
  start === end ? String(start) : `${start}–${end}`,
);
```

In the presidents demo, `Term.Card` keeps `useCell(data)`. It selects `president { match fetch { … } }`, and the reader of `PresidentRef.fetch` gets a cell today ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L136-L152)), so its type gets a `Cell` in PR 2 of declared-type-of-a-field.md. `Portrait`, `ZoomControls`, `ZoomablePortrait` and `RevealFunFact` lose it, like `NameplateControls`. In the pets demo, no component loses it, because `HomePage` and `PetPage` select `pet`, and `PetCard` and `PetDetails` select fields of the GraphQL plugin, which all have a `Cell`.

## What follows

- When the declared type of a selected field gains or loses a `Cell`, the type of `data` changes for each field that has this field in its tree and no other written `Cell` there. TypeScript reports each reader, in the file of the field that selects: at `useCell(data)` and `mapCell(data, …)` when the `Cell` goes, and at each read of a key of `data` when it comes. A field that selects only the component of such a field has no error, because a component has the type `_`.
- In `data`, a nested `fn` is a function. What a call of a `fn` returns is an open decision of data-as-one-cell.md, and [Not decided](#not-decided) says what this rule adds to it.
- An entrypoint gets what it gets before this change. `fn() => HomePage` returns the value of `Root.HomePage`, and the `data` of `HomePage` is not a part of that value.
- A field with `@disposable` gets its `data` by the same rule. `President.tabTitle` selects `name`, which has no `Cell`, so it reads `data.name` once, and its `data.subscribe` and `unsubscribe` go away ([tabTitle.ts](../../../demos/presidents/src/application/tabTitle.ts#L18-L37)).
- data-as-one-cell.md says that the `data` of every field is one cell. After this change, `data` is one cell or a plain object, and for a written `Cell` it still has no cell inside. The PR changes that sentence, the same sentence in declared-type-of-a-field.md and in the section `data` of enum-layers-in-selection-sets.md, and [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md).

## The differences from upstream

- Upstream gives a plain object as `data` in every case. Its generated component reads the store with `useReadAndSubscribe` and calls the author's function again with a new object after a change ([useReadAndSubscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useReadAndSubscribe.ts#L103-L125)), and each read calls the function of a field without `@component` again ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L567-L601)). Here the function of a field runs once for each run of its plan, because it can send a request or create a cell, so a `data` that changes is a cell. After this change, a `data` that cannot change is a plain object, as upstream.
- Upstream subscribes every component to the records that it read, whatever it selects ([useRerenderOnChange.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useRerenderOnChange.ts#L21-L37)). Here a field whose tree has no written `Cell` subscribes to nothing, because the declared types say which values change. Upstream has no such types.

## The PR

The change is one PR, and its first line is `not behavior-preserving`. It depends on PR 3 of data-as-one-cell.md and on PR 2 of declared-type-of-a-field.md. It adds `field_selects_cell`, writes the type of `data` and `dataIsCell`, changes `runPlan` and `returnData`, changes each field of the demos whose `data` becomes an object, and changes the pages that show `useCell(data)` for such a field. The type and the value at run time change together, and the memo has no production reader without them, so the PR is not split. It changes no core library. A subagent that did not write it reviews it, and the owner approves it.

## Not decided

- How does the executor know whether a `data` is a cell? This blocks the PR, and the plan grows with both options. The executor cannot derive it from `cells` as data-as-one-cell.md has them, because the entry of every step with a nested plan is a cell there, also the entry of the member `id`. It cannot derive it from the cells of one run either, because a nested plan runs on no record for `None` and for an empty list.
  - The step says it with `dataIsCell`, as above. No step of data-as-one-cell.md changes, and a `read` of a nested plan still gives a constant cell where nothing can change.
  - `cells` holds only the entries with a written `Cell` in their tree, and `selectionData` returns a plain object if none of its indices is in `cells`. `data`, a `read` of a nested plan and an aliased selection set then follow one rule, and no constant cell exists at run time. The plan says it for each entry of `selectionSets` in place of each `data`, and steps 1, 4 and 7 of data-as-one-cell.md change.
- Does the rule hold for the value of a `fn`? If it does, a call returns a cell exactly if the tree of the selection of the `fn` has a written `Cell`. Then `fn() => HomePage` returns the component, and `fn() => { age }` returns a cell. This is the first option of data-as-one-cell.md with this rule in place of "the entry is a cell". A `fn` has no `SelectableKey`, so the walk of the memo is then a function that a second caller uses. If every `fn` returns a cell, the rule holds only for `data`.
- What is `data` if a selected field has a type parameter of the declaration as its type, such as `node` in `field<T> Edge<T>.Row => { node }`? Neither doc says whether a type argument can have a `Cell`. If it can, the type of `data` depends on the type argument, and the step says `dataIsCell` for each use. The other option is that a type parameter is opaque like `_`, and a cell in it is passed on.
- Does a parameter with a `Cell` in its type make `data` a cell? declared-type-of-a-field.md has not decided whether such a parameter exists. As the rule stands, it does not. If a change of the parameter changes a selection that takes it as an argument, that selection has to make `data` a cell.
- Does a written starred enum that removes nothing also put nothing around its block? enum-layers-in-selection-sets.md says that it puts a layer that is always `Ready`, `Ok` or `Some`, and offers a quick fix that deletes it. This doc uses the other rule for `Cell` only.
