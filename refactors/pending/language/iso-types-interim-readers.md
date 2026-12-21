# Declaration readers while generic types are parsed

This amendment to steps 16, 18 and 20 of [iso types integration](iso-types-integration.md) specifies what each reader can answer before generic resolution. Upstream keeps the whole annotated variable type in `isograph/crates/isograph_lang_types/src/declarations/variable_declaration.rs:18` and a fallible target alongside the selectable's name and arguments in `isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:82-94`. The upstream grammar at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-854` has no generics. Here a parsed type can have a list that a reader cannot yet interpret. The file diagnostic points at the list. A dependent reader reports the same problem. Names, positions and counts stay available for independent queries.

## Step 16

`named_type_head` supplies arity to declaration lookup and the interim header diagnostic. It counts parameter slots, including malformed ones. Resolving the parameters still belongs to step 17. The first production traversal of a nonempty list of slots introduces the generalization of `items_that_parsed` in E8. Until then it keeps the slice signature.

Before the declaration parser change, every source entity has a fixed arity.

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
EntityContent::Declaration(_) => EntityHead { name, arity: 0 },
```

The declaration parser makes the arity available independently of the body.

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
EntityContent::Declaration(literal) => EntityHead {
    name,
    arity: literal.declaration.type_parameters.as_ref().map_or(0, |list| list.item.0.len()),
},
```

## Step 18

`field Root.f(x: String<Number>, y: String)` has two parameters. Validation can report missing arguments, and planning can assign variable positions. A request for the tuple type or a comparison involving the type of `x` fails with `ParameterTypeArguments`. Comparisons involving only `y` work.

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

After step 18 `field_argument_definitions` and `parameter_type_argument_errors` read the same result. The former preserves it for each first definition. The latter reports every occurrence, including duplicates. `parameters_type_module` propagates the error when it needs the tuple member type.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<EntityName, ParameterTypeArguments>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}", ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParameterTypeArguments))]
pub struct ParameterTypeArguments(pub LiteralSpan);

pub(crate) fn parameter_type(annotation: &TypeAnnotation) -> Result<EntityName, ParameterTypeArguments> {
    match annotation.arguments.as_ref() {
        Some(arguments) => ParameterTypeArguments(LiteralSpan(arguments.location)).wrap_err(),
        None => annotation.name.item.0.wrap_ok(),
    }
}

impl From<ParameterTypeArguments> for Diagnostic {
    fn from(error: ParameterTypeArguments) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
```

`composed_selection_set` and `Callee::expected` pass these results through to `compose_value`. Only the variable comparison needs both types. It propagates either failure as `InvalidDeclarationError::Lookup` before comparing the names.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct Received<'a> {
    type_: Result<EntityName, ParameterTypeArguments>,
    value: &'a ArgumentValue<PlanVariable>,
}

struct Expected {
    selected: SelectableKey,
    type_: Result<EntityName, ParameterTypeArguments>,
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

After step 20 `parse_selectable_declaration` calls `consume_to_target`. The outer span covers the clause beginning at `to`. The optional child exists only for a parsed type. The parser reports a failed annotation through the cursor and continues. A position on the keyword resolves to the clause, and a position on the type follows `TypeAnnotationParent::ToClause` through the clause to the field. The compiler's reference walk and header checks enter only parsed annotations.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub target_type: Option<WithSpan<ToClause>>,

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ToClause(
    #[resolve_field]
    #[parent_variant(ToClause)]
    pub Option<WithSpan<TypeAnnotation>>,
);

pub type ToClausePath<'a> = PositionResolutionPath<&'a ToClause, SelectableDeclarationPath<'a>>;

fn consume_to_target(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<ToClause>>
```

`selectable_kind_of_declaration` returns `UnresolvedTo` for an absent annotation in a written clause or an annotation with arguments. `target_entity` returns a name only for `To`. Hover and completion omit the target of `UnresolvedTo`, and semantic highlighting treats it as a field with `to`. Nested validation stops at the unresolved target. `selection_set_target` delegates to `selectable_target`, which reports the reason for failure. `declared_field` propagates the same failure before constructing a plan or a TypeScript overload. Step 21 replaces the unsupported-list case with full type resolution.

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectableKind {
    Opaque,
    To(EntityName),
    UnresolvedTo(TargetTypeError),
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
