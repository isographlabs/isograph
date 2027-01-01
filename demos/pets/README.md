# Pets demo

A React app that gets its data from a GraphQL server with the [plugin `graphql`](../../docs-website/docs/plugins/graphql.md) of Isograph. The home page shows the pets of the viewer, the youngest cats, the news and the favorite pet, and each pet has a page. The favorite pet is a field of the app, [`Root.favoritePet`](./src/favoritePet.ts), so its card has a query of its own. The buttons on the page of a pet and in the news send a second query.

`pnpm watch` in the root of the repository builds everything and starts the app at <http://localhost:5200> and the server. To start them without it, build the compiler and the Babel plugin as in [the quickstart](../../docs-website/docs/quickstart.md), and run each of these commands in this folder in its own terminal:

```sh
pnpm server
pnpm dev
```

After a change of an `iso` literal or of `schema.graphql`, `pnpm iso compile` writes the files in `src/__isograph` again. `pnpm iso start` starts a daemon that does this after each change.

## The server

The server serves [`schema.graphql`](./schema.graphql) with data in memory. A restart undoes all mutations.

It runs at <http://localhost:4100/graphql> and waits 300 milliseconds before each response. Restart it after a change to `schema.graphql`.

The same address in a browser is a page for queries, which loads its script from unpkg.com. For example, this query asks for the first two dogs, their owners and all pets of these owners:

```graphql
{
  pets(first: 2, filter: { species: [DOG] }) {
    edges {
      node {
        name
        owners {
          id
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
curl http://localhost:4100/graphql --json '{"query":"{ pets(first: 2, filter: { species: [DOG] }) { edges { node { name owners { id pets { name } } } } pageInfo { hasNextPage endCursor } } }"}'
```
