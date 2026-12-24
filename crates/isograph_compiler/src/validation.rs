mod directives;
mod expected_enum;
mod extra_arguments;
mod opaque_selection;

pub(crate) use directives::check_directives;
pub use directives::{MissingDirectiveArgument, TooManyDirectiveArguments, VariableInDirective};
pub(crate) use expected_enum::ParentType;
pub use expected_enum::{EnumSelection, ExpectedEnumError, NonEnumType, TypeSource};
pub use extra_arguments::TooManyFieldArguments;
pub(crate) use extra_arguments::extra_argument_removal;
pub use opaque_selection::SelectionSetOnFieldWithoutTargetError;
use opaque_selection::selection_set_removal;

pub use iso_value_check::{
    Constructor, ConstructorShapeMismatch, LiteralMismatch, NameMismatch, QualifiedVariant,
    WrittenTypeMismatch, WrittenValueType,
};
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, EntityName, IsographDirectiveName, RelatedInformation, RelativePathToSourceFile,
    SelectableName, SelectionName, ValueKeyName, VariableName, VariantName,
};
use indexmap::IndexSet;
use indexmap::set::Slice;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use iso_types::{IsoType, TypeParameterName, built_in, root_type};
use iso_value_check::MemberNames;
use isograph_parser::{
    ArmPattern, EntityNameWrapper, IsoLiteralItem, IsographResolutionNode as Node,
    LoadableDeclaration, MatchArms, ParsedIsoLiteral, SelectableDeclaration, Selection,
    SelectionBody, SelectionItem, SelectionSet, Slot, TypeAnnotation, UnparsedChunkItems,
    VariableDeclarationList, VariableNameWrapperParent, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{Callee, FieldCallee, Scope, SelectionOwner, check_arguments};
use crate::declaration::{check_type_parameter, declaration_errors, resolve_type_with};
use crate::field_declaration::{argument_definitions, field_header_check, loadable_variables};
use crate::growing_argument::{GrowingArgumentError, growing_argument_errors};
use crate::resolve_selection::{
    enum_variants, field_key, fields_with_literals, resolve_selection, resolve_variant,
    wildcard_payload,
};
use crate::schema::{
    DuplicateSelectableError, EntityKeyword, SourceIsoLiteralItem, keyword_of, literal_item,
    source_entity_definitions, source_selectable_definitions,
};
use crate::self_selection::{SelfSelectionError, self_selection_errors};
use crate::type_parameter_for_path::{parameters, type_parameter_for_path, variable_for_path};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FileDiagnostic, IsographDb,
    LiteralDiagnostic, LiteralId, LiteralSpan, QuickFix, iso_literal, iso_literal_starts_in_file,
    parsed_iso_literal,
};
use crate::{ParentMismatch, SelectionTypeArgumentCountError};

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
    #[error("This selection needs an alias, like `details: ...`.")]
    MissingAlias,
    #[error("{0}")]
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
    #[error("Naming variables `true` or `false` is not allowed.")]
    LiteralArgumentName,
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
    #[error("{0}")]
    UnknownDirective(UnknownDirective),
    #[error("The directive `@{0}` is written more than once.")]
    DuplicateDirective(IsographDirectiveName),
    #[error(
        "A struct accepts `@id` on only one key. For an ID with several parts, use a struct as the type of the key."
    )]
    SecondId,
    #[error("{0}")]
    TooManyDirectiveArguments(TooManyDirectiveArguments),
    #[error("{0}")]
    MissingDirectiveArgument(MissingDirectiveArgument),
    #[error("{0}")]
    VariableInDirective(VariableInDirective),
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is not used.")]
    UnusedLoadableTypeParameter(TypeParameterName),
    #[error("The parameter `{0}` is not used.")]
    UnusedParameter(VariableName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    SelectionTypeArgumentCount(SelectionTypeArgumentCountError),
    #[error("{0}")]
    SelfSelection(SelfSelectionError),
    #[error("{0}")]
    GrowingArgument(Box<GrowingArgumentError>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{target} do not accept the directive `@{directive}`.")]
pub struct UnknownDirective {
    pub target: DirectiveTarget,
    pub directive: IsographDirectiveName,
}

/// What a list of directives stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "Record keys")]
    RecordKey,
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`fn` declarations")]
    Loadable,
    #[strum(to_string = "Selections")]
    Selection,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{selected}` expects `{expected}`, but `{owner}` declares `{variable}` as `{variable_type}`."
)]
pub struct VariableTypeMismatch {
    pub owner: SelectionOwner,
    pub variable: VariableName,
    pub variable_type: IsoType,
    pub selected: SelectableKey,
    pub expected: IsoType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Undeclared variable `{variable}` in `{owner}`.")]
pub struct UndeclaredVariableError {
    pub owner: SelectionOwner,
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
#[error("`{owner}` declares `{variable}` more than once.")]
pub struct DuplicateArgumentDefinition {
    pub owner: SelectionOwner,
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
pub struct UnparsedSelectionError(pub SelectionOwner);

pub use crate::field_key::SelectableKey;

#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic<ValidationError>>> {
    iso_literal_starts_in_file(db, client, path)
        .as_ref()?
        .iter()
        .enumerate()
        .flat_map(|(index, start)| {
            let literal = LiteralId {
                client,
                path,
                index,
            };
            let start = start.dereference();
            iso_literal_validation_errors(db, literal)
                .iter()
                .map(move |error| error.clone().map_location(|span| span.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_validation_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Vec<LiteralDiagnostic<ValidationError>> {
    let Some(source) = iso_literal(db, literal) else {
        return Vec::new();
    };
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    match source.declaration(parsed) {
        Err(error) => Diagnostic::new(
            ValidationError::Standalone(error.item),
            LiteralSpan(error.location),
        )
        .wrap_vec(),
        Ok(None) => Vec::new(),
        Ok(Some(item)) => item_validation_errors(db, literal, item, parsed).collect(),
    }
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = LiteralDiagnostic<ValidationError>> + 'a>;

fn removal(declaration: LiteralId, span: Span, title: StringKey) -> QuickFix {
    QuickFix {
        title,
        span: LiteralSpan(span),
        replacement: "".intern(),
        declaration,
    }
}

/// `None` when a part of a slot did not parse.
fn complete<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> Option<()> {
    slots
        .into_iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
        .to_option()
}

/// `None` when several literals declare `field`, or when text after its
/// declaration did not parse.
fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(
    LiteralId,
    SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>,
)> {
    let mut declarations = source_selectable_definitions(db, client, field);
    let (literal, source) = declarations.next()?;
    let parsed = parsed_iso_literal(db, source.literal.iso_literal_text.clone());
    (declarations.next().is_none() && parsed.extra().is_none())
        .to_option()
        .map(|()| (literal, source))
}

fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    literal: LiteralId,
    item: &'a IsoLiteralItem,
    parsed: &'a ParsedIsoLiteral,
) -> ValidationErrors<'a> {
    let client = literal.client;
    match item {
        IsoLiteralItem::Entity(declaration) => {
            let mut errors = duplicate_entity_error(db, literal, declaration.name).map_or_else(
                || declaration_errors(db, client, declaration),
                Postfix::wrap_vec,
            );
            if let Some(list) = declaration.directive_set.as_ref() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Entity(keyword_of(declaration)),
                    list.item.reference(),
                    &mut |error| errors.push(error),
                );
            }
            errors.into_iter().boxed()
        }
        IsoLiteralItem::Selectable(declaration) => {
            let mut errors = Vec::new();
            if let Some(list) = declaration.directive_set.as_ref() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Field,
                    list.item.reference(),
                    &mut |error| errors.push(error),
                );
            }
            selectable_declaration_errors(db, literal, declaration, parsed)
                .chain(errors)
                .boxed()
        }
        IsoLiteralItem::Loadable(declaration) => {
            loadable_errors(db, client, declaration, parsed).boxed()
        }
    }
}

fn loadable_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &LoadableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = LiteralDiagnostic<ValidationError>> + use<TProfile> {
    let mut problems = Vec::new();
    validate_loadable(
        db,
        client,
        Scope {
            owner: SelectionOwner::Loadable,
            type_parameters: Slice::new(),
            variables: [].as_slice().wrap_some(),
        },
        ParentType {
            type_: root_type().reference(),
            type_source: None,
        },
        declaration,
        parsed.extra(),
        &mut |error| problems.push(error),
    );
    unused_parameter_errors(parsed, &mut |error| problems.push(error));
    selection_syntax_errors(db, client, parsed, &mut |error| problems.push(error));
    let directives = declaration
        .selection
        .as_ref()
        .ok()
        .and_then(|selection| selection.item.directive_set());
    if let Some(list) = directives {
        check_directives(
            db,
            client,
            DirectiveTarget::Loadable,
            list.item.reference(),
            &mut |error| problems.push(error),
        );
    }
    problems.into_iter()
}

/// `extra` holds the items that did not parse after the selection.
fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    loadable: &LoadableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let mut type_parameters = scope
        .type_parameters
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    parameters(loadable.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, report);
    });
    let scope = Scope {
        type_parameters: type_parameters.as_slice(),
        ..scope
    };
    let list = loadable.variable_definitions.as_ref().ok();
    list.into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let _ = resolve_type_with(
                db,
                client,
                scope.type_parameters,
                variable.item.type_.reference(),
                report,
            );
        });
    duplicate_argument_definition_errors(scope.owner, scope.variables.unwrap_or_default(), list)
        .map(|(error, _)| error)
        .chain(literal_argument_name_errors(list))
        .for_each(&mut *report);
    let Ok(selection) = loadable.selection.as_ref() else {
        return;
    };
    let variables = loadable_variables(db, client, scope, loadable);
    validate_item(
        db,
        client,
        Scope {
            variables: variables
                .as_ref()
                .ok()
                .map(|(_, variables)| variables.as_slice()),
            ..scope
        },
        parent,
        selection.item.reference(),
        extra,
        report,
    );
}

/// Reports each parameter and each type parameter of a `fn` that nothing
/// in the literal uses.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let mut used = BTreeSet::new();
    parsed.for_each_path(|path| match path.item.reference() {
        Node::VariableNameWrapper(name) => {
            if let VariableNameWrapperParent::Usage(_) = name.parent {
                used.extend(variable_for_path(name).map(|variable| variable.name.location));
            }
        }
        Node::EntityNameWrapper(name) => {
            used.extend(type_parameter_for_path(name).map(|parameter| parameter.location));
        }
        _ => {}
    });
    parsed.for_each_path(|path| {
        let Node::LoadableDeclaration(loadable) = path.item else {
            return;
        };
        if loadable.inner.selection.is_err() {
            return;
        }
        let type_parameters = parameters(loadable.inner.type_parameters.as_ref())
            .map(|parameter| parameter.item.0.with_span(parameter.location));
        unused_names(type_parameters, used.reference())
            .map(|name| {
                Diagnostic::new(
                    ValidationError::UnusedLoadableTypeParameter(name.item),
                    LiteralSpan(name.location),
                )
            })
            .for_each(&mut *report);
        let variables = loadable
            .inner
            .variable_definitions
            .iter()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .map(|variable| variable.item.name.map(|name| name.0));
        unused_names(variables, used.reference())
            .map(|name| {
                Diagnostic::new(
                    ValidationError::UnusedParameter(name.item),
                    LiteralSpan(name.location),
                )
            })
            .for_each(&mut *report);
    });
}

/// A use of a name that the list declares twice counts for both.
fn unused_names<TName: Copy + Ord>(
    names: impl Iterator<Item = WithSpan<TName>>,
    used: &BTreeSet<Span>,
) -> impl Iterator<Item = WithSpan<TName>> {
    let mut first_locations = BTreeMap::new();
    names.filter(move |name| {
        let first = first_locations.entry(name.item).or_insert(name.location);
        !used.contains(first)
    })
}

/// The error of a declaration that is not the first definition of its name.
fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<LiteralDiagnostic<ValidationError>> {
    let related_information = if built_in(name.item.0).is_some() {
        Vec::new()
    } else {
        let (earlier, source) =
            source_entity_definitions(db, literal.client, name.item.0).next()?;
        if earlier == literal {
            return None;
        }
        earlier_declaration(earlier, source.item.name.location).wrap_vec()
    };
    Diagnostic {
        related_information,
        ..Diagnostic::new(
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0)),
            LiteralSpan(name.location),
        )
    }
    .wrap_some()
}

/// `name` is the span of the name that `literal` declares.
fn earlier_declaration(literal: LiteralId, name: Span) -> RelatedInformation {
    RelatedInformation {
        message: "The earlier declaration.",
        literal,
        span: LiteralSpan(name),
    }
}

fn selectable_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    declaration: &SelectableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = LiteralDiagnostic<ValidationError>> {
    let client = literal.client;
    let mut problems = Vec::new();
    let (parent, parameters) = field_header_check(db, client, declaration, &mut |error| {
        problems.push(error);
    });
    let name = declaration.name.item.0;
    let key = parent.as_ref().map_or_else(
        || SelectableKey::bare(declaration.parent_name().item.0, name),
        |parent| field_key(name, parent),
    );
    let candidate = fields_with_literals(db, client, name)
        .find(|(candidate, _)| candidate == literal.reference())
        .and_then(|(_, parent)| parent.as_ref().ok());
    if let Some(candidate) = candidate {
        problems.extend(candidate.overlaps.iter().map(|overlap| {
            let duplicate = DuplicateSelectableError {
                key: candidate.key,
                record: overlap.record.clone(),
            };
            let earlier = fields_with_literals(db, client, name)
                .nth(overlap.earlier)
                .and_then(|(earlier, _)| {
                    let source = literal_item(db, earlier)?.selectable()?;
                    earlier_declaration(earlier, source.item.name.location).wrap_some()
                });
            Diagnostic {
                related_information: earlier.into_iter().collect(),
                ..Diagnostic::new(
                    ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
                        duplicate,
                    )),
                    LiteralSpan(declaration.name.location),
                )
            }
        }));
    }
    let owner = SelectionOwner::Field(key);
    let variables = declaration.variable_definitions.as_ref();
    duplicate_argument_definition_errors(owner, &[], variables).for_each(|(error, annotation)| {
        problems.push(error);
        let _ = resolve_type_with(
            db,
            client,
            parameters.as_slice(),
            annotation,
            &mut |error| problems.push(error),
        );
    });
    problems.extend(literal_argument_name_errors(variables));
    let Some(selection_set) = declaration.selection_set.as_ref() else {
        return problems.into_iter();
    };
    selection_syntax_errors(db, client, parsed, &mut |error| problems.push(error));
    unused_parameter_errors(parsed, &mut |error| problems.push(error));
    if let Some(parent) = parent {
        let variables = argument_definitions(db, client, parameters.as_slice(), variables);
        let scope = Scope {
            owner,
            variables: variables.as_deref(),
            type_parameters: parameters.as_slice(),
        };
        validate_selection_set(
            db,
            client,
            scope,
            ParentType {
                type_: parent.reference(),
                type_source: None,
            },
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
        self_selection_errors(
            db,
            client,
            key,
            parent.reference(),
            selection_set.item.reference(),
            &mut |error| {
                problems.push(Diagnostic::new(
                    ValidationError::SelfSelection(error.item),
                    LiteralSpan(error.location),
                ));
            },
        );
        growing_argument_errors(db, client, key, parsed, &mut |error| {
            problems.push(Diagnostic::new(
                ValidationError::GrowingArgument(error.item.boxed()),
                LiteralSpan(error.location),
            ));
        });
    }
    problems.into_iter()
}

/// The names of `enclosing` count as declared.
pub(crate) fn duplicate_argument_definition_errors<'a>(
    owner: SelectionOwner,
    enclosing: &[ArgumentDefinition],
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<
    Item = (
        LiteralDiagnostic<ValidationError>,
        &'a WithSpan<TypeAnnotation>,
    ),
> + use<'a> {
    let mut seen = enclosing
        .iter()
        .map(|definition| definition.name)
        .collect::<BTreeSet<_>>();
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter_map(move |variable| {
            let name = variable.item.name.reference();
            let DuplicateKey(duplicate) =
                insert_into_set_if_unique(&mut seen, name.item.0).err()?;
            let error = ValidationError::DuplicateArgumentDefinition(DuplicateArgumentDefinition {
                owner,
                variable: duplicate,
            });
            (
                Diagnostic::new(error, LiteralSpan(name.location)),
                variable.item.type_.reference(),
            )
                .wrap_some()
        })
}

pub(crate) fn literal_argument_name_errors(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = LiteralDiagnostic<ValidationError>> + '_ {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter_map(|variable| {
            let name = variable.item.name;
            variable_name_error(name.item.0)
                .map(|error| Diagnostic::new(error, LiteralSpan(name.location)))
        })
}

pub fn variable_name_error(name: VariableName) -> Option<ValidationError> {
    matches!(name.lookup(), "true" | "false")
        .to_option()
        .map(|()| ValidationError::LiteralArgumentName)
}

fn selection_syntax_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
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
                    report(Diagnostic::new(
                        ValidationError::DuplicateResponseName(duplicate),
                        LiteralSpan(name.location),
                    ));
                }
            });
        }
        Node::AliasedSelection(selection) => {
            let item = selection.inner.item.reference();
            if selected_set(item.item.reference()).is_some()
                && selection.inner.reader_alias.is_none()
            {
                report(Diagnostic::new(
                    ValidationError::MissingAlias,
                    LiteralSpan(item.location),
                ));
            }
            if let Some(list) = item.item.directive_set() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Selection,
                    list.item.reference(),
                    report,
                );
            }
        }
        _ => {}
    });
}

/// The set, with or without `fn` in front of it.
fn selected_set(item: &SelectionItem) -> Option<&SelectionSet> {
    match item {
        SelectionItem::SelectionSet(set) => set.wrap_some(),
        SelectionItem::Loadable(loadable) => {
            selected_set(loadable.selection.as_ref().ok()?.item.reference())
        }
        SelectionItem::Field(_) | SelectionItem::Variant(_) => None,
    }
}

fn validate_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let parsed = selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok());
    parsed.for_each(|slot| {
        validate_item(
            db,
            client,
            scope,
            parent,
            slot.item.item.item.item.reference(),
            slot.extra.as_ref(),
            report,
        );
    });
}

/// `extra` holds the items that did not parse after the selection.
fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    match item {
        SelectionItem::Field(field) => {
            validate_selection(db, client, scope, parent, field, extra, report);
        }
        SelectionItem::SelectionSet(set) => {
            validate_selection_set(db, client, scope, parent, set, report);
        }
        SelectionItem::Loadable(loadable) => {
            validate_loadable(db, client, scope, parent, loadable, extra, report);
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name;
            let Some((_, payload)) =
                resolve_variant(db, client, parent, name.item.0, &mut |error| {
                    report(Diagnostic::new(error, LiteralSpan(name.location)));
                })
            else {
                return;
            };
            let Ok(nested) = variant.selection_set.as_ref() else {
                return;
            };
            match payload {
                Some(target) => validate_selection_set(
                    db,
                    client,
                    scope,
                    ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Payload(name.item.0).wrap_some(),
                    },
                    nested.item.reference(),
                    report,
                ),
                None if nested.item.0.is_empty() => {}
                None => report(Diagnostic::new(
                    ValidationError::UnitVariantSelection(name.item.0),
                    LiteralSpan(nested.location),
                )),
            }
        }
    }
}

/// `extra` holds the items that did not parse after the selection.
fn validate_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection: &Selection,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let Some(resolved) = resolve_selection(
        db,
        client,
        scope.type_parameters,
        parent.type_,
        selection,
        report,
    ) else {
        return;
    };
    let complete_selection = extra.is_none().to_option().map(|()| selection);
    check_arguments(
        db,
        client,
        Callee::Field(FieldCallee {
            scope,
            field: resolved.field,
            editable: complete_selection,
        }),
        resolved.parameters.as_deref(),
        selection.name.location,
        selection.arguments.as_ref(),
        report,
    );
    if let Some(Ok(nested)) = selection.selection_set.as_ref()
        && let Ok(record) = resolved.record
    {
        match record {
            None => report(Diagnostic {
                code_actions: complete_selection
                    .and_then(|selection| {
                        selection_set_removal(db, client, resolved.field, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(
                    ValidationError::SelectionSetOnFieldWithoutTarget(
                        SelectionSetOnFieldWithoutTargetError(resolved.field),
                    ),
                    LiteralSpan(nested.location),
                )
            }),
            Some(target) => {
                validate_body(
                    db,
                    client,
                    scope,
                    selection.name.map(|name| ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Field(name.0).wrap_some(),
                    }),
                    nested,
                    report,
                );
            }
        }
    }
}

fn validate_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    body: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let arms = match body.item.reference() {
        SelectionBody::Fields(set) => {
            return validate_selection_set(db, client, scope, parent.item, set, report);
        }
        SelectionBody::Match(arms) => arms,
    };
    let Some(variants) = enum_variants(
        db,
        client,
        parent.item,
        EnumSelection::Match,
        &mut |error| {
            report(Diagnostic::new(error, LiteralSpan(parent.location)));
        },
    ) else {
        return;
    };
    let mut seen = BTreeSet::new();
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let ArmPattern::Variant(name) = pattern.item.reference() else {
            return;
        };
        if !seen.insert(name.0) {
            report(Diagnostic::new(
                ValidationError::DuplicateMatchArm(name.0),
                LiteralSpan(pattern.location),
            ));
        }
        let Some((_, payload)) = resolve_variant(db, client, parent.item, name.0, &mut |error| {
            report(Diagnostic::new(error, LiteralSpan(pattern.location)));
        }) else {
            return;
        };
        let Ok(nested) = arm.item.body.as_ref() else {
            return;
        };
        match payload {
            Some(target) => {
                validate_body(
                    db,
                    client,
                    scope,
                    ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Payload(name.0).wrap_some(),
                    }
                    .with_span(pattern.location),
                    nested,
                    report,
                );
            }
            None => validate_unit_arm(name.0, nested, report),
        }
    });
    if let Some((target, nested)) = check_coverage(
        arms.with_span(body.location),
        variants,
        seen.reference(),
        report,
    ) {
        let target = target.as_ref().map(|type_| ParentType {
            type_,
            type_source: None,
        });
        validate_body(db, client, scope, target, nested, report);
    }
}

fn validate_unit_arm(
    variant: VariantName,
    nested: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    if !matches!(nested.item.reference(), SelectionBody::Fields(set) if set.0.is_empty()) {
        report(Diagnostic::new(
            ValidationError::UnitVariantSelection(variant),
            LiteralSpan(nested.location),
        ));
    }
}

fn check_coverage<'a>(
    arms: WithSpan<&'a MatchArms>,
    variants: &MemberNames<VariantName, Option<()>>,
    seen: &BTreeSet<VariantName>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) -> Option<(WithSpan<IsoType>, &'a WithSpan<SelectionBody>)> {
    let slots = arms.item.0.as_slice();
    let (prefix, last) = slots.split_at(slots.len().saturating_sub(1));
    let misplaced = items_that_parsed(prefix)
        .filter(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)))
        .inspect(|arm| {
            report(Diagnostic::new(
                ValidationError::WildcardMustBeLast,
                LiteralSpan(arm.item.pattern.location),
            ));
        })
        .count();
    let wildcard = items_that_parsed(last)
        .find(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)));
    let MemberNames::Complete(names) = variants else {
        return None;
    };
    if every_item(slots).is_err() {
        return None;
    }
    let Some(arm) = wildcard else {
        if misplaced != 0 {
            return None;
        }
        names
            .keys()
            .filter(|name| !seen.contains(*name))
            .for_each(|variant| {
                report(Diagnostic::new(
                    ValidationError::MissingMatchArm(*variant),
                    LiteralSpan(arms.location),
                ));
            });
        return None;
    };
    let body = arm.item.body.as_ref().ok()?;
    let target = wildcard_payload(names, seen)
        .inspect_err(|unit| {
            validate_unit_arm(unit.dereference(), body, report);
        })
        .ok()?;
    (target.with_span(arm.item.pattern.location), body).wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use intern::string_key::Intern;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{iso_literal_validation_errors, iso_literal_validation_errors_in_file};
    use crate::test_profile::{CLIENT, db_with};
    use crate::{CompilationProfile, ConfigFile, IsographDb, LiteralId};

    static ERROR_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn error_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        literal: LiteralId,
    ) -> usize {
        ERROR_READS.fetch_add(1, Ordering::SeqCst);
        iso_literal_validation_errors(db, literal).len()
    }

    #[test]
    fn a_reader_of_the_errors_of_a_literal_does_not_run_after_the_literal_moves() {
        let literal = LiteralId {
            client: CLIENT,
            path: "src/a.ts".intern().to(),
            index: 0,
        };
        let mut db = db_with(&[("src/a.ts", "iso(`field Missing.a`)")]);
        assert_eq!(error_count(db.reference(), literal), 1.reference());
        db.insert_disk_file(literal.path, "\niso(`field Missing.a`)".to_owned());
        error_count(db.reference(), literal);
        assert_eq!(ERROR_READS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_entity_in_a_file_that_is_not_a_source_file_is_not_a_duplicate() {
        let path = "src/a.ts";
        let mut db = db_with(&[(path, "iso(`entity User`)")]);
        db.set(ConfigFile::Json(r#"{"source_files":[]}"#.to_owned()));
        assert_eq!(
            iso_literal_validation_errors_in_file(db.reference(), CLIENT, path.intern().to()),
            &Vec::new().wrap_some()
        );
    }
}
