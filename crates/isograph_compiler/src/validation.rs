mod expected_enum;
mod extra_arguments;
mod opaque_selection;

pub(crate) use expected_enum::ParentType;
pub use expected_enum::{EnumSelection, ExpectedEnumError, NonEnumType, TypeSource};
pub use extra_arguments::TooManyFieldArguments;
pub use opaque_selection::SelectionSetOnFieldWithoutTargetError;

pub use iso_value_check::{
    Constructor, ConstructorShapeMismatch, LiteralMismatch, NameMismatch, QualifiedVariant,
    WrittenTypeMismatch, WrittenValueType,
};
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DeserializationError, EntityName, RelativePathToSourceFile, SelectableName, SelectionName,
    ValueKeyName, VariableName, VariantName,
};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use iso_types::{IsoType, TypeParameterName};
use iso_value_check::MemberNames;
use isograph_parser::{
    ArmPattern, EntityNameWrapper, IsoLiteralItem, IsographFieldDirectiveList,
    IsographResolutionNode as Node, MatchArms, ParsedIsoLiteral, SelectableDeclaration, Selection,
    SelectionBody, SelectionItem, SelectionSet, TypeAnnotation, UnparsedChunkItems,
    VariableDeclarationList, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;
use span::{Span, WithSpan, WithSpanPostfix};

pub use crate::check_value::SelectedField;
use crate::check_value::{Scope, check_argument_values, check_arguments};
use crate::compiler_errors::LiteralSite;
use crate::directive_set::DirectiveSetError;
use crate::field_declaration::{field_header_check, variables_of_declaration};
use crate::resolve_selection::{
    enum_variants, field_key, loadable_resolution, resolve_field_type, resolve_selection,
    resolve_variant, wildcard_payload, written_arguments,
};
use crate::schema::{
    DefinitionLocation, DuplicateSelectableError, SourceIsoLiteralItem, entity_named,
    source_selectable_definitions,
};
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, FileDiagnostic, HostLanguage,
    IsoLiteralStartIndex, IsographDb, LiteralSpan, QuickFix, SelectableDeclarationDirectiveSet,
    directive_set, parsed_iso_literals_in_file,
};
use crate::{ParentMismatch, SelectionTypeArgumentCountError, fields_named};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{0}")]
    Standalone(crate::StandaloneDeclarationError),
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
    ExpectedEnum(ExpectedEnumError),
    #[error("This match needs an arm for `{0}`.")]
    MissingMatchArm(VariantName),
    #[error("This match already has an arm for `{0}`.")]
    DuplicateMatchArm(VariantName),
    #[error("The wildcard must be the last arm of the match.")]
    WildcardMustBeLast,
    #[error("`{0}` has no payload. Its selection set must be empty.")]
    UnitVariantSelection(common_lang_types::VariantName),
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
    #[error("The type name `{0}` must start with an uppercase letter.")]
    EntityNameInitial(EntityName),
    #[error("The variant name `{0}` must start with an uppercase letter.")]
    VariantNameInitial(iso_types::VariantName),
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
    #[error("A selection set needs an alias, like `details: {{ {0} }}`.")]
    SelectionSetWithoutAlias(SelectionName),
    #[error("{0}")]
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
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
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{selected}` expects `{expected}`, but `{field}` declares `{variable}` as `{variable_type}`."
)]
pub struct VariableTypeMismatch {
    pub field: SelectableKey,
    pub variable: VariableName,
    pub variable_type: IsoType,
    pub selected: SelectedField,
    pub expected: IsoType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Undeclared variable `{variable}` in `{field}`.")]
pub struct UndeclaredVariableError {
    pub field: SelectableKey,
    pub variable: VariableName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A field with name or alias `{0}` has already been defined")]
pub struct DuplicateResponseName(pub SelectionName);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Missing argument `{variable}` for `{field}`.")]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("Wrong number of arguments for `{field}`. Expected {declared}, got {passed}.")]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);

pub use crate::field_key::SelectableKey;

#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic<ValidationError>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| -> ValidationErrors<'_> {
            let site = LiteralSite {
                path,
                span: extraction.span(),
            };
            match extraction.declaration(parsed) {
                Err(error) => {
                    std::iter::once(site.diagnostic(error.map(ValidationError::Standalone))).boxed()
                }
                Ok(None) => std::iter::empty().boxed(),
                Ok(Some(item)) => item_validation_errors(db, client, site, item, parsed),
            }
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = FileDiagnostic<ValidationError>> + 'a>;

impl LiteralSite {
    fn start(self) -> IsoLiteralStartIndex {
        IsoLiteralStartIndex(self.span.0.start as usize)
    }

    fn diagnostic(self, error: WithSpan<ValidationError>) -> FileDiagnostic<ValidationError> {
        error
            .map_location(|location| LiteralSpan(location).in_file(self.start()))
            .to()
    }

    fn removal(
        self,
        source: SourceIsoLiteralItem<'_, impl HostLanguage, SelectableDeclaration>,
        span: Span,
        title: StringKey,
    ) -> QuickFix {
        QuickFix {
            title,
            span: LiteralSpan(span).in_file(self.start()),
            replacement: "".intern(),
            call: self,
            declaration: LiteralSite {
                path: source.path,
                span: source.extraction.span(),
            },
        }
    }
}

fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    let mut declarations = source_selectable_definitions(db, client, field);
    let source = declarations.next()?;
    declarations.next().is_none().to_option().map(|()| source)
}

fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    item: &'a IsoLiteralItem,
    parsed: &'a ParsedIsoLiteral,
) -> ValidationErrors<'a> {
    let parse_errors = parsed.errors.as_slice();
    match item {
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
                .map(move |error| site.diagnostic(error))
                .boxed()
        }
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, site, declaration, parsed)
                .chain(
                    directive_set_error::<SelectableDeclarationDirectiveSet>(
                        declaration.directive_set.as_ref(),
                    )
                    .map(|error| site.diagnostic(error)),
                )
                .boxed()
        }
        IsoLiteralItem::Loadable(declaration) => {
            let mut errors = Vec::new();
            loadable_resolution(db, client, declaration, parse_errors, &mut |error| {
                errors.push(error);
            });
            errors
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .map(move |error| site.diagnostic(error))
                .boxed()
        }
    }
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
    }
}

/// The error of a declaration that is not the first definition of its name.
fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    let location = DefinitionLocation::of_name(site.path, site.start(), name.location);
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
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = FileDiagnostic<ValidationError>> {
    let parse_errors = parsed.errors.as_slice();
    let mut problems = Vec::new();
    let (parent, parameters) =
        field_header_check(db, client, declaration, parse_errors, &mut |error| {
            problems.push(site.diagnostic(error));
        });
    let name = declaration.name.item.0;
    let key = parent.as_ref().map_or_else(
        || SelectableKey::bare(declaration.parent_name().item.0, name),
        |parent| field_key(name, parent),
    );
    let location = DefinitionLocation::of_name(site.path, site.start(), declaration.name.location);
    let candidate = fields_named(db, client, name)
        .iter()
        .find(|candidate| candidate.definition == location)
        .and_then(|field| field.parent.as_ref().ok());
    if let Some(candidate) = candidate {
        problems.extend(candidate.overlaps.iter().cloned().map(|overlap| {
            site.diagnostic(
                ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(overlap))
                    .with_span(declaration.name.location),
            )
        }));
    }
    duplicate_argument_definition_errors(key, declaration.variable_definitions.as_ref()).for_each(
        |(error, annotation)| {
            problems.push(site.diagnostic(error));
            let _ = resolve_field_type(
                db,
                client,
                parameters.as_slice(),
                annotation,
                parse_errors,
                &mut |error| {
                    problems.push(site.diagnostic(error));
                },
            );
        },
    );
    problems.extend(
        literal_argument_name_errors(declaration.variable_definitions.as_ref())
            .map(|error| site.diagnostic(error)),
    );
    let Some(selection_set) = declaration.selection_set.as_ref() else {
        return problems.into_iter();
    };
    selection_syntax_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
    let variables =
        variables_of_declaration(db, client, parameters.as_slice(), declaration, parse_errors);
    validate_selection_set(
        db,
        client,
        Scope {
            site,
            field: key,
            variables: variables.reference(),
            type_parameters: parameters.as_slice(),
            parse_errors,
        },
        parent.as_ref().map(|type_| ParentType {
            type_,
            type_source: None,
        }),
        selection_set.item.reference(),
        &mut |error| problems.push(error),
    );
    problems.into_iter()
}

pub(crate) fn duplicate_argument_definition_errors(
    field: SelectableKey,
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = (WithSpan<ValidationError>, &WithSpan<TypeAnnotation>)> {
    let mut seen = BTreeSet::new();
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter_map(move |variable| {
            let name = variable.item.name.reference();
            let DuplicateKey(duplicate) =
                insert_into_set_if_unique(&mut seen, name.item.0).err()?;
            let error = ValidationError::DuplicateArgumentDefinition(DuplicateArgumentDefinition {
                field,
                variable: duplicate,
            });
            (
                error.with_span(name.location),
                variable.item.type_.reference(),
            )
                .wrap_some()
        })
}

pub(crate) fn literal_argument_name_errors(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + '_ {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter_map(|variable| {
            let name = variable.item.name;
            variable_name_error(name.item.0).map(|error| error.with_span(name.location))
        })
}

pub fn variable_name_error(name: VariableName) -> Option<ValidationError> {
    matches!(name.lookup(), "true" | "false")
        .to_option()
        .map(|()| ValidationError::LiteralArgumentName)
}

fn selection_syntax_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    parsed.for_each_path(|path| match path.item {
        Node::SelectionSet(set) => {
            let mut seen = BTreeSet::new();
            items_that_parsed(set.inner.0.reference()).for_each(|selection| {
                if let Some(name) = selection.item.response_name()
                    && let Err(DuplicateKey(response_name)) =
                        insert_into_set_if_unique(&mut seen, name.item.0)
                {
                    let duplicate = DuplicateResponseName(response_name);
                    report(
                        ValidationError::DuplicateResponseName(duplicate).with_span(name.location),
                    );
                }
            });
        }
        Node::AliasedSelection(selection) => {
            let item = selection.inner.item.reference();
            if let SelectionItem::SelectionSet(set) = item.item.reference()
                && selection.inner.reader_alias.is_none()
            {
                let error = ValidationError::SelectionSetWithoutAlias(first_field_name(set));
                report(error.with_span(item.location));
            }
            let directive_set = item.item.directive_set();
            if let Some(error) = directive_set_error::<EmptyDirectiveSet>(directive_set) {
                report(error);
            }
        }
        _ => {}
    });
}

/// The name of the first field that the set selects, or `name`.
fn first_field_name(set: &SelectionSet) -> SelectionName {
    items_that_parsed(set.0.reference())
        .find_map(|selection| match selection.item.item.item.reference() {
            SelectionItem::Field(field) => field.name.item.0.wrap_some(),
            SelectionItem::Variant(_) | SelectionItem::SelectionSet(_) => None,
        })
        .unwrap_or_else(|| "name".intern().to())
}

/// `parent` is `None` when the type that the set selects on is not known. The
/// set is then checked for mistakes that do not depend on the type.
fn validate_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<ParentType<'_>>,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
) {
    let site = scope.site;
    let parsed = selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok());
    parsed.for_each(|slot| match slot.item.item.item.item.reference() {
        SelectionItem::Field(field) => {
            let extra = slot.extra.as_ref();
            validate_selection(db, client, scope, parent, field, extra, report);
        }
        SelectionItem::SelectionSet(set) => {
            validate_selection_set(db, client, scope, parent, set, report);
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name;
            let resolved = parent.and_then(|parent| {
                resolve_variant(db, client, parent, name.item.0, &mut |error| {
                    report(site.diagnostic(error.with_span(name.location)));
                })
            });
            let Ok(nested) = variant.selection_set.as_ref() else {
                return;
            };
            let target = match resolved.as_ref() {
                Some((_, None)) => {
                    if !nested.item.0.is_empty() {
                        report(
                            site.diagnostic(
                                ValidationError::UnitVariantSelection(name.item.0)
                                    .with_span(nested.location),
                            ),
                        );
                    }
                    return;
                }
                Some((_, Some(type_))) => ParentType {
                    type_,
                    type_source: TypeSource::Payload(name.item.0).wrap_some(),
                }
                .wrap_some(),
                None => None,
            };
            validate_selection_set(db, client, scope, target, nested.item.reference(), report);
        }
    });
}

fn validate_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<ParentType<'_>>,
    selection: &Selection,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
) {
    let site = scope.site;
    let nested = selection
        .selection_set
        .as_ref()
        .and_then(|nested| nested.as_ref().ok());
    let mut report_error = |error| report(site.diagnostic(error));
    let resolved = if let Some(parent) = parent {
        resolve_selection(
            db,
            client,
            scope.type_parameters,
            parent.type_,
            selection,
            scope.parse_errors,
            &mut report_error,
        )
    } else {
        let _ = written_arguments(
            db,
            client,
            scope.type_parameters,
            selection.type_arguments.as_ref(),
            scope.parse_errors,
            &mut report_error,
        );
        None
    };
    let Some(resolved) = resolved else {
        let selected = SelectedField::Unresolved(selection.name.item.0);
        check_argument_values(db, client, scope, selected, selection, &mut report_error);
        if let Some(nested) = nested {
            validate_body(db, client, scope, None, nested, report);
        }
        return;
    };
    let complete_selection = extra.is_none().to_option().map(|()| selection);
    match resolved.header.as_ref() {
        Ok(header) => {
            check_arguments(
                db,
                client,
                scope,
                resolved.field,
                header.parameters.as_slice(),
                selection,
                &mut site.argument_diagnostics(
                    db,
                    client,
                    complete_selection.and_then(|field| field.arguments.as_ref()),
                    scope.parse_errors,
                    report,
                ),
            );
        }
        Err(_) => {
            let selected = SelectedField::Resolved(resolved.field);
            check_argument_values(db, client, scope, selected, selection, &mut report_error);
        }
    }
    let Some(nested) = nested else {
        return;
    };
    let target = match resolved.record.as_ref() {
        Ok(None) => {
            report(
                SelectionSetOnFieldWithoutTargetError(resolved.field).diagnostic(
                    db,
                    client,
                    site,
                    complete_selection,
                    nested,
                    scope.parse_errors,
                ),
            );
            return;
        }
        Ok(Some(type_)) => selection
            .name
            .map(|name| ParentType {
                type_,
                type_source: TypeSource::Field(name.0).wrap_some(),
            })
            .wrap_some(),
        Err(_) => None,
    };
    validate_body(db, client, scope, target, nested, report);
}

/// `parent` is `None` when the type that the body selects on is not known.
pub(crate) fn validate_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<WithSpan<ParentType<'_>>>,
    body: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
) {
    let arms = match body.item.reference() {
        SelectionBody::Fields(set) => {
            let parent = parent.map(|parent| parent.item);
            return validate_selection_set(db, client, scope, parent, set, report);
        }
        SelectionBody::Match(arms) => arms,
    };
    let matched = parent.and_then(|parent| {
        let report = &mut |error: ValidationError| {
            report(scope.site.diagnostic(error.with_span(parent.location)));
        };
        enum_variants(db, client, parent.item, EnumSelection::Match, report)
            .map(|variants| (parent.item, variants))
    });
    let mut seen = BTreeSet::new();
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let ArmPattern::Variant(name) = pattern.item.reference() else {
            return;
        };
        if !seen.insert(name.0) {
            report(scope.site.diagnostic(
                ValidationError::DuplicateMatchArm(name.0).with_span(pattern.location),
            ));
        }
        let resolved = matched.and_then(|(parent, _)| {
            resolve_variant(db, client, parent, name.0, &mut |error| {
                report(scope.site.diagnostic(error.with_span(pattern.location)));
            })
        });
        let Ok(nested) = arm.item.body.as_ref() else {
            return;
        };
        let target = match resolved.as_ref() {
            Some((_, None)) => {
                return validate_unit_arm(name.0, nested, &mut |error| {
                    report(scope.site.diagnostic(error));
                });
            }
            Some((_, Some(type_))) => ParentType {
                type_,
                type_source: TypeSource::Payload(name.0).wrap_some(),
            }
            .with_span(pattern.location)
            .wrap_some(),
            None => None,
        };
        validate_body(db, client, scope, target, nested, report);
    });
    if let Some((target, nested)) = check_coverage(
        arms.with_span(body.location),
        matched.map(|(_, variants)| variants),
        seen.reference(),
        &mut |error| report(scope.site.diagnostic(error)),
    ) {
        let target = target.as_ref().map(|target| {
            target.as_ref().map(|type_| ParentType {
                type_,
                type_source: None,
            })
        });
        validate_body(db, client, scope, target, nested, report);
    }
}

fn validate_unit_arm(
    variant: VariantName,
    nested: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    if !matches!(nested.item.reference(), SelectionBody::Fields(set) if set.0.is_empty()) {
        report(ValidationError::UnitVariantSelection(variant).with_span(nested.location));
    }
}

/// Returns the type and the body of a last arm `_`. The type is `None` when the
/// variants that the arm handles are not known.
fn check_coverage<'a>(
    arms: WithSpan<&'a MatchArms>,
    variants: Option<&MemberNames<VariantName, Option<()>>>,
    seen: &BTreeSet<VariantName>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(Option<WithSpan<IsoType>>, &'a WithSpan<SelectionBody>)> {
    let slots = arms.item.0.as_slice();
    let (prefix, last) = slots.split_at(slots.len().saturating_sub(1));
    let misplaced = items_that_parsed(prefix)
        .filter(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)))
        .inspect(|arm| {
            report(ValidationError::WildcardMustBeLast.with_span(arm.item.pattern.location));
        })
        .count();
    let wildcard = items_that_parsed(last)
        .find(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)));
    let names = match variants {
        Some(MemberNames::Complete(names)) if slots.iter().all(|slot| slot.item.is_ok()) => {
            names.wrap_some()
        }
        _ => None,
    };
    let Some(arm) = wildcard else {
        if misplaced == 0 {
            names
                .into_iter()
                .flat_map(BTreeMap::keys)
                .filter(|name| !seen.contains(*name))
                .for_each(|variant| {
                    report(ValidationError::MissingMatchArm(*variant).with_span(arms.location));
                });
        }
        return None;
    };
    let body = arm.item.body.as_ref().ok()?;
    let Some(names) = names else {
        return (None, body).wrap_some();
    };
    let target = wildcard_payload(names, seen)
        .inspect_err(|unit| {
            validate_unit_arm(unit.dereference(), body, report);
        })
        .ok()?
        .with_span(arm.item.pattern.location);
    (target.wrap_some(), body).wrap_some()
}
