use std::collections::BTreeSet;

use common_lang_types::{
    DeserializationError, EntityName, RelativePathToSourceFile, SelectableName, SelectionName,
    ValueKeyName, VariableName, VariantName,
};
use intern::Lookup;
use iso_types::{EntityType, IsoType, TypeParameterName};
use isograph_parser::{
    EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem, IsographFieldDirectiveList,
    ParseError, SelectableDeclaration, Selection, SelectionSet, TypeAnnotation,
    VariableDeclarationList, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{Scope, check_arguments, field_scope};
use crate::declaration::parse_error_in;
use crate::directive_set::DirectiveSetError;
use crate::field_declaration::field_header_check;
use crate::schema::{
    DefinitionLocation, DuplicateSelectableError, EntityKeyword, SelectableKind, entity_named,
    named_type_head, selectable_definitions, selectable_kind, selection_set_target,
};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsoLiteralStartIndex, IsographDb, LiteralSpan,
    SelectableDeclarationDirectiveSet, WithFileSpan, WithLiteralSpan, directive_set,
    field_argument_definitions, parsed_iso_literals_in_file,
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{0}")]
    LiteralMismatch(LiteralMismatch),
    #[error("{0}")]
    NotFinite(crate::NotFinite),
    #[error("{0}")]
    NameMismatch(NameMismatch),
    #[error("{0}")]
    WrittenTypeMismatch(WrittenTypeMismatch),
    #[error("`{}` declares no variant `{}`.", .0.entity, .0.variant)]
    UnknownVariant(QualifiedVariant),
    #[error("{0}")]
    ConstructorShape(ConstructorShapeMismatch),
    #[error("This record does not write the key `{0}`.")]
    MissingKey(ValueKeyName),
    #[error("The constructor of this record declares no key `{0}`.")]
    UnknownKey(ValueKeyName),
    #[error("This object has more than one entry named `{0}`.")]
    DuplicateObjectKey(ValueKeyName),
    #[error("{0}")]
    UndeclaredVariable(UndeclaredVariableError),
    #[error("{0}")]
    VariableTypeMismatch(VariableTypeMismatch),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
    #[error("{0}")]
    TypeArgumentCount(iso_types::TypeArgumentCountError),
    #[error("The type parameter `{0}` takes no type arguments.")]
    TypeParameterArguments(TypeParameterName),
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is declared more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("A payload in parentheses holds exactly one type, as in `(String)`.")]
    WrappedTypeCount,
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateRecordKey(ValueKeyName),
    #[error("This enum declares the variant `{0}` more than once.")]
    DuplicateVariant(iso_types::VariantName),
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
    UnknownSelectable(UnknownSelectableError),
    #[error("{0}")]
    DuplicateDefinition(DuplicateDefinitionError),
    #[error("{0}")]
    SelectionSetOnFieldWithoutTarget(SelectionSetOnFieldWithoutTargetError),
    #[error("{0}")]
    MissingFieldArgument(MissingFieldArgument),
    #[error("{0}")]
    DuplicateResponseName(DuplicateResponseName),
    #[error("{0}")]
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
    #[error("This integer does not fit in a 64-bit signed integer.")]
    IntegerDoesNotFitI64,
    #[error("Naming variables `true` or `false` is not allowed.")]
    LiteralArgumentName,
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
    #[error("Isograph does not support {0} yet.")]
    UnsupportedIsoSyntax(IsoSyntax),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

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

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` uses the variable `{variable}`, which it does not declare.")]
pub struct UndeclaredVariableError {
    pub field: SelectableKey,
    pub variable: VariableName,
}

/// The iso syntax that the parser reads and the compiler does not support yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "the type parameters after `field`")]
    ParentTypeParameters,
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "the type parameters of a field")]
    FieldTypeParameters,
    #[strum(to_string = "the type arguments of a selection")]
    SelectionTypeArguments,
    #[strum(to_string = "type arguments of an entrypoint")]
    EntrypointTypeArguments,
    #[strum(to_string = "a struct, enum or generic type as the parent of a field or an entrypoint")]
    StructOrEnumReference,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A field with name or alias `{0}` has already been defined")]
pub struct DuplicateResponseName(pub SelectionName);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares `{variable}`, and this selection does not pass it.")]
pub struct MissingFieldArgument {
    pub field: SelectableKey,
    pub variable: VariableName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares `{variable}` more than once.")]
pub struct DuplicateArgumentDefinition {
    pub field: SelectableKey,
    pub variable: VariableName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Too many arguments: `{field}` takes {declared}, and this selection passes {passed}.")]
pub struct TooManyFieldArguments {
    pub field: SelectableKey,
    pub declared: usize,
    pub passed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("Wrong number of arguments: `{field}` takes {declared}, and a selection passes {passed}.")]
pub struct ArgumentCountError {
    pub field: SelectableKey,
    pub declared: usize,
    pub passed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Entity `{0}` is not defined.")]
pub struct UnknownEntityError(pub EntityName);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{}.{}` is not defined.", .0.entity, .0.selectable)]
pub struct UnknownSelectableError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DuplicateDefinitionError {
    #[error("Entity `{0}` is defined more than once.")]
    Entity(EntityName),
    #[error("{0}")]
    Selectable(DuplicateSelectableError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{}.{}` has no target to select into.", .0.entity, .0.selectable)]
pub struct SelectionSetOnFieldWithoutTargetError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}")]
pub struct SelectableKey {
    pub entity: EntityName,
    pub selectable: SelectableName,
}

#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ValidationError>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| {
            let start = extraction.iso_literal_start_index;
            parsed
                .item
                .as_ref()
                .into_iter()
                .flat_map(move |parse| {
                    let site = LiteralSite {
                        path,
                        literal_start: start,
                    };
                    item_validation_errors(
                        db,
                        client,
                        site,
                        parse.item.item.item.reference(),
                        parsed.errors.as_slice(),
                    )
                })
                .map(move |error| error.map_location(|location| location.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = WithSpan<ValidationError>> + 'a>;

/// The literal that holds an item.
#[derive(Clone, Copy)]
struct LiteralSite {
    path: RelativePathToSourceFile,
    literal_start: IsoLiteralStartIndex,
}

fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    item: &'a IsoLiteralItem,
    parse_errors: &'a [WithSpan<ParseError>],
) -> impl Iterator<Item = WithLiteralSpan<ValidationError>> + 'a {
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => {
            duplicate_entity_error(db, client, site, declaration.name)
                .map_or_else(
                    || {
                        crate::declaration::declaration_errors(
                            db,
                            client,
                            declaration,
                            parse_errors,
                        )
                    },
                    Postfix::wrap_vec,
                )
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
        IsoLiteralItem::Selectable(declaration) => {
            let parent = parent_type_error(
                db,
                client,
                declaration.parent_type.item.reference(),
                IsoSyntax::ParentTypeArguments,
                parse_errors,
            );
            declaration
                .parent_type_parameters
                .iter()
                .filter_map(|list| {
                    unsupported_list(IsoSyntax::ParentTypeParameters, list, parse_errors)
                })
                .chain(parent)
                .chain(declaration.type_parameters.iter().filter_map(|list| {
                    unsupported_list(IsoSyntax::FieldTypeParameters, list, parse_errors)
                }))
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
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(parent_type_error(
                    db,
                    client,
                    declaration.parent_type.item.reference(),
                    IsoSyntax::EntrypointTypeArguments,
                    parse_errors,
                ))
                .chain(declaration.type_arguments.iter().filter_map(|list| {
                    unsupported_list(IsoSyntax::EntrypointTypeArguments, list, parse_errors)
                }))
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
    };
    errors.map(|error| error.map_location(LiteralSpan))
}

fn unsupported_list<T>(
    syntax: IsoSyntax,
    list: &Result<WithSpan<T>, ()>,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<WithSpan<ValidationError>> {
    let list = list.as_ref().ok()?;
    parse_error_in(list.location, parse_errors)
        .is_none()
        .to_option()
        .map(|()| unsupported(syntax, list.location))
}

fn unsupported(syntax: IsoSyntax, location: Span) -> WithSpan<ValidationError> {
    ValidationError::UnsupportedIsoSyntax(syntax).with_span(location)
}

pub fn unsupported_entity_reference<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<()> {
    let entity = entity_named(db, client, name).as_ref().ok()?;
    if entity.keyword == EntityKeyword::Entity
        && named_type_head(db, client, name)
            .as_ref()
            .is_ok_and(|head| head.apply(Vec::new()).is_ok())
    {
        return None;
    }
    ().wrap_some()
}

fn parent_type_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &TypeAnnotation,
    syntax: IsoSyntax,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<WithSpan<ValidationError>> {
    match parent.arguments.as_ref() {
        Some(arguments) => unsupported_list(syntax, arguments, parse_errors),
        None => struct_or_enum_reference_error(db, client, parent.name),
    }
}

fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    unsupported_entity_reference(db, client, name.item.0)
        .map(|()| unsupported(IsoSyntax::StructOrEnumReference, name.location))
}

fn directive_set_error<'a, T: Deserialize<'a>>(
    directives: Option<&'a WithSpan<IsographFieldDirectiveList>>,
) -> Option<WithSpan<ValidationError>> {
    let list = directives?;
    match directive_set::<T>(list.item.reference()) {
        Ok(_)
        | Err(DirectiveSetError::UnparsedDirective | DirectiveSetError::UnparsedArgument(_)) => {
            None
        }
        Err(DirectiveSetError::Deserialization(error)) => ValidationError::DirectiveSet(error)
            .with_span(list.location)
            .wrap_some(),
        Err(DirectiveSetError::IntegerDoesNotFitI64(span)) => ValidationError::IntegerDoesNotFitI64
            .with_span(span)
            .wrap_some(),
    }
}

/// The error of a declaration that is not the first definition of its name.
fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    let location = DefinitionLocation::of_name(site.path, site.literal_start, name.location);
    (entity_named(db, client, name.item.0)
        .as_ref()
        .ok()?
        .definition
        != location.wrap_some())
    .to_option()
    .map(|()| {
        ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
            .with_span(name.location)
    })
}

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
        .chain(declaration.selection_set.iter().flat_map(move |children| {
            selection_syntax_errors(children.item.reference(), parse_errors)
        }))
        .chain(selections.into_iter().flatten())
}

fn duplicate_argument_definition_errors<'a>(
    field: SelectableKey,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .scan(BTreeSet::new(), move |seen, variable| {
            let name = variable.item.name.reference();
            insert_into_set_if_unique(seen, name.item.0)
                .err()
                .map(|DuplicateKey(variable)| {
                    ValidationError::DuplicateArgumentDefinition(DuplicateArgumentDefinition {
                        field,
                        variable,
                    })
                    .with_span(name.location)
                })
                .wrap_some()
        })
        .flatten()
}

fn literal_argument_name_errors<'a>(
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter(|variable| matches!(variable.item.name.item.0.lookup(), "true" | "false"))
        .map(|variable| ValidationError::LiteralArgumentName.with_span(variable.item.name.location))
}

fn entrypoint_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.name.item.0;
    match entity_named(db, client, entity) {
        Err(_) => ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.item.name.location)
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

fn selection_syntax_errors<'a>(
    selection_set: &'a SelectionSet,
    parse_errors: &'a [WithSpan<ParseError>],
) -> ValidationErrors<'a> {
    let selections = || items_that_parsed(selection_set.0.reference());
    let duplicates = selections()
        .scan(BTreeSet::new(), |seen, selection| {
            let name = selection
                .item
                .reader_alias
                .as_ref()
                .unwrap_or(selection.item.name.reference());
            insert_into_set_if_unique(seen, name.item.0)
                .err()
                .map(|DuplicateKey(response_name)| {
                    ValidationError::DuplicateResponseName(DuplicateResponseName(response_name))
                        .with_span(name.location)
                })
                .wrap_some()
        })
        .flatten();
    duplicates
        .chain(selections().flat_map(move |item| {
            let selection = item.item.reference();
            selection
                .type_arguments
                .iter()
                .filter_map(move |list| {
                    unsupported_list(IsoSyntax::SelectionTypeArguments, list, parse_errors)
                })
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    selection.directive_set.as_ref(),
                ))
                .chain(selection.selection_set.iter().flat_map(move |children| {
                    selection_syntax_errors(children.item.reference(), parse_errors)
                }))
        }))
        .boxed()
}

fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'a>,
    parent: EntityName,
    selection_set: &'a SelectionSet,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    items_that_parsed(selection_set.0.reference()).flat_map(move |selection| {
        validate_selection(db, client, scope, parent, selection.item.reference())
    })
}

fn validate_selection<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'a>,
    parent: EntityName,
    selection: &'a Selection,
) -> ValidationErrors<'a> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    match selectable_kind(db, client, key.entity, key.selectable) {
        Err(_) => std::iter::once(
            ValidationError::UnknownSelectable(UnknownSelectableError(key))
                .with_span(selection.name.location),
        )
        .boxed(),
        Ok(kind) => {
            let mut arguments = Vec::new();
            if let Ok(declared) = field_argument_definitions(db, client, key.entity, key.selectable)
            {
                check_arguments(db, client, scope, key, declared, selection, &mut |error| {
                    arguments.push(error)
                });
            }
            let nested: ValidationErrors<'a> = match (selection.selection_set.as_ref(), kind) {
                (None, _) => std::iter::empty().boxed(),
                (Some(nested), SelectableKind::Opaque) => std::iter::once(
                    ValidationError::SelectionSetOnFieldWithoutTarget(
                        SelectionSetOnFieldWithoutTargetError(key),
                    )
                    .with_span(nested.location),
                )
                .boxed(),
                (Some(nested), SelectableKind::To(_)) => {
                    selection_set_target(db, client, key.entity, key.selectable)
                        .iter()
                        .flat_map(move |target| {
                            validate_selection_set(
                                db,
                                client,
                                scope,
                                target.dereference(),
                                nested.item.reference(),
                            )
                        })
                        .boxed()
                }
            };
            arguments.into_iter().chain(nested).boxed()
        }
    }
}
