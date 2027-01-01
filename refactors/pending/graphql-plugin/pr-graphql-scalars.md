# The project declares the type of a custom GraphQL scalar

This PR lets an app pass and read a scalar in the JSON representation chosen by its server. [Q120 and Q121](../graphql-plugin-status.md#q120-does-a-project-have-to-declare-a-custom-scalar-that-it-does-not-use) need answers before implementation. The example uses an opaque entity and works under either answer to each question.

```graphql
scalar DateTime
type Query { nextVisit(after: DateTime!): DateTime }
```

```ts
export const DateTime = iso(`entity DateTime`)<string>();
const load = iso(`fn(after: DateTime) => nextVisit(after)`);
```

The parameter of `Root.nextVisit` has type `DateTime`. Its target is `Cell<Async<Result<Option<DateTime>>>>`. With `'2026-03-14T07:00:00.000Z'` as the argument, the request declares `$v0: DateTime!` and sends that string unchanged. The server returns `'2026-03-14T14:30:00.000Z'`. The reader receives the string in `Option.Some` inside `Result.Ok` and `Async.Ready`. A null response yields `Option.None`.

## What the compiler generates

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs#L536-L557) initially assigns an unknown JavaScript type to a schema scalar. In iso the parameter and the target refer to the same declared entity. The plugin does not supply a second definition of `DateTime`.

- The [schema](../../../crates/graphql_plugin/src/graphql_schema.rs) memo `type_kind(db, client, config, name)` returns `Some(TypeKind::CustomScalar)` for a declared custom scalar. The five built-in scalars keep their existing mappings, even when the schema declares them. An unknown type stays unknown. The [enum PR](./pr-graphql-enums.md) and this PR can land in either order. The first adds the memo and the next extends it. The [rules for names](../graphql-plugin.md#names) apply to a scalar like `Number` that would otherwise resolve to a built-in entity.
- In [lib.rs](../../../crates/graphql_plugin/src/lib.rs), `signature` uses the scalar's iso name with no type arguments at the named type of an argument or a result. The existing recursion adds `Array` and `Option` at their own levels. The request uses the GraphQL name. The field has no link or nested GraphQL selections.
- The [request](../../../crates/graphql_plugin/src/request.rs) uses `(value) => value` as its `ConvertInput` at the scalar. The generated field file imports only the output functions it uses. Its conversion has type `Convert<Option<DateTime>>` in this example.

```ts
import type { DateTime } from '../../../../../types';
import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const Root$nextVisit = readField(
  'Query',
  'nextVisit',
  outputOption((value) => value as DateTime),
);
```

## Decisions before implementation

- Q120 determines when an absent declaration is an error. [Core](../../../crates/isograph_compiler/src/plugin.rs#L1503-L1624) already checks the targets, arguments and members of every definition the plugin lists. Publishing the example without the declaration would therefore produce ``Entity `DateTime` is not defined.`` within the error at the plugin in the config, even with no selection. A scalar that occurs in no listed definition escapes this check. Requiring every declaration would also cover that case. Requiring only used declarations would instead require excluding fields and input objects with unresolved scalars from the published definitions and reporting the missing type on use. [The plugin contract](../../../docs-website/docs/plugins/plugin-api.md#functions-that-read-the-project) forbids looking up project types in `entity` and `entity_names`. The used-only policy needs a design for that dependency before exposing such input objects.
- Q121 determines which declarations are allowed. An opaque entity gets its value from a parameter and can represent a JSON object whose keys the plugin cannot sort. An iso struct permits a literal such as `Location { lat: 47, lng: 8 }`. Supporting structs would need a separate PR for member types and the conversion of structured values in both directions. The schema supplies no member types for a scalar. Any change to the plugin API needs its own signatures and updates to [the guide](../../../docs-website/docs/plugins/writing-a-plugin.md) and [the reference](../../../docs-website/docs/plugins/plugin-api.md).

## Pets and verification

[Pets](../../../demos/pets/schema.graphql) declares `DateTime` for `CheckIn.time`. [PetDetails](../../../demos/pets/src/PetDetails.tsx) shows the times in `checkIns(Option.Some(3), 0) { time }` once [the list reader](../async-enum/pr-graphql-list-fields-declare-their-list.md) can read the items. Makayla's newest check-in is at `2026-03-14T21:00:00.000Z`. The first PR with both capabilities adds that selection. The scalar conversion itself needs no object list.

A compile and run fixture uses the query above, checks the scalar variable type and the reader value, and covers a nullable list of scalar values. The [unsupported types](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types) and [unsupported arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments) cases exercise the agreed missing-declaration policy for `Time`. A schema with an unused scalar distinguishes the two Q120 outcomes. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md) states the declaration rule and which JSON values the app supplies.
