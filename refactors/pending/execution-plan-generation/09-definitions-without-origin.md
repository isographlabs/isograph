# Step 9: the core does not know where a definition comes from

The user's rule, 2026-12-10: the network protocol defines entities and selectables, and so do `iso` literals. Once defined they are the same thing. The core does not treat an entity or selectable from the protocol as a different kind from one a literal declares. A network protocol does not imply that selections are merged into one request per entrypoint and fetched; that is one strategy, and the core does not assume it. Validation has no rule that forbids a construct ("cannot fetch `Query`", "needs a selection set"). It reports a name that does not exist or is defined twice, and text that cannot be read.

The rule is written in "Where entities and selectables come from" in `docs-website/docs/design-docs/mental-model.md`. No doc comment, error message or name that this step writes describes a definition by where it comes from.

This step reworks the open stack. It is four changes, each its own PR, in the order of "The stack".

Upstream: the core builds the merged selection set (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`), the protocol trait has `generate_query_text` and `wrap_merged_selection_map` (`../isograph/crates/isograph_schema/src/network_protocol.rs:37` and `:46`), and items carry `associated_data: DefinitionLocation<server data, client data>` (`../isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:54`). Deviation, by the user's rule above: i2's core has no merged selection, no query text and no fetch plan, and a definition carries no trace of where it comes from, because after this step nothing in the core reads one.

## The stack

Bottom to top, each one commit. PR numbers are kept where a PR exists; `gh stack` cannot insert below, so stack 1045 is unstacked and relinked in this order.

1. PR 1046, `epg/08-no-selection-directives`, rebased onto `i2` as the first PR. Its changes to `crates/isograph_compiler/src/execution_plan.rs` move into PR 1039 (the file does not exist below it). Nothing else in it changes.
2. PR 1038, `epg/03-source-entity-validation`, rewritten: section "Validation".
3. PR 1047, `epg/09-delete-query-generation`: section "Query generation".
4. PR 1048, `epg/09-definitions-without-origin`: sections "Schema file errors" and "Definitions", in one commit. The lookup error can be removed only in the commit in which the schema file reports what the lookup error reported.
5. PR 1039, `epg/04-execution-plan-model`, rewritten: section "Execution plan".
6. PR 1040, `epg/05-typescript-artifacts`, rewritten: section "Artifacts".
7. PR 1041, `epg/06-construction-demo`, rebased. The demo's generated files are regenerated; the expected diff is empty.
8. PR 1042, `epg/07-retire-pet-demo`, rebased. A pet demo file that no remaining test reads is deleted, not moved to the fixtures.

Each PR passes `cargo clippy --workspace --all-targets` and `cargo test --workspace` by itself. Stop and ask when a section does not match the code.

## Validation (PR 1038, rewritten)

Commit title: `Remove the validation rules that forbid a construct, and require an export on an entity literal`.

Relative to `i2` plus PR 1046, this PR does two things. It deletes rules from `crates/isograph_compiler/src/validation.rs`, and it keeps the host error for an `entity` literal that is not an exported const exactly as the current PR 1038 has it (`MissingEntityExport`, `EntityNotExported`, and their tests).

`crates/isograph_compiler/src/entrypoint.rs`, `query.rs` and `generation_errors.rs` are as on `i2`: no `EntrypointRoot`, no `EntrypointNotFetchableError::ClientPointer`. The next PR deletes those files.

Deleted from `ValidationError`:

```rust
// from crates/isograph_compiler/src/validation.rs, the variants this PR deletes
    EntrypointNotFetchable(EntrypointNotFetchableError<TNotFetchable>),
    SelectionSetOnLeaf(SelectableKey),
    MissingSelectionSet(SelectableKey),
    InputTarget(EntityName),
    InvalidEntity(InvalidEntityError),
```

Deleted with them: `InvalidEntityError`, `TargetShape`, `target_shape`, `parent_error`, `protocol_selection_without_selection_set_error`, and the shape half of `pointer_target_error` and of `selection_set_errors`. `EntrypointNotFetchableError` and `EntityNotFetchableError` stay defined in this PR, because `entrypoint.rs` and `query.rs` use them; `ValidationError` keeps its `TNotFetchable` parameter only if the compiler needs it, and the next PR removes both.

What remains, per literal:

- `entity`: `DuplicateDefinition`, `DirectiveSet`.
- `field`: `UnknownEntity` on the parent (and nothing else for that literal), `DuplicateDefinition`, `UnknownEntity` on each name in `to`, `DirectiveSet`, and the selection set's errors.
- `entrypoint`: `UnknownEntity`, `UnknownSelectable`, `DirectiveSet`.
- a selection: `DirectiveSet`, `DuplicateResponseName`, `UnknownSelectable`, the argument errors (`UnknownFieldArgument`, `MissingFieldArgument`, `Argument`), `SelectionSetOnFieldWithoutTarget`, and the nested selections' errors.

```rust
// from crates/isograph_compiler/src/validation.rs, after: the nested part of `validate_selection`'s `Unique` arm
                let nested: ValidationErrors<'a, TProfile> =
                    match (selection.selection_set.as_ref(), selectable.target_entity()) {
                        (None, _) => std::iter::empty().boxed(),
                        (Some(nested), None) => std::iter::once(
                            ValidationError::SelectionSetOnFieldWithoutTarget(
                                SelectionSetOnFieldWithoutTargetError(key),
                            )
                            .with_span(nested.location),
                        )
                        .boxed(),
                        (Some(nested), Some(target)) => {
                            selection_set_errors(db, client, variables, nested, target)
                        }
                    };

/// The errors of `nested`, a selection set on the entity named `target`. Nothing when `target` is not defined: the declaration that names it reports that.
fn selection_set_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a, TProfile> {
    match entity_definedness(db, client, target) {
        EntityDefinedness::Defined => {
            validate_selection_set(db, client, variables, target, nested.item.reference()).boxed()
        }
        EntityDefinedness::Undefined => std::iter::empty().boxed(),
    }
}
```

What the user sees:

- `entity Query`, `field Query.HomePage`, `entrypoint Query.HomePage`: no error.
- `field Query.user to User`, `entrypoint Query.user`: no error. A field declared with `to` has a value when selected without braces, and an entrypoint is such a selection.
- `field User.name to Name`, `field Query.X { user { name } }`: no error.
- A schema field with a composite type selected without braces, braces under a schema scalar whose names do not exist (`name { x }` reports ``Field `String.x` is not defined.``), a `field` declared on a scalar, an entrypoint on any defined field of any defined entity: no validation error from a deleted rule.
- `iso(`entity User`)<T>()` not assigned to an exported const: the host error, as the current PR 1038.

Until the next PR, the query generator's own errors still reach the editor through `iso_literal_generation_errors_in_file`. A test that asserted a deleted validation error asserts what is reported after this PR.

Tests: every test of a deleted rule is deleted. Kept or added, in `crates/isograph_lsp/src/file_diagnostics.rs`: one test per bullet of "What the user sees".

## Query generation (PR 1047)

Commit title: `Delete query generation and the protocol's fetch functions`.

Nothing reads query text: no artifact contains it at any point of this stack, and the user's rule says the core does not assume that selections are merged and fetched. AGENTS.md: "We do not have anything we do not use."

Deleted from `crates/isograph_compiler/src`: `merged_selection.rs`, `query.rs`, `generation_errors.rs`, `entrypoint.rs`, `protocol_shape.rs`, `normalization_ast.rs`, their exports in `lib.rs`, `CompilerError::Generation`, `EntrypointNotFetchableError`, `EntityNotFetchableError`, and the `TNotFetchable` parameter of `ValidationError`. `compiler_errors_in_file` chains parse, host and validation errors. `missing_field_arguments` stays in `validation.rs`.

```rust
// from crates/isograph_compiler/src/host_language.rs, after
pub trait NetworkProtocol: Sized + 'static {
    type EntityData: Clone + Debug + PartialEq + Eq + 'static;
    type SelectableData: Clone + Debug + PartialEq + Eq + 'static;
    type LookupError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;
    type ArgumentError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;
    type SchemaFileError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;

    fn should_include_schema_file(relative_path: &Path) -> IncludeFile;
    fn schema_file_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, path: RelativePathToSourceFile) -> Option<Vec<WithSpan<Self::SchemaFileError>>>;
    fn selection_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, selectable: SelectableKey, selection_name: Span, arguments: Option<&WithSpan<ArgumentList>>, variables: Option<&WithSpan<VariableDeclarationList>>) -> Vec<WithSpan<Self::ArgumentError>>;
    fn field_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, field_variables: Option<&WithSpan<VariableDeclarationList>>, arguments: Option<&WithSpan<ArgumentList>>, variables: Option<&WithSpan<VariableDeclarationList>>) -> Vec<WithSpan<Self::ArgumentError>>;
    fn entity<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Result<Option<ProtocolEntity<Self::EntityData>>, Self::LookupError>;
    fn selectable<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName, selectable: SelectableName) -> Result<Option<ProtocolSelectable<Self::SelectableData>>, Self::LookupError>;
    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName) -> Vec<(SelectableName, ProtocolSelectable<Self::SelectableData>)>;
}
```

Removed from the trait: `FetchPlan`, `NotFetchable`, `Options`, `fetch_plan`, `entity_shape`, `selectable_shape`, `discriminator`, `entrypoint_wrapper`, `options`, `query_text`.

Deleted from `crates/graphql_network_protocol/src`: `fetch_plan.rs`, `print_operation.rs`, `query_text.rs`, `root_operation_types.rs`, `tests/query.rs`, `tests/merged_selection.rs`, the tests in `tests.rs` of anything deleted, the trait functions above, and every item that loses its last caller (for a `pub` item, check with `git grep`). `GraphQLConfig`, `QueryTextFormat` and the `graphql` key of the config file are removed from `isograph_config`, because nothing reads them. The GraphQL crate keeps `variable_type.rs` (`VariableType`, `variable_type`, `print_variable_type`), which its argument check reads. The test profiles in `isograph_cli`, `isograph_lsp` and `isograph_compiler` lose the same functions. `crates/isograph_cli/src/compile.rs` loses `project_errors_include_a_generation_error_with_its_absolute_range` and any other test of a generation error.

Existing properties this PR alters: a GraphQL project gets no query text and no diagnostic from query generation. The errors that only the query generator reported are not reported: an entrypoint on a type the schema cannot fetch, a selection of a composite schema field without braces, an inline cycle, a merge conflict, an integer out of GraphQL's range, a variable that is not declared (the protocol's `Argument` errors in validation are unchanged).

## Schema file errors (PR 1048)

`graphql_schema_file_errors` reports what the by-name lookups returned as `Err`: a type defined more than once, a field or an input field defined more than once, an extension of a type that is never defined, an extension of another kind, and a field named like a refinement. Each is reported on the name of the definition, extension or field in `path`.

```rust
// from crates/graphql_network_protocol/src/schema_files.rs, after
pub enum GraphQLSchemaFileError {
    #[error("{0}")]
    Parse(graphql_schema_parser::ParseError),
    #[error("Type `{0}` is defined more than once in the schema.")]
    DuplicateDefinition(EntityName),
    #[error("Type `{0}` is extended but never defined.")]
    ExtensionWithoutDefinition(EntityName),
    #[error("An extension of `{0}` is not the kind of type `{0}` is defined as.")]
    ExtensionKindMismatch(EntityName),
    #[error("Field `{0}` is defined more than once in the schema.")]
    DuplicateField(SelectableKey),
    #[error("Input field `{0}` is defined more than once in the schema.")]
    DuplicateInputField(SelectableKey),
    #[error("Field `{0}` is defined in the schema and is also a refinement.")]
    RefinementCollision(SelectableKey),
}
```

A variant holds the name it is about. The lookup error structs (`DuplicateDefinition`, `ExtensionWithoutDefinition`, `ExtensionKindMismatch`, `DuplicateField`, `DuplicateInputField`, `RefinementCollision`, `EntitySyntaxError`, `RefinementTargetError`) and the enums that held them (`EntityLookupError`, `SelectableLookupError`, `GraphQLSelectableLookupError`, `GraphQLLookupError`) are deleted, because the error's span is the location and nothing reads the other definition's location.

A duplicate is reported on every definition of the name in `path`, as validation does for `entity` and `field` literals. A definition that does not parse is the `Parse` error and is not defined. An extension of another kind contributes no fields.

`InvalidIdField` is removed. It checked that an `id` field has type `ID!` for the identity that query generation read, and nothing reads identity.

The schema lookups return every definition: `entities_named` (memo) returns `Vec<SchemaEntity>`, `entity_named` returns the type when the schema defines it exactly once, and `fields_named` (memo) returns every field of that name on a type defined exactly once.

Tests, in `crates/graphql_network_protocol/src/tests.rs`: one per variant, asserting the message and the text or range the error covers, and one that a duplicate across two schema files is reported in both.

## Definitions (PR 1048)

Commit title: `Give definitions one type that does not record where they come from`.

```rust
// from crates/isograph_compiler/src/schema.rs, after
/// A node of the schema graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: DefinitionLocation,
}

/// A named pointer from an entity to a wrapper of an entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub name: SelectableName,
    pub parent_entity: EntityName,
    pub description: Option<DescriptionValue>,
    /// `None`: no file has its text.
    pub definition: Option<DefinitionLocation>,
    /// What selections under a selection of it select on. `None`: it has no target, and a selection of it takes no selection set.
    pub target: Option<SelectableTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectableTarget {
    Parsed(Wrapper<EntityName>),
    /// A `to` type with a list whose inner type did not parse (`to [!]`).
    Unparsed,
}

/// What the source files and the protocol define under one name.
pub(crate) enum Definitions<T> {
    Undefined,
    Unique(T),
    /// More than one definition among the source declarations and the protocol.
    Duplicated,
}
```

Deleted: `EntityOrigin`, `SelectableKind`, `ServerSelectable`, `ClientPointerTarget` (it is `SelectableTarget`; the old name says where the selectable comes from), `SourceSelectableKind` (`SourceSelectableDefinition` gets `target: Option<SelectableTarget>`), `ProtocolEntity` and `ProtocolSelectable` (the protocol returns `Entity` and `Selectable`), `ProfileEntity`, `ProfileSelectable`, `ProfileLookupError`, `Definitions::ProtocolLookupFailed`.

The reason the two types hold no protocol data: after the query generation PR nothing in the core reads `EntityData` or `SelectableData`, and the GraphQL protocol reads its own tables by name (`graphql_entity`, `graphql_selectable`), not the core's values. The data returns as a field when a reader in the core or a protocol needs it from a core lookup.

```rust
// from crates/isograph_compiler/src/host_language.rs, after
pub trait NetworkProtocol: Sized + 'static {
    type ArgumentError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;
    type SchemaFileError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;

    fn should_include_schema_file(relative_path: &Path) -> IncludeFile;
    fn schema_file_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, path: RelativePathToSourceFile) -> Option<Vec<WithSpan<Self::SchemaFileError>>>;
    fn selection_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, selectable: SelectableKey, selection_name: Span, arguments: Option<&WithSpan<ArgumentList>>, variables: Option<&WithSpan<VariableDeclarationList>>) -> Vec<WithSpan<Self::ArgumentError>>;
    fn field_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, field_variables: Option<&WithSpan<VariableDeclarationList>>, arguments: Option<&WithSpan<ArgumentList>>, variables: Option<&WithSpan<VariableDeclarationList>>) -> Vec<WithSpan<Self::ArgumentError>>;
    /// Every definition the protocol has of the entity named `name`.
    fn entities<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Vec<Entity>;
    /// Every definition the protocol has of the selectable named `selectable` on `entity`.
    fn selectables_named<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName, selectable: SelectableName) -> Vec<Selectable>;
    /// Every selectable the protocol defines on `entity`.
    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName) -> Vec<Selectable>;
}
```

`entity` and `selectable` are replaced by `entities` and `selectables_named`, because each returns every definition and not one. They stay by-name pico memos inside the protocol. `Definitions::count` counts the source declarations and the protocol's definitions together: none is `Undefined`, one is `Unique`, more is `Duplicated`. Which of two definitions a reader uses is not part of this step; `Duplicated` behaves as it does today.

What the GraphQL protocol returns: a type defined twice returns two entities; a field defined twice, an input field defined twice, or a field and a refinement of one name return two selectables; a type whose definition did not parse returns none; an extension without a definition returns none; an extension of the wrong kind is left out and the definition is returned without it. The previous PR reports each of these in the schema file.

`validate_selection` asks both argument checks and does not look at what the selectable is:

```rust
// from crates/isograph_compiler/src/validation.rs, after: the argument part of `validate_selection`'s `Unique` arm
                let arguments = field_argument_errors(db, client, variables, key, selection)
                    .into_iter()
                    .chain(
                        TProfile::NetworkProtocol::selection_argument_errors(db, client, key, selection.name.location, selection.arguments.as_ref(), variables)
                            .into_iter()
                            .map(|error| error.map(ValidationError::Argument)),
                    );
```

`field_argument_errors` returns nothing for a name without a `field` declaration (it does today). `selection_argument_errors` returns nothing for a selectable the protocol does not define; if the GraphQL implementation does not, make it so in this PR.

`entity_named`, `selectable_named` and `selectables_for_entity` keep their names and `DiagnosticResult`, with `Entity` and `Selectable` as the value. Every reader of `EntityOrigin` or `SelectableKind` outside the files the earlier PRs deleted is rewritten on `target`; hover text does not change.

Existing properties this PR alters: a lookup has no "the protocol failed" outcome; a selection of a schema name whose definition is broken reports `UnknownSelectable` or `UnknownEntity` where it reported nothing; the two associated types and the lookup error leave the trait; `ClientPointerTarget` is renamed.

## Execution plan (PR 1039, rewritten)

Relative to the current PR 1039 plus the `execution_plan.rs` changes of PR 1046:

- `entrypoint_execution_plan` does not ask whether the entrypoint can be fetched. `ExecutionPlanError::EntrypointNotFetchable` and `ExecutionPlanError::ProtocolEntrypoint` are deleted, and `ExecutionPlanError` has no type parameter. An entrypoint on an entity the schema defines gets a plan like any other.
- `DeclaredFieldError::ProtocolSelectable` is deleted. `resolve_selection` reads `target`:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
    let kind = match (selectable.target.as_ref(), selection.selection_set.as_ref()) {
        (None, None) => ReaderSelectionKind::Opaque,
        (None, Some(_)) => {
            return DeclaredFieldError::SelectionSetOnFieldWithoutTarget(key).wrap_err();
        }
        (Some(_), None) => ReaderSelectionKind::WithoutSelectionSet,
        (Some(target), Some(nested)) => {
            let target = target.target_entity().ok_or(DeclaredFieldError::UnparsedTarget(key))?;
            ReaderSelectionKind::WithSelectionSet(resolve_selection_set(db, client, target, nested.item.reference())?)
        }
    };
```

- A selection of a selectable that no `field` literal declares fails where the plan asks for its declaration: `ensure_step` calls `declared_field`, whose lookup of the declaration fails with `DeclaredFieldError::Lookup`. `field_declaration` reports ``Field `E.f` has no `field` declaration.`` where it reported ``Field `E.f` is not defined.``, because the function searches `field` declarations and a selectable can be defined without one.
- `entrypoint_execution_plan` looks up the entrypoint's selectable for its target and does not look up the entity.
- An entrypoint is a selection of its field without braces. After `ensure_step` adds the root step, when the root field is declared with `to`, `entrypoint_execution_plan` sets `without_selection_set = WithoutSelectionSet::Selected` on the root step's `to`, creating it when no selection had. The root step is the last step, so the executor's `values[values.length - 1]` is the root field's value without a selection set.

Tests: the tests of the two deleted errors and of `ProtocolSelectable` are deleted. New, in `execution_plan.rs`: `an_entrypoint_on_a_field_declared_with_to_selects_it_without_a_selection_set` (the root step is `To` with `without_selection_set: Selected` and no `nested`), `an_entrypoint_on_a_field_declared_without_to_has_an_opaque_last_step`, `an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error`. New, in `crates/graphql_network_protocol/src/tests.rs`, because they need a protocol that defines something: `an_entrypoint_on_an_entity_the_protocol_defines_has_a_plan`, `a_selection_of_a_selectable_without_a_field_declaration_is_a_lookup_error`.

## Artifacts (PR 1040, rewritten)

Relative to the current PR 1040: `SourceDeclarations` and the builders no longer mention the deleted errors. For an entrypoint whose field is declared with `to`, `entrypoint.ts` casts to `ItemCleanupPair<T>` where `T` is the type `param_type.rs` prints for a selection of that field without braces, and the `iso.ts` overload of that `entrypoint` literal uses the same type. `param_type.rs` has `selected_type(field: SelectableKey, kind: &ReaderSelectionKind) -> TypeScriptType` and `selected_output_type_name(field: SelectableKey, kind: &ReaderSelectionKind) -> String`, which `object_type` and `selected_output_types` call for a selection and `entrypoint_module` calls for the entrypoint. The entrypoint's kind is `Opaque` when the field is declared without `to` and `WithoutSelectionSet` when it is declared with `to`. The `iso.ts` overload is `typeof` the default export of `entrypoint.ts` and does not change. New test: `an_entrypoint_returns_what_a_selection_of_its_field_without_braces_reads`.

## Checks

After the last PR: `cargo clippy --workspace --all-targets`, `cargo test --workspace`, `pnpm -r typecheck`, the demo's build, and the demo regenerated from an empty `__isograph` folder with no diff. `git grep -n "EntityOrigin\|SelectableKind\|ProtocolLookupFailed\|entity_shape\|EntrypointRoot\|NotFetchable\|MissingSelectionSet\|SelectionSetOnLeaf" -- crates` prints nothing.
