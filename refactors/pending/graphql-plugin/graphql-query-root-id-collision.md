# GraphQL query-root ID collision

The GraphQL record-store adapter reads the query root's `version` for a nested `Query` object when the server gives that object the ID `"__ROOT"`.

## Reproduction

The [`graphql-query-type-with-id` fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-with-id) defines a `Query` object that can return another `Query` through its `query` field.

```graphql
type Query {
  id: ID!
  version: Int!
  query: Query!
}
```

Replacing the fixture's `server.ts` with the following file gives the query root version 1 and the nested object version 2.

```ts
const nested = { id: '__ROOT', version: 2 };

export const rootValue = {
  id: 'root-object',
  version: 1,
  query: { ...nested, query: nested },
};

export const args = { 'fn() => Page': [] };
```

From the repository root, `pnpm --dir demos/pets test graphqlFixtures -t graphql-query-type-with-id` runs the existing top-level `fn` and shows the changed response and page in the fixture diff. The generated request selects the root's `version` last.

```graphql
{
  id
  query {
    id
    query { id version }
    version
  }
  version
}
```

## Read results

The server returns `[1, 2, 2]` for `version`, `query.version` and `query.query.version`, in that order. Changing the nested ID to `"nested"` gives the same three values on the wire.

- On `i2` at `9f10ee02a9`, the generated readers return `[1, 2, 2]` with either ID. The store uses `null` as the query-root ID and keeps the server's string ID for the nested object. [Cell key](https://github.com/isographlabs/isograph/blob/9f10ee02a99d32f31d49eb2ca8e2a39503ba40dc/crates/graphql_plugin/src/store.ts#L68-L77) and [response writes](https://github.com/isographlabs/isograph/blob/9f10ee02a99d32f31d49eb2ca8e2a39503ba40dc/crates/graphql_plugin/src/fetch.ts#L98-L121)
- In the adapter at `699c1e1552`, the generated readers return `[1, 1, 1]` for `"__ROOT"` and `[1, 2, 2]` for `"nested"`. The adapter maps the query root to `(Query, "__ROOT")` and maps each nested object to its type and server ID. When both identify the same record, the last `version` in the request writes `1` to the field that all three readers read. [Query-root link](https://github.com/isographlabs/isograph/blob/699c1e1552e7d7c6ee9c80209cda73840fd23089/crates/graphql_plugin/src/store.ts#L32-L34) and [nested object link](https://github.com/isographlabs/isograph/blob/699c1e1552e7d7c6ee9c80209cda73840fd23089/crates/graphql_plugin/src/normalizeGraphQLResponse.ts#L49-L58)
- On `main` at `90af7d793e`, `normalizeData` followed by `readButDoNotEvaluate` returns `[1, 1, 1]` with either ID for the same response and selection order. The normalizer returns `ROOT_ID` for every object of type `Query` before consulting the object's `id`. [Record ID selection](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L590-L602)
