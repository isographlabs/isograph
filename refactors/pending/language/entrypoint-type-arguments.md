# Type arguments in an entrypoint

This specifies step 45 of [the integration plan](iso-types-integration.md#pr-45-the-parser-reads-an-entrypoints-record-type-and-type-arguments) on top of [field parents](field-parent-types.md). Upstream reads one identifier on either side of the period, then directives in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:105–135`. An iso entrypoint applies a field to a record type. In `entrypoint Page<Number>.printId<User>`, `Number` belongs to the record type and `User` to the field. The editor can navigate to each type. Until step 46 the compiler reports unsupported syntax at each parsed list and produces no executable key for that literal.

## Parser

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntrypointDeclaration {
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub parent_type: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

fn parse_type_dot_name<Parent>(
    cursor: &mut ItemCursor<'_>,
    name_role: DeclarationOrReference,
    parse_parent: impl FnOnce(&mut ItemCursor<'_>) -> Result<WithSpan<Parent>, WithSpan<AstError>>,
) -> Result<(WithSpan<Parent>, WithSpan<SelectableName>), WithSpan<AstError>> {
    let parent_type = parse_parent(cursor)?;
    cursor
        .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Period)))?;
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(name_role),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    (parent_type, name).wrap_ok()
}

fn parse_entrypoint(
    cursor: &mut ItemCursor<'_>,
) -> Result<EntrypointDeclaration, WithSpan<AstError>> {
    let (parent_type, name) =
        parse_type_dot_name(cursor, DeclarationOrReference::Reference, |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                Expectation::Token(NonBracketTokenKind::Identifier),
            )
            .map(|name| name.map(EntityNameWrapper))
        })?;
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    EntrypointDeclaration {
        parent_type,
        name: name.map(SelectableNameWrapper),
        directive_set,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntrypointDeclaration {
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(EntrypointDeclaration)]
    pub type_arguments: Option<Result<WithSpan<TypeArgumentList>, ()>>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

fn parse_type_dot_name(
    cursor: &mut ItemCursor<'_>,
    name_role: DeclarationOrReference,
) -> Result<(WithSpan<TypeAnnotation>, WithSpan<SelectableName>), WithSpan<AstError>> {
    let parent_type = parse_type_annotation(cursor)?;
    cursor
        .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Period)))?;
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(name_role),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    (parent_type, name).wrap_ok()
}

fn parse_entrypoint(
    cursor: &mut ItemCursor<'_>,
) -> Result<EntrypointDeclaration, WithSpan<AstError>> {
    let (parent_type, name) = parse_type_dot_name(cursor, DeclarationOrReference::Reference)?;
    let type_arguments = consume_type_argument_list(cursor);
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    EntrypointDeclaration {
        parent_type,
        name: name.map(SelectableNameWrapper),
        type_arguments,
        directive_set,
    }
    .wrap_ok()
}
```

Both declarations now use the same parent grammar. The field call drops its third argument, `parse_type_annotation`. A missing entrypoint parent produces the same type expectation as a missing field parent. The field name keeps its reference token on an entrypoint.

```rust
// from crates/isograph_parser/src/types.rs, before
fn type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, WithSpan<AstError>> {
    let name = parse_entity_name(cursor)?;
    let arguments = consume_type_list(
        cursor,
        Expectation::TypeAnnotation,
        type_annotation,
        |slots| TypeArgumentList(slots).boxed(),
    );
    TypeAnnotation { name, arguments }.wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/types.rs, after
fn type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, WithSpan<AstError>> {
    let name = parse_entity_name(cursor)?;
    let arguments = consume_type_argument_list(cursor)
        .map(|arguments| arguments.map(|list| list.map(Postfix::boxed)));
    TypeAnnotation { name, arguments }.wrap_ok()
}

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<TypeArgumentList>, ()>> {
    consume_type_list(cursor, Expectation::TypeAnnotation, type_annotation, TypeArgumentList)
}
```

The list has the same recovery as a type annotation. An absent list yields `None`, an unclosed or empty group yields `Some(Err(()))`, and a group with entries keeps its slots. Only a recursive annotation needs the box.

## Editor

Upstream navigates by the declared name in `isograph/crates/isograph_lsp/src/goto_definition.rs:229–245`. In i2 an annotation can also name a parameter of a containing entity declaration. The paths distinguish the field's own argument list from nested arguments of a type.

```rust
// from crates/isograph_parser/src/types.rs, before
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field(ok)]
    #[parent_from]
    pub arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = Box<TypeAnnotationPath<'a>>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeArgumentList(
    #[resolve_field]
    pub  NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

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

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, Box<TypeAnnotationPath<'a>>>;
```

```rust
// from crates/isograph_parser/src/types.rs, after
#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    #[from]
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    Entity(crate::EntityValuePath<'a>),
    Variant(crate::VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum TypeArgumentListParent<'a> {
    TypeAnnotation(Box<TypeAnnotationPath<'a>>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
}

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, TypeArgumentListParent<'a>>;
```

The derive on `TypeArgumentList` uses `TypeArgumentListParent<'a>`. The `arguments` field of `TypeAnnotation` replaces `#[parent_from]` with `#[parent_variant(TypeAnnotation)]`. The name path passes through the annotation, so `EntityNameWrapperParent` loses its direct entrypoint case. In `entity_or_selectable.rs`, `payload_declaration` previously recursed through every argument slot. It now recurses only through `TypeArgumentListParent::TypeAnnotation`. Both entrypoint parents return `None` for the enclosing entity declaration. The existing parser assertions follow these paths.

```rust
// from crates/isograph_compiler/src/references.rs, before
fn type_references(annotation: &TypeAnnotation) -> TypeNameIter<'_> {
    let arguments = annotation
        .arguments
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|argument| type_references(argument.item.reference()));
    std::iter::once(annotation.name).chain(arguments).boxed()
}

fn entrypoint_references(
    declaration: &EntrypointDeclaration,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>> {
    [
        entity_reference(declaration.parent_type),
        ReferenceTarget::Selectable(SelectableKey {
            entity: declaration.parent_type.item.0,
            selectable: declaration.name.item.0,
        })
        .with_span(declaration.name.location),
    ]
    .into_iter()
    .chain(
        declaration
            .directive_set
            .iter()
            .flat_map(directive_references),
    )
}
```

```rust
// from crates/isograph_compiler/src/references.rs, after
fn type_argument_references(list: &TypeArgumentList) -> impl Iterator<Item = WithSpan<EntityNameWrapper>> {
    items_that_parsed(list.0.reference())
        .flat_map(|argument| type_references(argument.item.reference()))
}

fn entrypoint_references(
    declaration: &EntrypointDeclaration,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>> {
    let field = ReferenceTarget::Selectable(SelectableKey {
        entity: declaration.parent_type.item.name.item.0,
        selectable: declaration.name.item.0,
    });
    type_references(declaration.parent_type.item.reference())
        .map(entity_reference)
        .chain(std::iter::once(field.with_span(declaration.name.location)))
        .chain(declaration.type_arguments.iter().flatten()
            .flat_map(|list| type_argument_references(list.item.reference()))
            .map(entity_reference))
        .chain(declaration.directive_set.iter().flat_map(directive_references))
}
```

The walk over parsed arguments moves from `type_references` into `type_argument_references` so both argument positions visit each parsed sibling in order. The selectable lookup in `selectable_for_path.rs` and token classification in `selectable_kinds.rs` read `parent_type.item.name` where they read `parent_type`.

## Validation and execution

The name checks in `entrypoint_declaration_error` use the same projection. An unknown parent highlights its name. Field lookup and directive checks are independent of argument syntax. The parent check moves from the field arm of `item_validation_errors` into a shared function. Each caller supplies the unsupported syntax for its own parent. A bare parent keeps the existing entity check.

```rust
// from crates/isograph_compiler/src/validation.rs, before
            let parent = match declaration.parent_type.item.arguments.as_ref() {
                Some(Ok(arguments))
                    if parse_error_in(arguments.location, parse_errors).is_none() =>
                {
                    unsupported(IsoSyntax::ParentTypeArguments, arguments.location).wrap_some()
                }
                Some(_) => None,
                None => struct_or_enum_reference_error(db, client, declaration.parent_name()),
            };

        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(struct_or_enum_reference_error(
                    db,
                    client,
                    declaration.parent_type,
                ))
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "type arguments of an entrypoint")]
    EntrypointTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}

fn parent_type_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &TypeAnnotation,
    syntax: IsoSyntax,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<WithSpan<ValidationError>> {
    match parent.arguments.as_ref() {
        Some(Ok(arguments)) if parse_error_in(arguments.location, parse_errors).is_none() => {
            unsupported(syntax, arguments.location).wrap_some()
        }
        Some(_) => None,
        None => struct_or_enum_reference_error(db, client, parent.name),
    }
}
```

The entrypoint arm also reports `EntrypointTypeArguments` for a parsed list after the field name. A parser error inside either list suppresses the interim diagnostic for that list only. `entrypoint_keys` supplies the execution plans and TypeScript artifacts. Like the existing check for broken directives, the guard applies to each occurrence before deduplication. `entrypoint Root.home` retains its key even if another literal reads `entrypoint Root.home<User>`. The plan of a bare field remains independent of the entrypoint literals.

```rust
// from crates/isograph_compiler/src/schema.rs, before
                SelectableKey {
                    entity: declaration.parent_type.item.0,
                    selectable: declaration.name.item.0,
                }
                .wrap_some()
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
if declaration.parent_type.item.arguments.is_some() || declaration.type_arguments.is_some() {
    return None;
}
SelectableKey {
    entity: declaration.parent_type.item.name.item.0,
    selectable: declaration.name.item.0,
}
.wrap_some()
```
