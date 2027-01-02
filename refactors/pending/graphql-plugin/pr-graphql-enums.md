# GraphQL enums become iso enums

This PR lets a selection pass a GraphQL enum value and read a typed variant. [Q124](../graphql-plugin-status.md#q124-what-happens-to-an-enum-value-that-is-not-a-valid-name-in-iso-such-as-created_asc) remains open. The owner needs to decide whether the plugin maps values such as `created_asc` under [the naming rules](../graphql-plugin.md#names) now or rejects their use until that mapping exists. A second proposal below concerns a response with an unknown value.

```graphql
enum Species { CAT }
extend enum Species { DOG }
type Query { bestMatches(species: [Species!]): [Species]! }
```

```ts
const load = iso(`fn() => Cell* Async* Result* {
  bestMatches(Option.Some([Species.DOG]))
}`);
```

The parameter is `Option<Array<Species>>`. The target is `Cell<Async<Result<Array<Option<Species>>>>>`. The request declares `$v0: [Species!]` and sends `{ v0: ['DOG'] }`. The store keeps `['DOG', null]` from the response. The reader's cell contains this value after success.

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

## The definition and the conversions

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs#L607-L626) gives a component a string. Here the compiler needs the variants to check iso arguments and selections. [The schema reader](../../../crates/graphql_plugin/src/graphql_schema.rs) combines the definition and the extensions of one enum across the configured files.

```rust
enum TypeKind { Object, Enum }

#[memo]
fn type_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<TypeKind>;
```

The first PR that needs `type_kind` introduces it. Each PR adds only the cases it reads. The object case uses the existing object rules when deciding whether to supply an entity or a link. [The plugin](../../../crates/graphql_plugin/src/lib.rs) includes the enum in `entity_names` and returns its location from `entity_location`. Its `entity` has no type parameters. The body is `EntityBody::Enum(Enum { directive_set: EnumDirectiveSet::None, variants })`. Each entry is a `Variant { payload: None, description }`. The entity and variant descriptions come from the schema. Each variant has exactly one GraphQL value and one iso name. Both conversions use the same correspondence in name order.

The files of `entity` include one input and one output module per enum. The converter for a named type supplies the corresponding import to `Code` alongside its expression. [Request::file](../../../crates/graphql_plugin/src/request.rs) needs the schema context for that choice. Each request or field imports only the directions it uses. Here are the generated exports for `Species`, using the compiler's `Species` and the existing `ConvertInput` and `Convert` types.

```ts
// entities/Species/input.ts
export const Species$input: ConvertInput = (value) =>
  ({ 'Species.CAT': 'CAT', 'Species.DOG': 'DOG' })[(value as Species).kind];
```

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

The generated request uses `inputOption(inputList(Species$input))`. The field uses `readField('Query', 'bestMatches', outputList(outputOption(Species$output)))`. Neither a list nor a nullable wrapper changes the named conversion. An enum has no link. The GraphQL operation never asks for fields beneath it.

## Proposal for an unknown response value

The proposal rejects the request before the first store write if any present enum value fails the generated lookup. This keeps the output type closed. The owner has yet to approve this failure policy.

The first PR for enums or [unions](./pr-graphql-unions.md#from-the-response-to-a-variant) supplies the shared check in the first response handler of [sendRequest](../../../crates/graphql_plugin/src/fetch.ts). For this field the generated selection carries `{ listDepth: 1, variant: Species$variant }` in addition to `link: null`. The lookup has type `(value: unknown) => Species | undefined`. The check follows only selected keys, skips nullable nulls and checks each enum item. Checking enum values below objects uses the [generated list depth](../../past/graphql-plugin/pr-graphql-list-depth.md). The check follows active fragments when unions are available. A missing variant takes the existing request failure path. Only the request records failure. Absent fields stay `Async.Pending`, and a disposed request writes nothing. Only checked values reach the output converter. An exception in a field or in the success callback that writes cells would bypass that failure path.

## Pets and verification

[PetCard](../../../demos/pets/src/PetCard.tsx) selects `species` alongside `name`. The field declares `Cell<Async<Result<Species>>>`. The card reads `species.kind` and shows Dog for Makayla and Cat for Mimi. This needs no list of objects. [The app test](../../../demos/pets/test/app.test.ts) checks the labels in the existing request. The [reference](../../../docs-website/docs/plugins/graphql-reference.md) shows the two representations.

A compile and run fixture exercises the extended enum above. It replaces the enum cases in the [unsupported types](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types) and [unsupported arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments) fixtures. A value beginning with a lowercase letter exercises Q124 after the decision. For the proposed failure policy a controlled fetch returns an unknown value at the end of a list alongside a changed field. The test checks that the previous value survives and an absent field stays pending while the request records failure. A real schema executor would reject the unknown value before the response reaches the plugin.
