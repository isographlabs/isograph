use std::collections::BTreeSet;

use common_lang_types::{
    DeserializationError, EntityName, RelativePathToSourceFile, SelectableName, SelectionName,
    ValueKeyName, VariableName, VariantName,
};
use intern::Lookup;
use iso_types::{EntityType, IsoType, TypeParameterName};
use isograph_parser::{
    EntityNameWrapper, IsoLiteralItem, IsographFieldDirectiveList, ParseError,
    SelectableDeclaration, SelectionSet, VariableDeclarationList, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;
use span::{WithSpan, WithSpanPostfix};

use crate::check_value::{Scope, check_arguments, field_scope};
use crate::directive_set::DirectiveSetError;
use crate::field_declaration::{field_header_check, field_parameters};
use crate::resolve_selection::{entrypoint_resolution, field_key, resolve_selection};
use crate::schema::{DefinitionLocation, DuplicateSelectableError, entity_named};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, IsoLiteralStartIndex, IsographDb, LiteralSpan,
    SelectableDeclarationDirectiveSet, WithFileSpan, WithLiteralSpan, directive_set,
    parsed_iso_literals_in_file,
};
use crate::{ParentMismatch, SelectionTypeArgumentCountError, fields_named};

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
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    SelectionTypeArgumentCount(SelectionTypeArgumentCountError),
    #[error("A field named `{0}` has an error in its declaration.")]
    InvalidSelectable(SelectableName),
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

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{record}.{field}` is not defined.")]
pub struct UnknownSelectableError {
    pub record: IsoType,
    pub field: SelectableName,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DuplicateDefinitionError {
    #[error("Entity `{0}` is defined more than once.")]
    Entity(EntityName),
    #[error("{0}")]
    Selectable(DuplicateSelectableError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
#[error("Field `{0}` has no target to select into.")]
pub struct SelectionSetOnFieldWithoutTargetError(pub SelectableKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

pub use crate::field_key::SelectableKey;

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
            selectable_declaration_errors(db, client, site, declaration, parse_errors)
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
        IsoLiteralItem::Entrypoint(declaration) => {
            let mut errors = Vec::new();
            entrypoint_resolution(db, client, declaration, parse_errors, &mut |error| {
                errors.push(error)
            });
            errors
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

fn selectable_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &SelectableDeclaration,
    parse_errors: &[WithSpan<ParseError>],
) -> impl Iterator<Item = WithSpan<ValidationError>> {
    let mut problems = Vec::new();
    let parent = field_header_check(db, client, declaration, parse_errors, &mut |error| {
        problems.push(error)
    });
    let name = declaration.name.item.0;
    let key = parent.as_ref().map_or_else(
        || SelectableKey::bare(declaration.parent_name().item.0, name),
        |parent| field_key(name, parent),
    );
    let location =
        DefinitionLocation::of_name(site.path, site.literal_start, declaration.name.location);
    let candidate = fields_named(db, client, name)
        .iter()
        .find(|candidate| candidate.definition == location)
        .and_then(|field| field.parent.as_ref().ok());
    if let Some(candidate) = candidate {
        problems.extend(candidate.overlaps.iter().cloned().map(|overlap| {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(overlap))
                .with_span(declaration.name.location)
        }));
    }
    problems.extend(duplicate_argument_definition_errors(
        key,
        declaration.variable_definitions.as_ref(),
    ));
    problems.extend(literal_argument_name_errors(
        declaration.variable_definitions.as_ref(),
    ));
    let Some(selection_set) = declaration.selection_set.as_ref() else {
        return problems.into_iter();
    };
    problems.extend(selection_syntax_errors(selection_set.item.reference()));
    if let Some(parent) = parent {
        let parameters = field_parameters(declaration);
        let scope = if candidate.is_some_and(|field| field.overlaps.is_empty()) {
            field_scope(db, client, key, parameters.as_slice(), parse_errors)
        } else {
            Scope {
                field: key,
                variables: None,
                type_parameters: parameters.as_slice(),
                parse_errors,
            }
        };
        validate_selection_set(
            db,
            client,
            scope,
            parent.reference(),
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
    }
    problems.into_iter()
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

fn selection_syntax_errors<'a>(selection_set: &'a SelectionSet) -> ValidationErrors<'a> {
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
            directive_set_error::<EmptyDirectiveSet>(selection.directive_set.as_ref())
                .into_iter()
                .chain(
                    selection.selection_set.iter().flat_map(move |children| {
                        selection_syntax_errors(children.item.reference())
                    }),
                )
        }))
        .boxed()
}

fn validate_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: &IsoType,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    items_that_parsed(selection_set.0.reference()).for_each(|item| {
        let selection = item.item.reference();
        let Some(resolved) = resolve_selection(
            db,
            client,
            scope.type_parameters,
            parent,
            selection,
            scope.parse_errors,
            report,
        ) else {
            return;
        };
        check_arguments(
            db,
            client,
            scope,
            resolved.field,
            resolved.parameters.as_slice(),
            selection,
            report,
        );
        if let Some(nested) = selection.selection_set.as_ref() {
            match resolved.record {
                None => report(
                    ValidationError::SelectionSetOnFieldWithoutTarget(
                        SelectionSetOnFieldWithoutTargetError(resolved.field),
                    )
                    .with_span(nested.location),
                ),
                Some(target) => validate_selection_set(
                    db,
                    client,
                    scope,
                    target.reference(),
                    nested.item.reference(),
                    report,
                ),
            }
        }
    });
}
