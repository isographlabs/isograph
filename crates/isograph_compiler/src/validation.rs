use std::collections::BTreeSet;

use common_lang_types::{
    DeserializationError, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName, SelectionName, ValueKeyName, VariableName,
};
use intern::Lookup;
use iso_types::TypeParameterName;
use isograph_parser::{
    Argument, ArgumentList, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    IsographFieldDirectiveList, NonConstantValue, ParseError, SelectableDeclaration, Selection,
    SelectionSet, Slot, UnparsedChunkItems, VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::directive_set::DirectiveSetError;
use crate::schema::{
    DefinitionLocation, DuplicateSelectableError, EntityKeyword, SelectableKind, entity_named,
    named_type_head, selectable_definitions, selectable_kind_of_declaration,
};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsoLiteralStartIndex, IsographDb, LiteralSpan,
    SelectableDeclarationDirectiveSet, WithFileSpan, WithLiteralSpan, directive_set,
    field_argument_names, field_declaration, parsed_iso_literals_in_file,
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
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
    #[error("This object has more than one entry named `{0}`.")]
    DuplicateObjectKey(ValueKeyName),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
    #[error("Isograph does not support {0} yet.")]
    UnsupportedIsoSyntax(IsoSyntax),
}

/// The iso syntax that the parser reads and the compiler does not support yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "a struct, enum or generic type named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "type arguments in a parameter type")]
    ParameterTypeArguments,
    #[strum(to_string = "type arguments after `to`")]
    TargetTypeArguments,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "A selection in the selection set of `{field}` passes an object with more than one entry named `{key}`."
)]
pub struct DuplicateObjectKeyError {
    pub field: SelectableKey,
    pub key: ValueKeyName,
}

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
            struct_or_enum_reference_errors(db, client, declaration)
                .chain(parameter_type_argument_errors(declaration))
                .chain(
                    declaration
                        .target_type
                        .iter()
                        .flatten()
                        .filter_map(|target| {
                            let arguments = target.item.arguments.as_ref()?.as_ref().ok()?;
                            unsupported(IsoSyntax::TargetTypeArguments, arguments.location)
                                .wrap_some()
                        }),
                )
                .chain(selectable_declaration_errors(db, client, site, declaration))
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(struct_or_enum_reference_error(
                    db,
                    client,
                    declaration.parent_type,
                ))
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
    };
    errors.map(|error| error.map_location(LiteralSpan))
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

fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    unsupported_entity_reference(db, client, name.item.0)
        .map(|()| unsupported(IsoSyntax::StructOrEnumReference, name.location))
}

/// The `StructOrEnumReference` errors of the header of `declaration`.
fn struct_or_enum_reference_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let parameter_types = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .map(|variable| variable.item.type_.item.name);
    std::iter::once(declaration.parent_type)
        .chain(parameter_types)
        .chain(
            declaration
                .target_type
                .iter()
                .flatten()
                .map(|target| target.item.name),
        )
        .filter_map(move |name| struct_or_enum_reference_error(db, client, name))
}

fn parameter_type_argument_errors(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = WithSpan<ValidationError>> + '_ {
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter_map(|variable| {
            let arguments = variable.item.type_.item.arguments.as_ref()?.as_ref().ok()?;
            unsupported(IsoSyntax::ParameterTypeArguments, arguments.location).wrap_some()
        })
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
) -> ValidationErrors<'a> {
    let entity = declaration.parent_type.item.0;
    match entity_named(db, client, entity) {
        Err(_) => std::iter::once(
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_type.location),
        )
        .boxed(),
        Ok(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
            };
            let location = DefinitionLocation::of_name(
                site.path,
                site.literal_start,
                declaration.name.location,
            );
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
            let targets = declaration
                .target_type
                .as_ref()
                .and_then(|target| target.as_ref().ok())
                .and_then(|target| pointer_target_error(db, client, target.item.name));
            duplicate
                .into_iter()
                .chain(duplicate_argument_definition_errors(
                    key,
                    declaration.variable_definitions.as_ref(),
                ))
                .chain(literal_argument_name_errors(
                    declaration.variable_definitions.as_ref(),
                ))
                .chain(targets)
                .chain(
                    declaration
                        .selection_set
                        .iter()
                        .flat_map(move |selection_set| {
                            validate_selection_set(
                                db,
                                client,
                                entity,
                                selection_set.item.reference(),
                            )
                        }),
                )
                .boxed()
        }
    }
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

fn pointer_target_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_named(db, client, name.item.0) {
        Err(_) => ValidationError::UnknownEntity(UnknownEntityError(name.item.0))
            .with_span(name.location)
            .wrap_some(),
        Ok(_) => None,
    }
}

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

fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &'a SelectionSet,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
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
    duplicates.chain(selections().flat_map(move |selection| {
        validate_selection(db, client, parent, selection.item.reference())
    }))
}

fn validate_selection<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &'a Selection,
) -> ValidationErrors<'a> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    let field = EntityNameAndSelectableName {
        parent_entity_name: key.entity,
        selectable_name: key.selectable,
    };
    let errors: ValidationErrors<'a> = match field_declaration(db, client, field) {
        None => std::iter::once(
            ValidationError::UnknownSelectable(UnknownSelectableError(key))
                .with_span(selection.name.location),
        )
        .boxed(),
        Some(declaration) => {
            let declaration = declaration.declaration.reference();
            let arguments = field_argument_errors(
                key,
                field_argument_names(db, client, key.entity, key.selectable),
                selection,
            );
            let nested: ValidationErrors<'a> = match (
                selection.selection_set.as_ref(),
                selectable_kind_of_declaration(declaration),
            ) {
                (None, _) | (Some(_), SelectableKind::To(Err(_))) => std::iter::empty().boxed(),
                (Some(nested), SelectableKind::Opaque) => std::iter::once(
                    ValidationError::SelectionSetOnFieldWithoutTarget(
                        SelectionSetOnFieldWithoutTargetError(key),
                    )
                    .with_span(nested.location),
                )
                .boxed(),
                (Some(nested), SelectableKind::To(Ok(target))) => {
                    selection_set_errors(db, client, nested, target)
                }
            };
            arguments.chain(nested).boxed()
        }
    };
    directive_set_error::<EmptyDirectiveSet>(selection.directive_set.as_ref())
        .into_iter()
        .chain(errors)
        .boxed()
}

/// The result is empty when `target` is not defined, because the declaration
/// that names `target` reports that error.
fn selection_set_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a> {
    match entity_named(db, client, target) {
        Ok(_) => validate_selection_set(db, client, target, nested.item.reference()).boxed(),
        Err(_) => std::iter::empty().boxed(),
    }
}

fn field_argument_errors<'a>(
    field: SelectableKey,
    declared: &'a DiagnosticResult<Vec<VariableName>>,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    declared
        .as_ref()
        .ok()
        .into_iter()
        .flat_map(move |declared| argument_count_errors(field, declared, selection))
        .chain(argument_value_errors(selection.arguments.as_ref()))
}

fn argument_count_errors<'a>(
    field: SelectableKey,
    declared: &'a [VariableName],
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let passed = argument_slots(selection.arguments.as_ref());
    let too_many = passed.iter().skip(declared.len()).map(move |argument| {
        ValidationError::TooManyFieldArguments(TooManyFieldArguments {
            field,
            declared: declared.len(),
            passed: passed.len(),
        })
        .with_span(argument.location)
    });
    missing_field_arguments(field, declared, selection)
        .map(move |missing| {
            ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
        })
        .chain(too_many)
}

type ArgumentSlot = WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>;

fn argument_slots(arguments: Option<&WithSpan<ArgumentList>>) -> &[ArgumentSlot] {
    arguments
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default()
}

fn argument_value_errors(
    arguments: Option<&WithSpan<ArgumentList>>,
) -> Vec<WithSpan<ValidationError>> {
    let mut errors = Vec::new();
    items_that_parsed(argument_slots(arguments)).for_each(|argument| {
        untyped_value_errors(argument.item.0.reference(), &mut |error| errors.push(error));
    });
    errors
}

/// Reports each object in `value` that has two entries of one key, and each
/// integer that does not fit in an `i64`.
fn untyped_value_errors(
    value: &WithSpan<NonConstantValue>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    match value.item.reference() {
        NonConstantValue::Variable(_)
        | NonConstantValue::String(_)
        | NonConstantValue::Boolean(_) => {}
        NonConstantValue::Integer(integer) => {
            if integer.0.lookup().parse::<i64>().is_err() {
                report(ValidationError::IntegerDoesNotFitI64.with_span(value.location));
            }
        }
        NonConstantValue::Object(object) => {
            let mut seen = BTreeSet::new();
            items_that_parsed(object.0.reference()).for_each(|entry| {
                let name = entry.item.name.reference();
                if let Err(DuplicateKey(key)) = insert_into_set_if_unique(&mut seen, name.item.0) {
                    report(ValidationError::DuplicateObjectKey(key).with_span(name.location));
                }
                untyped_value_errors(entry.item.value.reference(), report);
            });
        }
        NonConstantValue::List(list) => items_that_parsed(list.0.reference())
            .for_each(|item| untyped_value_errors(item.item.value.reference(), report)),
    }
}

/// The variables are in declaration order. The result is empty when an argument
/// of `selection` did not parse.
fn missing_field_arguments<'a>(
    field: SelectableKey,
    declared: &'a [VariableName],
    selection: &'a Selection,
) -> impl Iterator<Item = MissingFieldArgument> + 'a {
    selection
        .arguments
        .as_ref()
        .map_or_else(
            || Vec::new().wrap_ok(),
            |arguments| every_item(arguments.item.0.reference()),
        )
        .ok()
        .into_iter()
        .flat_map(move |passed| {
            declared
                .iter()
                .skip(passed.len())
                .map(move |name| MissingFieldArgument {
                    field,
                    variable: name.dereference(),
                })
        })
}
