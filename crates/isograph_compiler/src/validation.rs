use std::collections::BTreeMap;

use common_lang_types::{
    ArgumentName, DeserializationError, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName, SelectionName, VariableName,
};
use intern::Lookup;
use isograph_parser::{
    ArgumentList, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    IsographFieldDirectiveList, ListTypeAnnotation, NonConstantValue, SelectableDeclaration,
    Selection, SelectionSet, TypeAnnotation, UnionVariant, UnparsedChunkItems, VariableDeclaration,
    VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_if_unique};
use serde::Deserialize;
use span::{WithSpan, WithSpanPostfix};

use crate::directive_set::DirectiveSetError;
use crate::schema::{
    DefinitionsError, entity_definitions, selectable_definitions, selectable_kind_of_declaration,
};
use crate::variable_type::{NonNullVariableType, VariableType, print_variable_type, variable_type};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsographDb, SelectableDeclarationDirectiveSet,
    directive_set, field_declaration, parsed_iso_literals_in_file,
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
    UnknownFieldArgument(UnknownFieldArgument),
    #[error("This variable is not defined: {0}")]
    UndefinedVariable(VariableName),
    #[error(
        "Mismatched type. Received {}, with type {}, expected {}.",
        .0.variable,
        print_variable_type(.0.variable_type.reference()),
        print_variable_type(.0.expected.reference())
    )]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableTypeMismatch {
    pub variable: VariableName,
    pub variable_type: VariableType,
    pub expected: VariableType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares no variable `{argument}`.")]
pub struct UnknownFieldArgument {
    pub field: SelectableKey,
    pub argument: ArgumentName,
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
    #[error("Field `{}.{}` is defined more than once.", .0.entity, .0.selectable)]
    Selectable(SelectableKey),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}")]
pub struct SelectableKey {
    pub entity: EntityName,
    pub selectable: SelectableName,
}

/// The error spans are byte offsets in the file.
#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithSpan<ValidationError>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| {
            let offset = extraction.iso_literal_start_index.0 as u32;
            parsed
                .item
                .as_ref()
                .map(|parse| item_validation_errors(db, client, parse.item.item.item.reference()))
                .unwrap_or_else(|_| std::iter::empty().boxed())
                .map(move |error| error.item.with_span(error.location.with_offset(offset)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = WithSpan<ValidationError>> + 'a>;

/// The error spans are byte offsets in the literal.
fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    item: &'a IsoLiteralItem,
) -> ValidationErrors<'a> {
    match item {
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
    }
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
                Err(DefinitionsError::Duplicated) => {
                    ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(key))
                        .with_span(declaration.name.location)
                        .wrap_some()
                }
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
                                declaration.variable_definitions.as_ref(),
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

/// The error spans are byte offsets in the literal.
fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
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
        validate_selection(db, client, variables, parent, selection.item.reference())
    }))
}

fn validate_selection<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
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
            let arguments = field_argument_errors(variables, key, declaration, selection);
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
                    selection_set_errors(db, client, variables, nested, target)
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
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a> {
    match entity_definitions(db, client, target) {
        Ok(_) | Err(DefinitionsError::Duplicated) => {
            validate_selection_set(db, client, variables, target, nested.item.reference()).boxed()
        }
        Err(DefinitionsError::Undefined) => std::iter::empty().boxed(),
    }
}

/// `variables` are the variables of the declaration that contains `selection`.
fn field_argument_errors<'a>(
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    let field_variables = declaration.variable_definitions.as_ref();
    let unknown = declared_variables(field_variables)
        .ok()
        .into_iter()
        .flat_map(move |declared| {
            selection
                .arguments
                .iter()
                .flat_map(|arguments| items_that_parsed(arguments.item.0.reference()))
                .filter(move |argument| {
                    declared.iter().all(|variable| {
                        variable.item.name.item.0.lookup() != argument.item.name.item.0.lookup()
                    })
                })
                .map(move |argument| {
                    ValidationError::UnknownFieldArgument(UnknownFieldArgument {
                        field,
                        argument: argument.item.name.item.0,
                    })
                    .with_span(argument.item.name.location)
                })
        });
    missing_field_arguments(field, declaration, selection)
        .map(move |missing| {
            ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
        })
        .chain(unknown)
        .chain(argument_value_errors(
            field_variables,
            selection.arguments.as_ref(),
            variables,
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

struct Scope(Vec<(VariableName, Option<VariableType>)>);

impl Scope {
    fn of(variables: Option<&WithSpan<VariableDeclarationList>>) -> Self {
        Scope(
            variables
                .iter()
                .flat_map(|list| items_that_parsed(list.item.0.reference()))
                .map(|variable| {
                    (
                        variable.item.name.item.0,
                        variable_type(variable.item.type_.reference()),
                    )
                })
                .collect(),
        )
    }
}

/// `field_variables` are the variables of the field that receives `arguments`,
/// and `variables` are the variables of the declaration that contains the
/// selection.
fn argument_value_errors(
    field_variables: Option<&WithSpan<VariableDeclarationList>>,
    arguments: Option<&WithSpan<ArgumentList>>,
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Vec<WithSpan<ValidationError>> {
    let declared = Scope::of(field_variables);
    let scope = Scope::of(variables);
    arguments
        .into_iter()
        .flat_map(|arguments| items_that_parsed(arguments.item.0.reference()))
        .flat_map(|argument| {
            let expected = declared.0.iter().find_map(|(name, type_)| {
                if name.lookup() == argument.item.name.item.0.lookup() {
                    type_.as_ref()
                } else {
                    None
                }
            });
            expected.into_iter().flat_map(|expected| {
                value_errors(scope.reference(), argument.item.value.reference(), expected)
            })
        })
        .collect()
}

/// This function follows upstream's `variable_type_satisfies_argument_type`.
fn variable_type_satisfies(supplied: &VariableType, expected: &VariableType) -> bool {
    match (supplied, expected) {
        (VariableType::Nullable(_), VariableType::NonNull(_)) => false,
        (
            VariableType::NonNull(supplied) | VariableType::Nullable(supplied),
            VariableType::NonNull(expected) | VariableType::Nullable(expected),
        ) => match (supplied, expected) {
            (NonNullVariableType::Named(supplied), NonNullVariableType::Named(expected)) => {
                supplied == expected
            }
            (NonNullVariableType::List(supplied), NonNullVariableType::List(expected)) => {
                variable_type_satisfies(supplied, expected)
            }
            (NonNullVariableType::Named(_), NonNullVariableType::List(_))
            | (NonNullVariableType::List(_), NonNullVariableType::Named(_)) => false,
        },
    }
}

/// String, integer, boolean and object literals have no errors, because no rule
/// says which entity such a literal belongs to.
fn value_errors<'a>(
    scope: &'a Scope,
    value: &'a WithSpan<NonConstantValue>,
    expected: &'a VariableType,
) -> ValidationErrors<'a> {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let name = variable.0;
            match scope.0.iter().find(|(declared, _)| *declared == name) {
                None => std::iter::once(
                    ValidationError::UndefinedVariable(name).with_span(value.location),
                )
                .boxed(),
                Some((_, None)) => std::iter::empty().boxed(),
                Some((_, Some(variable_type))) => {
                    if variable_type_satisfies(variable_type, expected) {
                        std::iter::empty().boxed()
                    } else {
                        std::iter::once(
                            ValidationError::VariableTypeMismatch(
                                VariableTypeMismatch {
                                    variable: name,
                                    variable_type: variable_type.clone(),
                                    expected: expected.clone(),
                                }
                                .boxed(),
                            )
                            .with_span(value.location),
                        )
                        .boxed()
                    }
                }
            }
        }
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
                    .flat_map(move |item| {
                        value_errors(scope, item.item.value.reference(), item_type)
                    })
                    .boxed()
            }
            VariableType::NonNull(NonNullVariableType::Named(_))
            | VariableType::Nullable(NonNullVariableType::Named(_)) => std::iter::empty().boxed(),
        },
        NonConstantValue::String(_)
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
            declaration
                .variable_definitions
                .iter()
                .flat_map(|list| items_that_parsed(list.item.0.reference()))
                .map(|variable| variable.item.name.item.0)
                .filter(move |name| {
                    passed
                        .iter()
                        .all(|argument| argument.item.name.item.0.lookup() != name.lookup())
                })
                .map(move |variable| MissingFieldArgument { field, variable })
        })
}
