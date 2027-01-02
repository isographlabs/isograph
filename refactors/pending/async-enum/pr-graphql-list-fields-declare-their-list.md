# A field of the GraphQL plugin with a list of objects declares the list

not behavior-preserving

This PR is not built. It starts from `i2`, where braces and unwraps go through lists ([pr-braces-are-on-each-item-of-a-list.md](../../past/async-enum/pr-braces-are-on-each-item-of-a-list.md) and [pr-unwraps-go-through-lists.md](../../past/async-enum/pr-unwraps-go-through-lists.md)). The new target, the plans, the values and the change of `PetDetails` below ran in a throwaway build. The function `iso_type` has not run.

```text
schema.graphql: type Query { pets: [Pet!]! }

Root.pets before: Pet
Root.pets after:  Cell<Async<Result<Array<Pet>>>>
Pet.name, before and after: Cell<Async<Result<String>>>

before: field Root.HomePage => { pets { id, name } }
after:  field Root.HomePage => Cell* Async* Result* { pets { id, name } }
```

```ts
// before. `data.pets` is a cell, and each `name` is a cell.
type Before = {
  pets: ReadonlyCell<
    Async<
      Result<
        ReadonlyArray<{ id: string; name: ReadonlyCell<Async<Result<string>>> }>
      >
    >
  >;
};

// after. `data` is one cell. It holds `Async.Pending` first.
type After = ReadonlyCell<
  Async<Result<{ pets: ReadonlyArray<{ id: string; name: string }> }>>
>;
const dataAfterTheResponse = {
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: {
      pets: [
        { id: '1', name: 'Makayla' },
        { id: '2', name: 'Mimi' },
      ],
    },
  },
};
```

On `i2`, the cell, the `Async`, the `Result` and the list of `Root.pets` are in no type. They are inside the `ConstructedField` that `readLinks` builds. The literal `after` compiles on `i2` too, and its reader gets a wrong value.

## What

### What changes for an author

1. Braces on a field with a list of objects are on each object only if unwraps remove the `Cell`, the `Async` and the `Result` of the field. With fewer unwraps, they are an error that the compiler has today.

   ```text
   => { pets { name } }
   Field `Cell<Async<Result<Array<Pet>>>>.name` is not defined.

   => Cell* { pets { name } }
   Field `Async<Result<Array<Pet>>>.name` is not defined.
   ```

2. A reader that shows the loading state of the list by itself writes a `match`, as for a field with one object. The braces after `Ok` are on each pet.

   ```text
   => Cell* { match pets { Pending => {}, Ready => match { Err => {}, Ok => { id, name } } } }
   ```

3. No unwrap is in scope inside a nested `fn`, so the unwraps stand after its `=>`, as in `load: fn() => Cell* Async* Result* { friends(1, 0) { name } }`.
4. A selection of such a field without braces does not change. Its value is a cell of an `Async<Result<ReadonlyArray<Pet>>>`, where a `Pet` has only the key `id`.
5. The plugin supports the same types of the schema as before. A field with `[Pet]!`, `[Pet!]` or `[[Pet!]!]!` stays the error of today.

### The types and the signatures

```rust
// crates/graphql_plugin/src/lib.rs, in `signature`
// before, for a field that leads to an object type with an ID
match type_ {
    GraphQLType::NonNull(NonNullType::List(_)) => record,
    GraphQLType::NonNull(NonNullType::Named(_)) => async_result_type(record),
    GraphQLType::Nullable(_) => async_result_type(option_type(record)),
}
// after, for every field
async_result_type(iso_type(type_, &of_named_type).ok_or(UnsupportedType { argument: None, type_ })?)

// `T!` is `T`, `T` is `Option<T>`, and `[T]!` is `Array<T>`. `of_named_type`
// is new, as `conversion` has it. An argument passes the built-in scalars,
// and a field also the object type that `linked_object` returns for it.
fn iso_type(type_: &GraphQLType, of_named_type: &dyn Fn(EntityName) -> Option<IsoType>) -> Option<IsoType>; // was scalar_type(type_)
fn non_null_iso_type(type_: &NonNullType, of_named_type: &dyn Fn(EntityName) -> Option<IsoType>) -> Option<IsoType>; // was non_null_scalar_type(type_)
```

```ts
// __isograph/plugins/graphql/entities/Root/fields/pets.ts
// before
export const Root$pets = readLinks(
  graphqlField,
  outputRecord<import('../../../../../types').Pet>,
);
// after
export const Root$pets = readField(
  graphqlField,
  outputList(outputRecord<import('../../../../../types').Pet>),
);
```

- `readField` is the function of every field, and its code does not change. Its record is the cell of the store, with `convert` applied inside `Ready` and `Ok`.
- `readLinks.ts` goes, and so does `constructLatest.ts` of the plugin, which only `readLinks` calls. `constructOnCellValue` of `@isograph/runtime` constructs on each value of the cell.
- `field` passes the whole type of the field to `output_conversion`, so `outputList` converts a list of objects too.

The API for plugins, the execution plan and `@isograph/runtime` do not grow.

### From the literal to the value

1. `signature` returns `Cell<Async<Result<Array<Pet>>>>` for `pets: [Pet!]!`, and `field` writes the file `after` above.
2. For `pets { id, name }` below `Cell* Async* Result*`, the unwraps remove the three layers. The braces are on `Array<Pet>`, so they are on each `Pet`.
3. The plan has the steps of a field with one object, and one more for the list. This is the `field` of each step, from the outside in.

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
   // the plan of each pet
   selectMember('id');
   Pet__name__resolver satisfies (input: never) => ConstructedField<ReadonlyCell<unknown>>;
   ```

4. The query does not change. `select` in [request.rs](../../../crates/graphql_plugin/src/request.rs) goes through the nested plan of each variant and of each layer, so it writes `pets { id name }`.
5. At run time, the store holds the links to both pets. `readField` gives a cell of `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: [{ id: '1' }, { id: '2' }] } }`, and `constructOnItems` runs the plan of a pet on each of the two records.
6. `removeLayers` of the step of `HomePage` has a `List` node for `pets`, and the reader gets the value `dataAfterTheResponse`.

## Why

Validation, hover, the generated types and `removeLayers` read the declared type of a field, and for a list of objects it says `Pet` where the value is a cell of an `Async<Result<ReadonlyArray<…>>>`. With the real type, the functions that the compiler and the runtime have for a `Cell`, an enum and an `Array` construct and read the list, and the plugin needs no code for it.

## Changes

1. In [lib.rs](../../../crates/graphql_plugin/src/lib.rs), `signature`, `iso_type` and `non_null_iso_type` change as above. `field` always writes `readField`. `STORE_FILES` loses `readLinks` and `constructLatest`, and both files go.
2. 18 compile cases have braces after a field with a list of objects. Each such selection gets a `match`, and the selection set around it gets `Cell*` if it has none. In a nested `fn`, the unwraps stand after its `=>`.

   ```text
   before: pets { id, name }
   after:  match pets { Pending => {}, Ready => match { Err => {}, Ok => { id, name } } }
   ```

   `./scripts/regenerate-lsp-fixtures.sh` and `pnpm --filter pets-demo test -u graphqlFixtures` write the expected files. The `generated-files.expected` of 52 cases lose the lines of `readLinks.ts` and `constructLatest.ts`.

3. [graphqlPages.test.ts](../../../demos/pets/test/graphqlPages.test.ts) reads `graphql-several-pages`, whose `HomePage` and `AgePage` get the `match` and `Cell*`. An absent list is `pendingMatch`, including after a failed request. `petsOf` returns the page, which is a cell.
4. In [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md), the section "Types" loses the exception for a list of objects, the item for `[T!]!` has the type `Cell<Async<Result<Array<Pet>>>>` and the two literals of "What changes for an author", and each other literal with braces on such a field gets unwraps. [graphql.md](../../../docs-website/docs/plugins/graphql.md) shows `PetDetails.tsx` as it is after this PR.
5. `~/code/pico/plan-iso/i2/known-bugs.md` loses the line about `constructLatest` of the plugin. The line about a `set` during a construction loses the path `crates/graphql_plugin/src/constructLatest.ts`, and the line about plain values of field functions loses its sentence about `readLinks`.

## Tests and demo

- The test `an_object_type_with_an_id_has_fields_and_links` in `lib.rs` expects `Cell<Async<Result<Array<Pet>>>>` for `friends: [Pet!]!`.
- The new compile case `graphql-list-below-unwraps` has the literal `after` of the first example as `Page`, and a `server.ts` with Makayla and Mimi. Its `run.expected` shows `dataAfterTheResponse`. Without this PR, the page has a wrong value.
- In [graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts), the test "a later list of the GraphQL store replaces the records of the previous one" goes. The tests of `graphqlPages.test.ts` with a longer, a shorter and an empty list run `constructOnItems` with the store.

`PetDetails` of `demos/pets` selects `checkIns` and `owners` without braces, and they do not change. After this PR, it shows the cards of `potentialBestFriends: [Pet!]!`.

```tsx
// demos/pets/src/PetDetails.tsx
export const PetDetails = iso(`
  field Pet.PetDetails => {
    checkIns(Option.None, 0)
    owners
    friends: Cell* Result* Async* potentialBestFriends {
      id
      PetCard
    }
    details: Cell* Result* Async(*await) { … }
  }
`)(({ data }) => {
  // data.friends: ReadonlyCell<Result<Async<ReadonlyArray<{ id: string; PetCard: … }>>>>
  return function PetDetailsComponent() {
    const friends = useCell(data.friends);
    …
    const loadedFriends = readAsync(friends.value);
    …
        <h2>Potential best friends</h2>
        <div className="cards">
          {loadedFriends.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
  };
});
```

The test of the details in [app.test.ts](../../../demos/pets/test/app.test.ts) expects `potentialBestFriends` with the fields of `PetCard` in the query of `loadDetails`, and the cards of Henry, Tiberius, Kiki and Rezor in the details of Makayla, whose best friend is Mimi. The generated files of `demos/pets` follow.
