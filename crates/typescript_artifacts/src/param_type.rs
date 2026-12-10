use std::collections::BTreeMap;

use common_lang_types::ConstExportName;
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredField, ReaderSelectionKind, ReaderSelectionSet, SelectableKey,
};
use prelude::Postfix;

use crate::ArtifactError;
use crate::module::{
    Import, ImportKind, ImportSpecifier, ReadonlyProperty, TypeAlias, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, sorted_group,
};
use crate::names::{
    OUTPUT_TYPE, PARAM_TYPE, artifact_from_field_folder, artifact_path, constructed_field_name,
    entity_alias, output_type_name, param_type_name, source_from_field_folder,
};
use crate::project::Project;

/// `<E>/<f>/param_type.ts`: what the field's function receives.
pub(crate) fn param_type_module(
    project: &Project<'_>,
    field: &DeclaredField<ConstExportName>,
) -> Result<TypeScriptModule, ArtifactError> {
    let entity = project.entity(field.key.entity)?;
    let entity_import = Import::named(
        ImportKind::Type,
        ImportSpecifier::renamed(entity.context.lookup(), entity_alias(entity.name)).wrap_vec(),
        source_from_field_folder(project.source_from_artifact_folder(entity.path).as_str()),
    );
    let mut selected = BTreeMap::new();
    if let Some(data) = field.data.as_ref() {
        selected_output_types(project, data, &mut |specifier, name| {
            selected.insert(specifier, name);
        })?;
    }
    let output_type_imports = selected
        .into_iter()
        .map(|(from, name)| {
            Import::named(
                ImportKind::Type,
                ImportSpecifier::plain(name.as_str()).wrap_vec(),
                from,
            )
        })
        .collect();
    let data = match field.data.as_ref() {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        Some(data) => object_type(data),
    };
    TypeScriptModule {
        path: ArtifactPath(artifact_path(field.key, PARAM_TYPE)),
        imports: [entity_import.wrap_vec(), sorted_group(output_type_imports)].concat(),
        items: TypeScriptItem::ExportedTypeAlias(TypeAlias {
            name: param_type_name(field.key),
            aliased: TypeScriptType::Object(vec![
                property("data", data),
                property("parameters", empty_object()),
                property(
                    "self",
                    TypeScriptType::typeof_query(
                        entity_alias(entity.name).as_str(),
                        &[],
                        Vec::new(),
                    ),
                ),
            ]),
        })
        .wrap_vec(),
    }
    .wrap_ok()
}

/// Calls `found` with the specifier and the name of the type each selection in `selection_set`
/// reads, at any depth.
fn selected_output_types(
    project: &Project<'_>,
    selection_set: &ReaderSelectionSet,
    found: &mut impl FnMut(String, String),
) -> Result<(), ArtifactError> {
    selection_set.0.iter().try_for_each(|selection| {
        project.field(selection.field)?;
        found(
            artifact_from_field_folder(selection.field, OUTPUT_TYPE),
            selected_output_type_name(selection.field, selection.kind.reference()),
        );
        match selection.kind.reference() {
            ReaderSelectionKind::Opaque | ReaderSelectionKind::WithoutSelectionSet => ().wrap_ok(),
            ReaderSelectionKind::WithSelectionSet(nested) => {
                selected_output_types(project, nested, found)
            }
        }
    })
}

/// One `readonly <alias>: <type>` per selection, in written order, or
/// `Record<PropertyKey, never>` for an empty selection set.
fn object_type(selection_set: &ReaderSelectionSet) -> TypeScriptType {
    if selection_set.0.is_empty() {
        return empty_object();
    }
    TypeScriptType::Object(
        selection_set
            .0
            .iter()
            .map(|selection| {
                property(
                    selection.alias.lookup(),
                    selected_type(selection.field, selection.kind.reference()),
                )
            })
            .collect(),
    )
}

/// The name that `<E>/<f>/output_type.ts` exports and a selection of `field` of this `kind`
/// reads its type from.
pub(crate) fn selected_output_type_name(
    field: SelectableKey,
    kind: &ReaderSelectionKind,
) -> String {
    match kind {
        ReaderSelectionKind::Opaque => output_type_name(field),
        ReaderSelectionKind::WithoutSelectionSet | ReaderSelectionKind::WithSelectionSet(_) => {
            constructed_field_name(field)
        }
    }
}

/// The type a reader gets for a selection of `field` of this `kind`.
pub(crate) fn selected_type(field: SelectableKey, kind: &ReaderSelectionKind) -> TypeScriptType {
    match kind {
        ReaderSelectionKind::Opaque => TypeScriptType::reference(output_type_name(field).as_str()),
        ReaderSelectionKind::WithoutSelectionSet => return_type(TypeScriptType::typeof_query(
            constructed_field_name(field).as_str(),
            &["noSelectionSet"],
            Vec::new(),
        )),
        ReaderSelectionKind::WithSelectionSet(nested) => return_type(TypeScriptType::typeof_query(
            constructed_field_name(field).as_str(),
            &["readerSelectionSet"],
            vec![
                TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                object_type(nested),
            ],
        )),
    }
}

fn return_type(function: TypeScriptType) -> TypeScriptType {
    TypeScriptType::generic("ReturnType", function.wrap_vec())
}

/// `Record<PropertyKey, never>`
fn empty_object() -> TypeScriptType {
    TypeScriptType::generic(
        "Record",
        vec![
            TypeScriptType::reference("PropertyKey"),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ],
    )
}

fn property(name: &str, type_: TypeScriptType) -> ReadonlyProperty {
    ReadonlyProperty {
        name: name.to_owned(),
        type_,
    }
}
