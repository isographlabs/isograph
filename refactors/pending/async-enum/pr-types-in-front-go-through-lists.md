# A type in front of a selection set removes its layers inside lists

not behavior-preserving

This PR is not built. It starts from the commits of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) and [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md). Its runtime part ran on 40,000 random selection sets with lists, against a second implementation of the same rules, and the values were equal. The compiler part has not run.

Before this PR, a layer inside a list stays. After it, a type in front of a selection set goes through a list as it goes through braces.

```ts
// The project declares Root.pets with the type Cell<Async<Result<Array<Pet>>>>.
// Pet.name: Cell<Async<Result<String>>>
field Root.HomePage => Cell* Async* Result* { pets { name } }
```

```ts
// before
type Before = ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: ReadonlyCell<Async<Result<string>>> }> }>>>;
// after
type After = ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: string }> }>>>;
```

## What

- The list stays where it is. No type in front removes an `Array`, and no entry is for one.
- A removed layer that exists once for each item gives one layer of the block. `HomePage` is `Pending` while one `name` is `Pending`, and `Err` if one `name` is `Err`. The cell of the block holds a new value when the cell of one item does.
- An empty list has no layer to remove, so the block is `Ready`, `Ok` or `Some` with an empty array.
- A page that shows each item as soon as it is there writes a type with a name and no entry before `name`, or selects a component that waits by itself.

  ```text
  => Cell* Async(*await) Result(*catch) { *catch *await pets { name } }
  data: ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: Async<Result<string>> }> }>>>
  ```

### The types

```ts
// libs/isograph-runtime/src/removeLayers.ts
type Layers = /* the kinds of today */ | { readonly kind: 'List'; readonly item: Layers };
```

```rust
// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
pub enum PlanLayers {
    // The variants of today stay.
    /// The value is a list, and each item has these layers.
    List(Box<PlanLayers>),
}
```

A list in which no item has a removed layer has no node.

### From the literal to the value

1. The reader keeps the types in front in scope in the braces of a field with a list, and it makes a `List` node for an `Array` with a removed layer inside.

   ```ts
   // the node of `pets`, inside its removed `Cell`, `Async` and `Result`
   const pets = {
     kind: 'List',
     item: { kind: 'Object', selections: [{ alias: 'name', layers: nameLayers }] },
   };
   ```

2. The pass of `removeLayers` for one type in front handles each item and turns the array of results into one layer around an array. It has a function for that already, which it uses for the selections of an object. For `Async`, the array `[Ready('Mimi'), Pending]` gives `Pending`, and `[Ready('Mimi'), Ready('Kiki')]` gives `Ready(['Mimi', 'Kiki'])`.
3. The generated type has the `ReadonlyArray`, and inside it the type of the item without the removed layers.

## Why

A type in front of a selection set removes its layers at any depth of the selections. A list is the one place where this does not hold.

## Changes

1. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) passes no types in front into the braces of a field with an `Array`. This PR deletes that exception.
2. `List` in `removeLayers.ts`, `execution_plan.rs`, `param_type.rs` and `generated_plan.rs`, and in [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md).

## Tests and demo

- In `removeLayers.test.ts`, a block `Cell* Async*` on a list with the names of two pets is `Pending` until both are `Ready`, and then has both names. The same block on an empty list is `Ready` with an empty array.
- In [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs), one test asserts the type of `data` and the `List` node for a member of the type `Array<Pet>`.
- In `demos/presidents`, the `Cell*` of `loadFavorites` removes the cell of each `fetch` below `terms`. The literal does not change, and the Favorites page reads one cell.
