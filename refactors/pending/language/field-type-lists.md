# Type lists on fields and selections

These details amend [steps 41 and 43](iso-types-integration.md#pr-41-the-parser-reads-the-type-parameters-after-field) on the [field parent parser](field-parent-types.md). Both steps precede the type checker changes. The parser distinguishes an omitted list, an empty or unmatched list and a nonempty list with one slot per written item, as it does for entity declarations.

## Step 41

Upstream reads the parent identifier before the period and the field name at `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:171–187`. Iso fields can introduce the type parameters of their parent before that identifier. In `field<T> Page<T>.contains(item: T)` the parser reads the first `<T>` with the same function as in `entity Page<T>`. The following `Page<T>` remains one type annotation.

An inline `TypeParameterList` contains the first slot of a nonempty list. As with `TypeAnnotation::arguments`, the field stores a box only for a parsed list. The shared parameter parser still returns an inline list for an entity declaration. On the 64-bit development build, `IsoLiteralItem` occupies 304 bytes at step 41 and 320 bytes at step 43. Storing both lists inline would take 576 bytes.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
#[resolve_field(ok)]
pub type_parameters: Option<Result<WithSpan<TypeParameterList>, ()>>,

let (parent_type, name) = parse_type_dot_name(
    cursor,
    DeclarationOrReference::Declaration,
    parse_type_annotation,
)?;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, EntityDeclaration
#[resolve_field(ok)]
#[parent_variant(EntityDeclaration)]
pub type_parameters: Option<Result<WithSpan<TypeParameterList>, ()>>,

// SelectableDeclaration
#[resolve_field(ok)]
#[parent_variant(SelectableDeclaration)]
pub parent_type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,

fn consume_field_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<Box<TypeParameterList>>, ()>> {
    consume_type_parameter_list(cursor).map(|list| list.map(|spanned| spanned.map(Postfix::boxed)))
}

// parse_selectable_declaration
let parent_type_parameters = consume_field_type_parameter_list(cursor);
let (parent_type, name) = parse_type_dot_name(
    cursor,
    DeclarationOrReference::Declaration,
    parse_type_annotation,
)?;
```

```rust
// from crates/isograph_parser/src/types.rs, before
pub type TypeParameterListPath<'a> =
    PositionResolutionPath<&'a TypeParameterList, EntityDeclarationPath<'a>>;
```

```rust
// from crates/isograph_parser/src/types.rs, after
#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}

pub type TypeParameterListPath<'a> =
    PositionResolutionPath<&'a TypeParameterList, TypeParameterListParent<'a>>;
```

The derive on `TypeParameterList` takes that parent. The parser re-exports the parent for `entity_or_selectable_of_node`. The LSP keeps `DeclaredTypeParameter::named` for an entity declaration. A field parameter has its own semantic token and no navigation target until the field's parameter scope exists in step 42.

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, before
DeclaredTypeParameter::named(path.parent.parent.parent.inner, path.inner.0)
    .map(NavigationTarget::TypeParameter)
```

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after
match path.parent.parent.parent.reference() {
    TypeParameterListParent::EntityDeclaration(declaration) => {
        DeclaredTypeParameter::named(declaration.inner, path.inner.0)
            .map(NavigationTarget::TypeParameter)
    }
    TypeParameterListParent::SelectableDeclaration(_) => None,
}
```

## Step 43

Upstream parses variables immediately after a field name at `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:181–187` and arguments after a selection's alias and field name at lines 446–450. Iso fields can declare their own type parameters before the variables. A selection can pass types before its values. In `field Root.printId<T>(id: Id<T>)` and `alias: printId<User>(user)`, the two angle groups have different element types. The former declares names and the latter can refer to nested types.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
let variable_definitions = consume_variable_declaration_list(cursor);
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, SelectableDeclaration
#[resolve_field(ok)]
#[parent_variant(SelectableDeclaration)]
pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,

// parse_selectable_declaration
let type_parameters = consume_field_type_parameter_list(cursor);
let variable_definitions = consume_variable_declaration_list(cursor);
```

The field parser reads this list after `parse_type_dot_name` returns. The entrypoint also uses `parse_type_dot_name` and takes type arguments in step 45.

```rust
// from crates/isograph_parser/src/selections.rs, before
let arguments = consume_argument_list(cursor);
```

```rust
// from crates/isograph_parser/src/selections.rs, after, Selection
#[resolve_field(ok)]
#[parent_variant(Selection)]
pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,

// parse_selection
let type_arguments = consume_type_argument_list(cursor);
let arguments = consume_argument_list(cursor);
```

The selection and the type annotation share the existing type list parser. Both store the same boxed list. This keeps the type annotation finite and avoids reserving space for a nonempty list in every selection.

```rust
// from crates/isograph_parser/src/types.rs, before
#[resolve_field(ok)]
#[parent_from]
pub arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, Box<TypeAnnotationPath<'a>>>;

let arguments = consume_type_list(
    cursor,
    Expectation::TypeAnnotation,
    type_annotation,
    |slots| TypeArgumentList(slots).boxed(),
);
```

```rust
// from crates/isograph_parser/src/types.rs, after
#[resolve_field(ok)]
#[parent_variant(TypeAnnotation)]
pub arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,

#[derive(Debug)]
pub enum TypeArgumentListParent<'a> {
    TypeAnnotation(Box<TypeAnnotationPath<'a>>),
    Selection(crate::SelectionPath<'a>),
}

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, TypeArgumentListParent<'a>>;

let arguments = consume_type_argument_list(cursor);

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<Box<TypeArgumentList>>, ()>> {
    consume_type_list(
        cursor,
        Expectation::TypeAnnotation,
        type_annotation,
        |slots| TypeArgumentList(slots).boxed(),
    )
}
```

The derive on `TypeArgumentList` takes the new parent and the parser exports that parent. In `payload_declaration`, an annotation parent leads to the enclosing annotation as before. A selection ends the walk because its arguments do not belong to an entity declaration. Search includes parsed type names even if the selection has no resolved field. The existing `type_references` walk and the selection share the walk over one list.

```rust
// from crates/isograph_compiler/src/references.rs, before
.flat_map(|list| items_that_parsed(list.item.0.reference()))
.flat_map(|argument| type_references(argument.item.reference()))
```

```rust
// from crates/isograph_compiler/src/references.rs, after
fn type_argument_references(
    list: &TypeArgumentList,
) -> impl Iterator<Item = WithSpan<EntityNameWrapper>> {
    items_that_parsed(list.0.reference())
        .flat_map(|argument| type_references(argument.item.reference()))
}
```

## Interim diagnostics

File diagnostics and direct execution follow [step 37](field-parent-types.md). The validation error covers a parsed list. A parse error within the list suffices when the list is malformed. The selection reader rejects every written list before it returns a plan, including an invalid one. The guards run even if the field has no selection set or the selection has no value arguments. Name and target lookup remain available independently.

The header checks still look up each type name as an entity. If the project has no entity named `T`, the checker also reports an unknown entity at the parent in `field<T> T.describe` or the argument of `Id` in `field Root.printId<T>(id: Id<T>)`. Steps 42 and 44 resolve those names in the field's parameter scope.

```rust
// from crates/isograph_compiler/src/validation.rs, before
pub enum IsoSyntax {
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
pub enum IsoSyntax {
    #[strum(to_string = "the type parameters after `field`")]
    ParentTypeParameters,
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "the type parameters of a field")]
    FieldTypeParameters,
    #[strum(to_string = "the type arguments of a selection")]
    SelectionTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}

fn unsupported_list<T>(
    syntax: IsoSyntax,
    list: &Result<WithSpan<T>, ()>,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<WithSpan<ValidationError>>
```

`item_validation_errors` uses the helper for field headers. Step 41 adds `ParentTypeParameters`. Step 43 adds `FieldTypeParameters` and `SelectionTypeArguments`. The latter uses the same helper in `validate_selection`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
if literal.item.parent_type.item.arguments.is_some() {
    return Diagnostic::new(
        ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParentTypeArguments).to_string(),
        None,
    )
    .wrap_err();
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
fn unsupported(syntax: IsoSyntax) -> Diagnostic {
    Diagnostic::new(ValidationError::UnsupportedIsoSyntax(syntax).to_string(), None)
}

// selectable_reader_selection_set
if literal.item.parent_type_parameters.is_some() {
    return unsupported(IsoSyntax::ParentTypeParameters).wrap_err();
}
if literal.item.parent_type.item.arguments.is_some() {
    return unsupported(IsoSyntax::ParentTypeArguments).wrap_err();
}
if literal.item.type_parameters.is_some() {
    return unsupported(IsoSyntax::FieldTypeParameters).wrap_err();
}

// reader_selection
if selection.type_arguments.is_some() {
    return unsupported(IsoSyntax::SelectionTypeArguments).wrap_err();
}
```

## Selection diagnostics without a resolved parent

Upstream checks response names and descends through resolved targets in `isograph/crates/isograph_schema/src/validate_selection_sets.rs:68–85,352–374`. In i2 the editor can also diagnose duplicate response names, invalid selection directives and unsupported type argument lists inside a selection whose parent does not resolve. For example, `field Root.b { unknown { printId<User> } }` has an unknown field and a complete type argument list. The missing field prevents checking the arguments against a declaration. The parser already has the range of `<User>`.

Before the prefactor, `validate_selection_set` checks duplicate names and `validate_selection` checks directives in the same walk that looks up fields.

```rust
// from crates/isograph_compiler/src/validation.rs, before
fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'a>,
    parent: EntityName,
    selection_set: &'a SelectionSet,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a;
```

After the prefactor, `selectable_declaration_errors` calls `selection_syntax_errors` for each written selection set at the root of a field. The function visits each parsed child once, checks duplicate names within its own set and checks the directives on each selection. The original validation walk keeps its signature and checks only the parts that need a record. Step 43 adds a slice of parse errors to the syntax walk so that the walk can skip a list containing an existing parse error without skipping its siblings.

```rust
// from crates/isograph_compiler/src/validation.rs, after the prefactor
fn selection_syntax_errors(selection_set: &SelectionSet) -> ValidationErrors<'_>;
```

```rust
// from crates/isograph_compiler/src/validation.rs, after step 43
fn selection_syntax_errors<'a>(
    selection_set: &'a SelectionSet,
    parse_errors: &'a [WithSpan<ParseError>],
) -> ValidationErrors<'a>;
```
