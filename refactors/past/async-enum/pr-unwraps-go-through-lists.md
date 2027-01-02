# An unwrap removes its layers inside lists

not behavior-preserving

This is built, as [PR 2572](https://github.com/isographlabs/isograph/pull/2572).

An unwrap goes through a list as it goes through braces.

```text
// Root.pets: Cell<Async<Result<Array<Pet>>>>
// Pet.name: Cell<Async<Result<String>>>

=> Cell* Async* Result* { pets { name } }
data: ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: string }> }>>>
```

## What

- The list stays where it is. No unwrap removes an `Array`, and no entry is for one.
- A removed layer that exists once for each item gives one layer of the selection set. The value is `Pending` while one `name` is `Pending`, and `Err` if one `name` is `Err`. The cell of the selection set holds a new value when the cell of one item does.
- An empty list has no layer to remove, so the selection set is `Ready`, `Ok` or `Some` with an empty array.
- A page that shows each item as soon as it is there writes a type with a name and no entry before `name`, or selects a component that waits by itself.

  ```text
  => Cell* Async(*await) Result(*catch) { *catch *await pets { name } }
  data: ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: Async<Result<string>> }> }>>>
  ```

### The types

```ts
// libs/isograph-runtime/src/removeLayers.ts, a new kind of `Layers`
{ readonly kind: 'List'; readonly payload: Layers }
```

```rust
// crates/isograph_compiler/src/plan_layers.rs, in the API for plugins
pub enum PlanLayers {
    // …
    /// The value is a list, and each item has these layers.
    List(Box<PlanLayers>),
}
```

A list has no node if its item has none. A selection set inside an item that has unwraps is a node, also if they remove nothing, because its value still gets their layers.

### From the literal to the value

1. The unwraps in scope at a field are in scope in the items of its list, and an `Array` whose item has a node has a `List` node.

   ```ts
   // the node of `pets`, inside its removed `Cell`, `Async` and `Result`
   {
     kind: 'List',
     payload: {
       kind: 'Object',
       selections: [{ alias: 'name', layers: nameLayers }],
     },
   }
   ```

2. The pass of `removeLayers` for one unwrap handles each item and turns the array of results into one layer around an array, with the function that it uses for the selections of an object. For `Async`, the array `[Ready('Mimi'), Pending]` gives `Pending`, and `[Ready('Mimi'), Ready('Kiki')]` gives `Ready(['Mimi', 'Kiki'])`.
3. The generated type has the `ReadonlyArray`, and inside it the type of the item without the removed layers.

## Why

An unwrap removes its layers at any depth of the selections, and a list is no exception.

## Demo

In `demos/presidents`, `loadFavorites` of [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx) has `Cell* Result* Async* presidents(ids) { terms { FavoriteCard } }`, and each `FavoriteCard` waits for its own president.
