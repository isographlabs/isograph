# The generated request gives the list depth of each link

This is built, as commits [7a2e3aa675](https://github.com/isographlabs/isograph/commit/7a2e3aa675d9c0bab46b0b2987c30f1fab1182b5) and [1029551097](https://github.com/isographlabs/isograph/commit/1029551097).

The GraphQL plugin counts the lists around each object in the schema. The response writer uses that count to reach the objects in a nested list.

## What

In [graphql_schema.rs](../../../crates/graphql_plugin/src/graphql_schema.rs), `list_depth` counts one for each `NonNullType::List` and zero for `NonNullType::Named`. Nullability does not affect the count.

```rust
pub(crate) fn list_depth(type_: &GraphQLType) -> usize;

struct LinkedSelections {
    object: EntityName,
    list_depth: usize,
    selections: Selections,
}
```

[request.rs](../../../crates/graphql_plugin/src/request.rs) sets `list_depth` from the type of the field when it creates the `LinkedSelections`, and writes it into the generated request as `listDepth`. The [descriptor of each field](../../../docs-website/docs/plugins/graphql-reference.md#field-descriptors) has the same property.

```ts
// crates/graphql_plugin/src/graphqlLinkValues.ts
function mapLinks(
  value: unknown,
  listDepth: ListDepth,
  writeObject: (object: ResponseObject) => StoreLink | undefined,
): DataTypeValueLinked;
```

[normalizeGraphQLResponse](../../../crates/graphql_plugin/src/normalizeGraphQLResponse.ts) calls `mapLinks` on the value of each selected link.

- A null stays a null at every depth.
- At a positive depth, `mapLinks` maps the list at the depth minus one.
- At zero, `writeObject` writes the selected fields of the object and returns the link to its record.
- If an object has no `id`, `mapLinks` returns `undefined`, and the store keeps the value that the field had before.

## Why

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L284-L322) descends through nested lists and preserves nulls. It calls `isArray` to decide when to descend. The [plugin rule](../../../crates/graphql_plugin/AGENTS.md) requires the compiler to supply that information.

## Checks

- [graphqlLinkValues.test.ts](../../../demos/pets/test/graphqlLinkValues.test.ts) writes a nested list with a null row, an empty row and a null item.
- In the [objects fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/schema.graphql), the generated request has the depth `0` for `pet: Pet!` and `noPet: Pet`, and `1` for `pets: [Pet!]!` and `noPets: [Pet!]!`.
- In the [page tests](../../../demos/pets/test/graphqlPages.test.ts), a failed request leaves the missing age of a pet in a cached list pending.
