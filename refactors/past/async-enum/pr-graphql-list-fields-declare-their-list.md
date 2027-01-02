# A field of the GraphQL plugin with a list of objects declares the list

not behavior-preserving

This is built, as [PR 2573](https://github.com/isographlabs/isograph/pull/2573).

A list of objects in the GraphQL schema is an `Array` in the type of its field, as a list of scalars is.

```text
schema.graphql: type Query { pets: [Pet!]! }

Root.pets: Cell<Async<Result<Array<Pet>>>>
Pet.name: Cell<Async<Result<String>>>

field Root.HomePage => Cell* Result* Async* { pets { id, name } }
```

```ts
type Data = ReadonlyCell<
  Result<
    Async<{ pets: ReadonlyArray<{ readonly id: string; readonly name: string }> }>
  >
>;
const dataAfterTheResponse = {
  kind: 'Result.Ok',
  value: {
    kind: 'Async.Ready',
    value: {
      pets: [
        { id: '1', name: 'Makayla' },
        { id: '2', name: 'Mimi' },
      ],
    },
  },
};
```

## What

### What changes for an author

1. Braces on a list of objects are on each object if unwraps remove the `Cell`, the `Async` and the `Result` of the field. With fewer unwraps, they are an error.

   ```text
   => { pets { name } }
   Field `Cell<Async<Result<Array<Pet>>>>.name` is not defined.

   => Cell* { pets { name } }
   Field `Async<Result<Array<Pet>>>.name` is not defined.
   ```

2. No unwrap around a nested `fn` is in scope inside it, so the unwraps stand after its `=>`, as in `load: fn() => Cell* Async* Result* { friends { name } }`.
3. Without braces, the value is a cell of an `Async<Result<ReadonlyArray<Pet>>>`, where a `Pet` has only the key `id`.
4. Every arrangement of lists and nullable values around an object with an ID is supported. [pr-graphql-object-lists.md](../graphql-plugin/pr-graphql-object-lists.md) shows the nullable and the nested ones.

### The types and the signatures

One function gives the iso type of each field and each argument. `T!` is `T`, `T` is `Option<T>`, and `[T]!` is `Array<T>`. An argument passes the built-in scalars as `of_named_type`, and a field also the object types with an ID.

```rust
// crates/graphql_plugin/src/lib.rs
fn iso_type(
    type_: &GraphQLType,
    of_named_type: &dyn Fn(EntityName) -> Option<IsoType>,
) -> Option<IsoType>;
fn scalar_type(name: EntityName) -> Option<IsoType>;
```

`readField` is the function of every field, and it gets the conversion of the whole type.

```ts
// __isograph/plugins/graphql/entities/Root/fields/pets.ts
export const Root$pets = readField(
  graphqlField,
  outputList(outputRecord<import('../../../../../types').Pet>),
);
```

### From the literal to the value

1. `signature` returns `Cell<Async<Result<Array<Pet>>>>` for `pets: [Pet!]!`.
2. The unwraps remove the three layers around the list, so the braces of `pets { id, name }` are on each `Pet`.
3. The plan has one step for each layer. These are their functions, from the outside in.

   ```ts
   // `pets`
   Root__pets__resolver satisfies (input: never) => ConstructedField<ReadonlyCell<unknown>>;
   // the plan of the cell
   constructOnCellValue;
   // the plan of each value of the cell
   selectVariant('Async.Ready');
   // the plan of the payload of `Ready`
   selectVariant('Result.Ok');
   // the plan of the payload of `Ok`, which is the list
   constructOnItems;
   ```

4. The query is `pets { id name }`, and the store holds a link to each pet.
5. `readField` gives a cell of `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: [{ id: '1' }, { id: '2' }] } }`, and `constructOnItems` constructs the selections on each of the two records.
6. `removeLayers` gives the reader the value `dataAfterTheResponse`.

## Why

Validation, hover, the generated types and `removeLayers` read the declared type of a field. With the list in this type, the functions that the compiler and the runtime have for a `Cell`, an enum and an `Array` construct and read it, and the plugin needs no code for it.

## Tests and demo

- The compile cases select lists under unwraps. An item that can be `null` has a `when Some`.
- [HomePage.tsx](../../../demos/pets/src/HomePage.tsx) selects `petsById` once for all six pets, and the page sends one request.

  ```text
  field Root.HomePage => {
    Cell* Result* Async* petsById(
      ["pet-1", "pet-2", "pet-3", "pet-4", "pet-5", "pet-6"]
    ) {
      when Some {
        id
        PetCard
      }
    }
  }
  ```

- [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx) shows a card for each pet in `potentialBestFriends: [Pet!]!`.
