use crate::type_parameter_for_path::{SelectingDeclaration, parameters, parsed_variables};
pub use iso_value_check::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, ParameterSource, VariantArgumentValue,
    WrapperArgumentValue,
};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectionName, VariableName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::string_key::Intern;
use iso_types::{EntityType, FieldType, IsoType, SelectableKey, TypeParameterName, field_key};
use isograph_parser::{
    ArmPattern, LoadableDeclaration, SelectableDeclaration, Selection, SelectionBody,
    SelectionItem, SelectionSet, Unwrap, VariableDeclaration, VariableDeclarationList,
    canonical_type, complete, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::check_value::{
    Callee, EnclosingSets, FieldCallee, Scope, SelectionOwner, check_arguments,
};
use crate::declaration::{
    check_type_parameter, invalid_type, resolve_target_type_with, resolve_type_with,
};
use crate::directive_set::{is_global, written_description};
use crate::enclosing_types::types_inside_selection_set;
use crate::entity_definition::{
    entity_body, id_member, record_key_type, variant_payload, variants_with_type_argument,
};
use crate::entry_layers::{LayerAtSelection, layers_at_selection, target_at_selection};
use crate::resolve_selection::{
    SelectedField, definition_with_key, enum_variants, payload_is_type_parameter, record_type,
    resolve_selection, resolve_variant,
};
use crate::schema::{FieldLiteral, LiteralContextOf, literal_context, literal_item};
use crate::selectable_definition::{
    HeaderPart, ParameterPart, SelectableFunction, definition_of_literal,
    field_argument_definitions, field_function, field_parents, field_target, field_type,
    field_type_parameters, parent_type_parameters,
};
use crate::selection_set_layers::{
    LayerType, PlanLayers, SelectionSetLayers, UnwrapPosition, plan_layer,
};
use crate::validation::{EnumSelection, ParentType, SELECTION_ON_OPAQUE_TYPE, TypeSource};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralSpan};

pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<FieldLiteral<'_>> {
    let literal = definition_with_key(db, client, field)?.literal()?;
    literal_item(db, literal)?.field()
}

pub fn field_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)> {
    literal_context(db, field_literal(db, client, field)?.id)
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

pub(crate) fn declared_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> DiagnosticResult<IsoType> {
    let type_parameters = parameters(declaration.parent_type_parameters.as_ref())
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    let parent = declaration.parent_type.reference();
    record_type(db, client, type_parameters.as_slice(), parent)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterSignature {
    pub name: VariableName,
    pub type_: String,
    pub source: Result<ParameterSource, ()>,
    pub description: Option<DescriptionValue>,
}

pub fn parameter_signature(parameter: &VariableDeclaration) -> ParameterSignature {
    ParameterSignature {
        name: parameter.name.item.0,
        type_: canonical_type(parameter.type_.item.reference()),
        source: parameter_source(parameter).map_err(|_| ()),
        description: written_description(parameter.directive_set.as_ref()),
    }
}

pub fn parameter_signatures(list: &VariableDeclarationList) -> Vec<Result<ParameterSignature, ()>> {
    list.0
        .iter()
        .map(|slot| {
            let slot = slot.item.as_ref().map_err(|_| ())?;
            parameter_signature(slot.item.item.reference()).wrap_ok()
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    /// `Some` only for the selection set of a declaration or of a `fn`, and for
    /// the braces of a list. What the selection sets inside it remove is in
    /// these `selection_set_layers` too, up to the next list or `fn`.
    pub selection_set_layers: Option<SelectionSetLayers>,
    pub selections:
        BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    Field(ReaderSelection<TVariable, TTypeArguments, TRecord>),
    Variant(ReaderVariant<TVariable, TTypeArguments, TRecord>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments, TRecord>),
    Loadable(ReaderLoadable<TVariable, TTypeArguments, TRecord>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    pub type_parameters: Vec<TypeParameterName>,
    pub parameters: Vec<TVariable>,
    pub parameter_types: TTypeArguments,
    /// In a plan, the globals are the last, because `PlanVariable` counts the
    /// others.
    pub captured: Vec<CapturedVariable<TVariable>>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
    /// Where the removed layers are in the value of `selection`.
    pub layers: Option<PlanLayers>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CapturedVariable<TVariable> {
    pub outside: TVariable,
    pub inside: TVariable,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderVariant<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    pub entity: EntityName,
    pub variant: common_lang_types::VariantName,
    pub selection_set: NestedSelectionSet<TVariable, TTypeArguments, TRecord>,
}

/// The derived `Ord` decides the order of the selection sets in the generated
/// files, so another order of these fields changes the files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    pub name: SelectableKey,
    pub type_arguments: TTypeArguments,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub target: SelectedTarget<TVariable, TTypeArguments, TRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectedTarget<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    Opaque,
    WholeRecord(TRecord),
    Body(NestedSelectionSet<TVariable, TTypeArguments, TRecord>),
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

pub type NestedSelectionSet<V, A = Vec<FieldType>, R = FieldType> =
    ReaderBody<ReaderSelectionSet<V, A, R>, ReaderMatch<V, A, R>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderMatch<V, A = Vec<FieldType>, R = FieldType> {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ReaderArm<V, A, R>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderArm<V, A = Vec<FieldType>, R = FieldType> {
    /// The reader gets the payload of the variant as it is.
    WholePayload(R),
    Body(NestedSelectionSet<V, A, R>),
}

/// A position in the arguments of the loadable whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);

/// What a variable of a declaration is in a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalOrGlobal {
    Local(PlanVariable),
    /// The value that the app passes under this name where it starts the page.
    Global(VariableName),
}

pub fn target_detail_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> Option<String> {
    let target = declaration.target_type.as_ref()?.as_ref().ok()?;
    let type_parameters = SelectingDeclaration::Selectable(declaration)
        .declared_type_parameters()
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    match resolve_target_type_with(db, client, type_parameters.as_slice(), target, &mut |_| {}) {
        Ok(FieldType::Opaque(())) => None,
        Ok(target) => target.to_string().wrap_some(),
        Err(_) => target.item.name.item.to_string().wrap_some(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldSelf<'db> {
    Record(&'db EntityType),
    UnknownRecord,
    Id(RecordId<'db>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordId<'db> {
    pub member: SelectableKey,
    pub record: &'db EntityType,
}

pub fn field_self<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<FieldSelf<'_>> {
    let IsoType::Entity(record) = field_parent(db, client, field).clone_err()? else {
        return FieldSelf::UnknownRecord.wrap_ok();
    };
    match field_function(db, client, field).clone_err()? {
        SelectableFunction::SelectMember | SelectableFunction::SelectListMember => {
            return FieldSelf::Record(record).wrap_ok();
        }
        SelectableFunction::Attached | SelectableFunction::Plugin(_) => {}
    }
    match id_member(db, client, record.name())
        .clone_err()?
        .dereference()
    {
        None => FieldSelf::Record(record),
        Some(member) => FieldSelf::Id(RecordId { member, record }),
    }
    .wrap_ok()
}

pub fn record_id_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    id: RecordId<'_>,
) -> DiagnosticResult<FieldType> {
    let key = id.member.selectable.unchecked_conversion();
    record_key_type(
        db,
        client,
        id.record.clone().to::<EntityType<_>>().reference(),
        key,
    )
    .map_err(|()| invalid_type())
}

pub(crate) fn selected_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
) -> Option<DiagnosticResult<FieldType>> {
    let target = field_target(db, client, selected.field).as_ref()?;
    selected.substitute(target).wrap_some()
}

pub(crate) fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
) -> DiagnosticResult<FieldType> {
    selected.substitute(field_type(db, client, selected.field))
}

fn span_in_header(declaration: &SelectableDeclaration, part: HeaderPart) -> Option<LiteralSpan> {
    let (list, name) = match part {
        HeaderPart::ParentTypeParameter(name) => (&declaration.parent_type_parameters, name),
        HeaderPart::TypeParameter(name) => (&declaration.type_parameters, name),
        HeaderPart::Parameter(part) => {
            return span_of_parameter(declaration.variable_definitions.as_ref()?, part);
        }
    };
    let parameter = parameters(list.as_ref()).find(|parameter| parameter.item.0 == name)?;
    LiteralSpan(parameter.location).wrap_some()
}

pub(crate) fn span_of_parameter(
    list: &WithSpan<VariableDeclarationList>,
    part: ParameterPart,
) -> Option<LiteralSpan> {
    let (ParameterPart::Name(index) | ParameterPart::Type(index)) = part;
    let slot = list.item.0.get(index)?.item.as_ref().ok()?;
    let parameter = slot.item.item.reference();
    LiteralSpan(match part {
        ParameterPart::Name(_) => parameter.name.location,
        ParameterPart::Type(_) => parameter.type_.location,
    })
    .wrap_some()
}

pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> (Option<IsoType>, IndexSet<TypeParameterName>) {
    let mut scope = IndexSet::new();
    let annotation = declaration.parent_type.reference();
    parameters(declaration.parent_type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut scope, parameter, report);
    });
    let parent = resolve_type_with(db, client, scope.as_slice(), annotation, report).ok();
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut scope, parameter, report);
    });
    definition_of_literal(declaration)
        .header_errors(SelectionOwner::Field(declaration).reference())
        .into_iter()
        .filter_map(|(part, message)| {
            Diagnostic::new(message, span_in_header(declaration, part)?).wrap_some()
        })
        .for_each(&mut *report);
    parsed_variables(declaration.variable_definitions.as_ref()).for_each(|parameter| {
        let annotation = parameter.item.type_.reference();
        let _ = resolve_type_with(db, client, scope.as_slice(), annotation, report);
    });
    if let Some(Ok(annotation)) = declaration.target_type.as_ref() {
        let _ = resolve_target_type_with(db, client, scope.as_slice(), annotation, report);
    }
    (parent, scope)
}

pub(crate) fn argument_definitions<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    declarations: impl IntoIterator<Item = &'a WithSpan<VariableDeclaration>>,
) -> Vec<ArgumentDefinition> {
    declarations
        .into_iter()
        .map(|definition| ArgumentDefinition {
            name: definition.item.name.item.0,
            type_: record_type(
                db,
                client,
                type_parameters,
                definition.item.type_.reference(),
            ),
            source: parameter_source(definition.item.reference()),
        })
        .collect()
}

pub(crate) fn parameter_source(
    parameter: &VariableDeclaration,
) -> DiagnosticResult<ParameterSource> {
    is_global(parameter).map(|global| {
        if global {
            ParameterSource::Global
        } else {
            ParameterSource::Caller
        }
    })
}

pub(crate) fn unparsed_argument_definition(owner: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new(
        format!("An argument definition of `{owner}` did not parse."),
        None,
    )
}

#[memo]
pub fn field_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<IsoType> {
    field_parents(db, client, key.entity(), key.selectable)
        .iter()
        .flatten()
        .find(|parent| field_key(key.selectable, parent) == key)
        .cloned()
        .ok_or_else(|| field_declaration_diagnostic(key))
}

#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
    let parent = field_parent(db, client, field).clone_err()?;
    let Some(FieldLiteral { item, .. }) = field_literal(db, client, field) else {
        return None.wrap_ok();
    };
    let Some(selection_set) = item.selection_set.as_ref() else {
        return None.wrap_ok();
    };
    let of_parent = parent_type_parameters(db, client, field).clone_err()?;
    let own = field_type_parameters(db, client, field).clone_err()?;
    let type_parameters = of_parent.iter().chain(own.iter()).copied();
    let type_parameters = type_parameters.collect::<IndexSet<_>>();
    let scope = Scope {
        owner: SelectionOwner::Field(item),
        type_parameters: type_parameters.as_slice(),
        variables: field_argument_definitions(db, client, field).clone_err()?,
        enclosing_sets: EnclosingSets::EachIsClosed,
        enclosing_types: &[],
        selection_sets_in_reach: 0,
    };
    let record = FieldType::from(parent.clone());
    let parent = ParentType {
        type_: record.reference(),
        type_source: None,
        enum_layers: &[],
    };
    let unwraps = item.unwraps.iter();
    let set = selection_set.item.reference();
    let (reader, selection_set_layers) =
        reader_selection_set_with_unwraps(db, client, scope, parent, unwraps, set)?;
    ReaderSelectionSet {
        selection_set_layers,
        ..reader
    }
    .wrap_some()
    .wrap_ok()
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

/// Where the unwraps that are in scope remove layers, for each alias.
type LayersOfSelections = BTreeMap<SelectionName, Option<PlanLayers>>;

type BodyWithLayers = (NestedSelectionSet<VariableName>, Option<PlanLayers>);

fn reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<(ReaderSelectionSet<VariableName>, LayersOfSelections)> {
    let selections = selection_set
        .0
        .iter()
        .try_fold(BTreeMap::new(), |mut selections, slot| {
            let selection = slot
                .item
                .as_ref()
                .map_err(|_| unparsed_selection(scope.owner))?
                .item
                .item
                .reference();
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
            selections.wrap_ok::<Diagnostic>()
        })?;
    let (selections, layers) = selections
        .into_iter()
        .map(|(alias, (item, layers))| ((alias, item), (alias, layers)))
        .unzip();
    let reader = ReaderSelectionSet {
        selection_set_layers: None,
        selections,
    };
    (reader, layers).wrap_ok()
}

/// The `SelectionSetLayers` are not in the returned reader. A `fn` captures
/// the value of a field only if their readers are equal, and a `Cell` that an
/// unwrap further out removes can be around a layer of the selection set.
pub(crate) fn reader_selection_set_with_unwraps<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<(ReaderSelectionSet<VariableName>, Option<SelectionSetLayers>)> {
    let unwraps = unwraps.collect::<Vec<_>>();
    let enclosing_types =
        types_inside_selection_set(unwraps.iter().copied(), scope.enclosing_types);
    let inside = Scope {
        enclosing_types: enclosing_types.as_slice(),
        selection_sets_in_reach: scope.selection_sets_in_reach + 1,
        ..scope
    };
    let enum_layers = layers_inside_selection_set(parent.enum_layers);
    let parent = ParentType {
        enum_layers: enum_layers.as_slice(),
        ..parent
    };
    let (reader, selections) = reader_selection_set(db, client, inside, parent, selection_set)?;
    let unwraps = unwraps
        .into_iter()
        .map(|type_| {
            let entity = type_.item.name.item.0;
            LayerType {
                entity,
                variant: variants_with_type_argument(db, client, entity).next(),
            }
        })
        .collect::<Vec<_>>();
    let selection_set_layers = if unwraps.is_empty() {
        SelectionSetLayers::without_unwraps(selections)
    } else {
        SelectionSetLayers {
            unwraps,
            selections,
        }
        .wrap_some()
    };
    (reader, selection_set_layers).wrap_ok()
}

pub(crate) fn layers_inside_selection_set(layers: &[LayerAtSelection]) -> Vec<LayerAtSelection> {
    layers
        .iter()
        .map(|layer| LayerAtSelection {
            type_: layer.type_.clone(),
            removed_by: layer.removed_by.map(|type_| UnwrapPosition {
                selection_set: type_.selection_set + 1,
                ..type_
            }),
        })
        .collect()
}

fn reader_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
) -> DiagnosticResult<(ReaderSelectionItem<VariableName>, Option<PlanLayers>)> {
    match item {
        SelectionItem::Field(field) => {
            let (reader, layers) = reader_selection(db, client, scope, parent, field)?;
            (ReaderSelectionItem::Field(reader), layers)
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
            let parent = payload.parent(TypeSource::Payload(name).wrap_some());
            let (reader, layers) =
                reader_selection_set(db, client, scope, parent, nested.item.reference())?;
            let body = (ReaderBody::Fields(reader), PlanLayers::object(layers));
            let removed_layers = payload.removed_layers.as_slice();
            let (selection_set, layers) =
                inside_removed_layers(db, client, scope, removed_layers, body)?;
            let reader = ReaderVariant {
                entity,
                variant: name,
                selection_set,
            };
            (ReaderSelectionItem::Variant(reader), layers)
        }
        SelectionItem::SelectionSet(set) => {
            let (reader, layers) = reader_selection_set(db, client, scope, parent, set)?;
            (
                ReaderSelectionItem::SelectionSet(reader),
                PlanLayers::object(layers),
            )
        }
        SelectionItem::UnwrappedSelectionSet(unwrapped) => {
            let set = unwrapped
                .selection_set
                .as_ref()
                .map_err(|()| unparsed_selection(scope.owner))?;
            let unwraps = unwrapped.unwraps.iter();
            let set = set.item.reference();
            let (reader, selection_set_layers) =
                reader_selection_set_with_unwraps(db, client, scope, parent, unwraps, set)?;
            (
                ReaderSelectionItem::SelectionSet(reader),
                selection_set_layers.map(PlanLayers::UnwrappedSelectionSet),
            )
        }
        SelectionItem::Loadable(loadable) => {
            let reader = reader_loadable(db, client, scope, parent, loadable)?;
            (ReaderSelectionItem::Loadable(reader), None)
        }
    }
    .wrap_ok()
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
) -> DiagnosticResult<BodyWithLayers> {
    let arms = match body {
        SelectionBody::Fields(fields) => {
            let (reader, layers) = reader_selection_set(db, client, scope, target, fields)?;
            return (ReaderBody::Fields(reader), PlanLayers::object(layers)).wrap_ok();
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
    let slots = arms.0.as_slice();
    let wildcard = slots
        .iter()
        .position(|slot| {
            slot.item
                .as_ref()
                .is_ok_and(|slot| matches!(slot.item.item.pattern.item, ArmPattern::Wildcard(_)))
        })
        .unwrap_or(slots.len());
    let (before_wildcard, from_wildcard) = slots.split_at(wildcard);
    let mut named = BTreeMap::new();
    items_that_parsed(before_wildcard).for_each(|arm| {
        if let ArmPattern::Variant(name) = arm.item.pattern.item.reference() {
            named.entry(name.0).or_insert(arm);
        }
    });
    // Text before `_` that did not parse can be the arm of any variant.
    let arm_of_wildcard = || {
        if complete(before_wildcard).is_some() {
            items_that_parsed(from_wildcard).next().ok_or_else(invalid)
        } else {
            unparsed_selection(scope.owner).wrap_err()
        }
    };
    let (arms, layers_of_arms): (_, Vec<_>) = variants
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
            let parent = payload.parent(TypeSource::Payload(name).wrap_some());
            let body = reader_body(db, client, scope, parent, nested.item.reference())?;
            let removed_layers = payload.removed_layers.as_slice();
            let (body, layers) = inside_removed_layers(db, client, scope, removed_layers, body)?;
            let layers = layers.map(|layers| (name, layers));
            ((name, ReaderArm::Body(body)), layers).wrap_ok()
        })
        .collect::<DiagnosticResult<_>>()?;
    let layers = PlanLayers::variants(entity, layers_of_arms.into_iter().flatten().collect());
    (ReaderBody::Match(ReaderMatch { entity, arms }), layers).wrap_ok()
}

/// `layers` has no removed layer outside the objects of `body`.
fn body_with_selection_set_layers(
    body: NestedSelectionSet<VariableName>,
    layers: Option<PlanLayers>,
) -> NestedSelectionSet<VariableName> {
    match (body, layers) {
        (ReaderBody::Fields(reader), Some(PlanLayers::Object(selections))) => {
            ReaderBody::Fields(ReaderSelectionSet {
                selection_set_layers: SelectionSetLayers::without_unwraps(selections),
                ..reader
            })
        }
        (ReaderBody::Match(matched), Some(PlanLayers::Variants(mut variants))) => {
            let arms = matched.arms.into_iter().map(|(name, arm)| {
                let arm = match arm {
                    ReaderArm::WholePayload(_) => arm,
                    ReaderArm::Body(body) => ReaderArm::Body(body_with_selection_set_layers(
                        body,
                        variants.arms.remove(name.reference()),
                    )),
                };
                (name, arm)
            });
            ReaderBody::Match(ReaderMatch {
                entity: matched.entity,
                arms: arms.collect(),
            })
        }
        (body, _) => body,
    }
}

fn inside_removed_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    removed_layers: &[LayerAtSelection],
    body: BodyWithLayers,
) -> DiagnosticResult<BodyWithLayers> {
    removed_layers
        .iter()
        .rev()
        .try_fold(body, |(body, inside), layer| {
            let layers = plan_layer(db, client, scope.selection_sets_in_reach, layer, inside);
            if layer.is_cell() {
                return (body, layers).wrap_ok();
            }
            let entity = layer.type_.name();
            let Some(Ok(iso_value_check::ConstructorShape::Enum(variants))) =
                entity_body(db, client, entity)
            else {
                return invalid_type().wrap_err();
            };
            let arms = variants
                .parsed()
                .keys()
                .copied()
                .map(|name| {
                    let arm = if payload_is_type_parameter(db, client, entity, name) {
                        ReaderArm::Body(body.clone())
                    } else {
                        ReaderArm::WholePayload(
                            variant_payload(db, client, layer.type_.reference(), name)
                                .map_err(|()| invalid_type())?,
                        )
                    };
                    (name, arm).wrap_ok()
                })
                .collect::<DiagnosticResult<_>>()?;
            (ReaderBody::Match(ReaderMatch { entity, arms }), layers).wrap_ok()
        })
}

pub(crate) fn loaded_alias() -> SelectionName {
    "value".intern().to()
}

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
    let own_type_parameters = parameters(loadable.type_parameters.as_ref())
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    let type_parameters = scope
        .type_parameters
        .iter()
        .chain(own_type_parameters.iter())
        .copied()
        .collect::<IndexSet<_>>();
    let scope = Scope {
        type_parameters: type_parameters.as_slice(),
        enclosing_types: &[],
        selection_sets_in_reach: 1,
        ..scope
    };
    let declarations = loadable
        .variable_definitions
        .as_ref()
        .ok()
        .and_then(|list| every_item(list.item.0.reference()))
        .ok_or_else(|| unparsed_argument_definition(scope.owner))?;
    let definitions = argument_definitions(db, client, scope.type_parameters, declarations);
    let variables = [definitions.as_slice(), scope.variables].concat();
    let (parameters, parameter_types) = definitions
        .into_iter()
        .filter(|parameter| !matches!(parameter.source, Ok(ParameterSource::Global)))
        .map(|parameter| {
            parameter.source.map_err(|_| unchecked())?;
            let type_ = parameter.type_.map_err(|_| unchecked())?;
            (parameter.name, type_.to()).wrap_ok()
        })
        .collect::<DiagnosticResult<(Vec<_>, Vec<_>)>>()?;
    let enum_layers = layers_inside_selection_set(parent.enum_layers);
    let (selection, layers) = reader_item(
        db,
        client,
        Scope {
            variables: variables.as_slice(),
            ..scope
        },
        ParentType {
            enum_layers: enum_layers.as_slice(),
            ..parent
        },
        selection.item.reference(),
    )?;
    let captured = variables_in_item(selection.reference())
        .filter(|name| !parameters.contains(name))
        .collect::<IndexSet<_>>();
    ReaderLoadable {
        type_parameters: own_type_parameters.into_iter().collect(),
        parameters,
        parameter_types,
        captured: captured
            .into_iter()
            .map(|name| CapturedVariable {
                outside: name,
                inside: name,
            })
            .collect(),
        selection: selection.boxed(),
        layers,
    }
    .wrap_ok()
}

fn variables_in_item(
    item: &ReaderSelectionItem<VariableName>,
) -> Box<dyn Iterator<Item = VariableName> + '_> {
    match item {
        ReaderSelectionItem::SelectionSet(set) => {
            set.selections.values().flat_map(variables_in_item).boxed()
        }
        ReaderSelectionItem::Variant(variant) => {
            variables_in_body(variant.selection_set.reference())
        }
        ReaderSelectionItem::Loadable(loadable) => loadable
            .captured
            .iter()
            .map(|variable| variable.outside)
            .boxed(),
        ReaderSelectionItem::Field(selection) => {
            let in_target = match selection.target.reference() {
                SelectedTarget::Body(body) => variables_in_body(body),
                SelectedTarget::Opaque | SelectedTarget::WholeRecord(_) => {
                    std::iter::empty().boxed()
                }
            };
            selection
                .arguments
                .iter()
                .flat_map(variables_in_value)
                .chain(in_target)
                .boxed()
        }
    }
}

fn variables_in_body(
    body: &NestedSelectionSet<VariableName>,
) -> Box<dyn Iterator<Item = VariableName> + '_> {
    match body {
        ReaderBody::Fields(fields) => fields
            .selections
            .values()
            .flat_map(variables_in_item)
            .boxed(),
        ReaderBody::Match(matched) => matched
            .arms
            .values()
            .flat_map(|arm| match arm {
                ReaderArm::WholePayload(_) => std::iter::empty().boxed(),
                ReaderArm::Body(body) => variables_in_body(body),
            })
            .boxed(),
    }
}

fn variables_in_value(
    value: &ArgumentValue<VariableName>,
) -> Box<dyn Iterator<Item = VariableName> + '_> {
    match value {
        ArgumentValue::Variable(variable) => std::iter::once(variable.dereference()).boxed(),
        ArgumentValue::String(_) | ArgumentValue::Number(_) | ArgumentValue::Boolean(_) => {
            std::iter::empty().boxed()
        }
        ArgumentValue::Object(record) => {
            record.entries.values().flat_map(variables_in_value).boxed()
        }
        ArgumentValue::List(items) => items.iter().flat_map(variables_in_value).boxed(),
        ArgumentValue::Wrapper(wrapper) => variables_in_value(wrapper.payload.reference()),
        ArgumentValue::Variant(variant) => {
            variant.payload.iter().flat_map(variables_in_value).boxed()
        }
    }
}

pub(crate) fn reader_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection: &Selection,
) -> DiagnosticResult<(ReaderSelection<VariableName>, Option<PlanLayers>)> {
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
        resolved.parameters.as_slice(),
        selection.name.location,
        selection.arguments.as_ref(),
        &mut |_| {},
    )
    .ok_or_else(unchecked)?;
    let entries = selection.entries.as_slice();
    let enclosing_types = scope.enclosing_types;
    let (target, layers) = match (record, selection.selection_set.as_ref()) {
        (None, None) => (SelectedTarget::Opaque, None),
        (None, Some(_)) => {
            return Diagnostic::new(SELECTION_ON_OPAQUE_TYPE, None).wrap_err();
        }
        (Some(record), None) => {
            let target = record.reference();
            let layers = layers_at_selection(db, client, field, target, enclosing_types, entries)
                .iter()
                .rfold(None, |inside, layer| {
                    plan_layer(db, client, scope.selection_sets_in_reach, layer, inside)
                });
            (SelectedTarget::WholeRecord(record), layers)
        }
        (Some(record), Some(nested)) => {
            let nested = nested.as_ref().map_err(|()| unchecked())?;
            let target = target_at_selection(
                db,
                client,
                field,
                record.reference(),
                enclosing_types,
                entries,
            );
            let parent = target.parent(TypeSource::Field(selection.name.item.0).wrap_some());
            let nested = nested.item.reference();
            let is_list = field_function(db, client, field).as_ref().ok()
                == SelectableFunction::SelectListMember.reference().wrap_some();
            let (body, layers) = if is_list {
                let enclosing_types =
                    types_inside_selection_set(std::iter::empty(), enclosing_types);
                let scope = Scope {
                    enclosing_types: enclosing_types.as_slice(),
                    selection_sets_in_reach: 1,
                    ..scope
                };
                let (body, layers) = reader_body(db, client, scope, parent, nested)?;
                (body_with_selection_set_layers(body, layers), None)
            } else {
                reader_body(db, client, scope, parent, nested)?
            };
            let layers = (0..target.cells_that_stay).fold(layers, |layers, _| {
                layers.map(|layers| PlanLayers::Cell(layers.boxed()))
            });
            let body = (body, layers);
            let removed_layers = target.removed_layers.as_slice();
            let (body, layers) = inside_removed_layers(db, client, scope, removed_layers, body)?;
            (SelectedTarget::Body(body), layers)
        }
    };
    let reader = ReaderSelection {
        name: field,
        type_arguments: resolved.type_arguments,
        arguments,
        target,
    };
    (reader, layers).wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{Diagnostic, DiagnosticResult, SelectionName, VariableName};
    use indexmap::set::Slice;
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::{EntityType, FieldType, IsoType};
    use prelude::Postfix;

    use super::{
        ArgumentDefinition, ParameterSource, ReaderSelection, ReaderSelectionItem,
        ReaderSelectionSet, SelectedTarget, selectable_reader_selection_set,
    };
    use crate::SelectableKey;
    use crate::test_profile::{CLIENT, DEMO, TestProfile, db_with, key, number};
    use crate::{IsographDb, field_argument_definitions, field_argument_names};

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        selectable_reader_selection_set(db, CLIENT, field).clone()
    }

    fn without_selection_set_layers(
        selections: BTreeMap<SelectionName, ReaderSelectionItem<VariableName>>,
    ) -> ReaderSelectionSet<VariableName> {
        ReaderSelectionSet {
            selection_set_layers: None,
            selections,
        }
    }

    fn argument_definitions_of(sources: &str) -> DiagnosticResult<Vec<ArgumentDefinition>> {
        let db = db_with(&[("src/a.ts", sources)]);
        let field = key("Root", "a");
        field_argument_definitions(db.reference(), CLIENT, field).clone()
    }

    fn primitive(name: &str) -> IsoType {
        IsoType::Entity(EntityType::declared(name.intern().to(), Slice::new()))
    }

    #[test]
    fn the_argument_definitions_of_a_field_are_in_the_order_of_its_declaration() {
        assert_eq!(
            argument_definitions_of("iso(`field Root.a(size: Number, ids: String)`)"),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("Number").wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
                ArgumentDefinition {
                    name: "ids".intern().to(),
                    type_: primitive("String").wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
            ]
            .wrap_ok()
        );
        assert_eq!(argument_definitions_of("iso(`field Root.a`)"), Ok(vec![]));
    }

    #[test]
    fn the_names_of_the_arguments_are_unknown_when_text_after_one_did_not_parse() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`field Root.a(size: Number 5, ids: String)`)",
        )]);
        assert!(field_argument_names(db.reference(), CLIENT, key("Root", "a")).is_err());
    }

    #[test]
    fn a_later_argument_definition_of_a_name_is_in_its_position() {
        assert_eq!(
            argument_definitions_of("iso(`field Root.a(size: Number, size: String)`)"),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("Number").wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("String").wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
            ]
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
        let sources = "iso(`field Root.Page => {}`) iso(`fn() => Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "Page")),
            without_selection_set_layers(BTreeMap::new())
                .wrap_some()
                .wrap_ok()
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
                "iso(`field Root.user to Root`) iso(`field Root.name to Root`) iso(`field Root.first`) iso(`field Root.A => {selection_set}`)"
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
    fn a_selection_set_on_a_field_without_a_target_is_an_error() {
        let sources = "iso(`field Root.name`) iso(`field Root.A => { name { first } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            Diagnostic::new("A selection does not fit `_`.", None).wrap_err()
        );
    }

    #[test]
    fn a_selection_without_a_selection_set_has_the_type_of_its_record() {
        let sources = "iso(`field Root.at<T> to T`) iso(`field Root.A => { at<Number> }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            without_selection_set_layers(BTreeMap::from([(
                "at".intern().to(),
                ReaderSelectionItem::Field(ReaderSelection {
                    name: key("Root", "at"),
                    type_arguments: FieldType::from(primitive("Number")).wrap_vec(),
                    arguments: Vec::new(),
                    target: SelectedTarget::WholeRecord(primitive("Number").to()),
                }),
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }

    #[test]
    fn an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection() {
        let sources =
            "iso(`field Root.user(id: Number)`) iso(`field Root.A => { user(: 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            Diagnostic::new(
                "A selection in the declaration of `Root.A` passes arguments that have an error.",
                None,
            )
            .wrap_err()
        );
        let sources = "iso(`field Root.user(id: Number)`) iso(`field Root.other`) iso(`field Root.A => { user(1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            without_selection_set_layers(BTreeMap::from([
                (
                    "user".intern().to(),
                    ReaderSelectionItem::Field(ReaderSelection {
                        name: key("Root", "user"),
                        type_arguments: Vec::new(),
                        arguments: number("1").wrap_vec(),
                        target: SelectedTarget::Opaque,
                    }),
                ),
                (
                    "other".intern().to(),
                    ReaderSelectionItem::Field(ReaderSelection {
                        name: key("Root", "other"),
                        type_arguments: Vec::new(),
                        arguments: Vec::new(),
                        target: SelectedTarget::Opaque,
                    }),
                ),
            ]))
            .wrap_some()
            .wrap_ok()
        );
    }

    fn aliases_and_names(selection_set: &str) -> Vec<(&'static str, &'static str)> {
        let sources = format!(
            "iso(`field Root.a`) iso(`field Root.b`) iso(`field Root.A => {selection_set}`)"
        );
        let db = db_with(&[("src/a.ts", sources.as_str())]);
        declaration_selection_set_of(db.reference(), key("Root", "A"))
            .expect("the fixture's selection set parses")
            .expect("the fixture's field has a selection set")
            .selections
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
            "iso(`field Root.a to Root`) iso(`field Root.b`) iso(`field Root.c`) iso(`field Root.d`) iso(`field Root.A => { b, a { d, c } }`) iso(`field Root.B => { a { c, d }, b }`)",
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
            "iso(`field Root.next to Option<Root>`) iso(`field Root.a`) iso(`field Root.b`) iso(`field Root.A => {{ match next {{ {arms} }} }}`)"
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
        let sources = "iso(`field Root.a`) iso(`field Root.A => { a, a { 42 } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            without_selection_set_layers(BTreeMap::from([(
                "a".intern().to(),
                ReaderSelectionItem::Field(ReaderSelection {
                    name: key("Root", "a"),
                    type_arguments: Vec::new(),
                    arguments: vec![],
                    target: SelectedTarget::Opaque,
                }),
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }
}
