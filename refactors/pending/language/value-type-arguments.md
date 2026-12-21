# Type arguments on constructed values

This amends [steps 35 and 36](iso-types-integration.md#pr-35-the-parser-reads-the-type-arguments-of-a-value) and [the value checker](iso-types.md). The parser examples use `b42471ac7`. The checker examples use the shared constructor lookup from steps 30 and 32.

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
