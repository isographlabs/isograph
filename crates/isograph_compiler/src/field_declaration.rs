use crate::type_parameter_for_path::{SelectingDeclaration, parameters, parsed_variables};
pub use iso_value_check::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, ParameterSource, VariantArgumentValue,
    WrapperArgumentValue,
};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectionName, VariableName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::string_key::Intern;
use iso_types::{EntityType, IsoType, TypeParameterName};
use isograph_parser::{
    ArmPattern, LoadableDeclaration, SelectableDeclaration, Selection, SelectionBody,
    SelectionItem, SelectionSet, TypeAnnotation, TypeParameterList, VariableDeclaration,
    VariableDeclarationList, canonical_type, complete, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::check_value::{
    Callee, EnclosingSets, FieldCallee, Scope, SelectionOwner, check_arguments,
};
use crate::declaration::{
    check_type, check_type_parameter, invalid_type, resolve_type_with, type_parameter_names,
    unparsed_type,
};
use crate::directive_set::{is_global, written_description};
use crate::entity_definition::{id_member, record_key_type};
use crate::resolve_selection::{
    SelectedField, definition_with_key, enum_variants, field_key, field_parents, record_type,
    resolve_selection, resolve_variant,
};
use crate::schema::{FieldLiteral, LiteralContextOf, literal_context, literal_item};
use crate::selectable_definition::{
    SelectableDefinition, SelectableDefinitionId, SelectableFunction, definition_with_id,
};
use crate::validation::{EnumSelection, ParentType, SelectableKey, TypeSource, no_target_message};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralSpan, written_field_name};

/// The `field` literal that defines `field`. `None` if a `struct` or a plugin
/// defines it.
pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<FieldLiteral<'_>> {
    let SelectableDefinitionId::Literal(literal) = definition_with_key(db, client, field)? else {
        return None;
    };
    literal_item(db, literal)?.field()
}

/// The first definition with the key `field`.
pub(crate) fn field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableDefinition<'_>> {
    definition_with_key(db, client, field)
        .and_then(|id| definition_with_id(db, client, id, field.selectable))
        .ok_or_else(|| field_declaration_diagnostic(field))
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

/// A name that both lists of a field declare is only in `parent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    pub parent: Box<Slice<TypeParameterName>>,
    pub own: Box<Slice<TypeParameterName>>,
}

pub(crate) fn parameter_names(
    list: Option<Result<&TypeParameterList, ()>>,
) -> impl Iterator<Item = TypeParameterName> {
    list.into_iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .map(|parameter| parameter.item.0)
}

pub(crate) fn parent_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    let (Ok(names) | Err(names)) = definition.parent_type_parameters();
    names
}

/// The type of the parent. Its type parameters stay parameters.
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

pub(crate) fn field_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = parent_parameters(definition);
    names.extend(parameter_names(definition.type_parameters()));
    names
}

#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let definition = field_definition(db, client, key)?;
    definition.header().wrap_ok()
}

/// A parameter as its declaration writes it.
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

/// One item for each parameter, in order. `Err` when it did not parse.
pub fn parameter_signatures(list: &VariableDeclarationList) -> Vec<Result<ParameterSignature, ()>> {
    list.0
        .iter()
        .map(|slot| {
            let slot = slot.item.as_ref().map_err(|_| ())?;
            parameter_signature(slot.item.item.reference()).wrap_ok()
        })
        .collect()
}

/// The parameters of `field`, in order. `Err` when one did not parse.
#[memo]
pub fn field_parameter_signatures<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Vec<Result<ParameterSignature, ()>> {
    let Ok(definition) = field_definition(db, client, field) else {
        return Vec::new();
    };
    let parameters = definition.parameters().into_iter();
    parameters
        .map(|parameter| {
            parameter.map(|parameter| ParameterSignature {
                name: parameter.name,
                type_: parameter
                    .type_
                    .map_or_else(|()| "?".to_owned(), |type_| type_.to_string()),
                source: parameter.source,
                description: parameter.description,
            })
        })
        .collect()
}

#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<FieldTypeParameters> {
    let definition = field_definition(db, client, key)?;
    let unparsed = || {
        Diagnostic::new(
            format!("A type parameter list of `{definition}` did not parse."),
            None,
        )
    };
    let parent = definition.parent_type_parameters();
    let parent = parent.map_err(|_| unparsed())?;
    let own = type_parameter_names(definition.type_parameters());
    let mut own = own.map_err(|()| unparsed())?;
    own.retain(|name| !parent.contains(name));
    FieldTypeParameters {
        parent: parent.into_boxed_slice(),
        own: own.into_boxed_slice(),
    }
    .wrap_ok()
}

/// A map from the alias of each selection to the selection. The alias is the
/// name under which the reader reads the value: the alias that the selection
/// writes, or else its name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType>(
    pub BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    Field(ReaderSelection<TVariable, TTypeArguments, TRecord>),
    Variant(ReaderVariant<TVariable, TTypeArguments, TRecord>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments, TRecord>),
    Loadable(ReaderLoadable<TVariable, TTypeArguments, TRecord>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// The type parameters of the function, in order. A plan has none.
    pub type_parameters: Vec<TypeParameterName>,
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// The type of each parameter, in order. A plan has `()` here.
    pub parameter_types: TTypeArguments,
    /// The variables that `selection` uses and that are not `parameters`, each
    /// once, in the order of first use. In a plan, the globals are the last.
    pub captured: Vec<CapturedVariable<TVariable>>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
}

/// A declaration has the same name `outside` and `inside`. A plan numbers its
/// variables, so the two numbers can differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct CapturedVariable<TVariable> {
    /// The variable of the enclosing declaration or plan, or a global.
    pub outside: TVariable,
    /// The variable in the selection of the function.
    pub inside: TVariable,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ReaderVariant<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    pub entity: EntityName,
    pub variant: common_lang_types::VariantName,
    pub selection_set: ReaderSelectionSet<TVariable, TTypeArguments, TRecord>,
}

/// Two selection sets are compared pair by pair, alias first, and two
/// selections are compared field by field, in the order in which the fields are
/// declared here. A change of that order changes the order of the selection
/// sets under a field with `to`, and so the generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    pub name: SelectableKey,
    pub type_arguments: TTypeArguments,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub target: SelectedTarget<TVariable, TTypeArguments, TRecord>,
}

/// What a selection reads from the target of its field.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum SelectedTarget<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// The field is declared without `to`.
    Opaque,
    /// The selection has no selection set. Holds the type of the record, in the
    /// type parameters of the enclosing declaration.
    WholeRecord(TRecord),
    Body(NestedSelectionSet<TVariable, TTypeArguments, TRecord>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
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

pub type NestedSelectionSet<V, A = Vec<IsoType>, R = IsoType> =
    ReaderBody<ReaderSelectionSet<V, A, R>, ReaderMatch<V, A, R>>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ReaderMatch<V, A = Vec<IsoType>, R = IsoType> {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, NestedSelectionSet<V, A, R>>,
}

/// A position in the arguments of the loadable whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct PlanVariable(pub usize);

/// What a variable of a declaration is in a plan. The names of the generated
/// plans are hashes of the serialized form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(untagged)]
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
    record_type(db, client, type_parameters.as_slice(), target)
        .map_or_else(
            |_| target.item.name.item.0.to_string(),
            |target| target.to_string(),
        )
        .wrap_some()
}

/// The record that a selection set on `field` reads. `None` when the field has
/// no `to`. `Some(Err(_))` when the type has an error, and when no definition
/// has this key. For a member of the type `Array<X>` this is `X`.
#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DiagnosticResult<IsoType>> {
    field_definition(db, client, field)
        .and_then(|definition| definition.target_type(db, client))
        .transpose()
}

/// The type after `to`, or the type of the member, as it is declared. `None`
/// and `Some(Err(_))` are as in `field_target`.
#[memo]
pub fn field_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DiagnosticResult<IsoType>> {
    field_definition(db, client, field)
        .and_then(|definition| definition.type_(db, client))
        .transpose()
}

#[memo]
pub fn field_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableFunction> {
    field_definition(db, client, field)?.function().wrap_ok()
}

/// What the function of a field receives as `self`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldSelf<'db> {
    /// The record itself, which has this type.
    Record(&'db EntityType),
    /// The record itself. Its type is unknown, because the parent is a type
    /// parameter, as in `field<T> T.foo`.
    UnknownRecord,
    Id(RecordId<'db>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordId<'db> {
    /// The key with `@id`.
    pub member: SelectableKey,
    /// The type of the record that has the key.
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
        SelectableFunction::Attached | SelectableFunction::Plugin => {}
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

/// The type of the ID, with the type arguments of the record.
pub fn record_id_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    id: RecordId<'_>,
) -> DiagnosticResult<IsoType> {
    let key = id.member.selectable.unchecked_conversion();
    record_key_type(db, client, id.record, key).map_err(|()| invalid_type())
}

/// `field_target` with the bindings applied. `Some(Err(_))` also when the
/// target contains a type parameter that has no binding.
pub(crate) fn selected_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
) -> Option<DiagnosticResult<IsoType>> {
    let target = field_target(db, client, selected.field).as_ref()?;
    selected.substitute(target).wrap_some()
}

/// `field_type` with the bindings applied, as in `selected_target`.
pub(crate) fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
) -> Option<DiagnosticResult<IsoType>> {
    let ty = field_type(db, client, selected.field).as_ref()?;
    selected.substitute(ty).wrap_some()
}

pub(crate) fn mentions(ty: &TypeAnnotation, parameter: TypeParameterName) -> bool {
    ty.name.item.0 == parameter.unchecked_conversion::<EntityName>()
        || ty
            .arguments
            .iter()
            .flatten()
            .flat_map(|args| items_that_parsed(args.item.0.reference()))
            .any(|item| mentions(item.item.reference(), parameter))
}

/// `None` when `ty` names `parameter`, or when text of `ty` that did not parse
/// can name it.
fn leaves_out(ty: &TypeAnnotation, parameter: TypeParameterName) -> Option<()> {
    if ty.name.item.0 == parameter.unchecked_conversion::<EntityName>() {
        return None;
    }
    let Some(arguments) = ty.arguments.as_ref() else {
        return ().wrap_some();
    };
    let arguments = arguments.as_ref().ok()?.item.0.reference();
    complete(arguments)?;
    items_that_parsed(arguments).try_for_each(|item| leaves_out(item.item.reference(), parameter))
}

/// `leaves_out` for the types of the parameters and the type after `to`.
fn header_leaves_out(
    declaration: &SelectableDeclaration,
    parameter: TypeParameterName,
) -> Option<()> {
    let list = declaration.variable_definitions.iter();
    complete(list.flat_map(|list| list.item.0.iter()))?;
    if let Some(Err(())) = declaration.target_type {
        return None;
    }
    header_types(declaration).try_for_each(|ty| leaves_out(ty.item.reference(), parameter))
}

fn header_types(
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = &WithSpan<TypeAnnotation>> {
    let mut seen = BTreeSet::new();
    parsed_variables(declaration.variable_definitions.as_ref())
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
        if leaves_out(annotation.item.reference(), parameter.item.0).is_some() {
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
    scope: &mut IndexSet<TypeParameterName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, scope, parameter, report);
        if header_leaves_out(declaration, parameter.item.0).is_some() {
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

pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> (Option<IsoType>, IndexSet<TypeParameterName>) {
    let mut scope = IndexSet::new();
    let annotation = declaration.parent_type.reference();
    check_parent_type_parameters(db, client, declaration, &mut scope, report);
    let parent = resolve_type_with(db, client, scope.as_slice(), annotation, report).ok();
    check_own_type_parameters(db, client, declaration, &mut scope, report);
    header_types(declaration).for_each(|annotation| {
        let _ = resolve_type_with(db, client, scope.as_slice(), annotation, report);
    });
    (parent, scope)
}

/// The parameters of `field` whose position in a selection is known, in order.
/// A parameter that can be a global but is not known to be one has no known
/// position, and neither has any parameter after it. `Err` when the field is
/// not defined. Each is the parameter at the same index in
/// `field_parameter_signatures`, which can have more items.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    let definition = field_definition(db, client, field)?;
    let type_parameters = field_parameters(definition);
    let parameters = definition.parameters().into_iter();
    parameters
        .map_while(|parameter| {
            let parameter = parameter.ok()?;
            ArgumentDefinition {
                name: parameter.name,
                source: parameter.source.ok()?.wrap_ok(),
                type_: checked_type(db, client, type_parameters.as_slice(), parameter.type_),
            }
            .wrap_some()
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The parameters of `field` with `@global`, and their types. One whose type
/// has an error is left out.
#[memo]
pub(crate) fn global_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<BTreeSet<(VariableName, IsoType)>> {
    let parameters = field_definition(db, client, field)?.parameters();
    parameters
        .into_iter()
        .flatten()
        .filter(|parameter| parameter.source == Ok(ParameterSource::Global))
        .filter_map(|parameter| {
            // The type of a global cannot contain a type parameter.
            let type_ = checked_type(db, client, Slice::new(), parameter.type_).ok()?;
            (parameter.name, type_).wrap_some()
        })
        .collect::<BTreeSet<_>>()
        .wrap_ok()
}

fn checked_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    type_: Result<IsoType, ()>,
) -> DiagnosticResult<IsoType> {
    let type_ = type_.map_err(|()| unparsed_type())?;
    check_type(db, client, type_parameters, type_.reference()).map_err(|_| invalid_type())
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

fn unparsed_argument_definition(owner: impl std::fmt::Display) -> Diagnostic {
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
) -> DiagnosticResult<Vec<(VariableName, ParameterSource)>> {
    let parameters = field_definition(db, client, field)?.parameters();
    parameters
        .into_iter()
        .map(|parameter| {
            let parameter = parameter?;
            (parameter.name, parameter.source?).wrap_ok()
        })
        .collect::<Result<_, ()>>()
        .map_err(|()| unparsed_argument_definition(written_field_name(db, client, field)))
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
    let type_parameters = SelectingDeclaration::Selectable(item)
        .declared_type_parameters()
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    let scope = Scope {
        owner: SelectionOwner::Field(item),
        type_parameters: type_parameters.as_slice(),
        variables: field_argument_definitions(db, client, field).clone_err()?,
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
            (parameter.name, type_).wrap_ok()
        })
        .collect::<DiagnosticResult<(Vec<_>, Vec<_>)>>()?;
    let selection = reader_item(
        db,
        client,
        Scope {
            variables: variables.as_slice(),
            ..scope
        },
        parent,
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
    }
    .wrap_ok()
}

/// The variables of the enclosing declarations that `item` uses, in the order
/// of use.
fn variables_in_item(
    item: &ReaderSelectionItem<VariableName>,
) -> Box<dyn Iterator<Item = VariableName> + '_> {
    match item {
        ReaderSelectionItem::SelectionSet(set)
        | ReaderSelectionItem::Variant(ReaderVariant {
            selection_set: set, ..
        }) => set.0.values().flat_map(variables_in_item).boxed(),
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
        ReaderBody::Fields(fields) => fields.0.values().flat_map(variables_in_item).boxed(),
        ReaderBody::Match(matched) => matched.arms.values().flat_map(variables_in_body).boxed(),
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
        resolved.parameters.as_slice(),
        selection.name.location,
        selection.arguments.as_ref(),
        &mut |_| {},
    )
    .ok_or_else(unchecked)?;
    let target = match (record, selection.selection_set.as_ref()) {
        (None, None) => SelectedTarget::Opaque,
        (None, Some(_)) => {
            let field = written_field_name(db, client, field);
            return Diagnostic::new(no_target_message(field.reference()), None).wrap_err();
        }
        (Some(record), None) => SelectedTarget::WholeRecord(record),
        (Some(record), Some(nested)) => {
            let nested = nested.as_ref().map_err(|()| unchecked())?;
            let target = ParentType {
                type_: record.reference(),
                type_source: TypeSource::Field(selection.name.item.0).wrap_some(),
            };
            SelectedTarget::Body(reader_body(
                db,
                client,
                scope,
                target,
                nested.item.reference(),
            )?)
        }
    };
    ReaderSelection {
        name: field,
        type_arguments: resolved.type_arguments,
        arguments,
        target,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{Diagnostic, DiagnosticResult, VariableName};
    use indexmap::set::Slice;
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::{EntityType, IsoType};
    use prelude::Postfix;

    use super::{
        ArgumentDefinition, ParameterSource, ReaderSelection, ReaderSelectionItem,
        ReaderSelectionSet, SelectedTarget, field_argument_definitions, field_argument_names,
        selectable_reader_selection_set,
    };
    use crate::IsographDb;
    use crate::test_profile::{CLIENT, DEMO, TestProfile, db_with, key, number};
    use crate::validation::SelectableKey;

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
        let sources = "iso(`field Root.Page {}`) iso(`fn() => Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "Page")),
            ReaderSelectionSet(BTreeMap::new()).wrap_some().wrap_ok()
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
    fn a_selection_set_on_a_field_without_a_target_is_an_error() {
        let sources = "iso(`field Root.name`) iso(`field Root.A { name { first } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            Diagnostic::new("Field `Root.name` has no target to select into.", None).wrap_err()
        );
    }

    #[test]
    fn a_selection_without_a_selection_set_has_the_type_of_its_record() {
        let sources = "iso(`field Root.at<T> to T`) iso(`field Root.A { at<Number> }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Root", "A")),
            ReaderSelectionSet(BTreeMap::from([(
                "at".intern().to(),
                ReaderSelectionItem::Field(ReaderSelection {
                    name: key("Root", "at"),
                    type_arguments: primitive("Number").wrap_vec(),
                    arguments: Vec::new(),
                    target: SelectedTarget::WholeRecord(primitive("Number")),
                }),
            )]))
            .wrap_some()
            .wrap_ok()
        );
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
                    target: SelectedTarget::Opaque,
                }),
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }
}
