# Nullable and nested lists of GraphQL objects

This is built, as [PR 2573](https://github.com/isographlabs/isograph/pull/2573).

The plugin accepts any arrangement of lists and nullable values around an object that it supports. The type of the field follows from [the rule for every list](../async-enum/pr-graphql-list-fields-declare-their-list.md), and the response writer uses the [generated list depth](./pr-graphql-list-depth.md).

## What a reader gets

In [Pets](../../../demos/pets/schema.graphql), `petsById(ids: [ID!]!): [Pet]!` gives one position to each requested ID. The type of the field is `Cell<Async<Result<Array<Option<Pet>>>>>`.

```ts
const load = iso(`
  fn(ids: Array<String>) => {
    Cell* Result* Async* petsById(ids) {
      when Some {
        name
      }
    }
  }
`);

type Page = {
  readonly petsById: ReadonlyCell<
    Result<
      Async<ReadonlyArray<{ readonly Some: { readonly name: string } | null }>>
    >
  >;
};
```

For `['pet-1', 'missing', 'pet-1']`, one query asks for `id` and `name`. The store holds two links to Makayla’s record with a null between them. The items of the reader are `{ Some: { name: 'Makayla' } }`, `{ Some: null }` and `{ Some: { name: 'Makayla' } }`. Without braces, the value of each item is an `Option<Pet>`, with `null` in `None` and the record in `Some`.

`Option*` in place of the `when` makes the whole list `None` if one item is null.

## How the plugin generates the field

[linked_object](../../../crates/graphql_plugin/src/lib.rs) follows the type in the schema to the named type at any depth.

```rust
fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<EntityName>;
```

`iso_type` and `output_conversion` take the type of the whole field. Each list contributes an `Array` and [outputList](../../../crates/graphql_plugin/src/outputList.ts). Each nullable position contributes an `Option` and [outputOption](../../../crates/graphql_plugin/src/outputOption.ts) outside the conversion at that position.

```ts
export const Root$petsById = readField(
  graphqlField,
  outputList(outputOption(outputRecord<import('../../../../../types').Pet>)),
);
```

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L284-L322) preserves nulls at every level, and so does the plugin. The runtime constructs the selections through `constructOnItems` and `selectVariant`. When a list changes, the cell around it constructs the new selections and then cleans up the old ones. An equal list keeps the selections that exist.

## Verification

The fixture [graphql-lists-of-objects](../../../crates/isograph_cli/tests/fixtures/compile/graphql-lists-of-objects) selects `name` from four fields and runs the page against a server.

- `petsOrNull: [Pet!]` is null and gives `{ Some: null }`.
- `petOrNullList: [Pet]!` has Makayla and a null, and gives `[{ Some: { name: 'Makayla' } }, { Some: null }]`.
- `petOrNullListOrNull: [Pet]` has a null and Mimi, and gives `{ Some: [{ Some: null }, { Some: { name: 'Mimi' } }] }`.
- `petLists: [[Pet!]!]!` has an empty row between two others, and gives `[[{ name: 'Makayla' }, { name: 'Mimi' }], [], [{ name: 'Makayla' }]]`.
