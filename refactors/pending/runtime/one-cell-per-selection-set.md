# One cell for each selection set

A component reads its whole selection set in one step and receives plain values. Today, each field of a GraphQL type is a `PromiseWrapper` of its own, and the component reads each one with `readPromise`.

These points are decided:

- A selection set has one `PromiseWrapper` or cell, and not a bare promise. Its fields are plain values.
- A component does not call `readPromise` itself, because it has to subscribe to its data.
- A linked field that needs another request is visible in the type.
- This is a part of the stack that starts with [#2468](https://github.com/isographlabs/isograph/pull/2468).

The rest is a proposal. Nothing is implemented.

## Example

```tsx
export const PetCard = iso(`
  field Pet.PetCard {
    name
    potentialBestFriends {
      name
    }
  }
`)(({ data }) => () => {
  const pet = useCell(data);
  const friends = pet.potentialBestFriends.map(({ name }) => name);
  return (
    <p>
      {pet.name}: {friends.join(', ')}
    </p>
  );
});
```

`useCell` suspends until the response has all fields of the selection set. It then returns plain data and subscribes to changes. A cell cannot be without a value today, so this is new.

## Where there is a cell

```text
field Root.HomePage {
  pet("1") {
    name
    PetCard
    loadDetails: fn() => { age, tagline }
  }
  favoritePet { name }
}
```

`favoritePet` is a linked client field: `field Root.favoritePet to Pet`. The ID of the pet is known only after its function has run.

```ts
data: ReadonlyCell<{
  pet: {
    name: string;
    PetCard: () => ReactNode;
    loadDetails: () => ItemCleanupPair<
      ReadonlyCell<{ age: number; tagline: string }>
    >;
  };
  favoritePet: ReadonlyCell<{ name: string }>;
}>
```

- A linked field of the schema, such as `pet`, is in the same request. Its object is plain.
- A field with a selection set of its own, such as `PetCard`, has a cell of its own. `HomePage` does not wait for the data of `PetCard`.
- A nested `fn` returns a new cell with its cleanup. `HomePage` does not wait for it.
- The object of a linked client field is in a cell if the selection on it needs another request. `HomePage` does not wait for that request.
- If a linked client field leads to a list, the list is plain and each object in it is in a cell. `useCell` is a hook and cannot be called in a loop, so each object needs a component of its own.
- `favoritePet { PetCard }` is plain, because `HomePage` selects no data of the pet itself. If somebody adds `name`, the type changes, and TypeScript reports each place that reads `favoritePet`.

## What changes

- Runtime: a cell can be without a value, and `useCell` suspends then.
- Plan: one step reads all fields of a selection set from the record, as upstream's `readData` does. Today there is one step for each field.
- Plugin API: a plugin receives a selection set of its fields, and not only one field. It also says whether the selection on a linked client field needs another request, because only the plugin knows that.
- Generated types: the fields of a selection set are plain, and the cells are as above.
- GraphQL plugin: `Pet$fields.ts`, with one function for each field, is not needed.

The iso syntax does not change.

## Open questions

1. The function of each field receives a cell that can be without a value. The function of a component can run at once. A function that computes a value, such as the ID for `favoritePet` from an `age`, needs the data. The compiler cannot distinguish them.
   - Proposal: a built-in directive `@component`. Every function of a field then receives plain data. With `@component`, the function is the component, and a wrapper calls `useCell` for it. Without the directive, the runtime calls the function when its data is there. An author never handles the cell of `data`. This needs `@component` in this stack, but not directives that an author defines ([build-time-transforms.md](../language/build-time-transforms.md)).
   - Alternative without a directive: reading a cell without a value stops the function, and the runtime runs it again when the value is there. Such a function can run twice.
2. What does `fn() => age` return, which has one field and no selection set? `fn() => PetCard` has the same form and returns a component. With `@component`, the compiler can distinguish them: `age` is in a cell, and the component is not.
3. Several selection sets can read the same record. Does each of them have a cell, or does the plan of the record have one?
4. What does a cell do if its request fails? Today the component stays suspended. Upstream throws the error in the component by default.
5. Does a selection without GraphQL fields, as in the Presidents demo, also get a cell from a nested `fn`? If it does not, the type depends on where the data comes from.
6. In which PR of the stack does this belong? A PR must not contain code that a later PR of the stack deletes, which speaks for #2468 or directly after it.
