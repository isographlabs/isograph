use crate::type_parameter_for_path::{SelectingDeclaration, parameters};
pub use iso_value_check::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, VariantArgumentValue,
    WrapperArgumentValue,
};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile, SelectionName,
    VariableName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::string_key::Intern;
use iso_types::{IsoType, TypeParameterName};
use iso_value_check::Variables;
use isograph_parser::{
    ArmPattern, ListItems, LoadableDeclaration, MatchArm, ParsedList, SelectableDeclaration,
    Selection, SelectionBody, SelectionItem, SelectionSet, TypeAnnotation, TypeParameterList,
    UnparsedChunkItems, VariableDeclarationList,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::check_value::{
    Callee, EnclosingSets, FieldCallee, Scope, SelectionOwner, check_arguments,
};
use crate::declaration::{check_type_parameter, resolve_type_with, unparsed_type};
use crate::resolve_selection::{
    enum_variants, field_of_key, record_type, resolve_selection, resolve_variant,
};
use crate::schema::{LiteralContextOf, SelectableLiteral, source_selectable_definitions};
use crate::selectable_definition::SelectableDefinition;
use crate::validation::{EnumSelection, ParentType, SelectableKey, TypeSource};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralSpan};

pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SelectableLiteral<'_, TProfile::HostLanguage>> {
    source_selectable_definitions(db, client, field).next()
}

pub fn field_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)> {
    let source = field_literal(db, client, field)?;
    (source.id.path, source.literal.context.as_ref()?).wrap_some()
}

pub fn field_declaration_diagnostic(field: SelectableKey) -> Diagnostic {
    Diagnostic::new(
        format!(
            "Field `{}.{}` is not defined.",
            field.entity(),
            field.selectable
        ),
        None,
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    /// The parent names these parameters, so their positions do not matter.
    pub parent: Vec<TypeParameterName>,
    pub own: ListItems<TypeParameterName>,
}

fn unparsed_type_parameters(definition: SelectableDefinition<'_>) -> Diagnostic {
    Diagnostic::new(
        format!("A type parameter list of `{definition}` did not parse."),
        None,
    )
}

fn parameter_names(
    list: Option<Result<&TypeParameterList, ()>>,
) -> impl Iterator<Item = TypeParameterName> {
    list.into_iter()
        .flatten()
        .flat_map(ParsedList::items)
        .map(|parameter| parameter.item.0)
}

pub(crate) fn parent_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    parameter_names(definition.parent_type_parameters()).collect()
}

pub(crate) fn field_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    parameter_names(definition.parent_type_parameters())
        .chain(parameter_names(definition.type_parameters()))
        .collect()
}

#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    literal.item.header().wrap_ok()
}

pub fn field_value_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<&VariableDeclarationList> {
    let literal = field_literal(db, client, key)?;
    let list = literal.item.variable_definitions()?;
    list.item.reference().wrap_some()
}

#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<FieldTypeParameters> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    let unparsed = |()| unparsed_type_parameters(literal.item);
    let parent = literal.item.parent_type_parameters().transpose();
    let own = literal.item.type_parameters().transpose();
    FieldTypeParameters {
        parent: parent
            .map_err(unparsed)?
            .into_iter()
            .flat_map(ParsedList::items)
            .map(|parameter| parameter.item.0)
            .collect(),
        own: match own.map_err(unparsed)? {
            Some(list) => list.map(|parameter| parameter.item.0),
            None => Vec::new().to(),
        },
    }
    .wrap_ok()
}

/// Every type parameter of `field`, the parent's first.
pub fn every_field_type_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<impl Iterator<Item = TypeParameterName>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let parameters = field_type_parameters(db, client, field).clone_err()?;
    let own = parameters
        .own
        .complete()
        .ok_or_else(|| unparsed_type_parameters(literal.item))?;
    parameters.parent.iter().chain(own).copied().wrap_ok()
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
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<IsoType>> {
    /// The type parameters of the function, in order. A plan has none.
    pub type_parameters: Vec<TypeParameterName>,
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// The type of each parameter, in order. A plan has no types.
    pub parameter_types: TTypeArguments,
    /// The variables of the enclosing field that `selection` uses, each once,
    /// in the order of first use.
    pub captured: Vec<TVariable>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderVariant<TVariable, TTypeArguments = Vec<IsoType>> {
    pub entity: EntityName,
    pub variant: common_lang_types::VariantName,
    pub selection_set: ReaderSelectionSet<TVariable, TTypeArguments>,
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
    /// `Err` when the field has no target to select into.
    pub selection_set: Option<Result<NestedSelectionSet<TVariable, TTypeArguments>, ()>>,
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
    ReaderBody<ReaderSelectionSet<V, A>, ReaderMatch<V, A>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderMatch<V, A = Vec<IsoType>> {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, NestedSelectionSet<V, A>>,
}

/// A position in the arguments of the loadable whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);

pub fn target_detail_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: SelectableDefinition<'_>,
) -> Option<String> {
    let target = definition.target_type()?.ok()?;
    if let Some(Ok(_)) = target.item.arguments.as_ref()
        && let Ok(resolved) =
            record_type(db, client, field_parameters(definition).as_slice(), target)
    {
        return resolved.to_string().wrap_some();
    }
    target.item.name.item.0.to_string().wrap_some()
}

#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<IsoType>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(target) = literal.item.target_type() else {
        return None.wrap_ok();
    };
    let annotation = target.map_err(|()| unparsed_type())?;
    record_type(
        db,
        client,
        field_parameters(literal.item).as_slice(),
        annotation,
    )
    .map(Some)
}

/// The type after `to` of `field`, with the type parameters of `field` replaced
/// by `type_arguments`, the parent's first. `None` when `field` has no `to`.
pub fn selected_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    type_arguments: &[IsoType],
) -> DiagnosticResult<Option<IsoType>> {
    let Some(target) = field_target(db, client, field).clone_err()? else {
        return None.wrap_ok();
    };
    let substitution = every_field_type_parameter(db, client, field)?
        .zip(type_arguments.iter().cloned())
        .collect::<BTreeMap<_, _>>();
    target
        .substitute(substitution.reference())
        .wrap_some()
        .wrap_ok()
}

/// Whether the type does not name the parameter. A type argument that did not
/// parse can name it.
fn leaves_out(ty: &TypeAnnotation, parameter: TypeParameterName) -> bool {
    let has_other_name = ty.name.item.0 != parameter.unchecked_conversion::<EntityName>();
    has_other_name
        && ty.arguments.as_ref().is_none_or(|arguments| {
            arguments
                .as_ref()
                .ok()
                .and_then(|arguments| arguments.item.complete())
                .is_some_and(|arguments| {
                    arguments
                        .iter()
                        .all(|argument| leaves_out(argument.item.reference(), parameter))
                })
        })
}

/// Whether no type in the list names the type parameter. A part of the list
/// that did not parse can name it.
pub(crate) fn variables_leave_out(
    list: &VariableDeclarationList,
    parameter: TypeParameterName,
) -> bool {
    list.complete().is_some_and(|variables| {
        variables
            .iter()
            .all(|variable| leaves_out(variable.item.type_.item.reference(), parameter))
    })
}

/// Whether neither a parameter type nor the type after `to` names the type
/// parameter. Text that did not parse there can name it. `extra` is the text
/// after the declaration. Without a selection set, it can be a part of the
/// header.
fn header_leaves_out(
    declaration: &SelectableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    parameter: TypeParameterName,
) -> bool {
    let every_parameter_parsed = declaration
        .variable_definitions
        .as_ref()
        .is_none_or(|list| list.item.complete().is_some());
    let target_parsed = declaration.target_type.as_ref().is_none_or(Result::is_ok);
    let header_parsed = extra.is_none() || declaration.selection_set.is_some();
    every_parameter_parsed
        && target_parsed
        && header_parsed
        && header_types(declaration).all(|ty| leaves_out(ty.item.reference(), parameter))
}

fn header_types(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = &WithSpan<TypeAnnotation>> {
    let mut seen = BTreeSet::new();
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.items())
        .filter(move |parameter| seen.insert(parameter.item.name.item.0))
        .map(|parameter| parameter.item.type_.reference())
        .chain(declaration.target_type.iter().flatten())
}

fn check_parent_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    scope: &mut IndexSet<TypeParameterName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let annotation = declaration.parent_type.reference();
    parameters(declaration.parent_type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, scope, parameter, report);
        if leaves_out(annotation.item.reference(), parameter.item.0) {
            report(Diagnostic::new(
                format!(
                    "The type parameter `{}` is declared after `field` and is not in the parent.",
                    parameter.item.0
                ),
                LiteralSpan(parameter.location),
            ));
        }
    });
}

fn check_own_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    scope: &mut IndexSet<TypeParameterName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, scope, parameter, report);
        if header_leaves_out(declaration, extra, parameter.item.0) {
            report(Diagnostic::new(
                format!(
                    "The type parameter `{}` is declared after the name and is in no parameter type and not after `to`.",
                    parameter.item.0
                ),
                LiteralSpan(parameter.location),
            ));
        }
    });
}

/// `extra` is the text after the declaration that did not parse.
pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> (Option<IsoType>, IndexSet<TypeParameterName>) {
    let mut scope = IndexSet::new();
    let annotation = declaration.parent_type.reference();
    check_parent_type_parameters(db, client, declaration, &mut scope, report);
    let parent = resolve_type_with(db, client, scope.as_slice(), annotation, report).ok();
    check_own_type_parameters(db, client, declaration, extra, &mut scope, report);
    header_types(declaration).for_each(|annotation| {
        let _ = resolve_type_with(db, client, scope.as_slice(), annotation, report);
    });
    (parent, scope)
}

/// Returns the argument definitions of `field entity.selectable`, in the order
/// of the declaration. `Err` when the field is not defined.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<ListItems<ArgumentDefinition>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    argument_definitions(
        db,
        client,
        field_parameters(literal.item).as_slice(),
        literal.item.variable_definitions(),
    )
    .wrap_ok()
}

/// `Err` also when a part of the argument definitions did not parse.
pub fn every_field_argument_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<&[ArgumentDefinition]> {
    let definitions = field_argument_definitions(db, client, field).clone_err()?;
    definitions.complete().ok_or_else(|| {
        field_literal(db, client, field).map_or_else(
            || field_declaration_diagnostic(field),
            |literal| unparsed_argument_definition(SelectionOwner::Field(literal.item)),
        )
    })
}

/// The variables that a selection can use in a declaration with `parameters`.
/// A parameter replaces a variable of `enclosing` with the same name.
pub(crate) fn variables_in_declaration(
    enclosing: &Variables,
    parameters: &ListItems<ArgumentDefinition>,
) -> Variables {
    let with_parameters = |variables: BTreeMap<_, _>| {
        // The first parameter with a name counts.
        let own = parameters.items().iter().rev();
        variables
            .into_iter()
            .chain(own.map(|parameter| (parameter.name, parameter.type_.clone())))
            .collect::<BTreeMap<_, _>>()
    };
    match (parameters.complete(), enclosing) {
        (Some(_), Variables::Complete(enclosing)) => {
            Variables::Complete(with_parameters(enclosing.clone()))
        }
        (Some(_), Variables::Incomplete(enclosing)) => {
            Variables::Incomplete(with_parameters(enclosing.clone()))
        }
        // A parameter that did not parse can have the name of a variable of
        // `enclosing`.
        (None, _) => Variables::Incomplete(with_parameters(BTreeMap::new())),
    }
}

/// The parameters of `declaration`, and the variables that its selection can
/// use.
pub(crate) fn loadable_variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    declaration: &LoadableDeclaration,
) -> (ListItems<ArgumentDefinition>, Variables) {
    let parameters = match declaration.variable_definitions.as_ref() {
        Ok(list) => argument_definitions(db, client, scope.type_parameters, list.wrap_some()),
        Err(()) => ListItems::unknown(),
    };
    let variables = variables_in_declaration(scope.variables, parameters.reference());
    (parameters, variables)
}

pub(crate) fn argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    list: Option<&WithSpan<VariableDeclarationList>>,
) -> ListItems<ArgumentDefinition> {
    let Some(list) = list else {
        return Vec::new().to();
    };
    list.item.map(|definition| ArgumentDefinition {
        name: definition.item.name.item.0,
        type_: record_type(
            db,
            client,
            type_parameters,
            definition.item.type_.reference(),
        ),
    })
}

fn unparsed_argument_definition(owner: SelectionOwner<'_>) -> Diagnostic {
    Diagnostic::new(
        format!("An argument definition of `{owner}` did not parse."),
        None,
    )
}

#[memo]
pub fn field_argument_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<VariableName>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(list) = literal.item.variable_definitions() else {
        return Vec::new().wrap_ok();
    };
    list.item
        .complete()
        .ok_or_else(|| unparsed_argument_definition(SelectionOwner::Field(literal.item)))?
        .into_iter()
        .map(|definition| definition.item.name.item.0)
        .collect::<Vec<_>>()
        .wrap_ok()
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

#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(selection_set) = literal.item.selection_set() else {
        return None.wrap_ok();
    };
    let parent = field_parent(db, client, field)
        .as_ref()
        .map_err(Clone::clone)?;
    let parameters = field_parameters(literal.item);
    let variables = variables_in_declaration(
        Variables::Complete(BTreeMap::new()).reference(),
        field_argument_definitions(db, client, field).clone_err()?,
    );
    let scope = Scope {
        owner: SelectionOwner::Field(literal.item),
        type_parameters: parameters.as_slice(),
        variables: variables.reference(),
        enclosing_sets: EnclosingSets::EachIsClosed,
    };
    let parent = ParentType {
        type_: parent,
        type_source: None,
    };
    reader_selection_set(db, client, scope, parent, selection_set.item.reference()).map(Some)
}

fn unchecked_arguments(owner: SelectionOwner<'_>) -> Diagnostic {
    Diagnostic::new(
        format!("A selection in the declaration of `{owner}` passes arguments that have an error."),
        None,
    )
}

pub(crate) fn unparsed_selection(owner: SelectionOwner<'_>) -> Diagnostic {
    Diagnostic::new(
        format!("A selection in the selection set of `{owner}` did not parse."),
        None,
    )
}

fn reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<ReaderSelectionSet<VariableName>> {
    selection_set
        .slots()
        .iter()
        .try_fold(BTreeMap::new(), |mut selections, slot| {
            let selection = slot
                .item
                .as_ref()
                .map_err(|_| unparsed_selection(scope.owner))?
                .item
                .item
                .reference();
            // A `fn` without a field selects nothing.
            if let SelectionItem::Loadable(loadable) = selection.item.item.reference()
                && loadable.selection.is_err()
            {
                return selections.wrap_ok();
            }
            let alias = selection
                .response_name()
                .ok_or_else(|| unresolved_selection(scope.owner, None))?
                .item
                .0;
            if let Entry::Vacant(entry) = selections.entry(alias) {
                entry.insert(reader_item(
                    db,
                    client,
                    scope,
                    parent,
                    selection.item.item.reference(),
                )?);
            }
            selections.wrap_ok()
        })
        .map(ReaderSelectionSet)
}

fn reader_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
) -> DiagnosticResult<ReaderSelectionItem<VariableName>> {
    match item {
        SelectionItem::Field(field) => {
            reader_selection(db, client, scope, parent.type_, field).map(ReaderSelectionItem::Field)
        }
        SelectionItem::Variant(variant) => {
            let nested = variant
                .selection_set
                .as_ref()
                .map_err(|()| unparsed_selection(scope.owner))?;
            let name = variant.name.item.0;
            let mut problem = None;
            let (entity, payload) = resolve_variant(db, client, parent, name, &mut |message| {
                problem.get_or_insert(message);
            })
            .ok_or_else(|| unresolved_selection(scope.owner, problem))?;
            let selection_set = reader_selection_set(
                db,
                client,
                scope,
                ParentType {
                    type_: payload.reference(),
                    type_source: TypeSource::Payload(name).wrap_some(),
                },
                nested.item.reference(),
            )?;
            ReaderSelectionItem::Variant(ReaderVariant {
                entity,
                variant: name,
                selection_set,
            })
            .wrap_ok()
        }
        SelectionItem::SelectionSet(set) => reader_selection_set(db, client, scope, parent, set)
            .map(ReaderSelectionItem::SelectionSet),
        SelectionItem::Loadable(loadable) => {
            reader_loadable(db, client, scope, parent, loadable).map(ReaderSelectionItem::Loadable)
        }
    }
}

fn unresolved_selection(owner: SelectionOwner<'_>, problem: Option<String>) -> Diagnostic {
    let message = problem.unwrap_or_else(|| {
        format!("A selection in the declaration of `{owner}` could not be resolved.")
    });
    Diagnostic::new(message, None)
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
            return reader_selection_set(db, client, scope, target, fields).map(ReaderBody::Fields);
        }
        SelectionBody::Match(arms) => arms,
    };
    let invalid = || unresolved_selection(scope.owner, None);
    let entity = target.type_.entity_name().ok_or_else(invalid)?;
    let Some(iso_value_check::MemberNames::Complete(variants)) =
        enum_variants(db, client, target, EnumSelection::Match, &mut |_| {})
    else {
        return invalid().wrap_err();
    };
    let is_wildcard = |arm: &&WithSpan<MatchArm>| {
        matches!(arm.item.pattern.item.reference(), ArmPattern::Wildcard(_))
    };
    let mut named = BTreeMap::new();
    arms.items()
        .take_while(|arm| !is_wildcard(arm))
        .for_each(|arm| {
            if let ArmPattern::Variant(name) = arm.item.pattern.item.reference() {
                named.entry(name.0).or_insert(arm);
            }
        });
    // An arm before `_` that did not parse can be the arm of any variant.
    let arm_of_wildcard = || {
        arms.positioned()
            .find(is_wildcard)
            .ok_or_else(|| match arms.complete() {
                Some(_) => invalid(),
                None => unparsed_selection(scope.owner),
            })
    };
    let arms = variants
        .keys()
        .copied()
        .map(|name| {
            let arm = match named.get(name.reference()) {
                Some(arm) => arm.dereference(),
                None => arm_of_wildcard()?,
            };
            let nested = arm.item.body.as_ref().map_err(|()| invalid())?;
            let (_, payload) =
                resolve_variant(db, client, target, name, &mut |_| {}).ok_or_else(invalid)?;
            let payload = ParentType {
                type_: payload.reference(),
                type_source: TypeSource::Payload(name).wrap_some(),
            };
            reader_body(db, client, scope, payload, nested.item.reference())
                .map(|nested| (name, nested))
        })
        .collect::<DiagnosticResult<_>>()?;
    ReaderBody::Match(ReaderMatch { entity, arms }).wrap_ok()
}

/// The alias of what a `fn` loads, as the only item of a set.
pub(crate) fn loaded_alias() -> SelectionName {
    "value".intern().to()
}

/// `Err` when a parameter or the selection has an error.
pub(crate) fn reader_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    loadable: &LoadableDeclaration,
) -> DiagnosticResult<ReaderLoadable<VariableName>> {
    let unchecked = || unchecked_arguments(scope.owner);
    let selection = loadable
        .selection
        .as_ref()
        .map_err(|()| unparsed_selection(scope.owner))?;
    let own_type_parameters = SelectingDeclaration::Loadable(loadable).type_parameters();
    let type_parameters = scope
        .type_parameters
        .iter()
        .chain(own_type_parameters.iter())
        .copied()
        .collect::<IndexSet<_>>();
    let scope = Scope {
        type_parameters: type_parameters.as_slice(),
        ..scope
    };
    let (definitions, variables) = loadable_variables(db, client, scope, loadable);
    let definitions = definitions
        .complete()
        .ok_or_else(|| unparsed_argument_definition(scope.owner))?;
    let parameters = definitions
        .iter()
        .map(|parameter| parameter.name)
        .collect::<Vec<_>>();
    let parameter_types = definitions
        .iter()
        .map(|parameter| parameter.type_.clone().map_err(|_| unchecked()))
        .collect::<DiagnosticResult<_>>()?;
    let selection = reader_item(
        db,
        client,
        Scope {
            variables: variables.reference(),
            ..scope
        },
        parent,
        selection.item.reference(),
    )?;
    let mut captured = IndexSet::new();
    for_each_selection_in_item(
        selection.reference(),
        &mut parameters.clone(),
        &mut |selection, parameters| {
            selection.arguments.iter().for_each(|argument| {
                for_each_variable(argument, &mut |name| {
                    if !parameters.contains(name) {
                        captured.insert(name.dereference());
                    }
                });
            });
        },
    );
    ReaderLoadable {
        type_parameters: own_type_parameters.into_iter().collect(),
        parameters,
        parameter_types,
        captured: captured.into_iter().collect(),
        selection: selection.boxed(),
    }
    .wrap_ok()
}

/// `visit` receives each variable in `value`.
fn for_each_variable(value: &ArgumentValue<VariableName>, visit: &mut impl FnMut(&VariableName)) {
    match value {
        ArgumentValue::Variable(variable) => visit(variable),
        ArgumentValue::String(_) | ArgumentValue::Number(_) | ArgumentValue::Boolean(_) => {}
        ArgumentValue::Object(record) => record
            .entries
            .values()
            .for_each(|entry| for_each_variable(entry, visit)),
        ArgumentValue::List(items) => items.iter().for_each(|item| for_each_variable(item, visit)),
        ArgumentValue::Wrapper(wrapper) => for_each_variable(wrapper.payload.reference(), visit),
        ArgumentValue::Variant(variant) => {
            if let Some(payload) = variant.payload.as_ref() {
                for_each_variable(payload, visit);
            }
        }
    }
}

/// `visit` receives each field that `selection_set` selects at any depth, and
/// the parameters of each `fn` in front of it or around it, after those that
/// `parameters` already holds.
fn for_each_selection(
    selection_set: &ReaderSelectionSet<VariableName>,
    parameters: &mut Vec<VariableName>,
    visit: &mut impl FnMut(&ReaderSelection<VariableName>, &[VariableName]),
) {
    selection_set.0.values().for_each(|item| {
        for_each_selection_in_item(item, parameters, visit);
    });
}

fn for_each_selection_in_item(
    item: &ReaderSelectionItem<VariableName>,
    parameters: &mut Vec<VariableName>,
    visit: &mut impl FnMut(&ReaderSelection<VariableName>, &[VariableName]),
) {
    match item {
        ReaderSelectionItem::SelectionSet(set)
        | ReaderSelectionItem::Variant(ReaderVariant {
            selection_set: set, ..
        }) => {
            for_each_selection(set, parameters, visit);
        }
        ReaderSelectionItem::Loadable(loadable) => {
            let enclosing = parameters.len();
            parameters.extend_from_slice(loadable.parameters.as_slice());
            let item = loadable.selection.reference();
            for_each_selection_in_item(item, parameters, visit);
            parameters.truncate(enclosing);
        }
        ReaderSelectionItem::Field(selection) => {
            visit(selection, parameters);
            if let Some(Ok(body)) = selection.selection_set.as_ref() {
                for_each_selection_in_body(body, parameters, visit);
            }
        }
    }
}

fn for_each_selection_in_body(
    body: &NestedSelectionSet<VariableName>,
    parameters: &mut Vec<VariableName>,
    visit: &mut impl FnMut(&ReaderSelection<VariableName>, &[VariableName]),
) {
    match body {
        ReaderBody::Fields(fields) => {
            for_each_selection(fields, parameters, visit);
        }
        ReaderBody::Match(matched) => matched
            .arms
            .values()
            .for_each(|body| for_each_selection_in_body(body, parameters, visit)),
    }
}

fn reader_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: &IsoType,
    selection: &Selection,
) -> DiagnosticResult<ReaderSelection<VariableName>> {
    let unchecked = || unchecked_arguments(scope.owner);
    let mut problem = None;
    let (field, resolved) = resolve_selection(
        db,
        client,
        scope.type_parameters,
        parent,
        selection,
        None,
        &mut |error| {
            problem.get_or_insert_with(|| error.message.to_string());
        },
    )
    .and_then(|(field, resolved)| (field, resolved?).wrap_some())
    .ok_or_else(|| unresolved_selection(scope.owner, problem))?;
    let record = resolved.record?;
    let arguments = check_arguments(
        db,
        client,
        Callee::Field(FieldCallee {
            scope,
            field,
            editable: None,
        }),
        resolved.parameters.reference(),
        selection.name.location,
        selection.arguments.as_ref(),
        &mut |_| {},
    )
    .ok_or_else(unchecked)?;
    ReaderSelection {
        name: field,
        type_arguments: resolved.type_arguments,
        arguments,
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| {
                let Some(target) = record.as_ref() else {
                    return ().wrap_err().wrap_ok();
                };
                let nested = nested.as_ref().map_err(|()| unchecked())?;
                let target = ParentType {
                    type_: target,
                    type_source: TypeSource::Field(selection.name.item.0).wrap_some(),
                };
                reader_body(db, client, scope, target, nested.item.reference()).map(Ok)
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
        ArgumentDefinition, ListItems, ReaderSelection, ReaderSelectionItem, ReaderSelectionSet,
        field_argument_definitions, selectable_reader_selection_set,
    };
    use crate::test_profile::{DEMO, TestProfile, key, number, source_path};
    use crate::validation::SelectableKey;
    use crate::{ClientId, IsographDb};

    const CLIENT: ClientId = ClientId(1);

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(source_path(path), contents.dereference().to_owned());
        }
        db
    }

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        selectable_reader_selection_set(db, CLIENT, field).clone()
    }

    fn argument_definitions_of(sources: &str) -> DiagnosticResult<ListItems<ArgumentDefinition>> {
        let db = db_with(&[("src/a.ts", sources)]);
        let field = key("Root", "a");
        field_argument_definitions(db.reference(), CLIENT, field).clone()
    }

    fn primitive(name: &str) -> IsoType {
        IsoType::Entity(
            EntityHead::resolve(name.intern().to(), || None)
                .expect("the fixture names a built-in entity")
                .apply::<()>(Vec::new())
                .expect("the fixture names a primitive without parameters")
                .expect("there are no arguments"),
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
            .to::<ListItems<_>>()
            .wrap_ok()
        );
        assert_eq!(
            argument_definitions_of("iso(`field Root.a`)"),
            vec![].to::<ListItems<_>>().wrap_ok()
        );
    }

    #[test]
    fn a_later_argument_definition_of_a_name_is_in_its_position() {
        assert_eq!(
            argument_definitions_of("iso(`field Root.a(size: Number, size: String)`)"),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("Number").wrap_ok(),
                },
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("String").wrap_ok(),
                },
            ]
            .to::<ListItems<_>>()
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
        let sources = "iso(`field Root.Page {}`) iso(`fn() => Page`)";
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
                    "A selection in the selection set of `Root.A` did not parse.",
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
                "A selection in the declaration of `Root.A` passes arguments that have an error.",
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
                        arguments: number("1").wrap_vec(),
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
            .map(|(alias, item)| (alias.lookup(), name_of(alias.lookup(), item)))
            .collect::<Vec<_>>()
    }

    fn name_of(alias: &'static str, item: &ReaderSelectionItem<VariableName>) -> &'static str {
        match item {
            ReaderSelectionItem::Field(field) => field.name.selectable.lookup(),
            ReaderSelectionItem::Variant(variant) => variant.variant.lookup(),
            ReaderSelectionItem::SelectionSet(_) => alias,
            ReaderSelectionItem::Loadable(loadable) => {
                name_of(alias, loadable.selection.reference())
            }
        }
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

    fn reader_of_match(arms: &str) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        let source = format!(
            "iso(`field Root.next to Option<Root>`) iso(`field Root.a`) iso(`field Root.b`) iso(`field Root.A {{ match next {{ {arms} }} }}`)"
        );
        let db = db_with(&[("src/a.ts", source.as_str())]);
        declaration_selection_set_of(db.reference(), key("Root", "A"))
    }

    #[test]
    fn a_match_without_the_arm_of_a_variant_is_an_error() {
        for arms in [
            "Some => {}",
            "5 => { a }, _ => { b }",
            "None => {} 5, _ => { a }",
        ] {
            assert!(reader_of_match(arms).is_err(), "{arms}");
        }
    }

    #[test]
    fn unparsed_text_next_to_the_arms_of_every_variant_is_not_an_error() {
        let expected = reader_of_match("None => {}, Some => { a }");
        assert!(expected.is_ok());
        assert_eq!(reader_of_match("None => {}, Some => { a } 5"), expected);
    }

    #[test]
    fn a_later_arm_of_a_variant_is_not_read() {
        let expected = reader_of_match("None => {}, Some => { a }");
        assert!(expected.is_ok());
        for arms in [
            "None => {}, Some => { a }, Some => { b }",
            "None => {}, _ => { a }, Some => { b }",
        ] {
            assert_eq!(reader_of_match(arms), expected, "{arms}");
        }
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
