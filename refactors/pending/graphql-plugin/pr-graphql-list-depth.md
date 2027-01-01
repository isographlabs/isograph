# The generated request gives the list depth of each link

The GraphQL plugin counts the lists around each object in the schema. The same count tells the plugin how to write a response and how to reach the fields of an object when a request starts or fails.

This refactor preserves the representation in use when it lands. The [store port](../graphql-plugin-plan.md#shared-store) changes the leaf of each link from a bare ID to a `StoreLink`. [Declaring the list on a field](../async-enum/pr-graphql-list-fields-declare-their-list.md) fixes the reader for `[Pet!]!`. [Other lists of objects](./pr-graphql-object-lists.md) and [objects without an ID](./pr-graphql-object-identity.md) use the count.

## What

In [graphql_schema.rs](../../../crates/graphql_plugin/src/graphql_schema.rs), `GraphQLType::list_depth` counts one for each `NonNullType::List` and zero for `NonNullType::Named`. Both `GraphQLType::Nullable` and `GraphQLType::NonNull` contain a `NonNullType`. Nullability does not affect the count.

```rust
impl GraphQLType {
    pub(crate) fn list_depth(&self) -> usize;
}

struct LinkedSelections {
    object: EntityName,
    list_depth: usize,
    selections: Selections,
}
```

In [request.rs](../../../crates/graphql_plugin/src/request.rs), `select_field` has the field type already. It sets `list_depth` when it creates the `LinkedSelections`. Only `Selections::written` emits the new property. The query text, arguments and merge key stay the same.

```ts
type Link = {
  readonly type: string;
  readonly listDepth: number;
  readonly selections: ReadonlyArray<Selection>;
};

function mapLinks(
  value: unknown,
  listDepth: number,
  writeObject: (object: ResponseObject) => string,
): unknown;

function itemsOf(value: unknown, listDepth: number): Iterable<string>;
```

In [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts), `Selection.link` becomes `Link | null`. A scalar field still has `link: null`, even for a list of scalars. The two functions replace `[value].flat()`, the filter and `Array.isArray(value)`.

- `write` calls `mapLinks` on the selected response value. At `null` the result is `null`. At positive depth the function maps the list at depth minus one. At zero the callback writes the selected fields of the object and returns its ID. Only then does `write` store the result in the link cell.
- In `visitCellsWithoutValue`, `itemsOf` walks the value of a successful link in the store. It skips `null`, iterates each list at positive depth and yields each ID at zero. Both `clearError` and `writeError` reach the same cells as before. An empty list reaches none.

## Why

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L284-L322) descends through nested lists, preserves nulls and accumulates each index. It calls `isArray` to decide when to descend. The [plugin rule](../../../crates/graphql_plugin/AGENTS.md) requires the compiler to supply that information. The writer and the store traversal use the remaining depth. The adapter checks nullability separately at each position.

## Checks and Pets

The [objects fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/schema.graphql) already requests `pet: Pet!`, `noPet: Pet`, `pets: [Pet!]!` and `noPets: [Pet!]!`. Its generated request must contain depths `0`, `0`, `1` and `1` respectively. Before the store port, the successful values of the four link cells stay `'1'`, `null`, `['3', '1']` and `[]`. Its page output stays identical to the base of this PR.

The [Pets page tests](../../../demos/pets/test/graphqlPages.test.ts) exercise a failed request for an age through a cached list and a response after cleanup. Regenerating the Pets requests changes the metadata for `pet(id)` and, when present, `potentialBestFriends`. No component or schema changes.
