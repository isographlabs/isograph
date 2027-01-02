# The type of a field can be a GraphQL enum

This PR lets a selection read a GraphQL enum as a typed variant. [Arguments](../../past/graphql-plugin/pr-graphql-enum-arguments.md) have enums already, so the iso enum exists, and this PR adds the conversion from the response. Two decisions are open. One is about [values that are no valid names of variants](#values-that-are-no-valid-names-of-variants), and the other one is about [an unknown value in a response](#an-unknown-value-in-a-response).

```graphql
enum Species { CAT DOG }
type Query { bestMatches(species: [Species!]): [Species]! }
```

```ts
const load = iso(`fn() => Cell* Async* Result* {
  bestMatches(Option.Some([Species.DOG]))
}`);
```

The target is `Cell<Async<Result<Array<Option<Species>>>>>`. The store keeps `['DOG', null]` from the response. The reader's cell contains this value after success.

```ts
const ready = {
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: {
      bestMatches: [
        { kind: 'Option.Some', value: { kind: 'Species.DOG', value: null } },
        { kind: 'Option.None', value: null },
      ],
    },
  },
};
```

## The conversion

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs#L607-L626) gives a component a string. Here the value is the iso enum, because the compiler checks a `match` on its variants.

[Plugin::field](../../../crates/graphql_plugin/src/lib.rs) returns one output file for the enum of a field, as it returns the input file for an enum in an argument. The file of the field imports the conversion.

```ts
// entities/Species/output.ts
export function Species$variant(value: unknown): Species | undefined {
  switch (value) {
    case 'CAT': return { kind: 'Species.CAT', value: null } as Species;
    case 'DOG': return { kind: 'Species.DOG', value: null } as Species;
    default: return undefined;
  }
}

export const Species$output: Convert<Species> = (value) => Species$variant(value)!;
```

The field uses `readField(graphqlField, outputList(outputOption(Species$output)))`. An enum has no link, and the query asks for no fields beneath it.

## Values that are no valid names of variants

An iso variant starts with an uppercase letter, so an enum with a value such as `created_asc` does not exist in iso. [Q124](../graphql-plugin-status.md#q124-what-happens-to-an-enum-value-that-is-not-a-valid-name-in-iso-such-as-created_asc) asks whether the plugin maps such a value to a variant under [the rules for names](../graphql-plugin.md#names). The answer holds for arguments and for fields.

## An unknown value in a response

The proposal rejects the request before the first store write if any present enum value fails the generated lookup. This keeps the output type closed. The owner has yet to approve this failure policy.

[validateGraphqlResponse](../../../crates/graphql_plugin/src/validateGraphqlResponse.ts) already checks the nulls of a response before the first write. For this field the generated selection also carries `variant: Species$variant`, with the type `(value: unknown) => Species | undefined`, and the same function calls it for each enum item that is not null. [Unions](./pr-graphql-unions.md#from-the-response-to-a-variant) need the same kind of check for `__typename`. Only the request records the failure. Absent fields stay `Async.Pending`, and a disposed request writes nothing. Only checked values reach the output conversion.

## Pets and verification

[PetCard](../../../demos/pets/src/PetCard.tsx) selects `species` alongside `name`. The field declares `Cell<Async<Result<Species>>>`. The card reads `species.kind` and shows Dog for Makayla and Cat for Mimi. [The app test](../../../demos/pets/test/app.test.ts) checks the labels in the existing request. The [reference](../../../docs-website/docs/plugins/graphql-reference.md) shows the value of such a field.

A compile and run fixture exercises the query above. It replaces the enum cases in [graphql-unsupported-types](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types). A value beginning with a lowercase letter exercises Q124 after the decision. For the proposed failure policy a controlled fetch returns an unknown value at the end of a list alongside a changed field. The test checks that the previous value survives and an absent field stays pending while the request records failure. A real schema executor would reject the unknown value before the response reaches the plugin.
