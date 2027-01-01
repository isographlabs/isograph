# Parameter types and their readers

This amendment specifies step 19 of [iso types integration](iso-types-integration.md#pr-19-a-fields-parameter-types-are-iso-types) on top of the [interim readers](iso-types-interim-readers.md), step 15's alias generation and step 17's type resolution. The source references use `d16ed355c`. Each section below describes one independently reviewable change. The final section records the boundary with step 21.

Upstream keeps the complete annotation on the variable at `isograph/crates/isograph_lang_types/src/declarations/variable_declaration.rs:18`. It compares types recursively and prints both in a mismatch at `isograph/crates/isograph_schema/src/validate_argument_types.rs:54,151-163`. Its TypeScript conversion recurses into plural types at `isograph/crates/artifact_content/src/format_parameter_type.rs:5-40`. Its parser handles GraphQL annotations at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-854`. i2 has invariant positional type arguments, so a direct variable argument must have the same resolved iso type as its parameter. In `field Root.pages(after: Option<Cursor>)` the user receives `readonly [after: Option<Cursor>]`. Passing a variable of type `Option<Number>` reports both types. The runtime continues to receive positional values.

## 1. Read the first field without copying later declarations

The first declaration determines parameter order. File diagnostics must still visit every declaration. The parameter reader needs the first matching field’s parse errors to distinguish `Option<,Cursor>` from `Option<Cursor>` because the chunker reports the comma without adding a slot. The first-field lookup borrows the same source item as `entity_literal` at `crates/isograph_compiler/src/schema.rs:378-412`. The owned declaration keeps its current fields. No error vector is added to the memo.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
let declarations =
    source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
        IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
            == parent_entity_name
            && declaration.name.item.0 == selectable_name)
            .to_option()
            .map(|()| FieldDeclaration {
                path: source_item.path,
                literal_start: source_item.extraction.iso_literal_start_index,
                context: source_item.extraction.context.clone(),
                declaration: declaration.clone(),
            }),
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
    });
Definitions::of(declarations).map(|definitions| definitions.first)
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>>;

#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    field_literal(db, client, field).map(|source| FieldDeclaration {
        path: source.path,
        literal_start: source.extraction.iso_literal_start_index,
        context: source.extraction.context.clone(),
        declaration: source.item.clone(),
    })
}
```

`field_literal` uses `find_map` on `source_iso_literal_items` with the same two comparisons. It returns the borrowed field, path, start, context and parse errors of the first match or `None`. The all-definitions lookup for navigation and duplicate diagnostics stays independent.

## 2. Separate names and positions from types

At `crates/isograph_compiler/src/field_declaration.rs:155-196`, `field_argument_definitions` currently maps every parsed slot to a name and a type result, then takes the first of each name. Extract the ordered walk before computing types. An unparsed definition still gives the existing diagnostic for the field. A parsed definition with trailing text still has a position. The first occurrence wins even when its type is invalid.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before and after
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<ArgumentDefinition>>;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
fn first_arguments(
    key: SelectableKey,
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = DiagnosticResult<&Slot<VariableDeclaration, UnparsedChunkItems>>>;

#[memo]
pub fn field_argument_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<VariableName>>;
```

Both memos look up the first declaration and return `field_declaration_diagnostic` if absent. Both collect `first_arguments` in source order. `field_argument_names` reads only `slot.item.item.name.item.0`. The TypeScript readers below require the public re-export from `isograph_compiler`. The result is an owned vector because callers index, count or retain it through Pico.

```rust
// from crates/isograph_compiler/src/validation.rs, before
declared: &'a DiagnosticResult<Vec<ArgumentDefinition>>,
declared: &'a [ArgumentDefinition],
variable: definition.name,
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
declared: &'a DiagnosticResult<Vec<VariableName>>,
declared: &'a [VariableName],
variable: name.dereference(),
```

`field_argument_errors`, `argument_count_errors` and `missing_field_arguments` change only these inputs. `validate_selection` passes `field_argument_names`. The checks still skip missing arguments when the passed list did not parse. The following readers make the same lookup replacement.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
field_argument_definitions(db, client, entity, selectable)
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
field_argument_names(db, client, entity, selectable)
```

- `execution_plan.rs:140,638` uses the order for `entrypoint_arguments` and the length for `insert_selection_set`.
- `typescript_artifacts/src/entrypoint.rs:65` and `param_type.rs:56` ask only whether the list is empty.
- `typescript_artifacts/src/iso.rs:227-240` zips the arguments with names and writes `name.lookup()` in each mismatch message. The generated indexed access still reads the parameter tuple at the original position.

The typed consumers remain `composed_selection_set`, `compose_selection` and `parameters_type_artifact`. `isograph_extract_typescript/src/lib.rs:181-199` checks every written parameter label directly, including duplicates.

## 3. Resolve parameter types, compare them and emit the tuple

This is one vertical change. Accepting an applied type in validation requires planning and the generated tuple to use that same application. The compiler uses the annotation checks and resolver from step 17.

```rust
// from crates/isograph_compiler/src/declaration.rs, step 17
pub(crate) fn annotation_is_unparsed(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum TypeResolutionError {
    #[error("The type did not parse.")]
    Unparsed,
    #[error("The type has an error.")]
    Invalid,
}

pub(crate) fn resolve_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    check: &mut impl FnMut(EntityName) -> Result<(), NameProblem>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError>;
```

Step 19 adds the lookup for a use outside a declaration. It checks the validity of each referenced definition, including its dependencies. The declaration resolver keeps its separate recursion handling.

```rust
// from crates/isograph_compiler/src/declaration.rs, step 19
pub(crate) fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError> {
    resolve_type_with(
        db,
        client,
        type_parameters,
        annotation,
        &mut |name| entity_validity(db, client, name).dereference(),
        report,
    )
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<EntityName, ParameterTypeError>,
}

fn parameter_type(annotation: &TypeAnnotation) -> Result<EntityName, ParameterTypeError>;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, ParameterTypeError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParameterTypeError {
    #[error("The parameter type did not parse.")]
    Unparsed,
    #[error("The parameter type has an error.")]
    Invalid,
}

fn parameter_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    slot: &Slot<VariableDeclaration, UnparsedChunkItems>,
    errors: &[WithSpan<ParseError>],
) -> Result<IsoType, ParameterTypeError> {
    let annotation = slot.item.item.type_.reference();
    if slot.extra.is_some() || annotation_is_unparsed(annotation, errors).is_some() {
        return ParameterTypeError::Unparsed.wrap_err();
    }
    resolve_type(db, client, Slice::new(), annotation, &mut |_| {}).map_err(|error| match error {
        TypeResolutionError::Unparsed => ParameterTypeError::Unparsed,
        TypeResolutionError::Invalid => ParameterTypeError::Invalid,
    })
}
```

`parameter_type` returns `ParameterTypeError::Unparsed` immediately when a slot has trailing tokens or the parser reported an error inside the annotation. Otherwise it calls `resolve_type` in the empty field scope and maps each `TypeResolutionError` to the corresponding `ParameterTypeError`. The [resolver](resolved-entity-shapes.md#type-resolution-errors) returns the failure category even when the caller supplies an empty diagnostic callback.

`field_argument_definitions` reads the parse errors from `field_literal` and stores a separate result for each parameter. In `field Root.f(x: Missing, y: Number)`, the type of `x` is `Err(ParameterTypeError::Invalid)`. A comparison involving only `y` can still use `Number`.

In `field Root.f(x: Result<Missing, 5>)`, the parameter reader returns `Err(ParameterTypeError::Unparsed)` before looking up any names. File diagnostics use `check_parsed_annotations` to visit the intact arguments separately. The editor reports the unknown name `Missing` alongside the parse error on `5`. In `Result<Missing, OtherMissing>`, the resolver reports both unknown names and returns `Err(TypeResolutionError::Invalid)`.

```rust
// from crates/isograph_compiler/src/declaration.rs, before
fn check_parsed_annotations(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>),
);
```

```rust
// from crates/isograph_compiler/src/declaration.rs, after
pub(crate) fn check_parsed_annotations(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>),
);
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
            let _ = parameter_type(db, client, slot, errors, &mut |error| problems.push(error));
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
            check_parsed_annotations(slot.item.item.type_.reference(), errors, &mut |parsed| {
                let _ = resolve_type(db, client, Slice::new(), parsed, &mut |error| {
                    problems.push(error)
                });
            });
```

File diagnostics run on each declaration's parse. Step 17 supplies `parsed.errors.as_slice()` with the item at `validation.rs:183`. The locations stay in this path, outside the memoized parameter results.

```rust
// from crates/isograph_compiler/src/validation.rs, before
fn parameter_type_argument_errors(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = WithSpan<ValidationError>> + '_;
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    item: &'a IsoLiteralItem,
    parse_errors: &'a [WithSpan<ParseError>],
) -> impl Iterator<Item = WithLiteralSpan<ValidationError>> + 'a;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Vec<WithSpan<ValidationError>>;
```

`item_validation_errors` chains `field_header_check` before `selectable_declaration_errors`, independent of parent resolution. The check walks every parsed parameter slot, including later occurrences. The existing `duplicate_argument_definition_errors` already runs independently of parent resolution. It keeps its current input and diagnostic order. For each slot without surplus tokens the check resolves the intact annotations in the empty scope. The walk keeps going after an error. The validation path visits all written declarations, including later field definitions. The existing independent host and literal-name checks keep their inputs. Remove `parameter_type_argument_errors`, `IsoSyntax::ParameterTypeArguments` and the parameter branch of `struct_or_enum_reference_errors`. Keep the parent and target restrictions. `HeaderCheck::parse` and a second error hierarchy would have no reader at this step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
struct Received<'a> {
    type_: Result<EntityName, ParameterTypeError>,
    value: &'a ArgumentValue<PlanVariable>,
}

struct Expected {
    selected: SelectableKey,
    type_: Result<EntityName, ParameterTypeError>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
struct Received<'a> {
    type_: &'a Result<IsoType, ParameterTypeError>,
    value: &'a ArgumentValue<PlanVariable>,
}

#[derive(Clone, Copy)]
struct Expected<'a> {
    selected: SelectableKey,
    type_: &'a Result<IsoType, ParameterTypeError>,
}

impl<'a> Callee<'a> {
    fn expected(self, position: usize) -> Option<Expected<'a>>;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{variable_type}`, to `{selected}` at a position of type `{expected}`."
)]
pub struct VariableTypeMismatch {
    pub field: SelectableKey,
    pub variable: VariableName,
    pub variable_type: IsoType,
    pub selected: SelectableKey,
    pub expected: IsoType,
}
```

`composed_selection_set` and `Callee::expected` borrow the memoized type results via `.reference()`. `compose_value` takes `expected: Option<Expected<'_>>`. In its direct variable comparison at `execution_plan.rs:465-488` it calls `.clone_err()` on each result and maps failures through `InvalidDeclarationError::Lookup`. The successful types compare by reference. Only a mismatch clones them into the addressed error. `VariableTypeMismatch` loses `Copy`. The existing `IsoType` display includes all type arguments. Nested literal values continue to use the existing argument handling until step 24.

### The tuple and its imports

The existing `typescript_parameters` in `crates/typescript_artifacts/src/iso_type_alias.rs:208-223` takes each tuple label and calls `typescript_type` recursively. It distinguishes primitives, `ReadonlyArray` and named aliases. The import prefactor supplies `ModuleImports::iso_type_alias`. A label failure needs the original field-specific message from `parameters_type.rs:56-63`. An invalid alias must retain its own error.

```rust
// from crates/typescript_artifacts/src/iso_type_alias.rs, before
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError>;
```

```rust
// from crates/typescript_artifacts/src/iso_type_alias.rs, after
pub(crate) fn typescript_parameters<'a>(
    parameters: impl Iterator<Item = DiagnosticResult<(Identifier, &'a IsoType)>>,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> DiagnosticResult<TypeScriptType>;
```

The field module already converts each label to an identifier with the field name in its diagnostic. The iterator pairs that identifier with the borrowed type. The converter builds the final tuple in parameter order, propagating the diagnostic from a failed parameter and converting a type identifier error through `Diagnostic::from`. The existing test helper maps its fixture slice to the same pairs. The production reader removes the dead-code attribute. The artifact still skips empty parameter lists.

```rust
// from crates/typescript_artifacts/src/parameters_type.rs, before
type_: imports.bare_entity_type(db, client, definition.type_?)?,
```

```rust
// from crates/typescript_artifacts/src/parameters_type.rs, after
let parameters = definitions.iter().map(|definition| {
    let label = Identifier::try_from(definition.name.lookup()).map_err(|error| {
        Diagnostic::new(
            format!(
                "`{field}` declares an argument that cannot label an element of the tuple type of the field's arguments. {error}"
            ),
            None,
        )
    })?;
    (label, definition.type_.clone_err()?).wrap_ok()
});
let name = parameters_type_name(field)?;
let aliased = typescript_parameters(parameters, &mut |entity| {
    imports.iso_type_alias(entity, name)
})?;
```

The first failed type prevents that tuple from being generated. The success replaces `TypeScriptType::Tuple(members)` as the alias's right-hand side. `ModuleImports::statements` must reject an alias missing from `types.ts` even on a direct artifact request. The host validity check covers dependencies. The bare entity export guard for parents and entrypoints remains in force. The existing tuple assertions at `typescript_artifacts/tests/generate_artifacts.rs:564-577` change from opaque value queries to imported aliases. The reserved-label message at `:675-687` stays exact. Existing fixtures that used undeclared type names for successful comparisons must declare the entities they use.

### Navigation

Step 17’s recursive annotation walk covers the intact arguments of each parsed parameter in an empty scope. A declaration of a generic entity does not put its type parameters in scope at its uses. The editor already resolves each nested name by its own parse path. Navigation must not consult the parameter tuple or require a valid outer application.

## Boundary with step 21

Upstream keeps a fallible target beside the name and arguments at `isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:82-94`. Step 21 reuses `resolve_type`, `annotation_is_unparsed`, the parsed errors and the empty field scope. It extends `field_header_check` with the target independently of the parameters. A missing clause, a written clause whose annotation failed, and a resolved type remain distinguishable. A failed clause still supplies the semantic role of `to`. The syntax-only reader cannot require an `EntityName` for `field Root.f to`.

- `schema.rs:466-500` currently derives kind from syntax alone. The target reader needs the actual occurrence's parse errors for duplicate fields as well as the first definition. `selectable_for_path.rs:52-63`, `validation.rs:552-598` and `references.rs` need the resolved target's outer entity name to descend. They cannot use an unresolved target as an opaque field.
- `selectable_kinds.rs:15-84` and `isograph_lsp/src/semantic_tokens.rs:407` need the written target role even on failure. `hover.rs:72` and `completion.rs:150` need the full resolved type for display. `typescript_artifacts/src/entrypoint.rs:52` and `param_type.rs:140-180` need only to distinguish a field declared with `to` from one declared without it for the no-selection return type.
- `execution_plan.rs:594-619` currently reduces the target to `DeclaredFieldTarget::To(EntityName)`. Passing only that value to `typescript_artifacts/src/iso.rs:163-185` would erase the type arguments in `IdentityWithInputTo`. The overload needs the resolved target for `ModuleImports::iso_type`. The runtime and plan keys continue to use the entity name. `output_type.rs:54-60` needs only the target role. The step 21 design must place this projection after the overload can access the resolved type.
