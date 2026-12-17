use std::collections::BTreeMap;

use common_lang_types::{
    DeserializationError, EntityName, EntityNameAndSelectableName, RelativePathToSourceFile,
    SelectableName, SelectionName, ValueKeyName, VariableName,
};
use intern::Lookup;
use isograph_parser::{
    Argument, ArgumentList, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    IsographFieldDirectiveList, ListTypeAnnotation, NonConstantValue, SelectableDeclaration,
    Selection, SelectionSet, Slot, TypeAnnotation, UnionVariant, UnparsedChunkItems,
    VariableDeclaration, VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_if_unique};
use serde::Deserialize;
use span::{WithSpan, WithSpanPostfix};

use crate::directive_set::DirectiveSetError;
use crate::schema::{
    DefinitionsError, DuplicateSelectableError, entity_definitions, selectable_definitions,
    selectable_kind_of_declaration,
};
use crate::variable_type::{NonNullVariableType, VariableType, print_variable_type, variable_type};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsographDb, LiteralSpan,
    SelectableDeclarationDirectiveSet, WithFileSpan, WithLiteralSpan, directive_set,
    field_declaration, parsed_iso_literals_in_file,
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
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
    #[error("Naming variables `true`, `false` or `null` is not allowed.")]
    LiteralArgumentName,
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
    #[error("This object has more than one entry named `{0}`.")]
    DuplicateObjectKey(ValueKeyName),
    #[error("Expected non null input of type {}, found null", print_variable_type(.0))]
    NullForNonNull(Box<VariableType>),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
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
#[error("The `to` type of `{0}` did not parse.")]
pub struct UnparsedTargetTypeError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("Two selections in the selection set of `{field}` have the name or alias `{alias}`.")]
pub struct DuplicateAliasError {
    pub field: SelectableKey,
    pub alias: SelectionName,
}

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
                .flat_map(|parse| {
                    item_validation_errors(db, client, parse.item.item.item.reference())
                })
                .map(move |error| error.map_location(|location| location.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = WithSpan<ValidationError>> + 'a>;

fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ValidationError>> + 'a {
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => duplicate_entity_error(db, client, declaration.name)
            .into_iter()
            .chain(directive_set_error::<EmptyDirectiveSet>(
                declaration.directive_set.as_ref(),
            ))
            .boxed(),
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, declaration)
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
    };
    errors.map(|error| error.map_location(LiteralSpan))
}

fn directive_set_error<'a, T: Deserialize<'a>>(
    directives: Option<&'a WithSpan<IsographFieldDirectiveList>>,
) -> Option<WithSpan<ValidationError>> {
    let list = directives?;
    match directive_set::<T>(list.item.reference()) {
        Ok(_) | Err(DirectiveSetError::UnparsedArgument(_)) => None,
        Err(DirectiveSetError::Deserialization(error)) => ValidationError::DirectiveSet(error)
            .with_span(list.location)
            .wrap_some(),
    }
}

fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_definitions(db, client, name.item.0) {
        Err(DefinitionsError::Duplicated) => {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
                .with_span(name.location)
                .wrap_some()
        }
        Ok(_) | Err(DefinitionsError::Undefined) => None,
    }
}

fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ValidationErrors<'a> {
    let entity = declaration.parent_type.item.0;
    match entity_definitions(db, client, entity) {
        Err(DefinitionsError::Undefined) => std::iter::once(
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_type.location),
        )
        .boxed(),
        Ok(_) | Err(DefinitionsError::Duplicated) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
            };
            let duplicate = match selectable_definitions(db, client, key.entity, key.selectable) {
                Err(DefinitionsError::Duplicated) => ValidationError::DuplicateDefinition(
                    DuplicateDefinitionError::Selectable(DuplicateSelectableError(key)),
                )
                .with_span(declaration.name.location)
                .wrap_some(),
                Ok(_) | Err(DefinitionsError::Undefined) => None,
            };
            let targets = declaration.target_type.iter().flat_map(move |target_type| {
                named_types(target_type.item.reference())
                    .filter_map(move |name| pointer_target_error(db, client, name))
            });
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
        .scan(BTreeMap::new(), move |seen, variable| {
            let name = variable.item.name.reference();
            insert_if_unique(seen, name.item.0, name.location)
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
        .filter(|variable| {
            matches!(
                variable.item.name.item.0.lookup(),
                "true" | "false" | "null"
            )
        })
        .map(|variable| ValidationError::LiteralArgumentName.with_span(variable.item.name.location))
}

fn pointer_target_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_definitions(db, client, name.item.0) {
        Err(DefinitionsError::Undefined) => {
            ValidationError::UnknownEntity(UnknownEntityError(name.item.0))
                .with_span(name.location)
                .wrap_some()
        }
        Ok(_) | Err(DefinitionsError::Duplicated) => None,
    }
}

type NamedTypes<'a> = Box<dyn Iterator<Item = WithSpan<EntityNameWrapper>> + 'a>;

/// The named types are in source order.
fn named_types(annotation: &TypeAnnotation) -> NamedTypes<'_> {
    match annotation {
        TypeAnnotation::Named(named) => std::iter::once(named.name).boxed(),
        TypeAnnotation::List(list) => list_named_types(list),
        TypeAnnotation::Union(union) => union
            .0
            .iter()
            .flat_map(|variant| -> NamedTypes<'_> {
                match variant.item.reference() {
                    UnionVariant::Named(named) => std::iter::once(named.name).boxed(),
                    UnionVariant::List(list) => list_named_types(list),
                    UnionVariant::Null(_) => std::iter::empty().boxed(),
                }
            })
            .boxed(),
    }
}

fn list_named_types(list: &ListTypeAnnotation) -> NamedTypes<'_> {
    list.inner
        .iter()
        .flat_map(|inner| named_types(inner.item.reference()))
        .boxed()
}

fn entrypoint_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.0;
    match entity_definitions(db, client, entity) {
        Err(DefinitionsError::Undefined) => {
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_type.location)
                .wrap_some()
        }
        Ok(_) | Err(DefinitionsError::Duplicated) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
            };
            match selectable_definitions(db, client, key.entity, key.selectable) {
                Err(DefinitionsError::Undefined) => {
                    ValidationError::UnknownSelectable(UnknownSelectableError(key))
                        .with_span(declaration.name.location)
                        .wrap_some()
                }
                Ok(_) | Err(DefinitionsError::Duplicated) => None,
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
        .scan(BTreeMap::new(), |seen, selection| {
            let name = selection
                .item
                .reader_alias
                .as_ref()
                .unwrap_or(selection.item.name.reference());
            insert_if_unique(seen, name.item.0, name.location)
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
        Err(DefinitionsError::Undefined) => std::iter::once(
            ValidationError::UnknownSelectable(UnknownSelectableError(key))
                .with_span(selection.name.location),
        )
        .boxed(),
        Ok(declaration) => {
            let declaration = declaration.declaration.reference();
            let arguments = field_argument_errors(key, declaration, selection);
            let nested: ValidationErrors<'a> = match (
                selection.selection_set.as_ref(),
                selectable_kind_of_declaration(declaration).target_entity(),
            ) {
                (None, _) => std::iter::empty().boxed(),
                (Some(nested), None) => std::iter::once(
                    ValidationError::SelectionSetOnFieldWithoutTarget(
                        SelectionSetOnFieldWithoutTargetError(key),
                    )
                    .with_span(nested.location),
                )
                .boxed(),
                // The target type in the field's declaration did not parse, and
                // the declaration already has an error for that.
                (Some(_), Some(Err(_))) => std::iter::empty().boxed(),
                (Some(nested), Some(Ok(target))) => {
                    selection_set_errors(db, client, nested, target)
                }
            };
            arguments.chain(nested).boxed()
        }
        Err(DefinitionsError::Duplicated) => std::iter::empty().boxed(),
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
    match entity_definitions(db, client, target) {
        Ok(_) | Err(DefinitionsError::Duplicated) => {
            validate_selection_set(db, client, target, nested.item.reference()).boxed()
        }
        Err(DefinitionsError::Undefined) => std::iter::empty().boxed(),
    }
}

fn field_argument_errors<'a>(
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let field_variables = declaration.variable_definitions.as_ref();
    let passed = argument_slots(selection.arguments.as_ref());
    let too_many = declared_variables(field_variables)
        .ok()
        .into_iter()
        .flat_map(move |declared| {
            let declared = declared.len();
            passed.iter().skip(declared).map(move |argument| {
                ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                    field,
                    declared,
                    passed: passed.len(),
                })
                .with_span(argument.location)
            })
        });
    missing_field_arguments(field, declaration, selection)
        .map(move |missing| {
            ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
        })
        .chain(too_many)
        .chain(argument_value_errors(
            field_variables,
            selection.arguments.as_ref(),
        ))
}

fn declared_variables(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Result<Vec<&WithSpan<VariableDeclaration>>, &UnparsedChunkItems> {
    variables.map_or_else(
        || Vec::new().wrap_ok(),
        |list| every_item(list.item.0.reference()),
    )
}

type DefinitionSlot =
    WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>;
type ArgumentSlot = WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>;

fn definition_slots(variables: Option<&WithSpan<VariableDeclarationList>>) -> &[DefinitionSlot] {
    variables
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default()
}

fn argument_slots(arguments: Option<&WithSpan<ArgumentList>>) -> &[ArgumentSlot] {
    arguments
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default()
}

/// `field_variables` are the variables of the field that receives `arguments`.
fn argument_value_errors(
    field_variables: Option<&WithSpan<VariableDeclarationList>>,
    arguments: Option<&WithSpan<ArgumentList>>,
) -> Vec<WithSpan<ValidationError>> {
    let definitions = definition_slots(field_variables);
    let mut errors = Vec::new();
    argument_slots(arguments)
        .iter()
        .enumerate()
        .filter_map(|(index, argument)| (index, argument.item.as_ref().ok()?).wrap_some())
        .for_each(|(index, argument)| {
            let value = argument.item.item.0.reference();
            untyped_value_errors(value, &mut |error| errors.push(error));
            let expected = definitions
                .get(index)
                .and_then(|definition| definition.item.as_ref().ok())
                .and_then(|definition| variable_type(definition.item.item.type_.reference()));
            if let Some(expected) = expected {
                errors.extend(value_errors(value, expected.reference()));
            }
        });
    errors
}

/// Reports each object in `value` that has two entries of one key, which does
/// not depend on the type of the position of `value`.
fn untyped_value_errors(
    value: &WithSpan<NonConstantValue>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    match value.item.reference() {
        NonConstantValue::Variable(_)
        | NonConstantValue::String(_)
        | NonConstantValue::Integer(_)
        | NonConstantValue::Boolean(_)
        | NonConstantValue::Null(_) => {}
        NonConstantValue::Object(object) => {
            let mut seen = BTreeMap::new();
            items_that_parsed(object.0.reference()).for_each(|entry| {
                let name = entry.item.name.reference();
                if let Err(DuplicateKey(key)) =
                    insert_if_unique(&mut seen, name.item.0, name.location)
                {
                    report(ValidationError::DuplicateObjectKey(key).with_span(name.location));
                }
                untyped_value_errors(entry.item.value.reference(), report);
            });
        }
        NonConstantValue::List(list) => items_that_parsed(list.0.reference())
            .for_each(|item| untyped_value_errors(item.item.value.reference(), report)),
    }
}

/// String, integer, boolean and object literals have no errors, because no rule
/// says which entity such a literal belongs to.
fn value_errors<'a>(
    value: &'a WithSpan<NonConstantValue>,
    expected: &'a VariableType,
) -> ValidationErrors<'a> {
    match value.item.reference() {
        NonConstantValue::Null(_) => match expected {
            VariableType::Nullable(_) => std::iter::empty().boxed(),
            VariableType::NonNull(_) => std::iter::once(
                ValidationError::NullForNonNull(expected.clone().boxed()).with_span(value.location),
            )
            .boxed(),
        },
        NonConstantValue::List(list) => match expected {
            VariableType::NonNull(NonNullVariableType::List(item_type))
            | VariableType::Nullable(NonNullVariableType::List(item_type)) => {
                items_that_parsed(list.0.reference())
                    .flat_map(move |item| value_errors(item.item.value.reference(), item_type))
                    .boxed()
            }
            VariableType::NonNull(NonNullVariableType::Named(_))
            | VariableType::Nullable(NonNullVariableType::Named(_)) => std::iter::empty().boxed(),
        },
        NonConstantValue::Variable(_)
        | NonConstantValue::String(_)
        | NonConstantValue::Integer(_)
        | NonConstantValue::Boolean(_)
        | NonConstantValue::Object(_) => std::iter::empty().boxed(),
    }
}

/// The variables are in declaration order. The result is empty when an argument
/// of `selection` did not parse.
fn missing_field_arguments<'a>(
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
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
            definition_slots(declaration.variable_definitions.as_ref())
                .iter()
                .skip(passed.len())
                .filter_map(|definition| definition.item.as_ref().ok())
                .map(move |definition| MissingFieldArgument {
                    field,
                    variable: definition.item.item.name.item.0,
                })
        })
}
