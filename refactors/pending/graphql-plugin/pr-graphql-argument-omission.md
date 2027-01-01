# Option.None omits a GraphQL argument

This PR lets the server apply the default of a nullable argument. It needs no other plugin change.

```graphql
type Query { intOrNull(value: Int = 10): String! }
```

```ts
const load = iso(`fn() => intOrNull(Option.None)`);
```

The parameter has type `Option<Number>`. The request still declares the variable and uses it in the query. The object passed to `graphqlFetch` has no `v0` property.

```ts
graphqlFetch('query ($v0: Int) { intOrNull__v0: intOrNull(value: $v0) }', {});
```

The fixture server returns `"10"`. The reader gets that string inside `Async.Ready` and `Result.Ok`. A selection still passes every argument in schema order. For `skip: Int! = 0`, the parameter remains `Number` and the selection supplies a number. Iso has no way to send an explicit null argument with this mapping.

## Conversion

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/makeNetworkRequest.ts#L212-L217) passes the app's variables directly to the network. Here the compiler generates a conversion from the declared GraphQL type because iso uses tagged options. The [request generator](../../../crates/graphql_plugin/src/request.rs) retains one converter per variable and the original indices.

```ts
type ConvertInput = (value: unknown) => unknown;
declare const inputOption: (convert: ConvertInput) => ConvertInput;
declare const inputList: (convert: ConvertInput) => ConvertInput;
```

- [inputOption](../../../crates/graphql_plugin/src/inputOption.ts) returns `undefined` for `Option.None`. For `Option.Some` it converts the payload.
- [inputList](../../../crates/graphql_plugin/src/inputList.ts) maps each item with `item => convert(item) ?? null`. This keeps the position of a missing item at any depth. For `[[Int]]`, a present list with a missing inner list and a present list containing a missing number becomes `[null, [null]]`.
- [sendRequest](../../../crates/graphql_plugin/src/fetch.ts) converts each variable once and writes the key `v${index}` only when the result differs from `undefined`. A node request still includes `id`. This PR changes only network variables. The [store port](../graphql-plugin-plan.md#graphql-adapter) switches both the writer and the reader to keys computed from the resolved arguments.

## Pets and verification

[PetDetails](../../../demos/pets/src/PetDetails.tsx) shows the number of check-ins with `checkIns(Option.None, 0)`. The [server](../../../demos/pets/server/schema.ts) returns all six for Makayla. The selection needs only the records, as in [graphql-objects-without-braces](../../../crates/isograph_cli/tests/fixtures/compile/graphql-objects-without-braces/src/page.ts). [The app test](../../../demos/pets/test/app.test.ts) checks the variables of the existing details request. The limit is absent, the skip is zero and the ID is `pet-1`.

In [graphql-argument-literals](../../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-literals) and [graphql-argument-parameters](../../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-parameters), `intOrNull` gets the default above. Both echo functions use `JSON.stringify(value) ?? 'omitted'` so an absent argument without a default still produces a non-null string. The expected requests omit absent variables, retain later indices and preserve `[1, null]`, zero, false and the empty string. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#arguments) describes omission and list positions.
