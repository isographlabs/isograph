# Type arguments on constructed values

This amends [steps 35 and 36](iso-types-integration.md#pr-35-the-parser-reads-the-type-arguments-of-a-value) and [the value checker](../../pending/language/iso-types.md). The parser examples use `b42471ac7`. The checker examples use the shared constructor lookup from steps 30 and 32.

## Parse the type at a value

Upstream distinguishes variables by the dollar sign at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:593-610` and parses type annotations at `794-854`. Upstream GraphQL has no constructor with type arguments. In i2 an identifier followed by `<` starts a type in a value. An identifier without a constructor delimiter keeps its variable or boolean meaning. A type application followed by parentheses, braces or a period constructs a wrapper, a record or a variant respectively.

The syntax of `Option<Number>` in `Option<Number>.Some(1)` is identical to an annotation. The meaning of an omitted argument list depends on the position. The two value fields keep the name `ValueType`. An alias lets both positions use `parse_type_annotation`, its resolution paths, the reference walk and the type resolver. A second argument-list parent and a second annotation walker would each encode the same distinction already available in the annotation's parent. The parser records absence as `None`, an empty or unmatched list as `Some(Err(()))`, and a nonempty list with individual slots as `Some(Ok(list))`. A failed slot never shortens the argument list.

```rust
// from crates/isograph_parser/src/arguments.rs, before
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ValueTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ValueType {
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub name: WithSpan<EntityNameWrapper>,
}

#[derive(Debug)]
pub enum ValueTypeParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
pub type ValueType = TypeAnnotation;
```

```rust
// from crates/isograph_parser/src/types.rs, after
#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    #[from]
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    Entity(crate::EntityValuePath<'a>),
    Variant(crate::VariantValuePath<'a>),
}
```

The last two variants move from `ValueTypeParent`. The existing `TypeAnnotationPath` and `TypeAnnotation` variants of `EntityNameWrapperParent` and `IsographResolutionNode` replace their value-only counterparts. The parser removes the redundant path, parent, node and their exports. The LSP removes the redundant completion and navigation arms. The field and argument grammar continues to treat the name as an entity reference. In particular, `payload_declaration` in `crates/isograph_lsp/src/entity_or_selectable.rs` follows a nested type argument back to its enclosing annotation. Both new parents return `None`, even for a value in a directive on a generic type declaration. Only declaration payload annotations refer to the declaration's type parameters.

```rust
// from crates/isograph_parser/src/arguments.rs, before
let entity =
    cursor.spanning(|cursor| parse_entity_name(cursor).map(|name| ValueType { name }))?;
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
let entity = parse_type_annotation(cursor)?;
```

The two existing signatures stay the same. The identifier lookahead in `parse_non_constant_value` adds `BracketKind::Angle` to the two group cases and `ChunkContentItem::UnclosedAngle(_)` alongside the period case. The parser consumes the list in `parse_constructed_value`. Only the type grammar uses `parse_entity_name`, which becomes private to `types.rs`.

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_non_constant_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NonConstantValue>, WithSpan<AstError>>

fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>>
```

## Preserve a parsed qualifier during editing

Upstream propagates the parse failure for a missing value at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:587-590`. i2 recovers a parsed name when a required child is missing, as in `crates/isograph_parser/src/parse_iso_literal.rs:336-374`. The editor can navigate to `Size` in `Size.` and to both `Id` and `User` in `Id<User>`. The variant name change ships independently before step 35. The constructor payload change ships with step 35 because a written application can lack all three following delimiters.

```rust
// from crates/isograph_parser/src/arguments.rs, before
pub struct EntityValue {
    #[resolve_field]
    #[parent_variant(Entity)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    pub payload: WithSpan<ConstructorPayload>,
}

pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    #[parent_variant(Value)]
    pub variant: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
pub struct EntityValue {
    #[resolve_field]
    #[parent_variant(Entity)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field(ok)]
    pub payload: Result<WithSpan<ConstructorPayload>, ()>,
}

pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field(ok)]
    #[parent_variant(Value)]
    pub variant: Result<WithSpan<VariantNameWrapper>, ()>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}
```

`parse_constructed_value` reports the existing `Expectation::Constructor` or `Expectation::Variant` error to the cursor. The parser records no span for a missing child. A parenthesized payload following a missing variant name still has its own parsed values and references. The checker and `value_at_step` stop at a required child that failed to parse. An invalid value cannot enter an execution plan.

```rust
// from crates/isograph_compiler/src/references.rs, before
let name = std::iter::once(entity_reference(entity.entity.item.name));
match entity.payload.item.reference() {
```

```rust
// from crates/isograph_compiler/src/references.rs, after
let names = type_references(entity.entity.item.reference()).map(entity_reference);
let Ok(payload) = entity.payload.as_ref() else {
    return names.boxed();
};
match payload.item.reference() {
```

`value_references(value: &NonConstantValue) -> ReferenceIter<'_>` chains the same recursive `type_references` walk for a variant ahead of its optional payload. The walk includes all parsed argument names in selections and directives. It requires no entity lookup. A malformed argument does not hide names in the other slots.

## Interim validation

The compiler recognizes a written argument list in the shared constructor lookup in `crates/isograph_compiler/src/check_value.rs`. Step 35 returns no checked value when the list is present. The parser supplies errors for broken lists. For a parsed list the checker reports `ValidationError::UnsupportedIsoSyntax` on the angle group. The outer value has no prior validation error for this case.

```rust
// from crates/isograph_compiler/src/validation.rs, step 35
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "type arguments on a constructed value")]
    ValueTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}
```

The entity and variant arms of `check_value` pass the annotation and the current literal's parser errors. Only the present-list case changes in step 35.

```rust
// from crates/isograph_compiler/src/check_value.rs, before
fn check_entity<'db, 'ty, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: WithSpan<EntityNameWrapper>,
    expected: &'ty IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, &'ty [IsoType])>
```

```rust
// from crates/isograph_compiler/src/check_value.rs, step 35
fn check_entity<'db, 'ty, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: &WithSpan<ValueType>,
    parse_errors: &[WithSpan<ParseError>],
    expected: &'ty IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, &'ty [IsoType])>
```

## Check a written application

Upstream checks the value against the field parameter at `isograph/crates/isograph_schema/src/validate_argument_types.rs:143-174`. In i2 [the argument model](../../../docs-website/docs/design-docs/mental-model.md#arguments) puts the type check before the host. The compiler uses the same check to validate each selection and to build its plan. Step 36 removes `IsoSyntax::ValueTypeArguments`.

- `Id("u1")` against `Id<User>` resolves the name and borrows the expected arguments. If a valid name differs from the expected entity's name the compiler reports `NameMismatch` at the written name. A missing or invalid declaration still has its own error.
- `Id<User>("u1")` must resolve to the full expected type. `Id<Post>("u1")` reports `WrittenTypeMismatch` at the whole value. An application resolves to an `EntityType` because the value position has no local type parameters. Nested arguments and the outer name use the same `resolve_type` as a target. `Result<Option<Number>>.Ok(Option.None)` receives the existing arity diagnostic on the written application. Unknown or invalid declarations retain their own name spans.
- A parser error inside the annotation prevents comparison. The compiler checks intact child applications through `check_parsed_annotations`. A stray comma in `Box<,Number>(1)`, a missing close bracket or an empty list cannot supply contextual arguments. The failure of one value does not stop checks on its siblings.
- The plan uses the same entity name, variant name and checked data for a matching application and an omitted list. The runtime cannot observe the choice. A shape error shows exactly the arguments the constructor wrote, as in `Option<Number>.Some()`.

The existing `ValidationError::NameMismatch(NameMismatch)` accepts a name alone. The new sibling carries a resolved entity and the expected type. The prior shape errors use a bare `EntityName` at the four entity cases, in `Constructor::Entity` and in `QualifiedVariant::entity`. All six become `WrittenValueType`. An application already owns the arguments and has a canonical display implementation in `iso_types`. Storing the resolved application avoids a second list conversion and a duplicated entity name. The enum distinguishes omission from a supplied application throughout diagnostics. The compiler reexports both added types beside `NameMismatch`.

```rust
// from crates/isograph_compiler/src/validation.rs, step 36
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct WrittenTypeMismatch {
    pub found: EntityType,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum WrittenValueType {
    #[strum(transparent)]
    Name(EntityName),
    #[strum(transparent)]
    Applied(EntityType),
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum Constructor {
    #[strum(to_string = "{0}")]
    Entity(WrittenValueType),
    #[strum(to_string = "{0}")]
    Variant(QualifiedVariant),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}`.")]
    Unit(QualifiedVariant),
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(Constructor),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(WrittenValueType),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(WrittenValueType),
    #[error("`{0}` is a list, so its value is written `[<items>]`.")]
    List(WrittenValueType),
    #[error("`{0}` is an opaque entity, so it has no constructed value.")]
    Opaque(WrittenValueType),
}
```

`check_entity` gains the whole value's span for the mismatch and returns the written type alongside the existing two borrows. The payload checker borrows the expected arguments on both paths. Only diagnostics consume the written type. `check_variant` gains that type after the arguments, keeping its other parameters and return type from [step 32](value-checking.md). The member and entity names for the plan come from the same parsed qualifier. An invalid member or a missing payload yields no plan data.

```rust
// from crates/isograph_compiler/src/check_value.rs, step 36
fn check_entity<'db, 'ty, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: &WithSpan<ValueType>,
    parse_errors: &[WithSpan<ParseError>],
    location: Span,
    expected: &'ty IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, &'ty [IsoType], WrittenValueType)>

fn check_variant<TReport: FnMut(WithSpan<ValidationError>)>(
    variant: &VariantValue,
    location: Span,
    named: &NamedEntity,
    arguments: &[IsoType],
    written: WrittenValueType,
    report: &mut TReport,
    check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &IsoType,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<VariantArgumentValue<VariableName>>
```
