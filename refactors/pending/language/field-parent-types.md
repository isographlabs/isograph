# Field parent annotations

## Step 37

Upstream parses one identifier before the period of a client field in `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:171–185` and the same for an entrypoint at lines 111–127. Iso fields can name an application such as `field Page<Number>.sum` or `field Option<Option<Cursor>>.flat`. The editor can navigate each of those type names while the user edits the field. The entrypoint grammar keeps one name until step 45.

### The identifier reader

The shared parser reads both identifiers with the same token check and diagnostic as `require_interned_identifier` in `crates/isograph_parser/src/arguments.rs`. The first change uses that helper before the two parent grammars diverge. The position, semantic role and expected token stay the same.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
fn parse_type_dot_name(
    cursor: &mut ItemCursor<'_>,
    name_role: DeclarationOrReference,
) -> Result<(WithSpan<EntityNameWrapper>, WithSpan<SelectableName>), WithSpan<AstError>> {
    let parent_type = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::Type(DeclarationOrReference::Reference),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    cursor
        .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Period)))?;
    let name = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::FieldName(name_role),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    (
        parent_type.interned().map(EntityNameWrapper),
        name.interned(),
    )
        .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
fn parse_type_dot_name(
    cursor: &mut ItemCursor<'_>,
    name_role: DeclarationOrReference,
) -> Result<(WithSpan<EntityNameWrapper>, WithSpan<SelectableName>), WithSpan<AstError>> {
    let parent_type = require_interned_identifier(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    cursor
        .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Period)))?;
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(name_role),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    (parent_type.map(EntityNameWrapper), name).wrap_ok()
}
```

### The field parent

The parent field previously held the location of the name alone.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
#[resolve_field]
#[parent_variant(SelectableDeclaration)]
pub parent_type: WithSpan<EntityNameWrapper>,

let (parent_type, name) = parse_type_dot_name(cursor, DeclarationOrReference::Reference)?;
let (parent_type, name) = parse_type_dot_name(cursor, DeclarationOrReference::Declaration)?;
```

The new parent retains the complete type, including nested arguments and failed slots. The outer name keeps its own span through the same `TypeAnnotation` as the target. The two calls supply the parser for the left side, following `parse_name_colon` in `arguments.rs`. An absent field parent now reports the same expectation as an absent type after `to`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectableDeclaration {
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field(ok)]
    #[parent_variant(SelectableDeclaration)]
    pub target_type: Option<Result<WithSpan<TypeAnnotation>, ()>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    pub description: Option<WithSpan<Description>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

impl SelectableDeclaration {
    pub fn parent_name(&self) -> WithSpan<EntityNameWrapper> {
        self.parent_type.item.name
    }
}

#[derive(Debug)]
pub enum EntityNameWrapperParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
    TypeAnnotation(TypeAnnotationPath<'a>),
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

// in parse_entrypoint
let (parent_type, name) = parse_type_dot_name(cursor, DeclarationOrReference::Reference, |cursor| {
    require_interned_identifier(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )
    .map(|name| name.map(EntityNameWrapper))
})?;

// in parse_selectable_declaration
let (parent_type, name) = parse_type_dot_name(
    cursor,
    DeclarationOrReference::Declaration,
    parse_type_annotation,
)?;
```

### Readers

The field index, `field_literal`, completion, selectable definitions, selection paths, semantic tokens and local field hover still ask for the outer name. In `schema.rs`, `field_declaration.rs`, `selectable_for_path.rs`, `selectable_kinds.rs`, `references.rs`, `validation.rs` and `hover.rs`, each field name read changes from `declaration.parent_type.item.0` to `declaration.parent_name().item.0`. Unknown-parent diagnostics change `declaration.parent_type.location` to `declaration.parent_name().location`. A missing `Page` highlights only `Page`. A nested argument has a separate reference.

```rust
// from crates/isograph_compiler/src/references.rs, before
std::iter::once(entity_reference(declaration.parent_type))
    .chain(variables)
```

```rust
// from crates/isograph_compiler/src/references.rs, after
type_references(declaration.parent_type.item.reference())
    .map(entity_reference)
    .chain(variables)
```

The interim field key has no type arguments. File diagnostics report that limitation once for a parsed application. Parsing errors inside the parent already identify malformed arguments. Bare parents keep the existing check for unsupported entities. Parameter, target and directive diagnostics keep their own checks.

```rust
// from crates/isograph_compiler/src/validation.rs, before
struct_or_enum_reference_error(db, client, declaration.parent_type)
    .into_iter()
    .chain(field_header_check(db, client, declaration, parse_errors))
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}

let parent = match declaration.parent_type.item.arguments.as_ref() {
    Some(Ok(arguments)) if parse_error_in(arguments.location, parse_errors).is_none() => {
        unsupported(IsoSyntax::ParentTypeArguments, arguments.location).wrap_some()
    }
    Some(_) => None,
    None => struct_or_enum_reference_error(db, client, declaration.parent_name()),
};
parent.into_iter().chain(field_header_check(db, client, declaration, parse_errors))
```

The execution plan and TypeScript field parameter artifact read `selectable_reader_selection_set`. That reader must reject a field with parent arguments even if it has no selection set. The name-only lookup stays available to editor operations.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
let Some(selection_set) = literal.item.selection_set.as_ref() else {
    return None.wrap_ok();
};
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
if literal.item.parent_type.item.arguments.is_some() {
    return Diagnostic::new(
        ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParentTypeArguments).to_string(),
        None,
    )
    .wrap_err();
}
let Some(selection_set) = literal.item.selection_set.as_ref() else {
    return None.wrap_ok();
};
```
