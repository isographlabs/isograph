# Step 9: the core does not know where a definition comes from

The user's rule, 2026-12-10: once an entity or a selectable is defined, the core does not treat it differently by where its definition comes from. Fetching is not a step of the core: a selection is not merged into one request per entrypoint, and no rule says that something can or cannot be fetched. Validation has no rule that forbids a construct ("cannot fetch `Query`", "needs a selection set"). It reports a name that does not exist or is defined twice, and text that cannot be read.

The rule is written in "Where entities and selectables come from" in `docs-website/docs/design-docs/mental-model.md`. No doc comment, error message or name that this step writes describes a definition by where it comes from.

The user decided later on 2026-12-10 that the network protocol does not exist in the core ("the network protocol should not exist", "rip off the band-aid and reimplement it correctly later"). An `iso` literal is the only definition. The plan to give the protocol and the literals one definition type is replaced by the deletion of the protocol.

Upstream: the core builds the merged selection set (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`), the protocol trait has `generate_query_text` and `wrap_merged_selection_map` (`../isograph/crates/isograph_schema/src/network_protocol.rs:37` and `:46`), and items carry `associated_data: DefinitionLocation<server data, client data>` (`../isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:54`). Deviation, by the user's rule above: i2's core has no network protocol, no merged selection, no query text and no fetch plan, and a definition carries no trace of where it comes from.

## State

This step is implemented. Nothing in this document remains to be written. Its changes to the core are on `i2`, merged before steps 4 and 5. Its changes to the planner and the artifacts are part of steps 4 and 5, in the stack whose top is `518a259fe`.

1. `cab249816` (#1038): `Remove the validation rules that forbid a construct, and require an export on an entity literal`. Section "Validation".
2. `b7fbcac69`: `Delete query generation and the protocol's fetch functions`. Section "Query generation".
3. `bc43bcfb3`: `Delete the network protocol`. Section "The network protocol".
4. `bc8e15c9e`: `Delete the pet demo`, which is step 7.
5. `1dc8af007`, `1fb20fa50` (#1064) and `38e3a3ff7` (#1067). Section "Definitions".
6. The planner and the artifacts, in the commits of steps 4 and 5. Sections "Execution plan" and "Artifacts".

## Validation

Deleted from `ValidationError`:

```rust
// from crates/isograph_compiler/src/validation.rs, the variants that are deleted
    EntrypointNotFetchable(EntrypointNotFetchableError<TNotFetchable>),
    SelectionSetOnLeaf(SelectableKey),
    MissingSelectionSet(SelectableKey),
    InputTarget(EntityName),
    InvalidEntity(InvalidEntityError),
```

Deleted with them: `InvalidEntityError`, `TargetShape`, `target_shape`, `parent_error`, `protocol_selection_without_selection_set_error`, and the shape half of `pointer_target_error` and of `selection_set_errors`. The host error for an `entity` literal that is not an exported const (`TypeScriptHostError::MissingEntityExport`) stays.

`ValidationError` has these variants at `518a259fe`: `UnknownEntity`, `UnknownSelectable`, `DuplicateDefinition`, `SelectionSetOnFieldWithoutTarget`, `MissingFieldArgument`, `DuplicateResponseName`, `UnknownFieldArgument`, `UndefinedVariable`, `VariableTypeMismatch`, `NullForNonNull` and `DirectiveSet`. What each literal reports:

- `entity`: `DuplicateDefinition`, `DirectiveSet`.
- `field`: `UnknownEntity` on the parent (and nothing else for that literal), `DuplicateDefinition`, `UnknownEntity` on each name in `to`, `DirectiveSet`, and the selection set's errors.
- `entrypoint`: `UnknownEntity`, `UnknownSelectable`, `DirectiveSet`.
- a selection: `DirectiveSet`, `DuplicateResponseName`, `UnknownSelectable`, the argument errors (`UnknownFieldArgument`, `MissingFieldArgument`, `UndefinedVariable`, `VariableTypeMismatch`, `NullForNonNull`), `SelectionSetOnFieldWithoutTarget`, and the nested selections' errors.

```rust
// from crates/isograph_compiler/src/validation.rs: the nested part of `validate_selection`'s `Ok` arm
                let nested: ValidationErrors<'a> =
                    match (selection.selection_set.as_ref(), selectable.target_entity()) {
                        (None, _) => std::iter::empty().boxed(),
                        (Some(nested), None) => std::iter::once(
                            ValidationError::SelectionSetOnFieldWithoutTarget(
                                SelectionSetOnFieldWithoutTargetError(key),
                            )
                            .with_span(nested.location),
                        )
                        .boxed(),
                        // The parse error of the declaration of the field reports this.
                        (Some(_), Some(Err(_))) => std::iter::empty().boxed(),
                        (Some(nested), Some(Ok(target))) => {
                            selection_set_errors(db, client, variables, nested, target)
                        }
                    };
```

```rust
// from crates/isograph_compiler/src/validation.rs
/// The errors of `nested`, a selection set on the entity named `target`. Nothing when `target`
/// is not defined: the declaration that names it reports that.
fn selection_set_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a> {
    match entity_definitions(db, client, target) {
        Ok(_) | Err(DefinitionsError::Duplicated) => {
            validate_selection_set(db, client, variables, target, nested.item.reference()).boxed()
        }
        Err(DefinitionsError::Undefined) => std::iter::empty().boxed(),
    }
}
```

What the user sees:

- `entity Query`, `field Query.HomePage`, `entrypoint Query.HomePage`: no error.
- `field Query.user to User`, `entrypoint Query.user`: no error. A field declared with `to` has a value when selected without braces, and an entrypoint is such a selection.
- `field User.name to Name`, `field Query.X { user { name } }`: no error.
- An entrypoint on any defined field of any defined entity: no validation error from a deleted rule.
- `iso(`entity User`)<T>()` not assigned to an exported const: the host error `MissingEntityExport`.

Tests, in `crates/isograph_lsp/src/file_diagnostics.rs`: one test per bullet of "What the user sees" (`an_entrypoint_on_a_field_declared_with_to_has_no_error` is the second).

## Query generation

Nothing read query text: no artifact contains it, and the user's rule says the core does not assume that selections are merged and fetched. AGENTS.md: "We do not have anything we do not use."

Deleted from `crates/isograph_compiler/src`: `merged_selection.rs`, `query.rs`, `generation_errors.rs`, `entrypoint.rs`, `protocol_shape.rs`, `normalization_ast.rs`, their exports in `lib.rs`, `CompilerError::Generation`, `EntrypointNotFetchableError`, `EntityNotFetchableError`, and the `TNotFetchable` parameter of `ValidationError`. `compiler_errors_in_file` chains parse, host and validation errors. The `graphql.query_text_format` config option is removed, because nothing reads it.

Existing properties this change alters: no project gets query text or a diagnostic from query generation. The errors that only the query generator reported are not reported: an entrypoint on a type that cannot be fetched, a selection of a composite schema field without braces, an inline cycle, a merge conflict, and an integer out of GraphQL's range.

## The network protocol

A profile names a host language and nothing else:

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
```

Deleted: the `NetworkProtocol` trait, `CompilationProfile::NetworkProtocol` and the crate `crates/graphql_network_protocol`. Schema files are not in the database, the daemon or the LSP: `SchemaPathMap`, `FileMembership::schema_file`, `schema_file_paths`, `schema_errors_in_file`, `lsp_diagnostics_for_schema_file`, the `schema` globs of `ProjectGlobs`, and the `schema` key of `isograph.config.json`, which is an unknown key. `graphql_schema_parser` stays, and no crate depends on it.

Three checks of the values that a selection passes to a `field` declaration do not depend on a schema, and they are in the core: a `$variable` that the enclosing declaration does not declare (`ValidationError::UndefinedVariable`), a variable whose type the position does not accept (`VariableTypeMismatch`), and `null` in a non-null position (`NullForNonNull`). `VariableType` is in `isograph_compiler`.

Existing properties this change alters: a string, integer, boolean or object literal is not checked against the type of its position, because only GraphQL scalars, enums and input objects said which literals a type accepts. A GraphQL schema file has no errors, because the compiler does not read it.

## Definitions

```rust
// from crates/isograph_compiler/src/schema.rs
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
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}

/// What a selectable points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    /// `field P.f` with no `to`: its value is what its resolver returns, and a selection of
    /// it takes no selection set.
    Opaque,
    /// `field P.f to T`: its resolver returns a link to a `T`. The entity is the first entity
    /// that the type after `to` names. `Err`: the type after `to` did not parse, so it names no
    /// entity.
    To(Result<EntityName, UnparsedTargetTypeError>),
}

/// Why the source files do not define exactly one thing under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DefinitionsError {
    Undefined,
    Duplicated,
}

/// The one definition in `definitions`.
pub(crate) fn unique_definition<T>(
    mut definitions: impl Iterator<Item = T>,
) -> Result<T, DefinitionsError> {
    match (definitions.next(), definitions.next()) {
        (None, _) => DefinitionsError::Undefined.wrap_err(),
        (Some(definition), None) => definition.wrap_ok(),
        (Some(_), Some(_)) => DefinitionsError::Duplicated.wrap_err(),
    }
}
```

Deleted: `EntityOrigin`, the data type parameters of `Entity` and `Selectable`, the `Server` variant of `SelectableKind`, `ClientPointerTarget`, `Wrapper::try_map`, `Wrapper::nullability`, `Nullability`, `Definitions<T>` and `EntityDefinedness`. `Selectable::definition` and `References::declaration` are not optional, because every definition has text.

`entity_definitions` and `selectable_definitions` return `unique_definition` of the source definitions under one name. `entity_named`, `selectable_named` and `field_declaration` turn a `DefinitionsError` into the messages "Entity `X` is not defined.", "Field `X.y` is not defined." and "... is defined more than once.". `selectables_for_entity` returns `DiagnosticResult<Vec<Result<Selectable, DuplicateSelectableError>>>`: one entry per name, and the `Err` of a name that more than one declaration defines.

Which of two definitions a reader uses is not part of this step. A duplicated name is `Err(DefinitionsError::Duplicated)`, and the duplicate-definition check reports it on each declaration.

## Execution plan

In the commits of step 4 ([04-execution-plan-model.md](04-execution-plan-model.md)):

- `entrypoint_execution_plan` does not ask whether the entrypoint can be fetched. An entrypoint on any defined entity gets a plan.
- The planner reads `declared_field(..)?.target`, a `DeclaredFieldTarget`, which is `SelectableKind` with the `Result` of `To` unwrapped. No error of the planner names where a field comes from.
- An entrypoint is a selection of its field without braces. `entrypoint_execution_plan` runs the walk for that one selection, so the entrypoint's field is the last step, and for a field declared with `to` that step is `ToStep::WithoutSelectionSet`. The executor's `values[values.length - 1]` is the root field's value without a selection set.

Tests in `crates/isograph_compiler/src/execution_plan.rs`: `an_entrypoint_on_a_field_declared_with_to_selects_it_without_a_selection_set`, `an_entrypoint_on_a_field_declared_without_to_has_an_opaque_last_step`, `an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error`.

## Artifacts

In the commits of step 5 ([05-typescript-artifacts.md](05-typescript-artifacts.md)): `entrypoint.ts` casts to `ItemCleanupPair<T>`, where `T` is `type_without_selection_set` of the entrypoint's field, the type that `param_type.ts` prints for a selection of that field without braces. The `iso.ts` overload of an `entrypoint` literal is `typeof` the default export of `entrypoint.ts`. Test: `an_entrypoint_returns_what_a_selection_of_its_field_without_braces_reads` in `crates/typescript_artifacts/tests/generate_artifacts.rs`.

## Checks

`cargo clippy --workspace --all-targets`, `cargo test --workspace`, `pnpm -r typecheck`, and the demo's build. `git grep -n "EntityOrigin\|ProtocolLookupFailed\|entity_shape\|EntrypointRoot\|NotFetchable\|MissingSelectionSet\|SelectionSetOnLeaf\|NetworkProtocol\|ClientPointerTarget" -- crates` prints nothing.
