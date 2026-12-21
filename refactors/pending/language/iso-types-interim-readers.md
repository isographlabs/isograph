# Declaration readers while generic types are parsed

This amendment to steps 16, 18 and 20 of [iso types integration](iso-types-integration.md) specifies what each reader can answer before generic resolution. Upstream keeps the whole annotated variable type in `isograph/crates/isograph_lang_types/src/declarations/variable_declaration.rs:18` and a fallible target alongside the selectable's name and arguments in `isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:82-94`. The upstream grammar at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-854` has no generics. Here a parsed type can have a list that a reader cannot yet interpret. The file diagnostic points at the list. A dependent reader reports the same problem. Names, positions and counts stay available for independent queries.

## Step 16

Upstream has no angle brackets in `isograph/crates/isograph_lang_parser/src/token_kind.rs:7-89`. i2 matches them before parsing. A cut after an unmatched opening angle would make `to X<Y` indistinguishable from `to X` in the syntax tree. The matcher retains the unmatched opening angle at its source location. The bracket diagnostic still belongs to the matcher. The chunker passes this marker through like a token. All subsequent items at the cut level remain discarded.

Before the change the matcher emits only raw tokens or closed groups. The declaration has no parameter list, and an annotation contains only its name. The success cases and slot types follow the integration plan. The following changes supersede the angle-bracket recovery and field signatures there.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
pub enum BracketItem {
    Raw(NonBracketToken),
    Bracketed(Bracketed),
    UnclosedAngle,
}
```

```rust
// from crates/isograph_parser/src/chunk.rs
pub enum ChunkContentItem {
    NonBracket(NonBracketToken),
    Group(ChunkedGroup),
    UnclosedAngle(UnclosedAngle),
}

pub struct UnclosedAngle;
pub type UnclosedAnglePath<'a> =
    PositionResolutionPath<&'a UnclosedAngle, ChunkContentItemParent<'a>>;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub type_parameters: Option<Result<WithSpan<TypeParameterList>, ()>>,
```

```rust
// from crates/isograph_parser/src/types.rs
pub struct TypeAnnotation {
    pub name: WithSpan<EntityNameWrapper>,
    pub arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
}

fn consume_type_list<T, L>(
    cursor: &mut ItemCursor<'_>,
    expected: Expectation,
    parse: impl Fn(&mut ItemCursor<'_>) -> Result<T, WithSpan<AstError>>,
    list: impl FnOnce(NonEmpty<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>) -> L,
) -> Option<Result<WithSpan<L>, ()>>;

pub(crate) fn consume_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<TypeParameterList>, ()>>;
```

`parse_entity` calls `consume_type_parameter_list`. Both that function and `type_annotation` use `consume_type_list`. Only a missing list gives `None`. An unclosed list or an empty group gives `Some(Err(()))` with a diagnostic in the parse. This keeps the name, the written list and the independent parts of the declaration distinguishable. In `field Root.t(a: Option<>, b: Cursor)` the list of `Option` fails and both parameter names keep their positions. A nonempty group keeps every chunk in source order, including failed slots and surplus text. The derive traverses the located success and skips the spanless failure. The declaration remains available for navigation even when its list failed.

A written parameter list has no scope until step 17. The compiler reports `DeclarationTypeParameters` at a parsed list and skips the scoped body. For an unparameterized declaration it reports `DeclarationTypeArguments` at each parsed argument list, without attempting to apply that name with zero arguments. An unparsed list already has a diagnostic. The compiler continues to check independent annotations. Each occurrence of a generic name in a field or entrypoint header remains unsupported.

Before step 16 every source entity has a fixed arity. The compiler distinguishes a missing name from a present name.

```rust
// from crates/isograph_compiler/src/schema.rs
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityHead>;
```

Step 16 introduces source declarations whose names exist but whose headers are invalid. `EntityHead::resolve` receives the first declaration's ordered, unique names only when each parameter parsed without surplus text and no parameter duplicates another or shadows an entity. `named_type_head` reads the first definition through `entity_literal`. This lookup distinguishes an unknown name from a declared name with an invalid header. The position of a parse error belongs to the header when it starts in the half-open span of the parameter list. This includes a stray comma that produced no slot, as in `entity Page<,T>`. A missing body reported immediately after `>` has no effect on the header. An invalid list gives `NameProblem::InvalidDeclaration`. A bare use in another declaration receives `InvalidDeclaration`, and a field or entrypoint header still receives `StructOrEnumReference`. Step 17 computes diagnostic counts from the written slots, including failed and duplicated slots. A diagnostic count cannot form a resolved head.

```rust
// from crates/isograph_compiler/src/schema.rs
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<EntityHead, NameProblem>;
```

The callback in `entity_declaration_check` returns no item for an unparsed list. The wrapper, record and enum checks visit each returned item. A body error in a dependency is still checked by `entity_validity_without`.

```rust
// from crates/isograph_compiler/src/declaration.rs
check_type: &impl Fn(&WithSpan<TypeAnnotation>) -> DeclarationItem,
```

```rust
// from crates/isograph_compiler/src/declaration.rs
check_type: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<DeclarationItem>,
```

## Step 18

`field Root.f(x: String<Number>, y: String)` has two parameters. Validation can report missing arguments, and planning can assign variable positions. A request for the tuple type or a comparison involving the type of `x` fails with `ParameterTypeError`. Comparisons involving only `y` work.

Before step 18 the parameter and both operands of a planner comparison hold bare names.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: EntityName,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct Received<'a> {
    type_: EntityName,
    value: &'a ArgumentValue<PlanVariable>,
}

struct Expected {
    selected: SelectableKey,
    type_: EntityName,
}
```

After step 18 `field_argument_definitions` keeps the unlocated type result for each first definition. Moving a parameter does not change its type. `parameter_type_argument_errors` reads the argument list location from each parsed annotation and reports every occurrence, including duplicates. `parameters_type_module` propagates the error when it needs the tuple member type.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<EntityName, ParameterTypeError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParameterTypeError {
    #[error("The parameter type did not parse.")]
    Unparsed,
    #[error("{}", ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParameterTypeArguments))]
    TypeArguments,
}

fn parameter_type(annotation: &TypeAnnotation) -> Result<EntityName, ParameterTypeError> {
    match annotation.arguments.as_ref() {
        Some(Ok(_)) => ParameterTypeError::TypeArguments.wrap_err(),
        Some(Err(())) => ParameterTypeError::Unparsed.wrap_err(),
        None => annotation.name.item.0.wrap_ok(),
    }
}

impl From<ParameterTypeError> for Diagnostic {
    fn from(error: ParameterTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
```

`composed_selection_set` and `Callee::expected` pass these results through to `compose_value`. Only the variable comparison needs both types. It propagates either failure as `InvalidDeclarationError::Lookup` before comparing the names.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct Received<'a> {
    type_: Result<EntityName, ParameterTypeError>,
    value: &'a ArgumentValue<PlanVariable>,
}

struct Expected {
    selected: SelectableKey,
    type_: Result<EntityName, ParameterTypeError>,
}
```

## Step 20

In `field Root.f(x: Number) to Page<Number>` the field keeps its definition, parameter and semantic token. Its target cannot yet be used for nested selections or artifact generation. A missing or malformed type after `to` also preserves the field. For `field Root.f to { id }`, the parser reports the missing type at the group and parses the selection set. An absent clause still means an opaque field.

Before step 20 a missing target aborts the declaration.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub target_type: Option<WithSpan<EntityNameWrapper>>,

fn consume_to_target(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<EntityNameWrapper>>, WithSpan<AstError>>
```

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectableKind {
    Opaque,
    To(EntityName),
}
```

After step 20 `parse_selectable_declaration` calls `consume_to_target` without propagating its failure to the field. The parser reports the failure through the cursor and continues with directives, a description and the field's own selections. The keyword belongs to the field. Only a successfully parsed target has a type span. The compiler's reference walk and header checks enter only parsed annotations.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub target_type: Option<Result<WithSpan<TypeAnnotation>, ()>>,

fn consume_to_target(cursor: &mut ItemCursor<'_>) -> Option<Result<WithSpan<TypeAnnotation>, ()>>;
```

`selectable_kind_of_declaration` preserves the distinction between an absent clause, a failed target and a target whose name can be used. Hover and completion omit failed targets. Semantic highlighting treats a written `to` as a field with a target even on failure. Nested validation stops at a failed target. `selection_set_target` delegates to `selectable_target`. Planning and TypeScript generation propagate the same failure. Step 21 replaces the unsupported-list case with full type resolution.

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectableKind {
    Opaque,
    To(Result<EntityName, TargetTypeError>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TargetTypeError {
    #[error("The type after `to` did not parse.")]
    Unparsed,
    #[error("{}", ValidationError::UnsupportedIsoSyntax(IsoSyntax::TargetTypeArguments))]
    TypeArguments,
}

impl From<TargetTypeError> for Diagnostic {
    fn from(error: TargetTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
```
