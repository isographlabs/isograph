# GraphQL schema errors and unsaved edits

The [GraphQL plugin](../../../crates/graphql_plugin/src/lib.rs) reads `schema` followed by `schema_extensions` in config order. [An app can already select fields from an extension](../../../crates/isograph_cli/tests/fixtures/compile/graphql-extended-types/src/page.ts). The [schema reader](../../../crates/graphql_plugin/src/graphql_schema.rs) also recognizes `extend schema`, a query type with another name and interfaces added by `extend type`. Each PR that exposes a new kind of type covers its extensions, descriptions and definition locations.

## Schema diagnostics

The [parser](../../../crates/graphql_schema_parser/src/parse_schema.rs) reports one syntax error per failed definition and resumes at another definition. The plugin omits the failed definition. The following PRs check what the plugin needs to construct declarations. Each can use the parsed schema before the plugin supports every type in a query.

- One PR checks the query root across all configured files. Without an explicit query root, the plugin looks for `Query`. If neither exists, the proposed message at the start of the schema is `The schema has no query type.` An explicit `schema { query: Catalog }` with no `Catalog` gets the undefined type error below.
- One PR checks type references against the declarations and the five standard scalars. In `type Query { pets: [Pte!]! }`, the error at `Pte` is ``Type `Pte` is not defined.`` A declared type that the plugin cannot expose yet keeps its [error on selection](../../../docs-website/docs/plugins/graphql-reference.md#in-an-iso-literal). A missing iso declaration for a declared GraphQL scalar follows the [scalar plan](./pr-graphql-scalars.md).
- One PR checks the target of each extension. If the schema declares `scalar Tag`, then `extend type Tag { text: String }` gets `Expected an object type, found a scalar.` at `Tag`. A missing target uses the preceding check.
- One PR checks repeated declarations in their own scope before collection into maps. It covers types, fields, arguments, input members and enum values. For example, a second `type Pet` gets ``Type `Pet` is defined more than once.`` at the second `Pet`. The owner needs to decide whether a field in an extension may replace an earlier field. [The existing test](../../../crates/graphql_plugin/src/lib.rs#L681-L701) expects the last field to win. Rejecting that override would break schemas that use it.

Each error on a name belongs to the file containing it. The [plugin API](../../../crates/isograph_compiler/src/plugin.rs#L219-L265) returns locations separately from types and fields. In the [extension fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-extended-types/extensions/pets.graphql), Go to Definition on `owner` should open that token in the extension. Inserting a line above it changes the location alone. The owner still needs to decide whether Go to Definition should also reach parameters and variants. The API has no location for either.

The reported stack overflow on deeply nested list types needs a separate reproduction against the [current parser](../../../crates/graphql_schema_parser/src/type_annotation.rs) and schema reader. A fix belongs at each stage that still overflows. The [list depth](../../past/graphql-plugin/pr-graphql-list-depth.md) concerns generated code for reading objects.

## Conflicting identifiers

The following reports need reproduction on the current compiler before a fix. Each PR starts with the smallest failing fixture.

- A schema argument can share a parameter with the store global. In `type Query { count(graphqlStore: Int!): Int! }`, the request needs an integer and the reader needs the store. The owner can choose between a duplicate parameter error in core and a distinct iso parameter that maps back to `graphqlStore` in the request. The latter lets the app use the field.
- A declaration such as `type GraphQLStore { id: ID! }` competes with a type that [the plugin supplies](../../../crates/graphql_plugin/src/lib.rs#L96-L158). The same applies to `GraphQLFetch`. One PR reports the duplicate at the schema type before either definition can hide the other. [Type namespaces](../graphql-plugin.md#names) remain separate work.
- A core PR checks plugin entity names that differ only in case, such as `Pet` and `PET`, before writing their files. Core [already checks fields](../../../crates/isograph_cli/tests/fixtures/compile/graphql-names-that-differ-only-in-case/compile.expected). Supporting both fields would require an owner decision on distinct iso identifiers. Any mapping must preserve the original field in the request, response lookup and definition location.

## Unsaved schema text

The [compiler](../../../crates/isograph_compiler/src/isograph_database.rs#L90-L116) reads each client's open buffer before the disk file. The [VS Code selector](../../../vscode-extension/src/languageClient.ts#L40-L49) and [Zed manifest](../../../zed-extension/extension.toml) omit GraphQL. Each editor can ship independently of schema validation.

- The VS Code PR covers [activation](../../../vscode-extension/package.json#L18-L25) with a schema open first and document synchronization for `.graphql` files, including extensions.
- The Zed PR verifies the language identifier with the GraphQL extension and registers the Isograph server for that language.

In each editor, changing the description of `Pet.name` in the [Pets schema](../../../demos/pets/schema.graphql) without saving should change hover in [PetCard](../../../demos/pets/src/PetCard.tsx). Removing the colon after `name` should show a syntax error in the buffer. Discarding the edit should restore the saved description and clear the error. A second client should keep its own view throughout.

Keeping `Pet.age` available while `Pet.name` fails to parse would require the parser to recover within a definition. The owner can decide on that change independently of buffer synchronization. The [project routing plan](../multiple-configs.md) covers config discovery and changes. A shared schema outside the project may route to a different daemon. Sending unsaved changes to every project that reads it needs a separate decision.
