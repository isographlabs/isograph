use std::collections::BTreeSet;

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
use prelude::Postfix;
use serde::Deserialize;
use span::{WithSpan, WithSpanPostfix};

use crate::directive_set::DirectiveSetError;
use crate::schema::{DefinitionsError, entity_definitions, selectable_definitions};
use crate::variable_type::{NonNullVariableType, VariableType, print_variable_type, variable_type};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsographDb, SelectableDeclarationDirectiveSet,
    directive_set, field_declaration, parsed_iso_literals_in_file,
};

/// A reference in an iso literal that the source declarations do not satisfy.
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
    UnknownFieldArgument(UnknownFieldArgument),
    #[error("This variable is not defined: ${0}")]
    UndefinedVariable(VariableName),
    #[error(
        "Mismatched type. Received ${}, with type {}, expected {}.",
        .0.variable,
        print_variable_type(.0.variable_type.reference()),
        print_variable_type(.0.expected.reference())
    )]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    #[error("Expected non null input of type {}, found null", print_variable_type(.0))]
    NullForNonNull(Box<VariableType>),
    /// A directive list that is not one of the sets its position accepts.
    #[error("{0}")]
    DirectiveSet(DeserializationError),
}

/// A selection whose response name, its alias or else its name, an earlier selection in the
/// same selection set has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A field with name or alias `{0}` has already been defined")]
pub struct DuplicateResponseName(pub SelectionName);

/// A selection of `field` that passes no value for `variable`, which has no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares `${variable}` with no default, and this selection does not pass it.")]
pub struct MissingFieldArgument {
    pub field: SelectableKey,
    pub variable: VariableName,
}

/// A variable a selection passes in a position whose type does not accept the variable's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableTypeMismatch {
    pub variable: VariableName,
    pub variable_type: VariableType,
    pub expected: VariableType,
}

/// An argument a selection passes to a `field` declaration that does not declare it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares no variable `${argument}`.")]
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

/// The type after `to` in the declaration of this field did not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("The `to` type of `{0}` did not parse.")]
pub struct UnparsedTargetTypeError(pub SelectableKey);

/// A selection in the selection set of this field did not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

/// The identity of a selectable: its parent entity and its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}")]
pub struct SelectableKey {
    pub entity: EntityName,
    pub selectable: SelectableName,
}

/// Validation errors of every iso literal in `path` as `client` reads it, as file-absolute spans.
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

/// The validation errors of one iso literal item, in literal-relative spans.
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

/// `DirectiveSet` on `directives` when the list is not a `T`.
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

/// `DuplicateDefinition` on `name` when more than one source file declaration defines it.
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

/// `field E.x { .. }`: `E` is defined, `E.x` is not duplicated, and the selection set
/// selects on `E`. Nothing under an undefined `E` is checked.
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

/// `UnknownEntity` on `name`, a type a `to` clause names, when it is not defined.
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

/// Every named type in `annotation`, in source order.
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

/// `entrypoint E.f`: `E` and `E.f` are defined.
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

/// The validation errors of `selection_set`, a selection set on `parent`, in literal-relative
/// spans. Each branch stops at its first error; sibling selections are still checked.
fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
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
            (!seen.insert(name.item.0))
                .to_option()
                .map(|()| {
                    ValidationError::DuplicateResponseName(DuplicateResponseName(name.item.0))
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
    let errors: ValidationErrors<'a> =
        match selectable_definitions(db, client, key.entity, key.selectable) {
            Err(DefinitionsError::Undefined) => std::iter::once(
                ValidationError::UnknownSelectable(UnknownSelectableError(key))
                    .with_span(selection.name.location),
            )
            .boxed(),
            Ok(selectable) => {
                let arguments = field_argument_errors(db, client, variables, key, selection);
                let nested: ValidationErrors<'a> =
                    match (selection.selection_set.as_ref(), selectable.target_entity()) {
                        (None, _) => std::iter::empty().boxed(),
                        (Some(nested), None) => std::iter::once(
                            ValidationError::SelectionSetOnFieldWithoutTarget(
                                SelectionSetOnFieldWithoutTargetError(key),
                            )
                            .with_span(nested.location),
                        )
                        .boxed(),
                        // The parse error of the declaration of the field reports this.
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

/// The errors of `nested`, a selection set on the entity named `target`. Nothing when `target`
/// is not defined: the declaration that names it reports that.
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

/// The errors of the arguments `selection` passes to the `field` declaration `field`, inside a
/// declaration whose variables are `variables`: each variable with no default it does not pass,
/// each argument the field does not declare, and the errors of the values.
fn field_argument_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    field: SelectableKey,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()
    .ok()
    .into_iter()
    .flat_map(move |declaration| {
        let field_variables = declaration.declaration.variable_definitions.as_ref();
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
                            variable.item.name.item.0.item.0.lookup()
                                != argument.item.name.item.0.lookup()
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
        missing_field_arguments(db, client, field, selection)
            .map(move |missing| {
                ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
            })
            .chain(unknown)
            .chain(argument_value_errors(
                field_variables,
                selection.arguments.as_ref(),
                variables,
            ))
    })
}

/// The variables that `variables` declares, in source order. `Err` holds the tokens of the
/// first declaration that did not parse.
fn declared_variables(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Result<Vec<&WithSpan<VariableDeclaration>>, &UnparsedChunkItems> {
    variables.map_or_else(
        || Vec::new().wrap_ok(),
        |list| every_item(list.item.0.reference()),
    )
}

/// The variables of a `field` declaration, with their types when they converted.
struct Scope(Vec<(VariableName, Option<VariableType>)>);

impl Scope {
    fn of(variables: Option<&WithSpan<VariableDeclarationList>>) -> Self {
        Scope(
            variables
                .iter()
                .flat_map(|list| items_that_parsed(list.item.0.reference()))
                .map(|variable| {
                    (
                        variable.item.name.item.0.item.0,
                        variable_type(variable.item.type_.reference()),
                    )
                })
                .collect(),
        )
    }
}

/// The errors of the values of `arguments`, passed to a `field` declaration whose variables are
/// `field_variables`, inside a `field` declaration whose variables are `variables`.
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

/// Whether a variable of `supplied` type is accepted in a position of `expected` type
/// (upstream's `variable_type_satisfies_argument_type`).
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

/// The errors of `value` in a position of `expected` type: a variable `scope` does not declare,
/// a variable whose type the position does not accept, and `null` in a non-null position. A
/// list literal in a list position is checked item by item. No rule says which entity a string,
/// integer, boolean or object literal belongs to, so those literals have no errors.
fn value_errors<'a>(
    scope: &'a Scope,
    value: &'a WithSpan<NonConstantValue>,
    expected: &'a VariableType,
) -> ValidationErrors<'a> {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let name = variable.0.item.0.item.0;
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

/// The variables of the `field` declaration `field` that have no default and that `selection`
/// does not pass, in declaration order. Empty when the declaration cannot be read, and when an
/// argument of `selection` did not parse.
fn missing_field_arguments<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    selection: &'a Selection,
) -> impl Iterator<Item = MissingFieldArgument> + 'a {
    field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()
    .ok()
    .into_iter()
    .flat_map(move |declaration| {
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
                    .declaration
                    .variable_definitions
                    .iter()
                    .flat_map(|list| items_that_parsed(list.item.0.reference()))
                    .filter(|variable| variable.item.default_value.is_none())
                    .map(|variable| variable.item.name.item.0.item.0)
                    .filter(move |name| {
                        passed
                            .iter()
                            .all(|argument| argument.item.name.item.0.lookup() != name.lookup())
                    })
                    .map(move |variable| MissingFieldArgument { field, variable })
            })
    })
}
