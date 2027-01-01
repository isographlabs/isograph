# A GraphQL union is an iso enum with an object in each variant

This PR lets a page select fields of the members of a union in one query. It uses [object identity](./pr-graphql-object-identity.md) for each member and [lists of objects](./pr-graphql-object-lists.md) for each list around the union.

## What a page reads

The [Pets schema](../../../demos/pets/schema.graphql) has `union SearchResult = Pet | Clinic`. The plugin supplies these declarations.

```iso
enum SearchResult { Clinic(Clinic), Pet(Pet) }
field Root.search(text: String, limit: Option<Number>) to Cell<Async<Result<Array<SearchResult>>>>
```

```ts
const load = iso(`
  fn(text: String) => Cell* Async* Result* {
    search(text, Option.Some(2)) {
      when Clinic { address { city } }
      when Pet { name }
    }
  }
`);
```

The [server](../../../demos/pets/server/schema.ts#L96-L109) matches `"a"` against Makayla and The Brave Patient. For a call with that text, the cell goes from `Async.Pending` to `Async.Ready` with this value inside `Result.Ok`.

```ts
const page = {
  search: [
    { Clinic: null, Pet: { name: 'Makayla' } },
    { Clinic: { address: { city: 'Testville' } }, Pet: null },
  ],
};
```

Only the active arm constructs fields. An exhaustive `match` instead gives each item its qualified `kind` and the selected object in `value`. With no braces the reader gets the enum itself. A nullable union or item adds `Option` at the nullable position. No layer removes `SearchResult`.

## From the schema to the query

```rust
#[memo]
fn possible_types<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<BTreeSet<EntityName>>;

struct LinkedSelections {
    object: EntityName,
    list_depth: usize,
    target: Target,
}

enum Target {
    Concrete(Concrete),
    Abstract(BTreeMap<EntityName, Concrete>),
}

struct Concrete {
    identity: Identity,
    selections: Selections,
}
```

[The schema reader](../../../crates/graphql_plugin/src/graphql_schema.rs) adds `TypeKind::Union` and gathers the members of one union from its definition and extensions. `None` means the schema supplies no such union. Both the enum and the generated mapping need every member, including the ones with no selected fields. [The plugin](../../../crates/graphql_plugin/src/lib.rs) lists the union in `entity_names`, supplies its description and definition location and returns `EntityBody::Enum` with no type parameters, `EnumDirectiveSet::None` and a `Variant` with the corresponding object type as payload for each member. The variant and object use the same iso name. The query uses the schema name. For a schema name that cannot be an iso variant, the [naming decision](./pr-graphql-enums.md) also applies here.

[RequestBuilder::select](../../../crates/graphql_plugin/src/request.rs) follows a `VariantStep` into a fragment only when the step's entity is the union of the current link. It follows the variants of the surrounding `Async`, `Result` and `Option` on the same link. For example, `Result.Ok` cannot select a union member called `Ok`. Within each fragment the builder merges the fields of all readers by field and arguments, including nested selections. A nested `fn` still has its own plan.

```graphql
query ($v0: String!, $v1: Int) {
  search__v0__v1: search(text: $v0, limit: $v1) {
    __typename
    ... on Clinic { Clinic__id: id Clinic__address: address { city } }
    ... on Pet { Pet__id: id Pet__name: name }
  }
}
```

The query asks for `__typename` once and for the ID of every member that needs one, even with no arm. A member without an ID or selected fields needs no fragment in the query. The compiler assigns distinct response keys across fragments, including IDs and fields with arguments. It uses each key in both the query and the generated selections. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/graphql_network_protocol/src/query_text.rs#L86-L128) aliases by arguments. Two arms can also have different return types for the same field, such as `String` and `String!`, which need distinct keys for the query to validate.

## From the response to a variant

```ts
declare const typeNameBrand: unique symbol;
type TypeName = string & { readonly [typeNameBrand]: true };
type StoreLink = { readonly __typename: TypeName; readonly __link: DataId };
type Concrete = {
  readonly type: TypeName;
  readonly selections: ReadonlyArray<Selection>;
} & (
  | { readonly identity: 'Id'; readonly responseKey: Selection['responseKey'] }
  | { readonly identity: 'Path' | 'Query' }
);
type Link = { readonly listDepth: number } & (
  | { readonly kind: 'Concrete'; readonly object: Concrete }
  | { readonly kind: 'Abstract'; readonly fragments: ReadonlyArray<Concrete> }
);

function mapLinks(
  value: unknown,
  listDepth: number,
  writeObject: (object: ResponseObject, indexes: ReadonlyArray<number>) => DataId | StoreLink,
): unknown;

function itemsOf(value: unknown, listDepth: number): Iterable<DataId | StoreLink>;
```

The generated fragments include every possible type. [The request](../../../crates/graphql_plugin/src/fetch.ts) follows the generated list depth and looks up each non-null object's `__typename` in those fragments. The `Id` instruction reads the generated response key of the ID selection. `Path` uses the parent, field, arguments and every list index. `Query` uses the query object's fixed identity.

For `{ __typename: 'Pet', Pet__id: 'pet-1', Pet__name: 'Makayla' }`, the writer fills the cell for `Pet`, `pet-1`, `name`, `{}` before writing `{ __typename: 'Pet', __link: 'pet-1' }` in the search list. As [upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/cache.ts#L345-L365) does, the writer visits only the matching fragment. Concrete links still store an ID. The generated output conversion for the union maps the stored type to the qualified variant and applies the concrete object's conversion to the ID. The result is `{ kind: 'SearchResult.Pet', value: { id: 'pet-1' } }`. A member without an ID gets its opaque record. Each generated field imports the conversion it uses inside `outputList` and `outputOption`.

A missing or unknown `__typename` fails the request. The closed enum has no value for that object. The response check runs before the first write, through the generated selections and active fragments, in the promise step that checks `errors`. A failure preserves earlier successful cells and turns reachable pending cells into `Result.Err`. On failure and retry, `visitCellsWithoutValue` follows the stored type and ID through the matching fragment. The cleanup guard and uncaught exceptions of readers during writes stay as in [the request tests](../../../demos/pets/test/graphqlRequest.test.ts).

## Checks and Pets

The Pets search displays the pet name or the city of the clinic. [The app test](../../../demos/pets/test/app.test.ts) checks the two results and one request. The [compile fixtures](../../../crates/isograph_cli/tests/fixtures/compile) exercise an extension, different nullability of the same field in two fragments, a member without a selected arm, a nested list with nulls and an object without an ID, and the same ID on two different types. The [unsupported types fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types/src/page.ts) loses its three `Animal` errors. A request test puts an unknown type after a valid item and checks that no part of the response was written. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md) describes the enum and failure behavior.
