# A GraphQL enum can be an argument

This is built, as [PR 2576](https://github.com/isographlabs/isograph/pull/2576).

An enum of the schema is an iso enum with the same name, and a literal can select a field that has the enum, or lists of it, as an argument. [A field whose type is an enum](../../pending/graphql-plugin/pr-graphql-enums.md) is not built.

```graphql
enum Species { CAT }
extend enum Species { DOG }

type Query {
  speciesList(value: [Species]!): String!
}
```

```ts
export const Page = iso(`
  field Root.Page(list: Array<Option<Species>>) => {
    literal: speciesList([Option.Some(Species.DOG), Option.None])
    parameter: speciesList(list)
  }
`)(({ data }) => data);
```

The plugin writes a known value into the query, and it sends the value of a parameter as a variable.

```graphql
query ($v0: [Species]!) {
  speciesList__v0: speciesList(value: $v0)
  speciesList____value___a__5bDOG_2c_20null_5d: speciesList(value: [DOG, null])
}
```

If the app passes the same list for `list`, the variables are `{ v0: ['DOG', null] }`, and both selections read the field `speciesList:value=["DOG",null]` of the store.

## The definition

Each value of the enum, also one from `extend enum`, is a variant without a payload. The enum and its variants have the descriptions of the schema.

An enum with a value that is not a valid name of a variant, such as `created_asc`, does not exist in iso. A selection of a field with such an argument keeps the error `… which the GraphQL plugin does not support yet.`

```rust
#[memo]
fn is_supported_enum(db, client, config, name: EntityName) -> bool;
```

## The conversion of a variable

Each enum that an argument of a selected field reaches has a generated file. The files of the fields and the requests that use the enum import it.

```ts
// entities/Species/input.ts
const values = {
  'Species.CAT': 'CAT',
  'Species.DOG': 'DOG',
};
export const Species$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').Species).kind];
```

`Plugin::field` returns this file, and `Plugin::entity` returns no file for an enum. A schema with many enums therefore adds no files for those that no selection needs.

## Verification

The fixture [graphql-enum-arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-enum-arguments) runs against a server with literals, parameters, null items, omitted arguments and a default value. In [graphql-unsupported-arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments), `enum Order { NAME, created_asc }` gives the error.
