use std::collections::BTreeSet;

use common_lang_types::{
    DeserializationError, EntityName, EntityNameAndSelectableName, RelativePathToSourceFile,
    SelectableName, SelectionName, VariableName,
};
use intern::Lookup;
use isograph_parser::{
    Argument, ArgumentList, EntrypointDeclaration, IsoLiteralItem, IsographFieldDirectiveList,
    NonConstantValue, SelectableDeclaration, Selection, SelectionSet, Slot, UnparsedChunkItems,
    VariableDeclaration, VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::directive_set::DirectiveSetError;
use crate::iso_types::{
    LiteralSource, SelectionChecks, SelectionResolution, field_key, field_selection_checks,
    iso_field,
};
use crate::schema::{entity_definitions, selectable_definitions};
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
    SelectionSetOnFieldWithoutTarget(SelectionSetOnFieldWithoutTargetError),
    #[error("Isograph does not check {0} yet.")]
    UnsupportedIsoSyntax(IsoSyntax),
    #[error("{0}")]
    MissingFieldArgument(MissingFieldArgument),
    #[error("{0}")]
    DuplicateResponseName(DuplicateResponseName),
    #[error("This integer does not fit in a 64-bit signed integer.")]
    IntegerDoesNotFitI64,
    #[error("Naming variables `true` or `false` is not allowed.")]
    LiteralArgumentName,
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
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
#[error("Field `{}.{}` has no target to select into.", .0.entity, .0.selectable)]
pub struct SelectionSetOnFieldWithoutTargetError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

/// The iso syntax that the parser reads and the compiler does not check yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "type arguments")]
    TypeArguments,
    #[strum(to_string = "a float")]
    Float,
    #[strum(to_string = "a constructed value")]
    ConstructedValue,
    #[strum(to_string = "a list that writes its type")]
    TypedList,
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "the type parameters of a field")]
    FieldTypeParameters,
    #[strum(to_string = "the type arguments of a selection")]
    SelectionTypeArguments,
    #[strum(to_string = "the type arguments of an entrypoint")]
    EntrypointTypeArguments,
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
                    let source = LiteralSource {
                        path,
                        literal_start: start,
                    };
                    item_validation_errors(db, client, source, parse.item.item.item.reference())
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
    source: LiteralSource,
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ValidationError>> + 'a {
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => {
            directive_set_error::<EmptyDirectiveSet>(declaration.directive_set.as_ref())
                .into_iter()
                .boxed()
        }
        IsoLiteralItem::Selectable(declaration) => header_unsupported_syntax(declaration)
            .map(|syntax| syntax.map(ValidationError::UnsupportedIsoSyntax))
            .chain(selectable_declaration_errors(
                db,
                client,
                source,
                declaration,
            ))
            .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                declaration.directive_set.as_ref(),
            ))
            .boxed(),
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(entrypoint_syntax_errors(declaration))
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

/// The syntax in the header of a field that Isograph does not check yet.
pub(crate) fn header_unsupported_syntax(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = WithSpan<IsoSyntax>> + '_ {
    let type_parameters = [
        declaration.parent_type_parameters.as_ref(),
        declaration.type_parameters.as_ref(),
    ]
    .into_iter()
    .flatten()
    .map(|parameters| IsoSyntax::FieldTypeParameters.with_span(parameters.location));
    let parent = declaration
        .parent_type
        .item
        .arguments
        .as_ref()
        .map(|arguments| IsoSyntax::ParentTypeArguments.with_span(arguments.location));
    let types = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.slots.reference()))
        .map(|variable| variable.item.type_.reference())
        .chain(declaration.target_type.as_ref())
        .filter_map(|type_| type_.item.arguments.as_ref())
        .map(|arguments| IsoSyntax::TypeArguments.with_span(arguments.location));
    type_parameters.chain(parent).chain(types)
}

fn entrypoint_syntax_errors(
    declaration: &EntrypointDeclaration,
) -> impl Iterator<Item = WithSpan<ValidationError>> + '_ {
    declaration
        .parent_type
        .item
        .arguments
        .as_ref()
        .map(|arguments| arguments.location)
        .into_iter()
        .chain(
            declaration
                .type_arguments
                .as_ref()
                .map(|arguments| arguments.location),
        )
        .map(|location| unsupported(IsoSyntax::EntrypointTypeArguments, location))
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
        Err(DirectiveSetError::IntegerDoesNotFitI64(span)) => ValidationError::IntegerDoesNotFitI64
            .with_span(span)
            .wrap_some(),
    }
}

/// The selection set is checked against the selection checks of the field
/// that `source` declares, which a declaration with an error does not have.
fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
    declaration: &'a SelectableDeclaration,
) -> ValidationErrors<'a> {
    let checks = iso_field(db, client, source).and_then(|field| {
        field_selection_checks(db, client, field_key(field))
            .as_ref()
            .ok()?
            .as_ref()
    });
    literal_argument_name_errors(declaration.variable_definitions.as_ref())
        .chain(
            declaration
                .selection_set
                .iter()
                .flat_map(move |selection_set| {
                    validate_selection_set(db, client, checks, selection_set.item.reference())
                }),
        )
        .boxed()
}

fn literal_argument_name_errors<'a>(
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.slots.reference()))
        .filter(|variable| matches!(variable.item.name.item.0.lookup(), "true" | "false"))
        .map(|variable| ValidationError::LiteralArgumentName.with_span(variable.item.name.location))
}

fn entrypoint_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.name.item.0;
    match entity_definitions(db, client, entity) {
        None => ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.location)
            .wrap_some(),
        Some(_) => {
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

/// `checks` are the selection checks of `selection_set`. A selection after
/// the first of its alias is not checked against them.
fn validate_selection_set<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    checks: Option<&'a SelectionChecks>,
    selection_set: &'a SelectionSet,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    items_that_parsed(selection_set.0.reference())
        .scan(BTreeSet::new(), move |seen, selection| {
            let selection = selection.item.reference();
            let alias = selection
                .reader_alias
                .as_ref()
                .unwrap_or(selection.name.reference());
            let errors: ValidationErrors<'a> = match insert_into_set_if_unique(seen, alias.item.0) {
                Err(DuplicateKey(response_name)) => std::iter::once(
                    ValidationError::DuplicateResponseName(DuplicateResponseName(response_name))
                        .with_span(alias.location),
                )
                .boxed(),
                Ok(()) => checks
                    .and_then(|checks| checks.0.get(alias.item.0.reference()))
                    .and_then(|check| check.as_ref().ok())
                    .into_iter()
                    .flat_map(move |resolution| {
                        resolved_selection_errors(db, client, resolution, selection)
                    })
                    .boxed(),
            };
            directive_set_error::<EmptyDirectiveSet>(selection.directive_set.as_ref())
                .into_iter()
                .chain(selection.type_arguments.as_ref().map(|arguments| {
                    unsupported(IsoSyntax::SelectionTypeArguments, arguments.location)
                }))
                .chain(errors)
                .wrap_some()
        })
        .flatten()
}

/// The errors of the arguments and of the selection set of `selection`,
/// which resolves to `resolution`.
fn resolved_selection_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    resolution: &'a SelectionResolution,
    selection: &'a Selection,
) -> ValidationErrors<'a> {
    let field = resolution.field;
    let arguments: ValidationErrors<'a> = match field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    ) {
        Some(declaration) => {
            field_argument_errors(field, declaration.declaration.reference(), selection).boxed()
        }
        None => std::iter::empty().boxed(),
    };
    let nested: ValidationErrors<'a> = match (
        selection.selection_set.as_ref(),
        resolution.selection_set.as_ref(),
    ) {
        (Some(nested), Some(Ok(checks))) => {
            validate_selection_set(db, client, checks.wrap_some(), nested.item.reference()).boxed()
        }
        (Some(nested), Some(Err(error))) => std::iter::once(
            ValidationError::SelectionSetOnFieldWithoutTarget(error.dereference())
                .with_span(nested.location),
        )
        .boxed(),
        (None, _) | (Some(_), None) => std::iter::empty().boxed(),
    };
    arguments.chain(nested).boxed()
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
        .chain(argument_value_errors(selection.arguments.as_ref()))
}

fn declared_variables(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Result<Vec<&WithSpan<VariableDeclaration>>, &UnparsedChunkItems> {
    variables.map_or_else(
        || Vec::new().wrap_ok(),
        |list| every_item(list.item.slots.reference()),
    )
}

type DefinitionSlot =
    WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>;
type ArgumentSlot = WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>;

fn definition_slots(variables: Option<&WithSpan<VariableDeclarationList>>) -> &[DefinitionSlot] {
    variables
        .map(|list| list.item.slots.as_slice())
        .unwrap_or_default()
}

fn argument_slots(arguments: Option<&WithSpan<ArgumentList>>) -> &[ArgumentSlot] {
    arguments
        .map(|list| list.item.slots.as_slice())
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

/// Reports each integer in `value` that does not fit in an `i64`, and the
/// syntax in `value` that the compiler does not check yet.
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
        NonConstantValue::Float(_) => report(unsupported(IsoSyntax::Float, value.location)),
        NonConstantValue::Entity(_) | NonConstantValue::Variant(_) => {
            report(unsupported(IsoSyntax::ConstructedValue, value.location));
        }
        NonConstantValue::List(list) => {
            if let Some(type_) = list.type_.as_ref() {
                report(unsupported(IsoSyntax::TypedList, type_.location));
            }
            items_that_parsed(list.items.item.slots.reference())
                .for_each(|item| untyped_value_errors(item.item.value.reference(), report));
        }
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
            |arguments| every_item(arguments.item.slots.reference()),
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
