# Option.None omits a GraphQL argument

This is built, as PRs [2545](https://github.com/isographlabs/isograph/pull/2545) and [2570](https://github.com/isographlabs/isograph/pull/2570).

`Option.None` leaves a nullable argument out of the request, so the server applies the default of the argument.

```graphql
type Query { intOrNull(value: Int = 10): String! }
```

```ts
export const Ints = iso(`
  field Root.Ints(number: Option<Number>) => {
    literal: intOrNull(Option.None)
    parameter: intOrNull(number)
  }
`)(({ data }) => data);
```

```graphql
query ($v0: Int) {
  intOrNull
  intOrNull__v0: intOrNull(value: $v0)
}
```

- A literal `Option.None` leaves the argument out of the query.
- If the app passes `Option.None` for `number`, the query still contains the variable, and the variables are `{}`.

The server returns `"10"` for both, and both read the field `intOrNull` of the store.

A selection still passes every argument in the order of the schema. An argument without null in its type needs a value, also if it has a default, as in `skip: Int! = 0`. An argument cannot be an explicit null.

## Conversion

The compiler generates one conversion for each variable, because iso has tagged options. [Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/makeNetworkRequest.ts#L212-L217) passes the variables of the app on as they are.

- [inputOption](../../../crates/graphql_plugin/src/inputOption.ts) returns `undefined` for `Option.None` and converts the payload of `Option.Some`.
- [inputList](../../../crates/graphql_plugin/src/inputList.ts) keeps the position of an item that is `Option.None` as null, at any depth. A list of the type `[[Int]]` can become `[null, [null]]`.
- [inputObject](./pr-graphql-input-objects.md#the-conversion-of-a-variable) leaves a member out.
- [sendRequest](../../../crates/graphql_plugin/src/fetch.ts) writes `v0` into the variables only if its value is not `undefined`.

## Pets and verification

[PetDetails](../../../demos/pets/src/PetDetails.tsx) shows the number of check-ins with `checkIns(Option.None, 0)`, and the query contains `checkIns(skip: 0)`. [The app test](../../../demos/pets/test/app.test.ts) checks the query.

The fixtures [graphql-argument-literals](../../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-literals) and [graphql-argument-parameters](../../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-parameters) run the two selections of `intOrNull` above, and also pass null items, zero, false and the empty string.
