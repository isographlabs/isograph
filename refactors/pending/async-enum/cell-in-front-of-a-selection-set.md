# `Cell` in front of a selection set collects the cells of its fields

`Cell` can stand in front of a selection set, in the place of an enum. It removes `Cell` layers from the selections and puts one `Cell` layer around the block, so the reader gets one cell of plain values and subscribes once. `Cell*` removes every `Cell` layer, and `Cell(*live)` removes one only where `*live` stands before a field. Without `Cell` in front, a selection set is a plain object in which each field keeps its cells. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design of blocks, which this doc calls the main doc, and [declared-type-of-a-field.md](./declared-type-of-a-field.md) says where a `Cell` stands in the type after `to`. `Cell*` is in the minimum of [enum-block-prs.md](./enum-block-prs.md), and it is the first form of a block that has to work. This doc has no example with an `Array`, and it states no rule for a type that has a `Cell` and an `Array`. Nothing in this doc is built, and nothing has run.

## The rule

```tsx
// Pet.name: Cell<Async<Result<String>>>
// Pet.age: Cell<Async<Result<Number>>>
export const PetCard = iso(`
  field Pet.PetCard => Cell* {
    name
    age
  }
`)(({ data }) => {
  // data: ReadonlyCell<{ readonly age: Async<Result<number>>; readonly name: Async<Result<string>> }>
  return function PetCardComponent() {
    const { name, age } = useCell(data);
    return <Card name={name} age={age} />;
  };
});
```

- `Cell*` is a starred item of a block. It removes every `Cell` layer of every selection of the block, at any depth of the selections and of the types, and the block gets one `Cell` layer. The cell of the block holds a new object each time one of the removed cells holds a new value.
- `Cell(*live)` introduces the name `live`, and only a field with `*live` loses a `Cell` layer. Every other field keeps its cell, and the reader calls `useCell` on it. With `Cell(*live) { *live name, age }` on the same field, `data` is a `ReadonlyCell<{ readonly age: ReadonlyCell<Async<Result<number>>>; readonly name: Async<Result<string>> }>`.
- The `Cell` layer of the block stands at its written position among the enums. `Cell* Async(*await) { … }` is a `ReadonlyCell<Async<{ … }>>`, and `data` is a `ReadonlyCell` exactly if `Cell` is the first item in front of the selection set of the declaration.
- A block with `Cell` stands in the two places of every block. After an alias, `card: Cell* { name }` gives the enclosing object a `card` of the type `ReadonlyCell<{ readonly name: Async<Result<string>> }>`.

## A selection set without `Cell` in front

```tsx
// Root.favoritePet: Cell<Pet>
// Pet.name: Cell<Async<Result<String>>>
export const HomePage = iso(`
  field Root.HomePage => {
    favoritePet {
      name
    }
  }
`)(({ data }) => {
  // data: { readonly favoritePet: ReadonlyCell<{ readonly name: ReadonlyCell<Async<Result<string>>> }> }
  return function HomePageComponent() {
    const favoritePet = useCell(data.favoritePet);
    const name = useCell(favoritePet.name);
    return <Name name={name} />;
  };
});
```

- `data` is the object of the selection set, and no cell is around it. The executor builds it once.
- A field keeps every `Cell` of its declared type, so `name` is the cell that its function returned. An author opts into one cell of plain values by writing `Cell` in front.
- The braces of a field are on its named type, so `favoritePet { name }` is valid on `Cell<Pet>`. The reader gets a cell of the object of the braces, and the selections run again on each pet that the cell holds.
- A `match` on a field whose outermost layer left is a `Cell` is an error, because a `match` handles an enum. `Root.pet` of the GraphQL plugin has the type `Cell<Async<Result<Option<Pet>>>>`, and `match pet(id) { … }` gets the message "`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is a cell, so it has no variants to match. `Cell*` in front of the selection set removes the cell." Under `Cell*`, the outermost layer left is the `Async`, and the `match` is valid.

## `Cell` and the enums of one block

```text
// Pet.name: Cell<Async<Result<String>>>

// An error. This block asks for Async<{ name: Cell<Result<String>> }>.
Async(*await) { *await name }
// ReadonlyCell<Async<{ readonly name: Result<string> }>>
Cell* Async(*await) { *await name }
// The same error.
Async(*await) Cell* { *await name }
```

The first block cannot be built. Whether `name` is pending is known only by reading its cell, and the answer changes later, so no `Async` can stand outside that cell. A layer can move into a cell and never out of one. What is inside a `Cell` at the field is inside that `Cell` in the type of the result.

The design adds no rule for this. A block that removes a layer `L` from a field moves `L` outward, past every layer that stays outside `L` and past every layer that the block puts inside `L`. Each such move needs a function from `A<L<X>>` to `L<A<X>>`, and the check below is the list of the functions that exist.

- `A` and `L` are enums, and the function exists. From `Async<Result<X>>` to `Result<Async<X>>`, it gives `Ok(Pending)` for `Pending`, `Err` for `Ready(Err)` and `Ok(Ready(x))` for `Ready(Ok(x))`. So two enums can stand in either order. `Cell* Async(*await) Result(*catch) { *catch *await name }` is a `ReadonlyCell<Async<Result<{ readonly name: string }>>>`, and with `Result(*catch) Async(*await)` it is a `ReadonlyCell<Result<Async<{ readonly name: string }>>>`.
- `A` is an enum and `L` is a `Cell`, and the function exists. From `Option<Cell<X>>` to `Cell<Option<X>>`, it gives a cell that always holds `None` for `None`, and `mapCell(c, Some)` for `Some(c)`. `Kennel.weight` has the type `Option<Cell<Number>>`. `Cell* { weight }` is a `ReadonlyCell<{ readonly weight: Option<number> }>`. In `Option(*nonNull) Cell* { *nonNull weight }`, no layer passes another, and the block is an `Option<ReadonlyCell<{ readonly weight: number }>>`.
- `A` is a `Cell` and `L` is an enum, and no function exists. From `Cell<Async<X>>` to `Async<Cell<X>>`, it would have to decide once whether the value is pending, from a cell whose content changes later. This is the error of the first and the third block.

The compiler checks each layer `X` that a block `B` removes against each `Cell` layer `C` that is around `X` and inside `B`. `C` is around `X` if it is a layer of the same type outside `X`, or a layer of a field whose braces the selection of `X` is inside. A layer that stays needs no check.

- `C` stays, or a block inside `B` removes it. This is an error.
- `B` removes `C`. This is valid if the item of `C` in front of `B` is the item of `X` or stands before it, and an error otherwise.
- A block around `B` removes `C`. This is valid.

The error is at the entry that removes `X`, and it has this message: "`*await` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell. Write `Cell*` before `Async` in front of the selection set." An entry of an enum that is at a `Cell` layer gets the same message, as `*await` in the first block does.

## The rules of the main doc for `Cell`

- The entries before a field match the enums and the `Cell`s among the layers that are left, from the outside in. In `Cell(*live) Async(*await) { *await *live name }`, `*live` is nearest to the field, because the `Cell` is the outermost layer.
- Rules 1, 2 and 4 of "Which block removes a layer" hold for `Cell` as for an enum. Rule 3 says that different enums never compete. The check above is the one place where `Cell` and an enum depend on each other.
- By rule 4, the `Cell` around a block inside a block stays at its alias. It is no layer of a field, so it is no `C` of the check. `Settings.theme` has the type `Async<String>`, and `Settings.volume` has `Cell<Number>`. In `Async(*await) { later: Cell* { *await theme, volume } }`, the `Async` goes to the outer block, and the type is `Async<{ readonly later: ReadonlyCell<{ readonly theme: string; readonly volume: number }> }>`.
- "Where the removal ends" holds as it is. `Cell*` removes no layer from a nested `fn`, from a `_`, or from a block inside its block that has `Cell`. A cell that is part of a `_` is not written in the type, so the reader keeps it.
- Several `Cell` layers of one field are all removed, and they give the block one layer. Under `Cell*`, a field of the type `Cell<Option<Cell<Number>>>` gives the reader an `Option<number>`. The second `Cell*` in `Cell* Cell* { … }` finds no layer, and its cell never changes.
- "The value of a block" holds for the enums of a block with `Cell`. The layers of the enums before `Cell` are decided once, when the field is constructed, and the layers of the enums after `Cell` are decided again for each object that the cell holds.
- `*_` can be for a `Cell` layer, as for a layer of any enum, and the cell stays at the field. Every entry further from the field is then for a layer inside that cell, so a name there is the error of the check. A `*_` for a `Cell` is valid and never needed. It arrives with `*_` in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md).

## Run time

The plan says which cells a block collects in the `Block` of [enum-block-transformation.md](./enum-block-transformation.md#what-changes-in-the-plan). One type changes, and the plan gets no kind of node, no kind of step and no field.

```ts
// libs/isograph-runtime/src/removeLayers.ts
type Block = {
  enums: ReadonlyArray<VariantKind | 'Cell'>; // was ReadonlyArray<VariantKind>
  selections: Selections;
};
```

- `'Cell'` is the entry of a `Cell` in front of the block, at its written position. A `Cell` layer that the block removes is a `Removed` whose `block` and `index` are those of this entry, and the value at that node is a `ReadonlyCell`.
- No node is at a `Cell` that stays, because no layer inside one goes to a block outside it. The walk of a block ends there, as at a nested `fn`, and a block inside the braces of such a field has its own `removeLayers` in the nested plan.
- [data-as-one-cell.md](./data-as-one-cell.md#the-plan-of-the-example) has the generated plan of one field before and after, and the signatures of `flatMapCell`, `collectCells` and `createConstantCell`.

`removeLayers(block, field)` calls `field` with the value of the block as `data`. `valueOfBlock(block, object)` computes it from the object that the executor built, and handles the entries of `enums` from the first to the last.

1. For the enums before the first `'Cell'`, it does steps 4 and 5 of [enum-block-transformation.md](./enum-block-transformation.md#what-the-executor-does) once. The check above puts their layers outside every cell, so the walk reads no cell. If a value is recorded, it is the value of the block, and no cell is built.
2. At a `'Cell'`, it walks the object and takes the cell at each `Removed` of this entry that it reaches. It goes into an enum value only in the variant that holds the value that stays. If it reaches no cell, the layer is `createConstantCell` of what the later entries give for this object.
3. Otherwise the layer is `flatMapCell(collectCells(cells), (values) => …)`. The function does step 2 again, on the object in which each of these cells is replaced by its value. A record inside a removed cell and a second `Cell` layer of one field are reached in that next round.
4. The entries after the `'Cell'` are handled inside that function. Steps 4 to 6 of that doc therefore run on the current values, once for each array that the collected cell holds. The value of a `Block` node is computed in the same way, after the entries of the outer block.

The cell of a block subscribes to nothing until a caller subscribes to it, because `flatMapCell` and `collectCells` subscribe only then. This trace is for `Cell* Async(*await) Result(*catch) { *catch *await name, *catch *await age }` on the record of Makayla.

- `runPlan` runs the steps of `name` and `age`, and their values are the cells N and A, which hold `Pending`. It builds `{ age: A, name: N }`, and `removeLayers` gives `PetCard` the cell of the block as `data`. `useCell(data)` subscribes, `collectCells` subscribes to A and N, and `data` holds `{ kind: 'Async.Pending', value: null }`.
- The store sets A to `Ready(Ok(3))`. The walk records the `Pending` of `name`, so `data` still holds a `Pending`.
- The store sets N to `Ready(Ok('Makayla'))`. `data` holds `Ready(Ok({ age: 3, name: 'Makayla' }))`.

## What a function returns and what the executor does

- The value of a field has a `ReadonlyCell` exactly where its type has a `Cell`. No function changes for this doc.
- The function of a field with `to` returns a `ConstructedField`, as today. For braces inside a `Cell`, it runs the nested plan on each record that its cell holds, and gives each reader a cell ([data-as-one-cell.md](./data-as-one-cell.md#a-record-inside-a-cell)). This is the same for a `Cell` that stays and for one that a block removes.
- `runPlan` builds the object of a selection set once and passes it on as `data`. Today it puts a constant cell around it ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L353)). It subscribes to no cell. `removeLayers`, which the generated plan calls, builds the cell of a block.
- The value of a `fn` is the value of its selection, and `execute` returns it as it is ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L314-L319)). It is a cell if the outermost layer of that value is a `Cell`, from a block or from the type of a field.

## The fields of the GraphQL plugin and the two demos

Every field of the GraphQL plugin that is not a list of objects declares `Cell<Async<Result<…>>>`, and thirteen fields of `demos/presidents` declare `Cell<…>` ([cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md)). Each reader with a `match` on such a field, or with an entry before one, then needs `Cell` in front, before the enums.

- 11 field declarations have such a `match`. These are `HomePage` and `PetPage` in `demos/pets`, and `TimelineRow`, `Card`, `Nameplate`, `Stepper`, `Lineage`, `LineagePage`, `MountRushmorePage`, `GalleryPage` and `TimelinePage` in `demos/presidents`. Each gets `Cell*` in front.
- `PetCard` and `PetDetails` have the entries that [enum-block-syntax.md](./enum-block-syntax.md#the-demo) writes. With `Cell*` first, as in `Cell* Async(*await) Result(*catch) { … }`, every entry stays as written. Without it, each entry is at a `Cell` and is the error above.
- The top-level `fn` `loadFavorites` and the nested `fn` `loadMoreTerms` of `demos/presidents` have such a `match` and no block around it. Each gets a block after an alias inside its braces, or a block after its `=>` if item 1 of [enum-block-syntax.md](./enum-block-syntax.md#not-decided) allows one.
- `President.zoom` and `President.isFavorite` have no `to`. Their cells are part of a `_`, and their readers keep `useCell` on them.
- `PetCard` calls `useCell` on `data` and on each of three fields today ([PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L13-L16)). With `Cell*` in front, it calls `useCell(data)` once, and `name` in the result is an `Async<Result<string>>`.

## The differences from upstream

- Upstream gives every component a plain `data` and one subscription for its whole selection set ([useReadAndSubscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useReadAndSubscribe.ts#L103-L125), [useRerenderOnChange.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useRerenderOnChange.ts#L21-L37)). Here the author writes `Cell*` for that, because a selection set without it lets a component subscribe to one field.
- Upstream reads the whole fragment again after a write and compares the result ([subscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/subscribe.ts#L111-L119)). Here a block reads only the cells that it collected, because the runtime has no store.
- Upstream calls its subscribers once for one response ([subscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/subscribe.ts#L63-L80)). Here each `set` of a collected cell gives the block a new value.
- Upstream calls the function of a client field without `@component` at each read ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L567-L601)). Here the function runs once for each run of its plan, and a later value reaches the reader through a cell.

## The PRs

This order keeps both demos and the tests working at every commit. It changes PRs of the two tracks of [enum-block-prs.md](./enum-block-prs.md), and adds one PR.

1. The constant cell around `data` goes away. It is PR 3 of [data-as-one-cell.md](./data-as-one-cell.md#the-prs), it is new, and it depends on no other PR.
2. PR 2 of track A lands in two parts. The first part is the compiler: `FieldType::Cell`, the braces that go through a `Cell`, and the error for a `match` on a field whose `Cell` stays. No plugin and no demo declares a `Cell` in it.
3. PR 1 of track B also reads a star after the identifier of an item, with `BlockEnumForm` and `Starred` of [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md#the-ast-and-the-parser). `RemovableLayer` gets the variant `Cell`, which `removable_layer` returns for the name `Cell`, and the message of the check ends with "Only `Async`, `Result`, `Option` and `Cell` can." A starred item other than `Cell` is the error "`Async*` is not built yet. Only `Cell` can have a star." This check exists only until PR 1 of that doc lands and deletes it.
4. PR 2 of track B depends on the first part of PR 2 of track A. `Layer` gets the variant `Cell`, and a `Cell` layer gets the `entry` and the `removed_by` of an `EnumLayer`. `entry_layers` gets the step for a starred item from [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md#which-layers-a-starred-enum-removes). `EntryError` gets the variant for the error of the check above, and `RemovedByStar`.
5. PR 4 of track B adds `'Cell'` to `Block.enums` and steps 1 to 4 to `valueOfBlock`. `flatMapCell` and `collectCells` land in it, with `removeLayers` as their first caller.
6. PR 5 of track B grows the generated plan by the entry `'Cell'`, and the owner approves it. `block_type` writes `ReadonlyCell<…>` at a `Cell`, and `layered_type` writes it for a `Cell` layer that stays. The second part of PR 2 of track A is in the same PR: the declarations of the GraphQL plugin and of `demos/presidents` get their `Cell`, the 13 field declarations and the two `fn`s above get their block, and each compile fixture with a `match` on a field that gets a `Cell` gets `Cell*`.

The declarations cannot land before PR 5 of track B, because a `match` on their fields is an error until `Cell*` removes the cell. They cannot land after it, because from that PR on the entries of `PetCard` and `PetDetails` remove a layer of a value that is a cell. PR 3 of track A lands without `flatMapCell`, and PR 4 of track A does not change.

## After the minimum

A pattern of a `match` writes a layer, as in Rust. This section is not designed further.

- `match favoritePet { Cell => { … } }` selects inside the cell, and the reader gets a `ReadonlyCell<…>` of the arm.
- `Cell(Ok) => { … }` is a nested pattern. It is defined as the nested `match`, which is `Cell => match { Ok => { … } }`. The same nested pattern works for enums, as in `Ready(Ok) => { … }`.

The starred enums `Async*`, `Result*` and `Option*` stay after the minimum, in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md).

## Not decided

1. The rule for a type with a `Cell` and an `Array` is not written. `loadFavorites` has a `match fetch` below two lists, and `TimelinePage` and `PetDetails` select a list inside a cell, so item 6 of "The PRs" cannot convert the demos without it. This item blocks that PR.
2. It is not decided whether the check of item 3 of "The PRs" is built. The other option parses and handles the star for every item at once. Items 3 and 4 already contain all code of the starred enum, so the check saves only the demo change, the tests and the docs of `Async*`. This doc builds the check, so no PR is blocked.
3. It is not decided whether a `Cell` can move out of a `Cell`. The function from `Cell<Cell<X>>` to `Cell<Cell<X>>` that exchanges the two exists. It flattens both and puts a cell that never changes around the result. This doc builds the check as stated, so such a move is an error, and the walk of a block never reads inside a cell that stays. No PR is blocked.
4. It is not decided whether item 6 of "The PRs" is one PR. It can be two if PR 1 of track B writes no entry into `PetCard` and `PetDetails`. PR 5 of track B then lands with fixtures only, and the declarations and the demos follow. No PR is blocked.
5. The texts of the three messages, the variant of `EntryError`, and the names `collectCells` and `'Cell'` are proposals of this doc. No PR is blocked.
