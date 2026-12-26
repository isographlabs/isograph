# Pets demo

A GraphQL server for the demo of the GraphQL plugin. It serves [`schema.graphql`](./schema.graphql) with data in memory. A restart undoes all mutations. There is no frontend yet.

Start the server in this folder:

```sh
pnpm install
pnpm dev
```

It runs at <http://localhost:4100/graphql> and waits 300 milliseconds before each response. Restart it after a change to `schema.graphql`.

The same address in a browser is a page for queries, which loads its script from unpkg.com. For example, this query asks for the first two dogs, their owners and all pets of these owners:

```graphql
{
  pets(first: 2, filter: { species: [DOG] }) {
    edges {
      node {
        name
        owners {
          name
          pets {
            name
          }
        }
      }
    }
    pageInfo {
      hasNextPage
      endCursor
    }
  }
}
```

The same query without a browser:

```sh
curl http://localhost:4100/graphql --json '{"query":"{ pets(first: 2, filter: { species: [DOG] }) { edges { node { name owners { name pets { name } } } } pageInfo { hasNextPage endCursor } } }"}'
```
