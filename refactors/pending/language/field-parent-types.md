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

## Step 38 starts with the field parent

Upstream looks up a client field's parent at the name and requires an object in `../isograph/crates/isograph_schema/src/process_client_field_declaration.rs:41–83`. In i2 a field can be on any record type, including a primitive. The selection set reads the parent, as in [the mental model](../../../docs-website/docs/design-docs/mental-model.md#selectabledeclaration). The [field declaration rules](iso-types-algorithms.md#4-validate-field-declarations) require the same type resolution for a field parent as for a parameter or target.

For `field Array.size` the error on `Array` gives the declared and supplied argument counts. For `field Gone.x(a: Missing) to Absent { y }` the user sees the three missing types. Checking `y` requires a record type. For `field Box<Missing, 5>.x` the parser reports the number and the compiler checks the name `Box` and the intact argument `Missing`. The broken application gives no arity error.

### Header diagnostics

`selectable_declaration_errors` passes a callback to `field_header_check` following `check_arguments` in `crates/isograph_compiler/src/check_value.rs:48–57`. The return value is the resolved parent when the current field key can represent it. Errors in other annotations leave that record available. The parent's type parameter scope is empty until step 42, so a resolved parent is an `EntityType`. An unparsed application keeps the name check from step 37. The intact arguments use the same recovery as the parameters and target.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Vec<WithSpan<ValidationError>> {
    let mut problems = Vec::new();
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.as_ref().ok())
        .filter(|slot| slot.extra.is_none())
        .map(|slot| slot.item.item.type_.reference())
        .chain(declaration.target_type.iter().flatten())
        .for_each(|annotation| {
            check_parsed_annotations(annotation, errors, &mut |parsed| {
                resolve_type(db, client, parsed, &mut |error| problems.push(error));
            });
        });
    problems
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<EntityType> {
    let annotation = declaration.parent_type.reference();
    let parent = if annotation_is_unparsed(annotation, errors).is_some() {
        let name = declaration.parent_name();
        if let Err(problem) = entity_validity(db, client, name.item.0) {
            report(problem.validation_error().with_span(name.location));
        }
        check_parsed_annotations(annotation, errors, &mut |parsed| {
            resolve_type(db, client, parsed, report);
        });
        None
    } else {
        let resolved = resolve_type(db, client, annotation, report);
        if let Some(Ok(arguments)) = annotation.item.arguments.as_ref() {
            report(
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParentTypeArguments)
                    .with_span(arguments.location),
            );
            None
        } else {
            resolved
        }
    };
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.as_ref().ok())
        .filter(|slot| slot.extra.is_none())
        .map(|slot| slot.item.item.type_.reference())
        .chain(declaration.target_type.iter().flatten())
        .for_each(|annotation| {
            check_parsed_annotations(annotation, errors, &mut |parsed| {
                resolve_type(db, client, parsed, report);
            });
        });
    parent
}
```

### Selection checks

`item_validation_errors` delegates the header to `selectable_declaration_errors` so the parent resolves once. A parsed argument list still gets the interim diagnostic on the list until step 39. A resolved bare struct or enum still gets the interim diagnostic on its name until the artifacts convert the record type. When the parent is missing, malformed or uses unsupported type arguments, checking selections by the outer name would assume a record that has not resolved to a supported key. The selection walk takes the name of a resolved bare parent while fields use name keys. The editor keeps the outer name available directly from the parse.

```rust
// from crates/isograph_compiler/src/validation.rs, before
        IsoLiteralItem::Selectable(declaration) => {
            let parent = match declaration.parent_type.item.arguments.as_ref() {
                Some(Ok(arguments)) if parse_error_in(arguments.location, parse_errors).is_none() =>
                {
                    unsupported(IsoSyntax::ParentTypeArguments, arguments.location).wrap_some()
                }
                Some(_) => None,
                None => struct_or_enum_reference_error(db, client, declaration.parent_name()),
            };
            parent
                .into_iter()
                .chain(field_header_check(db, client, declaration, parse_errors))
                .chain(selectable_declaration_errors(
                    db,
                    client,
                    site,
                    declaration,
                    parse_errors,
                ))
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, site, declaration, parse_errors)
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
```
```rust
// from crates/isograph_compiler/src/validation.rs, before
fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &'a SelectableDeclaration,
    parse_errors: &'a [WithSpan<ParseError>],
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let entity = declaration.parent_name().item.0;
    let parent = entity_named(db, client, entity).as_ref();
    let key = SelectableKey {
        entity,
        selectable: declaration.name.item.0,
    };
    let location =
        DefinitionLocation::of_name(site.path, site.literal_start, declaration.name.location);
    let duplicate = selectable_definitions(db, client, key.entity, key.selectable)
        .is_some_and(|definitions| {
            definitions
                .later
                .iter()
                .any(|selectable| selectable.definition == location)
        })
        .to_option()
        .map(|()| {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
                DuplicateSelectableError(key),
            ))
            .with_span(declaration.name.location)
        });
    let selections = parent
        .ok()
        .and(declaration.selection_set.as_ref())
        .map(|selection_set| {
            let scope = if duplicate.is_some() {
                Scope {
                    field: key,
                    variables: None,
                    parse_errors,
                }
            } else {
                field_scope(db, client, key, parse_errors)
            };
            validate_selection_set(db, client, scope, entity, selection_set.item.reference())
        });
    parent
        .err()
        .map(|_| {
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_name().location)
        })
        .into_iter()
        .chain(duplicate)
        .chain(duplicate_argument_definition_errors(
            key,
            declaration.variable_definitions.as_ref(),
        ))
        .chain(literal_argument_name_errors(
            declaration.variable_definitions.as_ref(),
        ))
        .chain(selections.into_iter().flatten())
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &'a SelectableDeclaration,
    parse_errors: &'a [WithSpan<ParseError>],
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let mut problems = Vec::new();
    let parent = field_header_check(db, client, declaration, parse_errors, &mut |error| {
        problems.push(error)
    });
    if parent.is_some() {
        problems.extend(struct_or_enum_reference_error(
            db,
            client,
            declaration.parent_name(),
        ));
    }
    let key = SelectableKey {
        entity: declaration.parent_name().item.0,
        selectable: declaration.name.item.0,
    };
    let location =
        DefinitionLocation::of_name(site.path, site.literal_start, declaration.name.location);
    let duplicate = selectable_definitions(db, client, key.entity, key.selectable)
        .is_some_and(|definitions| {
            definitions
                .later
                .iter()
                .any(|selectable| selectable.definition == location)
        })
        .to_option()
        .map(|()| {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
                DuplicateSelectableError(key),
            ))
            .with_span(declaration.name.location)
        });
    let selections = parent
        .zip(declaration.selection_set.as_ref())
        .map(|(parent, selection_set)| {
            let scope = if duplicate.is_some() {
                Scope {
                    field: key,
                    variables: None,
                    parse_errors,
                }
            } else {
                field_scope(db, client, key, parse_errors)
            };
            validate_selection_set(
                db,
                client,
                scope,
                parent.name(),
                selection_set.item.reference(),
            )
        });
    problems
        .into_iter()
        .chain(duplicate)
        .chain(duplicate_argument_definition_errors(
            key,
            declaration.variable_definitions.as_ref(),
        ))
        .chain(literal_argument_name_errors(
            declaration.variable_definitions.as_ref(),
        ))
        .chain(selections.into_iter().flatten())
}
```

The existing field parent test checks the arity of a bare generic.

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs, before
    let error = ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::StructOrEnumReference);
```

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs, after
    let error = ValidationError::TypeArgumentCount(TypeArgumentCountError {
        entity: name("Array"),
        declared: 1,
        passed: 0,
    });
```

## Step 38 checks entrypoint records

Upstream looks up the field on the entrypoint parent in `../isograph/crates/isograph_schema/src/memoized/entrypoint_access.rs:42–70`. The [i2 entrypoint](../../../docs-website/docs/design-docs/mental-model.md#entrypoint) has a record type. At this step the user writes one name. The compiler resolves that name in an empty scope and applies its head to zero arguments before looking for the field. The parent check uses `named_type_head` and `entity_validity` as in `crates/isograph_compiler/src/declaration.rs:466–509`.

`entrypoint Option.x` reports the arity at `Option`. `entrypoint Gone.x` reports the missing entity and `entrypoint Broken.x` reports the invalid declaration when `Broken` has an invalid payload. A resolved record without the requested field gives an error at the field name. A defined field on a struct or enum keeps the temporary diagnostic until the record conversion in the artifacts.

`item_validation_errors` receives the first error of the record or its field from `entrypoint_declaration_error`. Directives keep an independent check.

```rust
// from crates/isograph_compiler/src/validation.rs, before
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
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
```

```rust
// from crates/isograph_compiler/src/validation.rs, before
fn entrypoint_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.0;
    match entity_named(db, client, entity) {
        Err(_) => ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.location)
            .wrap_some(),
        Ok(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
            };
            match selectable_definitions(db, client, key.entity, key.selectable) {
                None => ValidationError::UnknownSelectable(UnknownSelectableError(key))
                    .with_span(declaration.name.location)
                    .wrap_some(),
                Some(_) => None,
            }
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
fn entrypoint_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.0;
    let record = named_type_head(db, client, entity)
        .dereference()
        .and_then(|head| entity_validity(db, client, entity).map(|()| head))
        .map_err(NameProblem::validation_error)
        .and_then(|head| head.apply(Vec::new()).map_err(ValidationError::TypeArgumentCount));
    match record {
        Err(error) => error.with_span(declaration.parent_type.location).wrap_some(),
        Ok(record) => {
            let key = SelectableKey {
                entity: record.name(),
                selectable: declaration.name.item.0,
            };
            match selectable_definitions(db, client, key.entity, key.selectable) {
                None => ValidationError::UnknownSelectable(UnknownSelectableError(key))
                    .with_span(declaration.name.location)
                    .wrap_some(),
                Some(_) => struct_or_enum_reference_error(db, client, declaration.parent_type),
            }
        }
    }
}
```
