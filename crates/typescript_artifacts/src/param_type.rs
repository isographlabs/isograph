use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, NestedSelectionSet,
    ReaderBody, ReaderSelection, ReaderSelectionItem, ReaderSelectionSet, SelectableKey,
    field_argument_names, field_parent, no_target_message, selectable_reader_selection_set,
    selected_target, written_field_name,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{ImportedName, LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::loadable::loadable_function_type;
use crate::module::{
    MemberKey, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType,
};
use crate::names::{FieldArtifact, GeneratedModule};
use crate::{TypeScriptLiteralContext, printed};

#[memo(raw)]
pub(crate) fn param_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(param_type_module(db, client, field)?)
}

/// The module `param_type.ts` of a field exports the type of the input that
/// the field's function receives.
pub(crate) fn param_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let data = selectable_reader_selection_set(db, client, field)
        .clone_err()?
        .as_ref();
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::ParamType(field))?;
    let owner = TypeOwner::Field(field);
    let data_type = match data {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        Some(data) => {
            let object = object_type(db, client, owner, data, &mut imports)?;
            imports.generic_runtime_type(RuntimeTypeName::ReadonlyCell, object.wrap_vec())?
        }
    };
    let file = GeneratedModule::of_field(field, FieldArtifact::ParamType);
    let parent = field_parent(db, client, field).clone_err()?;
    let self_type = imports.iso_type(owner, parent)?;
    let (type_params, parameters_type) = if field_argument_names(db, client, field)
        .clone_err()?
        .is_empty()
    {
        (
            imports.alias_parameters(db, client, field)?,
            TypeScriptType::Tuple(Vec::new()),
        )
    } else {
        let type_params = imports.field_parameters(db, client, field)?;
        let parameters =
            imports.parameters_type(field, TypeParam::arguments(type_params.as_slice()))?;
        (type_params, parameters)
    };
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params,
        name,
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type)?,
            property("parameters", parameters_type)?,
            property("self", self_type)?,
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
                let type_ = item_type(db, client, owner, selection, imports)?;
                property(alias.lookup(), type_).map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<BTreeMap<_, _>>>()?,
    )
    .wrap_ok()
}

/// The type of the value that a selection reads.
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
            object_type(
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
        imports.identifier(LocalName::Generated("Record"))?,
        vec![
            TypeScriptType::reference(imports.identifier(LocalName::Generated("PropertyKey"))?),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ],
    )
    .wrap_ok()
}

fn property(
    name: &str,
    type_: TypeScriptType,
) -> Result<(MemberKey, TypeScriptType), NotIdentifierNameError> {
    (MemberKey::Named(name.parse::<PropertyName>()?), type_).wrap_ok()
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
            crate::iso_type::tagged_union(matched.entity, matched.arms.reference(), |payload| {
                nested_type(db, client, owner, payload, imports)
            })
        }
    }
}

fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match selection.selection_set.as_ref() {
        None => type_without_selection_set(db, client, owner, selection, imports),
        Some(Err(())) => Diagnostic::new(
            no_target_message(written_field_name(db, client, selection.name).reference()),
            None,
        )
        .wrap_err(),
        Some(Ok(nested)) => {
            let args = imports.type_arguments(owner, selection.type_arguments.as_slice())?;
            let nested_type = nested_type(db, client, owner, nested, imports)?;
            read_type(selection.name, args, nested_type, imports).map_err(Diagnostic::from)
        }
    }
}

/// The type parameters in `selection` are those of `owner`.
fn type_without_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let field = selection.name;
    let type_arguments = selection.type_arguments.as_slice();
    let args = imports.type_arguments(owner, type_arguments)?;
    match selected_target(db, client, field, type_arguments)? {
        None => imports.output_type(field, args),
        Some(target) => {
            let record = imports.iso_type(owner, target.reference())?;
            read_type(field, args, record, imports)
        }
    }
    .map_err(Diagnostic::from)
}

/// The type of a selection of `field` whose reader receives an `on_record` for
/// each record.
fn read_type(
    field: SelectableKey,
    mut args: Vec<TypeScriptType>,
    on_record: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    args.push(on_record);
    return_type(
        TypeScriptType::typeof_query(
            imports.identifier(LocalName::Import(ImportedName::Read(field)))?,
            Vec::new(),
            args,
        ),
        imports,
    )
}

pub(crate) fn return_type(
    function: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        imports.identifier(LocalName::Generated("ReturnType"))?,
        function.wrap_vec(),
    )
    .wrap_ok()
}
