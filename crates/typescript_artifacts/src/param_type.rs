use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, SelectionName, VariableName};
use intern::Lookup;
use iso_types::{FieldType, IsoType};
use isograph_compiler::{
    ArtifactPath, CELL, ClientId, CompilationProfile, FieldSelf, HostLanguage, IsographDb,
    NestedSelectionSet, PlanLayers, ReaderArm, ReaderBody, ReaderSelection, ReaderSelectionItem,
    ReaderSelectionSet, SelectableFunction, SelectableKey, SelectedTarget, field_cells_at_outside,
    field_description, field_function, field_has_parameters, field_self, record_id_type,
    selectable_reader_selection_set,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::generated_names::{FieldArtifact, GeneratedModule, PROPERTY_KEY, RECORD, RETURN_TYPE};
use crate::identifier::{IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{ImportedName, LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::loadable::loadable_function_type;
use crate::module::{
    Member, MemberKey, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType,
};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed, swc};

#[memo(raw)]
pub(crate) fn param_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    printed(param_type_module(db, client, field)?)
}

pub(crate) fn param_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let data = selectable_reader_selection_set(db, client, field)
        .clone_err()?
        .as_ref();
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::FieldType((field, FieldArtifact::ParamType)))?;
    let owner = TypeOwner::Field(field);
    let data_type = match data {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        Some(data) => type_in_unwraps(data.layers.as_ref(), &mut imports, |layers, imports| {
            object_type(db, client, owner, data, layers, imports)
        })?,
    };
    let file = GeneratedModule::of_field(field, FieldArtifact::ParamType);
    let self_type = self_type(db, client, field, &mut imports)?;
    let (type_params, parameters_type) = if field_has_parameters(db, client, field)
        .clone_err()?
        .dereference()
    {
        let type_params = imports.field_parameters(db, client, field)?;
        let args = TypeParam::arguments(type_params.as_slice());
        let parameters = imports.field_type(field, FieldArtifact::ParametersType, args)?;
        (type_params, parameters)
    } else {
        (
            imports.alias_parameters(db, client, field)?,
            // `Record<PropertyKey, never>` allows reading any name.
            TypeScriptType::Object(BTreeMap::new()),
        )
    };
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params,
        name,
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", Member::undescribed(data_type))?,
            property("parameters", Member::undescribed(parameters_type))?,
            property("self", Member::undescribed(self_type))?,
        ])),
    })
    .wrap_vec();
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

fn self_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let owner = TypeOwner::Field(field);
    match field_self(db, client, field)? {
        FieldSelf::Record(record) => {
            imports.iso_type(owner, IsoType::Entity(record.clone()).reference())?
        }
        FieldSelf::UnknownRecord => TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
        FieldSelf::Id(id) => {
            let id_type = record_id_type(db, client, id)?;
            imports.iso_type(owner, id_type.reference())?
        }
    }
    .wrap_ok()
}

fn type_in_unwraps(
    layers: Option<&PlanLayers>,
    imports: &mut ModuleImports,
    type_inside: impl FnOnce(
        Option<&PlanLayers>,
        &mut ModuleImports,
    ) -> DiagnosticResult<TypeScriptType>,
) -> DiagnosticResult<TypeScriptType> {
    let Some(PlanLayers::Unwrapped(unwrapped)) = layers else {
        return type_inside(layers, imports);
    };
    let names = unwrapped
        .unwraps
        .iter()
        .map(|type_| {
            if type_.entity == *CELL {
                imports.runtime_type_identifier(RuntimeTypeName::ReadonlyCell)
            } else {
                imports.iso_type_alias(type_.entity)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let type_ = type_inside(unwrapped.payload.as_deref(), imports)?;
    names
        .into_iter()
        .rfold(type_, |type_, name| {
            TypeScriptType::generic(name, type_.wrap_vec())
        })
        .wrap_ok()
}

/// `layers` are those that an unwrap further out removes from the value.
fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection_set: &ReaderSelectionSet<VariableName>,
    layers: Option<&PlanLayers>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let layers = match layers.or(selection_set.layers.as_ref()) {
        Some(PlanLayers::Object(layers)) => layers.wrap_some(),
        _ => None,
    };
    let selections = selection_set.selections.reference();
    selections_type(db, client, owner, selections, layers, imports)
}

fn selections_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selections: &BTreeMap<SelectionName, ReaderSelectionItem<VariableName>>,
    layers: Option<&BTreeMap<SelectionName, Option<PlanLayers>>>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    if selections.is_empty() {
        return empty_object(imports).map_err(Diagnostic::from);
    }
    TypeScriptType::Object(
        selections
            .iter()
            .map(|(alias, selection)| {
                let description = match selection {
                    ReaderSelectionItem::Field(field) => field_description(db, client, field.name)
                        .clone_err()?
                        .dereference(),
                    ReaderSelectionItem::Variant(_)
                    | ReaderSelectionItem::SelectionSet(_)
                    | ReaderSelectionItem::Loadable(_) => None,
                };
                let layers = layers.and_then(|layers| layers.get(alias)?.as_ref());
                let type_ = item_type(db, client, owner, selection, layers, imports)?;
                property(alias.lookup(), Member { description, type_ }).map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<BTreeMap<_, _>>>()?,
    )
    .wrap_ok()
}

pub fn reader_item_type_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: Option<SelectableKey>,
    item: &ReaderSelectionItem<VariableName>,
    layers: Option<&PlanLayers>,
) -> DiagnosticResult<String> {
    let owner = field.map_or(TypeOwner::Loadable, TypeOwner::Field);
    let type_ = item_type(
        db,
        client,
        owner,
        item,
        layers,
        &mut ModuleImports::default(),
    )?;
    swc::type_text(type_.reference())
}

pub(crate) fn item_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    item: &ReaderSelectionItem<VariableName>,
    layers: Option<&PlanLayers>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    type_in_unwraps(layers, imports, |layers, imports| match item {
        ReaderSelectionItem::Field(field) => match layers {
            None => selected_type(db, client, owner, field, imports),
            Some(layers) => layered_type(db, client, owner, field, layers, imports),
        },
        ReaderSelectionItem::SelectionSet(set) => {
            object_type(db, client, owner, set, layers, imports)
        }
        ReaderSelectionItem::Loadable(loadable) => {
            let function = loadable_function_type(db, client, owner, loadable, imports)?;
            TypeScriptType::Function(function.boxed()).wrap_ok()
        }
        ReaderSelectionItem::Variant(variant) => TypeScriptType::Union(vec![
            nested_type(
                db,
                client,
                owner,
                variant.selection_set.reference(),
                layers,
                imports,
            )?,
            TypeScriptType::Keyword(TypeScriptKeyword::Null),
        ])
        .wrap_ok(),
    })
}

fn empty_object(imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        imports.identifier(LocalName::Generated(RECORD))?,
        vec![
            TypeScriptType::reference(imports.identifier(LocalName::Generated(PROPERTY_KEY))?),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ],
    )
    .wrap_ok()
}

fn property(name: &str, member: Member) -> Result<(MemberKey, Member), NotIdentifierNameError> {
    (MemberKey::Named(name.parse::<PropertyName>()?), member).wrap_ok()
}

fn nested_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    nested: &NestedSelectionSet<VariableName>,
    layers: Option<&PlanLayers>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match nested {
        ReaderBody::Fields(fields) => object_type(db, client, owner, fields, layers, imports),
        ReaderBody::Match(matched) => {
            // The reader has a `match` on each enum whose layer is removed.
            if let Some(PlanLayers::Removed(removed)) = layers
                && let Some(body) = matched.arms.values().find_map(|arm| match arm {
                    ReaderArm::WholePayload(_) => None,
                    ReaderArm::Body(body) => body.wrap_some(),
                })
            {
                let layers = removed.payload.as_deref();
                return nested_type(db, client, owner, body, layers, imports);
            }
            let arms = matched.arms.reference();
            crate::iso_type_alias::tagged_union(matched.entity, arms, |variant, arm| match arm {
                ReaderArm::WholePayload(payload) => {
                    imports.iso_type(owner, payload).map_err(Diagnostic::from)
                }
                ReaderArm::Body(body) => {
                    let layers = match layers {
                        Some(PlanLayers::Variants(variants)) => {
                            variants.arms.get(variant.reference())
                        }
                        _ => None,
                    };
                    nested_type(db, client, owner, body, layers, imports)
                }
            })
        }
    }
}

/// The declared type of the field without the removed layers.
fn layered_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection: &ReaderSelection<VariableName>,
    layers: &PlanLayers,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match selection.target.reference() {
        SelectedTarget::Opaque => selected_type(db, client, owner, selection, imports),
        SelectedTarget::WholeRecord(record) => {
            type_without_layers(owner, record, layers.wrap_some(), imports)
                .map_err(Diagnostic::from)
        }
        SelectedTarget::Body(body) => {
            // The reader of the braces has nothing for a `Cell`.
            let cells = cells_around_record(db, client, selection.name)?;
            let mut cells_that_stay = 0;
            let mut layers = layers.wrap_some();
            for _ in 0..cells {
                layers = match layers {
                    Some(PlanLayers::Removed(removed)) => removed.payload.as_deref(),
                    Some(PlanLayers::Cell(inside)) => {
                        cells_that_stay += 1;
                        inside.as_ref().wrap_some()
                    }
                    _ => {
                        cells_that_stay += 1;
                        None
                    }
                };
            }
            let type_ = nested_type(db, client, owner, body, layers, imports)?;
            (0..cells_that_stay).try_fold(type_, |type_, _| {
                let cell = imports.runtime_type_identifier(RuntimeTypeName::ReadonlyCell)?;
                TypeScriptType::generic(cell, type_.wrap_vec()).wrap_ok()
            })
        }
    }
}

/// The `Cell` layers on whose value the plan constructs.
fn cells_around_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<usize> {
    match field_function(db, client, field).clone_err()? {
        SelectableFunction::SelectMember | SelectableFunction::SelectListMember => 0.wrap_ok(),
        SelectableFunction::Attached | SelectableFunction::Plugin(_) => {
            field_cells_at_outside(db, client, field).clone()
        }
    }
}

fn type_without_layers(
    owner: TypeOwner,
    type_: &FieldType,
    layers: Option<&PlanLayers>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let inner = match type_ {
        FieldType::Entity(entity) => entity.arguments().first(),
        FieldType::Parameter(_) | FieldType::Opaque(_) => None,
    };
    match (layers, inner) {
        (Some(PlanLayers::Removed(removed)), Some(inner)) => {
            type_without_layers(owner, inner, removed.payload.as_deref(), imports)
        }
        (Some(PlanLayers::Cell(inside)), Some(inner)) => {
            let cell = imports.runtime_type_identifier(RuntimeTypeName::ReadonlyCell)?;
            let inner = type_without_layers(owner, inner, inside.as_ref().wrap_some(), imports)?;
            TypeScriptType::generic(cell, inner.wrap_vec()).wrap_ok()
        }
        (Some(PlanLayers::Variants(variants)), Some(inner)) => {
            let name = imports.iso_type_alias(variants.entity)?;
            // Without a `match`, each arm is for the type argument.
            let layers = variants.arms.values().next();
            let inner = type_without_layers(owner, inner, layers, imports)?;
            TypeScriptType::generic(name, inner.wrap_vec()).wrap_ok()
        }
        _ => imports.iso_type(owner, type_),
    }
}

/// The type parameters in `selection` are those of `owner`.
fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match selection.target.reference() {
        SelectedTarget::Opaque => {
            let args = imports.type_arguments(owner, selection.type_arguments.as_slice())?;
            imports
                .field_type(selection.name, FieldArtifact::OutputType, args)
                .map_err(Diagnostic::from)
        }
        SelectedTarget::WholeRecord(record) => {
            let cells = cells_around_record(db, client, selection.name)?;
            let record = record.inside_layers(cells).unwrap_or(record);
            let on_record = |imports: &mut ModuleImports| {
                imports.iso_type(owner, record).map_err(Diagnostic::from)
            };
            read_type(db, client, owner, selection, on_record, imports)
        }
        SelectedTarget::Body(body) => {
            let on_record = |imports: &mut _| nested_type(db, client, owner, body, None, imports);
            read_type(db, client, owner, selection, on_record, imports)
        }
    }
}

/// Of two imported names that collide, the first one that is printed has no
/// suffix, and the type arguments are printed first.
fn read_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection: &ReaderSelection<VariableName>,
    on_record: impl FnOnce(&mut ModuleImports) -> DiagnosticResult<TypeScriptType>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match field_function(db, client, selection.name).clone_err()? {
        SelectableFunction::SelectMember => on_record(imports)?,
        SelectableFunction::SelectListMember => TypeScriptType::generic(
            imports.identifier(LocalName::Generated("ReadonlyArray"))?,
            on_record(imports)?.wrap_vec(),
        ),
        SelectableFunction::Attached | SelectableFunction::Plugin(_) => {
            let mut args = imports.type_arguments(owner, selection.type_arguments.as_slice())?;
            args.push(on_record(imports)?);
            let read = LocalName::Import(ImportedName::Read(selection.name));
            return_type(
                TypeScriptType::typeof_query(imports.identifier(read)?, Vec::new(), args),
                imports,
            )?
        }
    }
    .wrap_ok()
}

pub(crate) fn return_type(
    function: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        imports.identifier(LocalName::Generated(RETURN_TYPE))?,
        function.wrap_vec(),
    )
    .wrap_ok()
}
