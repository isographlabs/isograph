use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, VariableName};
use intern::Lookup;
use iso_types::IsoType;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, FieldSelf, HostLanguage, IsographDb,
    NestedSelectionSet, ReaderArm, ReaderBody, ReaderSelection, ReaderSelectionItem,
    ReaderSelectionSet, SelectableFunction, SelectableKey, SelectedTarget, field_cells_at_outside,
    field_description, field_function, field_has_parameters, field_self, record_id_type,
    selectable_reader_selection_set,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::generated_names::{FieldArtifact, GeneratedModule, PROPERTY_KEY, RECORD, RETURN_TYPE};
use crate::identifier::{IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{ImportedName, LocalName, ModuleImports, TypeOwner};
use crate::loadable::loadable_function_type;
use crate::module::{
    Member, MemberKey, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType,
};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};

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
        Some(data) => object_type(db, client, owner, data, &mut imports)?,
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

fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection_set: &ReaderSelectionSet<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    if selection_set.0.is_empty() {
        return empty_object(imports).map_err(Diagnostic::from);
    }
    TypeScriptType::Object(
        selection_set
            .0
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
                let type_ = item_type(db, client, owner, selection, imports)?;
                property(alias.lookup(), Member { description, type_ }).map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<BTreeMap<_, _>>>()?,
    )
    .wrap_ok()
}

pub(crate) fn item_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    item: &ReaderSelectionItem<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match item {
        ReaderSelectionItem::Field(field) => selected_type(db, client, owner, field, imports),
        ReaderSelectionItem::SelectionSet(set) => object_type(db, client, owner, set, imports),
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
                imports,
            )?,
            TypeScriptType::Keyword(TypeScriptKeyword::Null),
        ])
        .wrap_ok(),
    }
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
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match nested {
        ReaderBody::Fields(fields) => object_type(db, client, owner, fields, imports),
        ReaderBody::Match(matched) => {
            crate::iso_type_alias::tagged_union(matched.entity, matched.arms.reference(), |arm| {
                match arm {
                    ReaderArm::WholePayload(payload) => {
                        imports.iso_type(owner, payload).map_err(Diagnostic::from)
                    }
                    ReaderArm::Body(body) => nested_type(db, client, owner, body, imports),
                }
            })
        }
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
            let cells = match field_function(db, client, selection.name).clone_err()? {
                SelectableFunction::SelectMember | SelectableFunction::SelectListMember => 0,
                SelectableFunction::Attached | SelectableFunction::Plugin(_) => {
                    *field_cells_at_outside(db, client, selection.name).clone_err()?
                }
            };
            let record = record.inside_layers(cells).unwrap_or(record);
            let on_record = |imports: &mut ModuleImports| {
                imports.iso_type(owner, record).map_err(Diagnostic::from)
            };
            read_type(db, client, owner, selection, on_record, imports)
        }
        SelectedTarget::Body(body) => {
            let on_record = |imports: &mut _| nested_type(db, client, owner, body, imports);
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
