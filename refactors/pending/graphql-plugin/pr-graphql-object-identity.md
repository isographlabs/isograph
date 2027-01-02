# GraphQL objects without an ID

This PR lets a page select fields on an object without `id: ID!`. The store identifies the object by the path from its parent. This PR uses the [generated list depth](../../past/graphql-plugin/pr-graphql-list-depth.md) for positions and [the declared list](../../past/async-enum/pr-graphql-list-fields-declare-their-list.md) for selections on list items. The [decisions below](#decisions-before-implementation) affect the types an author receives.

## Pets

The [schema](../../../demos/pets/schema.graphql) has `Pet.stats: PetStats` and `PetStats.cuteness: Int!`. The plugin currently leaves out `PetStats`. The proposal gives `Pet.stats` the type `Cell<Async<Result<Option<PetStats>>>>` and `PetStats.cuteness` the type `Cell<Async<Result<Number>>>`.

```ts
const load = iso(`
  fn(id: String) => Cell* Async* Result* {
    match pet(id) {
      None => {}
      Some => {
        match stats {
          None => {}
          Some => { cuteness }
        }
      }
    }
  }
`);
```

For `pet-1`, one request asks for `pet(id: $v0) { id stats { cuteness } }` under the response key for that argument. The plugin writes `50` to `cuteness` on the `PetStats` record and a link to that record in `Pet.stats`. The reader gets `{ cuteness: 50 }` inside the two `Some` arms. For `pet-5`, the pet exists and only `stats` gives `None`.

## Which objects the plugin defines

In [lib.rs](../../../crates/graphql_plugin/src/lib.rs), `entity_names` includes objects without IDs. For one name, `entity`, `object_of_entity` and `linked_object` ask [graphql_schema.rs](../../../crates/graphql_plugin/src/graphql_schema.rs) whether the schema defines an object. They use the same `type_kind(db, client, config, name)` lookup as [enums](./pr-graphql-enums.md), adding the object case when first needed. A missing definition stays missing. A field extension can provide the ID.

- For an object with a usable ID, `entity` returns the existing `EntityBody::Struct`. The member `id` is a string. [outputRecord](../../../crates/graphql_plugin/src/outputRecord.ts) still gives the reader `{ id }`.
- For an object without one, `entity` returns `EntityBody::Opaque` with the export `DataId` from [store.ts](../../../crates/graphql_plugin/src/store.ts). The type and field descriptions and definition locations come from the schema. `schema_field` excludes `id` only where it is a struct member. An `id: ID` or `id: String!` therefore has a cell like any other field.

```ts
declare const dataIdBrand: unique symbol;
export type DataId = string & { readonly [dataIdBrand]: true };
```

```ts
export const Pet$stats = readField(
  'Pet',
  'stats',
  outputOption((value) => value as import('../../../../../types').PetStats),
);
```

The value of `PetStats` without braces and the `self` of a field on it are the generated ID. [cellOf](../../../crates/graphql_plugin/src/cellOf.ts) already accepts a string. A generated ID cannot serve as a server ID in a `node` request.

## How the request identifies each object

[request.rs](../../../crates/graphql_plugin/src/request.rs) records how to obtain the ID of each linked object. The same choice determines the query text and the `identity` property of the [generated link](../../past/graphql-plugin/pr-graphql-list-depth.md#what).

```rust
enum Identity { Id, Path, Query }

fn output_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Code;

struct LinkedSelections {
    object: EntityName,
    identity: Identity,
    list_depth: usize,
    selections: Selections,
}
```

```ts
type Link = {
  readonly type: string;
  readonly identity: 'Id' | 'Path' | 'Query';
  readonly listDepth: number;
  readonly selections: ReadonlyArray<Selection>;
};

function mapLinks(
  value: unknown,
  listDepth: number,
  writeObject: (object: ResponseObject, indexes: ReadonlyArray<number>) => StoreLink,
): unknown;
```

`output_conversion` and `select_field` use the same facts from `has_id` and `query_type`. Only `Id` adds `id` automatically. For `Path` and `Query`, an empty selection requests `__typename` so the server can return an object. The plugin needs only the presence of that object. [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts) follows the generated instruction at each non-null leaf.

- `Id` reads the requested ID. If the response omits the key, the adapter leaves the link unwritten. A reader with no previous value gets `Async.Pending`. An explicit null for `ID!` fails the request. Only objects with the `Path` instruction get a positional identity.
- `Path` uses the parent type, parent store ID, schema field, arguments and zero-based list indexes from outermost to innermost. `mapLinks` starts with no indexes for each field and retains original positions across nulls. The field arguments are the same resolved values used to compute the field key. Aliases and variable numbers never enter the ID. The parent ID already distinguishes earlier links in the path.
- `Query` identifies the schema query type without an ID. The adapter supplies a link with the configured query type and the ID `__ROOT`. A null response writes null. A missing key stays missing.

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L575-L617) uses the parent type and ID, field name, each position and the field’s argument suffix. The generated instruction handles renamed query types and prevents reading an ordinary field called `id` as identity.

## Decisions before implementation

- [The proposed opaque type](../graphql-plugin-status.md#object-types-without-an-id-2469) carries the key that a field needs as `self`. An empty struct has no such key. The owner needs to settle the author-visible representation.
- The proposal preserves the real ID and existing `node` requests of [a query type with an ID](../../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-with-node/run.expected). Making every query object a singleton would also change the [nested query fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-with-id/run.expected). The owner needs to decide whether to change those existing cases.
- [A schema query type called `Root`](../../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-named-root/schema.graphql) currently works. Publishing that entity would conflict with the built-in `Root`. The owner needs to resolve the conflict before the plugin publishes that name.
- [has_id](../../../crates/graphql_plugin/src/graphql_schema.rs) checks the return type alone. A field `id(locale: String!): ID!` requires an argument and cannot be selected as a bare ID. The owner needs to decide whether an ID with only optional arguments supplies identity or stays an ordinary field too.

## Verification

[PetDetails](../../../demos/pets/src/PetDetails.tsx) adds `match *await stats { None => {} Some => { *await cuteness } }`. The [app test](../../../demos/pets/test/app.test.ts) checks Makayla's value and that the details request has no `id` under `stats`. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#id) describes the value of `self` and the lifetime of a positional ID.

- [graphql-unsupported-ids](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-ids) becomes a successful compile and run fixture. An empty selection on `WithoutId` requests `__typename`. Two ordinary `id` fields with the same value keep separate cells. [graphql-unsupported-types](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types) loses the errors for `stats`, `statsOrNull`, `statsList` and `query`.
- Two pages that reach the same pet through different aliases share the cell for its cuteness. Another pet gets its own cell. Clearing `stats` releases the old selections. A response after cleanup writes nothing.
- A fixture for `walks(year: Int!): [Walk!]!` with no ID on `Walk` checks different years and positions. With [nested lists](../../past/graphql-plugin/pr-graphql-object-lists.md), positions `[0, 1]` and `[1, 0]` must differ. A later response at the same position reuses that position's cells. If a different item replaces the first and the request omits a field, the old field can persist. A path alone cannot identify that replacement.
