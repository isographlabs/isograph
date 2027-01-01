# Nullable and nested lists of GraphQL objects

The plugin accepts any arrangement of lists and nullable values around an object it supports. This PR needs [generated list depth](./pr-graphql-list-depth.md) and [the three list changes ending with the declaration of `[T!]!`](../async-enum/pr-graphql-list-fields-declare-their-list.md). It can land before or after [objects without IDs](./pr-graphql-object-identity.md).

## What a reader gets

In [Pets](../../../demos/pets/schema.graphql), `petsById(ids: [ID!]!): [Pet]!` gives one position to each requested ID. The type of the field becomes `Cell<Async<Result<Array<Option<Pet>>>>>`. The [current diagnostic](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types/compile.expected) for `[Pet]!` goes away.

```ts
const load = iso(`
  fn(ids: Array<String>) => Cell* Async* Result* {
    match petsById(ids) {
      None => {}
      Some => { name }
    }
  }
`);

type Item =
  | { readonly kind: 'Option.None'; readonly value: {} }
  | { readonly kind: 'Option.Some'; readonly value: { readonly name: string } };
type Page = ReadonlyCell<Async<Result<{ readonly petsById: ReadonlyArray<Item> }>>>;
```

For `['pet-1', 'missing', 'pet-1']`, one query asks for `id` and `name`. The store holds two links to Makayla’s record with a null between them. The two `Some` arms each construct their selections. The `None` arm gives the empty object. With no `match` or braces the value of each item is an `Option<Pet>`, with `null` in `None` and the record in `Some`.

## How the plugin generates the field

[linked_object](../../../crates/graphql_plugin/src/lib.rs) currently admits only `T`, `T!` and `[T!]!`. It follows the schema type to the named type at any depth and applies the same object lookup there. The signature stays the same.

```rust
fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<EntityName>;
```

The existing recursive `iso_type` and `output_conversion` take the entire field type. Each list contributes an `Array` and [outputList](../../../crates/graphql_plugin/src/outputList.ts). Each nullable position contributes an `Option` and [outputOption](../../../crates/graphql_plugin/src/outputOption.ts) outside the conversion at that position.

```ts
export const Root$petsById = readField(
  'Query',
  'petsById',
  outputList(outputOption(outputRecord<import('../../../../../types').Pet>)),
);
```

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L284-L322) preserves nulls at every level. Here the generated depth governs normalization and traversal through stored links at every level. The runtime constructs selections through `constructOnItems` and `selectVariant`. When a list changes, the surrounding cell constructs the replacement and releases the old selections. An equal list leaves the existing constructions in place.

## Pets and verification

[PetDetails](../../../demos/pets/src/PetDetails.tsx) shows the reasons for `vetVisits: [VetVisit!]` with `match *await vetVisits { None => {} Some => { id, *await reason } }`. The [app test](../../../demos/pets/test/app.test.ts) checks that the details request includes `vetVisits { id reason }`. Makayla has ‘Yearly checkup’ followed by ‘Allergy test’. Mimi has an empty list. Kiki has no clinic and gets `None`.

- The [unsupported types fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types) loses the errors for `petsOrNull`, `petOrNullList`, `petOrNullListOrNull` and `petLists`. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#objects) describes their types by the same recursive rule.
- A compile and run fixture for `[[Pet]]` checks the generated depth `2` and the declared type `Cell<Async<Result<Option<Array<Option<Array<Option<Pet>>>>>>>>`. The stored value `[null, [], [null, { __typename: 'Pet', __link: 'pet-1' }]]` distinguishes a null row, an empty row and a null item. A later `null` for the field gives an outer `None`. A selection of `name` in the innermost `Some` reads Makayla.
- In the [page tests](../../../demos/pets/test/graphqlPages.test.ts), an absent field on a pet in a cached nested list stays `Async.Pending` after a failed request. A successful retry supplies its value. Changing the row to `null` releases the item's selections, and a response after cleanup changes no cell.
