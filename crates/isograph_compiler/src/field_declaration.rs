use crate::type_parameter_for_path::parameters;
pub use iso_value_check::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, ParameterTypeError,
    VariantArgumentValue, WrapperArgumentValue,
};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile, SelectionName,
    VariableName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{IsoType, TypeParameterName};
use iso_value_check::Variables;
use isograph_parser::{
    ArmPattern, ParseError, SelectableDeclaration, Selection, SelectionBody, SelectionItem,
    SelectionSet, Slot, TypeAnnotation, TypeParameterList, UnparsedChunkItems, VariableDeclaration,
    VariableDeclarationList, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{Scope, check_arguments};
use crate::declaration::{
    TypeResolutionError, annotation_is_unparsed, check_type_parameter, parse_error_in,
    type_validity,
};
use crate::resolve_selection::{
    enum_variants, field_of_key, record_type, resolve_field_type, resolve_selection,
    resolve_variant,
};
use crate::schema::{LiteralContextOf, SourceIsoLiteralItem, source_selectable_definitions};
use crate::validation::{
    ParentType, SelectableKey, TypeSource, UnparsedSelectionError,
    duplicate_argument_definition_errors, literal_argument_name_errors,
};
use crate::{
    ClientId, CompilationProfile, EnumSelection, HostLanguage, IsoLiteralStartIndex, IsographDb,
    ValidationError,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    let source = field_literal(db, client, field)?;
    FieldDeclaration {
        path: source.path,
        literal_start: source.extraction.iso_literal_start_index,
        context: source.extraction.context.clone()?,
        declaration: source.item.clone(),
    }
    .wrap_some()
}

pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    source_selectable_definitions(db, client, field).next()
}

pub fn field_declaration_diagnostic(field: SelectableKey) -> Diagnostic {
    Diagnostic::new(format!("Field `{field}` is not defined."), None)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    pub parent: Vec<TypeParameterName>,
    pub own: Vec<TypeParameterName>,
}

type ParameterList = Result<WithSpan<Box<TypeParameterList>>, ()>;

pub(crate) fn parent_parameters(
    declaration: &SelectableDeclaration,
) -> IndexSet<TypeParameterName> {
    parameters(declaration.parent_type_parameters.as_ref())
        .map(|p| p.item.0)
        .collect()
}

pub(crate) fn field_parameters(declaration: &SelectableDeclaration) -> IndexSet<TypeParameterName> {
    parameters(declaration.parent_type_parameters.as_ref())
        .chain(parameters(declaration.type_parameters.as_ref()))
        .map(|p| p.item.0)
        .collect()
}

pub(crate) fn parameters_parsed(
    list: Option<&ParameterList>,
    errors: &[WithSpan<ParseError>],
) -> Option<()> {
    let Some(list) = list else {
        return ().wrap_some();
    };
    let list = list.as_ref().ok()?;
    parse_error_in(list.location, errors).is_none().to_option()
}

#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    isograph_parser::canonical_header(literal.item).wrap_ok()
}

pub fn field_value_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<String> {
    let literal = field_literal(db, client, key)?;
    let list = literal.item.variable_definitions.as_ref()?;
    isograph_parser::canonical_parameters(list.item.reference())
}

#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<FieldTypeParameters> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    let names = |list: Option<&ParameterList>| {
        parameters_parsed(list, literal.parsed.errors.as_slice())
            .map(|()| parameters(list).map(|p| p.item.0).collect())
            .ok_or_else(|| {
                Diagnostic::new(
                    format!("A type parameter list of `{key}` did not parse."),
                    None,
                )
            })
    };
    FieldTypeParameters {
        parent: names(literal.item.parent_type_parameters.as_ref())?,
        own: names(literal.item.type_parameters.as_ref())?,
    }
    .wrap_ok()
}

/// A map from the alias of each selection to the selection. The alias is the
/// name under which the reader reads the value: the alias that the selection
/// writes, or else its name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<IsoType>>(
    pub BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments>>,
);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(ReaderSelection<TVariable, TTypeArguments>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderVariant<TVariable, TTypeArguments = Vec<IsoType>> {
    pub entity: EntityName,
    pub variant: common_lang_types::VariantName,
    pub selection_set: NestedFields<TVariable, TTypeArguments>,
}

/// Two selection sets are compared pair by pair, alias first, and two
/// selections are compared field by field, in the order in which the fields are
/// declared here. A change of that order changes the order of the selection
/// sets under a field with `to`, and so the generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<IsoType>> {
    pub name: SelectableKey,
    pub type_arguments: TTypeArguments,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub selection_set: Option<
        Result<
            NestedSelectionSet<TVariable, TTypeArguments>,
            crate::SelectionSetOnFieldWithoutTargetError,
        >,
    >,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderBody<F, M> {
    Fields(F),
    Match(M),
}

impl<F, M> ReaderBody<F, M> {
    pub(crate) fn as_ref(&self) -> ReaderBody<&F, &M> {
        match self {
            Self::Fields(fields) => ReaderBody::Fields(fields),
            Self::Match(matched) => ReaderBody::Match(matched),
        }
    }
}

pub type NestedSelectionSet<V, A = Vec<IsoType>> =
    ReaderBody<NestedFields<V, A>, ReaderMatch<V, A>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NestedFields<V, A = Vec<IsoType>> {
    pub selections: ReaderSelectionSet<V, A>,
    /// Unit variants and unresolved type parameters have no outer entity.
    pub entity: Option<EntityName>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderMatch<V, A = Vec<IsoType>> {
    pub entity: EntityName,
    /// A unit arm has no payload. An empty selection on a payload is distinct.
    pub arms: BTreeMap<VariantName, Option<NestedSelectionSet<V, A>>>,
}

/// A position in the arguments of the loadable whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);

fn parameter_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: &Slice<TypeParameterName>,
    slot: &Slot<VariableDeclaration, UnparsedChunkItems>,
    errors: &[WithSpan<ParseError>],
) -> Result<IsoType, ParameterTypeError> {
    let annotation = slot.item.item.type_.reference();
    if slot.extra.is_some() || annotation_is_unparsed(annotation, errors).is_some() {
        return ParameterTypeError::Unparsed.wrap_err();
    }
    record_type(db, client, parameters, annotation).map_err(|error| match error {
        TypeResolutionError::Unparsed => ParameterTypeError::Unparsed,
        TypeResolutionError::Invalid => ParameterTypeError::Invalid,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TargetTypeError {
    #[error("The type after `to` did not parse.")]
    Unparsed,
    #[error("The type after `to` has an error.")]
    Invalid,
}

impl From<TargetTypeError> for Diagnostic {
    fn from(error: TargetTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

pub fn target_detail_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Option<String> {
    let target = declaration.target_type.as_ref()?.as_ref().ok()?;
    if let Some(Ok(_)) = target.item.arguments.as_ref()
        && let Ok(resolved) = target_type(
            db,
            client,
            field_parameters(declaration).as_slice(),
            target,
            errors,
        )
    {
        return resolved.to_string().wrap_some();
    }
    target.item.name.item.0.to_string().wrap_some()
}

fn target_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    errors: &[WithSpan<ParseError>],
) -> Result<IsoType, TargetTypeError> {
    if annotation_is_unparsed(annotation, errors).is_some() {
        return TargetTypeError::Unparsed.wrap_err();
    }
    record_type(db, client, parameters, annotation).map_err(|error| match error {
        TypeResolutionError::Unparsed => TargetTypeError::Unparsed,
        TypeResolutionError::Invalid => TargetTypeError::Invalid,
    })
}

#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<IsoType>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(target) = literal.item.target_type.as_ref() else {
        return match lost_header_text(literal.reference()) {
            None => None.wrap_ok(),
            Some(()) => field_header_diagnostic(field).wrap_err(),
        };
    };
    let annotation = target.as_ref().map_err(|()| TargetTypeError::Unparsed)?;
    target_type(
        db,
        client,
        field_parameters(literal.item).as_slice(),
        annotation,
        literal.parsed.errors.as_slice(),
    )
    .map(Some)
    .map_err(Diagnostic::from)
}

fn mentions(ty: &TypeAnnotation, parameter: TypeParameterName) -> bool {
    ty.name.item.0 == parameter.unchecked_conversion::<EntityName>()
        || ty
            .arguments
            .iter()
            .flatten()
            .flat_map(|args| items_that_parsed(args.item.0.reference()))
            .any(|item| mentions(item.item.reference(), parameter))
}

fn header_types(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = &WithSpan<TypeAnnotation>> {
    let mut seen = BTreeSet::new();
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter(move |parameter| seen.insert(parameter.item.name.item.0))
        .map(|parameter| parameter.item.type_.reference())
        .chain(declaration.target_type.iter().flatten())
}

fn check_parent_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    scope: &mut IndexSet<TypeParameterName>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    let annotation = declaration.parent_type.reference();
    parameters(declaration.parent_type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, scope, parameter, report);
        if !mentions(annotation.item.reference(), parameter.item.0) {
            report(
                ValidationError::ParentTypeParameterNotInParent(parameter.item.0)
                    .with_span(parameter.location),
            );
        }
    });
}

fn check_own_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    scope: &mut IndexSet<TypeParameterName>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, scope, parameter, report);
        if !header_types(declaration).any(|ty| mentions(ty.item.reference(), parameter.item.0)) {
            report(
                ValidationError::UnusedTypeParameter(parameter.item.0)
                    .with_span(parameter.location),
            );
        }
    });
}

pub(crate) fn field_header_diagnostic(field: SelectableKey) -> Diagnostic {
    Diagnostic::new(format!("The header of field `{field}` has an error."), None)
}

/// `Some` when a part of the header can be missing from the parsed declaration,
/// because of an unmatched bracket or text that did not parse.
fn lost_header_text(
    literal: &SourceIsoLiteralItem<'_, impl HostLanguage, SelectableDeclaration>,
) -> Option<()> {
    if literal.unparsed_rest().is_some() {
        return ().wrap_some();
    }
    let body = literal.item.selection_set.as_ref().map(|set| set.location);
    literal.unmatched_bracket_before(body)
}

/// `Some` when a type parameter list or the argument list has a mistake other
/// than an error in the type of an argument.
#[memo]
pub(crate) fn field_header_problem<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<()> {
    let literal = field_literal(db, client, field)?;
    lost_header_text(literal.reference())
        .or_else(|| type_parameter_problem(db, client, literal.reference()))
        .or_else(|| argument_list_problem(field, literal.reference()))
}

fn type_parameter_problem<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal: &SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>,
) -> Option<()> {
    let declaration = literal.item;
    let errors = literal.parsed.errors.as_slice();
    if parameters_parsed(declaration.type_parameters.as_ref(), errors).is_none() {
        return ().wrap_some();
    }
    let mut problem = None;
    let mut scope = IndexSet::new();
    let mut report = |_| problem = ().wrap_some();
    check_parent_type_parameters(db, client, declaration, &mut scope, &mut report);
    check_own_type_parameters(db, client, declaration, &mut scope, &mut report);
    problem
}

fn argument_list_problem(
    field: SelectableKey,
    literal: &SourceIsoLiteralItem<'_, impl HostLanguage, SelectableDeclaration>,
) -> Option<()> {
    let list = literal.item.variable_definitions.as_ref()?;
    let outside_types = literal.parsed.errors.iter().any(|error| {
        list.location.contains(error.location)
            && !items_that_parsed(list.item.0.reference())
                .any(|argument| argument.item.type_.location.contains(error.location))
    });
    if outside_types {
        return ().wrap_some();
    }
    duplicate_argument_definition_errors(field, list.wrap_some())
        .map(|(error, _)| error)
        .chain(literal_argument_name_errors(list.wrap_some()))
        .next()
        .map(|_| ())
}

pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> (Option<IsoType>, IndexSet<TypeParameterName>) {
    let mut scope = IndexSet::new();
    let annotation = declaration.parent_type.reference();
    check_parent_type_parameters(db, client, declaration, &mut scope, report);
    let parent = resolve_field_type(db, client, scope.as_slice(), annotation, errors, report).ok();
    check_own_type_parameters(db, client, declaration, &mut scope, report);
    header_types(declaration).for_each(|annotation| {
        let _ = resolve_field_type(db, client, scope.as_slice(), annotation, errors, report);
    });
    (parent, scope)
}

/// The type of each variable in the body of a declaration. The first
/// definition of a name decides its type. The type of a name in text that did
/// not parse is not known.
pub(crate) fn variables_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: &Slice<TypeParameterName>,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
    literal_text: &str,
) -> Variables {
    let mut variables = Variables::new();
    let Some(list) = declaration.variable_definitions.as_ref() else {
        return variables;
    };
    let mut unparsed_start = list.location.start;
    list.item
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok())
        .filter(|slot| annotation_is_unparsed(slot.item.item.type_.reference(), errors).is_none())
        .for_each(|slot| {
            let argument = slot.item.reference();
            let unparsed = Span::new(unparsed_start, argument.location.start);
            insert_unknown_names(literal_text, unparsed, &mut variables);
            variables
                .entry(argument.item.name.item.0)
                .or_insert_with(|| parameter_type(db, client, parameters, slot, errors));
            unparsed_start = argument.location.end;
        });
    let unparsed = Span::new(unparsed_start, list.location.end);
    insert_unknown_names(literal_text, unparsed, &mut variables);
    variables
}

fn insert_unknown_names(literal_text: &str, unparsed: Span, variables: &mut Variables) {
    literal_text
        .get(unparsed.as_usize_range())
        .into_iter()
        .flat_map(|text| text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .for_each(|name| {
            variables
                .entry(name.intern().to())
                .or_insert(ParameterTypeError::Unparsed.wrap_err());
        });
}

/// Returns the first argument definition of each name of
/// `field entity.selectable`, in the order of the declaration. `Err` when the
/// field is not defined or when a definition did not parse.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let definitions = argument_list(literal.reference())?;
    let parameters = field_parameters(literal.item);
    first_arguments(field, definitions)
        .map(|definition| {
            let definition = definition?;
            ArgumentDefinition {
                name: definition.item.item.name.item.0,
                type_: parameter_type(
                    db,
                    client,
                    parameters.as_slice(),
                    definition,
                    literal.parsed.errors.as_slice(),
                ),
            }
            .wrap_ok()
        })
        .collect()
}

#[memo]
pub fn field_argument_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<VariableName>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let definitions = argument_list(literal.reference())?;
    first_arguments(field, definitions)
        .map(|definition| definition.map(|slot| slot.item.item.name.item.0))
        .collect()
}

fn argument_list<'a>(
    literal: &SourceIsoLiteralItem<'a, impl HostLanguage, SelectableDeclaration>,
) -> DiagnosticResult<Option<&'a VariableDeclarationList>> {
    let Some(list) = literal.item.variable_definitions.as_ref() else {
        return None.wrap_ok();
    };
    if let Some(error) = literal.bracket_errors_in(list.location).find(|error| {
        !items_that_parsed(list.item.0.reference())
            .any(|definition| definition.item.type_.location.contains(error.location))
    }) {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    list.item.reference().wrap_some().wrap_ok()
}

fn first_arguments(
    key: SelectableKey,
    definitions: Option<&VariableDeclarationList>,
) -> impl Iterator<Item = DiagnosticResult<&Slot<VariableDeclaration, UnparsedChunkItems>>> {
    let mut seen = BTreeSet::new();
    definitions
        .into_iter()
        .flat_map(|list| list.0.iter())
        .map(move |slot| {
            slot.item.as_ref().map_err(|_| {
                Diagnostic::new(
                    format!("An argument definition of `{key}` did not parse."),
                    None,
                )
            })
        })
        .filter(move |definition| match definition {
            Ok(slot) => seen.insert(slot.item.item.name.item.0),
            Err(_) => true,
        })
}

#[memo]
pub fn field_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<IsoType> {
    field_of_key(db, client, key)
        .map(|candidate| candidate.parent.clone())
        .ok_or_else(|| field_declaration_diagnostic(key))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldValidity {
    Valid,
    Invalid,
}

#[memo]
fn field_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> FieldValidity {
    let Some(candidate) = field_of_key(db, client, key) else {
        return FieldValidity::Invalid;
    };
    if !candidate.overlaps.is_empty() {
        return FieldValidity::Invalid;
    }
    let Some(source) = field_literal(db, client, key) else {
        return FieldValidity::Invalid;
    };
    let declaration = source.item;
    let errors = source.parsed.errors.as_slice();
    if parameters_parsed(declaration.type_parameters.as_ref(), errors).is_none()
        || declaration
            .variable_definitions
            .as_ref()
            .is_some_and(|list| parse_error_in(list.location, errors).is_some())
        || declaration.target_type.as_ref().is_some_and(|target| {
            target.is_err()
                || target
                    .as_ref()
                    .is_ok_and(|ty| annotation_is_unparsed(ty, errors).is_some())
        })
        || declaration
            .variable_definitions
            .iter()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .any(|var| matches!(var.item.name.item.0.lookup(), "true" | "false"))
    {
        return FieldValidity::Invalid;
    }
    let mut validity = FieldValidity::Valid;
    field_header_check(db, client, declaration, errors, &mut |_| {
        validity = FieldValidity::Invalid;
    });
    let parameters = field_parameters(declaration);
    let invalid_type = std::iter::once(declaration.parent_type.reference())
        .chain(header_types(declaration))
        .any(|annotation| {
            record_type(db, client, parameters.as_slice(), annotation)
                .ok()
                .and_then(|ty| type_validity(db, client, ty.reference()))
                .is_none()
        });
    if invalid_type {
        return FieldValidity::Invalid;
    }
    validity
}

#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    if field_validity(db, client, field).dereference() == FieldValidity::Invalid {
        return Diagnostic::new(
            format!("The declaration of field `{field}` has an error."),
            None,
        )
        .wrap_err();
    }
    let Some(selection_set) = literal.item.selection_set.as_ref() else {
        return None.wrap_ok();
    };
    if let Some(error) = literal.bracket_errors_in(selection_set.location).next() {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    let parent = field_parent(db, client, field)
        .as_ref()
        .map_err(Clone::clone)?;
    let parameters = field_parameters(literal.item);
    let parse_errors = literal.parsed.errors.as_slice();
    let variables = variables_of_declaration(
        db,
        client,
        parameters.as_slice(),
        literal.item,
        parse_errors,
        literal.extraction.iso_literal_text.as_str(),
    );
    let scope = Scope {
        site: crate::compiler_errors::LiteralSite {
            path: literal.path,
            span: literal.extraction.span(),
        },
        field,
        type_parameters: parameters.as_slice(),
        variables: variables.reference(),
        parse_errors,
    };
    let parent = ParentType {
        type_: parent,
        type_source: None,
    };
    reader_selection_set(db, client, scope, parent, selection_set.item.reference()).map(Some)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A selection in the declaration of `{0}` passes arguments that have an error.")]
pub(crate) struct UncheckedArgumentsError(pub SelectableKey);

fn reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<ReaderSelectionSet<VariableName>> {
    let unparsed = || Diagnostic::new(UnparsedSelectionError(scope.field).to_string(), None);
    let record = parent.type_;
    selection_set
        .0
        .iter()
        .try_fold(BTreeMap::new(), |mut selections, slot| {
            let selection = slot
                .item
                .as_ref()
                .map_err(|_| unparsed())?
                .item
                .item
                .reference();
            let alias = selection
                .response_name()
                .ok_or_else(|| {
                    Diagnostic::new(UnresolvedSelectionError(scope.field).to_string(), None)
                })?
                .item
                .0;
            if let Entry::Vacant(entry) = selections.entry(alias) {
                let value = match selection.item.item.reference() {
                    SelectionItem::Field(field) => ReaderSelectionItem::Field(reader_selection(
                        db, client, scope, record, field,
                    )?),
                    SelectionItem::Variant(variant) => {
                        let nested = variant.selection_set.as_ref().map_err(|()| unparsed())?;
                        let name = variant.name.item.0;
                        let mut problem = None;
                        let (entity, payload) =
                            resolve_variant(db, client, parent, name, &mut |error| {
                                problem.get_or_insert(error);
                            })
                            .ok_or_else(|| unresolved_selection(scope.field, problem))?;
                        let selection_set = match payload {
                            Some(ty) => nested_selection_set(
                                db,
                                client,
                                scope,
                                ParentType {
                                    type_: ty.reference(),
                                    type_source: TypeSource::Payload(name).wrap_some(),
                                },
                                nested.item.reference(),
                            )?,
                            None if nested.item.0.is_empty() => NestedFields {
                                entity: None,
                                selections: ReaderSelectionSet(BTreeMap::new()),
                            },
                            None => {
                                return Diagnostic::new(
                                    ValidationError::UnitVariantSelection(name).to_string(),
                                    None,
                                )
                                .wrap_err();
                            }
                        };
                        ReaderSelectionItem::Variant(ReaderVariant {
                            entity,
                            variant: name,
                            selection_set,
                        })
                    }
                    SelectionItem::SelectionSet(set) => ReaderSelectionItem::SelectionSet(
                        reader_selection_set(db, client, scope, parent, set)?,
                    ),
                };
                entry.insert(value);
            }
            selections.wrap_ok()
        })
        .map(ReaderSelectionSet)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A selection in the declaration of `{0}` could not be resolved.")]
pub(crate) struct UnresolvedSelectionError(pub SelectableKey);

fn unresolved_selection(field: SelectableKey, problem: Option<ValidationError>) -> Diagnostic {
    let message = problem.map_or_else(
        || UnresolvedSelectionError(field).to_string(),
        |error| error.to_string(),
    );
    Diagnostic::new(message, None)
}

fn nested_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    target: ParentType<'_>,
    nested: &SelectionSet,
) -> DiagnosticResult<NestedFields<VariableName>> {
    NestedFields {
        entity: target.type_.entity_name(),
        selections: reader_selection_set(db, client, scope, target, nested)?,
    }
    .wrap_ok()
}

fn checked_reader_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    target: WithSpan<ParentType<'_>>,
    nested: &WithSpan<SelectionBody>,
) -> DiagnosticResult<NestedSelectionSet<VariableName>> {
    if matches!(nested.item, SelectionBody::Match(_)) {
        if parse_error_in(nested.location, scope.parse_errors).is_some() {
            return Diagnostic::new(UnparsedSelectionError(scope.field).to_string(), None)
                .wrap_err();
        }
        // A field may exist on every concrete payload without being declared
        // on an unconstrained parameter. Expansion loses that distinction.
        let mut error = None;
        crate::validation::validate_body(db, client, scope, target, nested, &mut |problem| {
            error.get_or_insert(problem.message);
        });
        if let Some(problem) = error {
            return Diagnostic::new(problem.to_string(), None).wrap_err();
        }
    }
    reader_body(db, client, scope, target.item, nested.item.reference())
}

fn reader_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    target: ParentType<'_>,
    body: &SelectionBody,
) -> DiagnosticResult<NestedSelectionSet<VariableName>> {
    let arms = match body {
        SelectionBody::Fields(fields) => {
            return nested_selection_set(db, client, scope, target, fields).map(ReaderBody::Fields);
        }
        SelectionBody::Match(arms) => arms,
    };
    let invalid = || unresolved_selection(scope.field, None);
    let entity = target.type_.entity_name().ok_or_else(invalid)?;
    let Some(iso_value_check::MemberNames::Complete(variants)) =
        enum_variants(db, client, target, EnumSelection::Match, &mut |_| {})
    else {
        return invalid().wrap_err();
    };
    let mut named = BTreeMap::new();
    let wildcard = items_that_parsed(arms.0.reference()).find_map(|arm| {
        match arm.item.pattern.item.reference() {
            ArmPattern::Variant(name) => {
                named.insert(name.0, arm);
                None
            }
            ArmPattern::Wildcard(_) => arm.wrap_some(),
        }
    });
    let arms = variants
        .keys()
        .copied()
        .map(|name| {
            let arm = named
                .get(name.reference())
                .copied()
                .or(wildcard)
                .ok_or_else(invalid)?;
            let nested = arm.item.body.as_ref().map_err(|()| invalid())?;
            let (_, payload) =
                resolve_variant(db, client, target, name, &mut |_| {}).ok_or_else(invalid)?;
            let nested = payload
                .as_ref()
                .map(|type_| {
                    let payload = ParentType {
                        type_,
                        type_source: TypeSource::Payload(name).wrap_some(),
                    };
                    reader_body(db, client, scope, payload, nested.item.reference())
                })
                .transpose()?;
            (name, nested).wrap_ok()
        })
        .collect::<DiagnosticResult<_>>()?;
    ReaderBody::Match(ReaderMatch { entity, arms }).wrap_ok()
}

fn reader_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: &IsoType,
    selection: &Selection,
) -> DiagnosticResult<ReaderSelection<VariableName>> {
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(scope.field).to_string(), None);
    let mut problem = None;
    let resolved = resolve_selection(
        db,
        client,
        scope.type_parameters,
        parent,
        selection,
        scope.parse_errors,
        &mut |error| {
            problem.get_or_insert(error.item);
        },
    )
    .filter(|_| problem.is_none())
    .ok_or_else(|| unresolved_selection(scope.field, problem))?;
    let type_arguments = resolved.type_arguments?;
    let record = resolved.record?;
    let arguments = check_arguments(
        db,
        client,
        scope,
        resolved.field,
        resolved.parameters.as_deref(),
        selection,
        &mut |_| {},
    )
    .ok_or_else(unchecked)?;
    ReaderSelection {
        name: resolved.field,
        type_arguments,
        arguments,
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| {
                let Some(target) = record.as_ref() else {
                    return crate::SelectionSetOnFieldWithoutTargetError(resolved.field)
                        .wrap_err()
                        .wrap_ok();
                };
                let nested = nested.as_ref().map_err(|()| unchecked())?;
                let target = selection.name.map(|name| ParentType {
                    type_: target,
                    type_source: TypeSource::Field(name.0).wrap_some(),
                });
                checked_reader_body(db, client, scope, target, nested).map(Ok)
            })
            .transpose()?,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{Diagnostic, DiagnosticResult, VariableName};
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::{EntityHead, IsoType};
    use prelude::Postfix;

    use super::{
        ArgumentDefinition, ArgumentValue, ReaderSelection, ReaderSelectionItem,
        ReaderSelectionSet, field_argument_definitions, selectable_reader_selection_set,
    };
    use crate::test_profile::{DEMO, TestProfile, key};
    use crate::validation::SelectableKey;
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

    const CLIENT: ClientId = ClientId(1);

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        selectable_reader_selection_set(db, CLIENT, field).clone()
    }

    fn argument_definitions_of(sources: &str) -> DiagnosticResult<Vec<ArgumentDefinition>> {
        let db = db_with(&[("src/a.ts", sources)]);
        let field = key("Root", "a");
        field_argument_definitions(db.reference(), CLIENT, field).clone()
    }

    fn primitive(name: &str) -> IsoType {
        IsoType::Entity(
            EntityHead::resolve(name.intern().to(), || None)
                .expect("the fixture names a built-in entity")
                .apply(Vec::new())
                .expect("the fixture names a primitive without parameters"),
        )
    }

    #[test]
    fn the_argument_definitions_of_a_field_are_in_the_order_of_its_declaration() {
        assert_eq!(
            argument_definitions_of("iso(`field Root.a(size: Number, ids: String)`)"),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("Number").wrap_ok(),
                },
                ArgumentDefinition {
                    name: "ids".intern().to(),
                    type_: primitive("String").wrap_ok(),
                },
            ]
            .wrap_ok()
        );
        assert_eq!(argument_definitions_of("iso(`field Root.a`)"), Ok(vec![]));
    }

    #[test]
    fn the_first_argument_definition_of_a_name_is_used() {
        assert_eq!(
            argument_definitions_of("iso(`field Root.a(size: Number, size: String)`)"),
            ArgumentDefinition {
                name: "size".intern().to(),
                type_: primitive("Number").wrap_ok(),
            }
            .wrap_vec()
            .wrap_ok()
        );
    }

    #[test]
    fn a_field_declared_without_a_selection_set_has_none() {
        let db = db_with(&[("src/HomePage.tsx", DEMO)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("President", "name")),
            None.wrap_ok()
        );
    }

    #[test]
    fn a_field_with_an_empty_selection_set_has_an_empty_reader_selection_set() {
        let sources = "iso(`field Root.Page {}`) iso(`loadable Root.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "Page")),
            ReaderSelectionSet(BTreeMap::new()).wrap_some().wrap_ok()
        );
    }

    #[test]
    fn equal_selection_sets_at_two_positions_are_equal_reader_selection_sets() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`field Root.user to Root`) iso(`field Root.name`) iso(`field Root.other`) iso(`field Root.A { user { name }, other }`)",
            ),
            (
                "src/b.ts",
                "\n\n   iso(`field   Root.B   {\n  user { name },\n  other\n}`)",
            ),
        ]);
        let a = declaration_selection_set_of(db.reference(), key("Root", "A"));
        assert_eq!(a.as_ref().map(Option::is_some), true.wrap_ok());
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Root", "B"))
        );
    }

    #[test]
    fn a_selection_that_did_not_parse_at_any_depth_is_an_error() {
        for selection_set in [
            "{ 42 }",
            "{ user, 42 }",
            "{ user { 42 } }",
            "{ user { name { first, 42 } }, other }",
        ] {
            let sources = format!(
                "iso(`field Root.user to Root`) iso(`field Root.name to Root`) iso(`field Root.first`) iso(`field Root.A {selection_set}`)"
            );
            let db = db_with(&[("src/a.ts", sources.as_str())]);
            assert_eq!(
                declaration_selection_set_of(db.reference(), key("Root", "A")),
                Diagnostic::new(
                    "A selection in the selection set of `Root.A` did not parse.".to_owned(),
                    None
                )
                .wrap_err(),
                "{selection_set}"
            );
        }
    }

    #[test]
    fn an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection() {
        let sources =
            "iso(`field Root.user(id: Number)`) iso(`field Root.A { user(: 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            Diagnostic::new(
                "A selection in the declaration of `Root.A` passes arguments that have an error."
                    .to_owned(),
                None,
            )
            .wrap_err()
        );
        let sources = "iso(`field Root.user(id: Number)`) iso(`field Root.other`) iso(`field Root.A { user(1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            ReaderSelectionSet(BTreeMap::from([
                (
                    "user".intern().to(),
                    ReaderSelectionItem::Field(ReaderSelection {
                        name: key("Root", "user"),
                        type_arguments: Vec::new(),
                        arguments: ArgumentValue::Number("1".intern().to()).wrap_vec(),
                        selection_set: None,
                    }),
                ),
                (
                    "other".intern().to(),
                    ReaderSelectionItem::Field(ReaderSelection {
                        name: key("Root", "other"),
                        type_arguments: Vec::new(),
                        arguments: Vec::new(),
                        selection_set: None,
                    }),
                ),
            ]))
            .wrap_some()
            .wrap_ok()
        );
    }

    fn aliases_and_names(selection_set: &str) -> Vec<(&'static str, &'static str)> {
        let sources =
            format!("iso(`field Root.a`) iso(`field Root.b`) iso(`field Root.A {selection_set}`)");
        let db = db_with(&[("src/a.ts", sources.as_str())]);
        declaration_selection_set_of(db.reference(), key("Root", "A"))
            .expect("the fixture's selection set parses")
            .expect("the fixture's field has a selection set")
            .0
            .iter()
            .map(|(alias, selection)| match selection {
                ReaderSelectionItem::Field(field) => {
                    (alias.lookup(), field.name.selectable.lookup())
                }
                ReaderSelectionItem::Variant(variant) => (alias.lookup(), variant.variant.lookup()),
                ReaderSelectionItem::SelectionSet(_) => (alias.lookup(), alias.lookup()),
            })
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_written_in_another_order_are_equal_reader_selection_sets() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`field Root.a to Root`) iso(`field Root.b`) iso(`field Root.c`) iso(`field Root.d`) iso(`field Root.A { b, a { d, c } }`) iso(`field Root.B { a { c, d }, b }`)",
        )]);
        let a = declaration_selection_set_of(db.reference(), key("Root", "A"));
        assert_eq!(a.as_ref().map(Option::is_some), true.wrap_ok());
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Root", "B"))
        );
    }

    #[test]
    fn invalid_matches_do_not_produce_partial_readers() {
        for arms in [
            "Some => {}",
            "None => {}, _ => { length }",
            "None => {}, Some =>",
        ] {
            let source = format!(
                "iso(`field String.lookup to Option<String>`) iso(`field String.length`) iso(`field String.page {{ match lookup {{ {arms} }} }}`)"
            );
            let db = db_with(&[("src/a.ts", source.as_str())]);
            assert!(
                declaration_selection_set_of(db.reference(), key("String", "page")).is_err(),
                "{arms}"
            );
        }
    }

    #[test]
    fn selections_are_sorted_by_alias_before_name() {
        assert_eq!(
            aliases_and_names("{ z: a, y: b }"),
            [("y", "b"), ("z", "a")]
        );
    }

    #[test]
    fn two_selections_of_one_field_that_differ_only_in_alias_are_two_selections() {
        assert_eq!(aliases_and_names("{ x: a, a }"), [("a", "a"), ("x", "a")]);
    }

    #[test]
    fn the_first_selection_of_an_alias_is_used() {
        assert_eq!(aliases_and_names("{ a: b, a: c }"), [("a", "b")]);
    }

    #[test]
    fn a_later_selection_of_an_alias_is_not_read() {
        let sources = "iso(`field Root.a`) iso(`field Root.A { a, a { 42 } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            ReaderSelectionSet(BTreeMap::from([(
                "a".intern().to(),
                ReaderSelectionItem::Field(ReaderSelection {
                    name: key("Root", "a"),
                    type_arguments: Vec::new(),
                    arguments: vec![],
                    selection_set: None,
                }),
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }
}
