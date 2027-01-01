# A field of the GraphQL plugin with a list of objects declares the list

not behavior-preserving

This PR is not built, and nothing in this file has run. What it says about `i2` is read in the code at commit d32ec84a33. What it says about the state after the PR is derived from that code and from the PR files that it links. It starts from the commit of [pr-types-in-front-go-through-lists.md](./pr-types-in-front-go-through-lists.md), which has [pr-blocks-in-types-and-plans.md](../../past/async-enum/pr-blocks-in-types-and-plans.md) and [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md). It needs both list PRs.

- Without [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md), braces on a field of the type `Cell<Async<Result<Array<Pet>>>>` are the error ``Field `Array<Pet>.name` is not defined.``, because the braces after the arm `Ok` are on the list.
- Without [pr-types-in-front-go-through-lists.md](./pr-types-in-front-go-through-lists.md), the reader of [pr-blocks-in-types-and-plans.md](../../past/async-enum/pr-blocks-in-types-and-plans.md) starts the braces of a field with an `Array` in its type with no type in scope. A `match` on a field of the plugin inside the braces of a list then has no `Cell` in front that removes its cell. The compile cases `graphql-components-in-components`, `graphql-link-to-root` and `graphql-fn-with-parameters` have such a `match`.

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
const petsAfterTheResponse = {
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: [
      { id: '1', name: nameOfMakayla },
      { id: '2', name: nameOfMimi },
    ],
  },
};

// after. `data` is one cell. It holds `{ kind: 'Async.Pending', value: null }` first.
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

Before this PR, the cell, the `Async`, the `Result` and the list of `Root.pets` are in no type. They are inside the `ConstructedField` that `readLinks` builds. The literal `after` compiles before this PR too, and its reader gets a wrong value, which is the line that [pr-blocks-in-types-and-plans.md](../../past/async-enum/pr-blocks-in-types-and-plans.md) adds to `known-bugs.md`.

## What

### What changes for an author

1. Braces on a field with a list of objects are on each object only if types in front of a selection set remove the `Cell`, the `Async` and the `Result` of the field. With fewer types, they are an error that the compiler has today.

   ```text
   => { pets { name } }
   Field `Cell<Async<Result<Array<Pet>>>>.name` is not defined.

   => Cell* { pets { name } }
   Field `Async<Result<Array<Pet>>>.name` is not defined.
   ```

2. A reader that shows the loading state of the list by itself writes a `match`, as for a field with one object. The braces after `Ok` are on each pet.

   ```text
   => Cell* { match pets { Pending => {} Ready => match { Err => {} Ok => { id, name } } } }
   ```

3. No type is in scope inside a nested `fn`, so the item after its `=>` is a block, as in `load: fn() => Cell* Async* Result* { friends(1, 0) { name } }`.
4. A selection of such a field without braces does not change. Its value is a cell of an `Async<Result<ReadonlyArray<Pet>>>`, where a `Pet` has only the key `id`.
5. A list of scalars does not change. `nicknames: [String!]!` declares `Cell<Async<Result<Array<String>>>>` on `i2`, and its function is `readField`.
6. The plugin supports the same types of the schema as before. A field with `[Pet]!`, `[Pet!]` or `[[Pet!]!]!` stays the error of today, because `write` in [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts) stores the IDs of one object or of one flat list without `null`.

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
  'Query',
  'pets',
  outputRecord<import('../../../../../types').Pet>,
);
// after
export const Root$pets = readField(
  'Query',
  'pets',
  outputList(outputRecord<import('../../../../../types').Pet>),
);
```

- `readField` is the function of every field. It returns `applyDirectly` of the cell of the store, with `convert` applied inside `Ready` and `Ok`, and its code does not change.
- `readLinks.ts` goes. No function of the plugin builds a `ConstructedField` of its own.
- `constructLatest.ts` of the plugin goes, because only `readLinks` calls it. `constructOnCellValue` of `@isograph/runtime` constructs on each value of the cell.
- `outputList` converts a list of objects too, in `outputList(outputRecord<…>)`. `field` passes the whole type of the field to `output_conversion`. For a list of objects, it passed the type of one item.
- `cellOf`, `mapAsyncResult`, `outputOption` and `outputRecord` do not change.

The API for plugins and the execution plan do not grow, and `@isograph/runtime` gets no function. The generated plan uses `constructOnCellValue`, `selectVariant`, `constructOnItems` and `removeLayers`, which exist when this PR starts.

### From the literal to the value

1. `signature` returns `Cell<Async<Result<Array<Pet>>>>` for `pets: [Pet!]!`, and `field` writes the file `after` above.
2. For `pets { id, name }` below `Cell* Async* Result*`, `target_at_selection` of [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md) takes off the three layers. The braces are on `Array<Pet>`, so they are on each `Pet`.
3. The plan has the steps that a field with one object has, and `constructOnItems` around the step of `Ok`.

   ```ts
   // the step of `pets`. Its `field` was `Root__pets__resolver`.
   constructOnCellValue(Root__pets__resolver);
   // its nested plan, which runs on each value of the cell
   selectVariant('Async.Pending'); // nested: wholeRecord
   selectVariant('Async.Ready');
   // the nested plan of `Async.Ready`
   selectVariant('Result.Err'); // nested: wholeRecord
   constructOnItems(selectVariant('Result.Ok')); // nested: the plan of a pet, which is the nested plan of `pets` today
   ```

4. The query does not change. `select` in [request.rs](../../../crates/graphql_plugin/src/request.rs) goes through the plan of each step of a variant with the same object type, as it does for `pet: Pet!`, so it still writes `pets { id name }`. `request.rs` and `fetch.ts` do not change.
5. At run time, the store holds `['1', '2']` in `Ready` and `Ok`. `readField` returns a cell of `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: [{ id: '1' }, { id: '2' }] } }`, and `constructOnItems` runs the plan of a pet on each of the two records.
6. The step of `HomePage` has `removeLayers(block, Root__HomePage__resolver)`. The `block` has the `List` node that [pr-types-in-front-go-through-lists.md](./pr-types-in-front-go-through-lists.md) shows for `pets`, and the reader gets the value `dataAfterTheResponse`.

## Why

Validation, hover, the generated types and `removeLayers` read the declared type of a field, and for a list of objects it says `Pet` where the value is a cell of an `Async<Result<ReadonlyArray<…>>>`. With the real type, the functions that the compiler and the runtime have for a `Cell`, an enum and an `Array` construct and read the list, and the plugin needs no code for it.

## Changes

1. In [lib.rs](../../../crates/graphql_plugin/src/lib.rs), `signature`, `iso_type` and `non_null_iso_type` change as above. `field` always writes `readField`. `STORE_FILES` loses `readLinks` and `constructLatest`, and both files go.
2. 18 compile cases have braces after `pets`, `noPets`, `friends(…)` or `checkIns(…)`. Each such selection gets a `match`, and the selection set around it gets `Cell*` if it has none. A nested `fn` with such a selection after its `=>` gets a block, as `loadMoreTerms` does in [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md).

   ```text
   before: pets { id, name }
   after:  match pets { Pending => {} Ready => match { Err => {} Ok => { id, name } } }
   ```

   `./scripts/regenerate-lsp-fixtures.sh` and `pnpm --filter pets-demo test -u graphqlFixtures` write the expected files. The `generated-files.expected` of 50 cases lose the lines of `readLinks.ts` and `constructLatest.ts`. In a `run.expected`, a list that is `Pending` or `Err` has the value `{}` of its arm, which was `null`.

3. [graphqlPages.test.ts](../../../demos/pets/test/graphqlPages.test.ts) reads `graphql-several-pages`, whose `HomePage` and `AgePage` get the `match` and `Cell*`. A pending list is `pendingMatch` there, a failed one has `{}` as its value, and `petsOf` returns the page, which is a cell.
4. In [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md), the section "Types" loses the exception for a list of objects, the item for `[T!]!` has the type `Cell<Async<Result<Array<Pet>>>>` and the two literals of "What changes for an author", and each other literal with braces on such a field gets types in front. [graphql.md](../../../docs-website/docs/plugins/graphql.md) shows `PetDetails.tsx` as it is after this PR.
5. `~/code/pico/plan-iso/i2/known-bugs.md` loses the line about `constructLatest` of the plugin and the line about `Root.pets` that [pr-blocks-in-types-and-plans.md](../../past/async-enum/pr-blocks-in-types-and-plans.md) adds. The line about a `set` during a construction loses the path `crates/graphql_plugin/src/constructLatest.ts`, and the line about plain values of field functions loses its sentence about `readLinks`.

## Tests and demo

- The test `an_object_type_with_an_id_has_fields_and_links` in `lib.rs` expects `Cell<Async<Result<Array<Pet>>>>` for `friends: [Pet!]!`.
- The new compile case `graphql-list-below-types-in-front` has the literal `after` of the first example as `Page`, and a `server.ts` with Makayla and Mimi. Its `run.expected` shows `Async.Pending` before the response and `dataAfterTheResponse` after it. Without this PR, the page has a wrong value.
- In [graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts), the test of `readLinks` goes. The runtime test of `constructOnItems` with a list in a cell asserts the same order of construction and cleanup, and the tests of `graphqlPages.test.ts` with a longer, a shorter and an empty list run it with the store.

No reader of `demos/pets/src` selects a list of objects on `i2`. `Root.pets` of its schema is a `PetConnection!`, which the plugin does not define, and `HomePage` selects six pets by their IDs. After this PR, `PetDetails` shows the cards of `potentialBestFriends: [Pet!]!`.

```tsx
// demos/pets/src/PetDetails.tsx
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
    *await potentialBestFriends {
      id
      PetCard
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Async<Result<{
  //   favoritePhrase: Async<Option<string>>;
  //   nicknames: ReadonlyArray<string>;
  //   potentialBestFriends: ReadonlyArray<{ id: string; PetCard: … }>;
  // }>>>
  …
  const { nicknames, favoritePhrase, potentialBestFriends } = details.value.value;
  …
      <h2>Potential best friends</h2>
      <div className="cards">
        {potentialBestFriends.map(({ id, PetCard }) => (
          <PetCard key={id} />
        ))}
      </div>
  …
});
```

The second test of [app.test.ts](../../../demos/pets/test/app.test.ts) expects `potentialBestFriends { id age name tagline }` in the query of `loadDetails`, and the cards of Henry, Tiberius, Kiki and Rezor in the details of Makayla, whose best friend is Mimi. The generated files of `demos/pets` follow.
