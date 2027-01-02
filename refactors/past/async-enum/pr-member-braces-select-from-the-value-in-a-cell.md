# The braces after a member of a struct go through a `Cell` that an unwrap removes

not behavior-preserving

This is built, as [PR 2572](https://github.com/isographlabs/isograph/pull/2572).

```text
// struct Kennel { favorite: Cell<Pet> }
// Root.kennel: Kennel
// Pet.name: String

=> Cell* { kennel { favorite { name } } }
data: ReadonlyCell<{ kennel: { favorite: { name: string } } }>
```

A member is a field, so the braces, a `when` and a `match` after it follow the rule of a field with a function: they go through each layer that an unwrap removes, and they are on the first layer that stays.

## What

- The rule holds wherever a type can have a `Cell`: at the outside of a member, in the payload of a variant, in an item of a list and in a type argument. With `struct Box<T> { content: T }` and `Root.box: Box<Cell<Pet>>`, `=> Cell* { box { content { name } } }` is valid, and so is `=> Cell* { match maybe { None => {}, Some => { name } } }` on a `Root.maybe: Option<Cell<Pet>>`.
- Without an unwrap that removes it, the `Cell` stays and the braces are on the cell. The errors are those that the compiler has for an entity without the field or without variants.

  ```text
  // struct SillyPet { mood: Cell<SillyMood> }

  => { kennel { favorite { name } } }
  Field `Cell<Pet>.name` is not defined.

  => { sillyPet { mood { when Hungry { wants } } } }
  `mood` has type `Cell<SillyMood>`, and `Cell<SillyMood>` is an opaque entity, so it has no variant `Hungry`.

  => { sillyPet { match mood { Hungry => { wants }, _ => {} } } }
  `mood` has type `Cell<SillyMood>`, and `Cell<SillyMood>` is an opaque entity, so it has no variants to match.
  ```

- A field that is declared on every type or on `Cell<T>` can be selected in the braces on a cell that stays, and its function receives the cell as `self`.
- A member that is selected without braces gives the reader a `ReadonlyCell` of its value, unless an unwrap removes the `Cell`.

### From the literal to the value

1. `inside_field` of `ParentType` ([entry_layers.rs](../../../crates/isograph_compiler/src/entry_layers.rs)) assigns `Cell*` to the `Cell` of `favorite`, so the braces are on `Pet`.
2. The plan has the step of the member, and in its nested plan a step for the `Cell`. The function of that step takes the cell as `self`.

   ```ts
   { kind: 'ConstructField', field: selectMember('favorite'), selfKey: null, args: [], data: null, nested: getRecordPlan2 },
   // `getRecordPlan2`, the plan of the cell
   { kind: 'ConstructField', field: constructOnCellValue, selfKey: null, args: [], data: null, nested: getRecordPlan3 },
   ```

   ```ts
   // libs/isograph-runtime/src/executionPlan.ts
   export const constructOnCellValue: <R>(input: {
     readonly self: ReadonlyCell<R>;
   }) => ConstructedField<R>;
   ```

3. `constructOnCellValue` constructs the selections on the value that the cell holds, and again on each later one. `removeLayers` moves the cell outwards, so that it is around `data`.

## Why

The function of a field that declares `Cell` returns the cell, and a member of a struct holds one. Both are the same thing at run time, and the braces on both follow one rule.

## Demo

The plugin `isograph_test_plugin` declares the member `toys: Cell<SillyPair<String>>` of `SillyPet`, and [SillyPage.tsx](../../../demos/silly-pets/src/SillyPage.tsx) selects `Cell* toys { first, second }` and reads it with `useCell(sillyPet.toys)`.
