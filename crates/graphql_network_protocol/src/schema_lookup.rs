use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use graphql_schema_parser::{
    EntityNameWrapper, FieldDefinition, TypeDefinition, TypeExtension, TypeSystemDefinition,
    TypeSystemDefinitionOrExtension, TypeSystemExtension,
};
use isograph_compiler::{ClientId, CompilationProfile, IsographDb};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::schema_files::schema_entries;

/// A definition or extension and the schema file it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InSchemaFile<T> {
    pub path: RelativePathToSourceFile,
    pub item: WithSpan<T>,
}

/// Every schema source of one named entity: its one definition and its extensions, in
/// schema file path order then source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaEntity {
    pub definition: InSchemaFile<TypeDefinition>,
    pub extensions: Vec<InSchemaFile<TypeExtension>>,
}

/// The kind of a type definition or extension (spec 3.4).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum TypeKind {
    Scalar,
    Object,
    Interface,
    Union,
    Enum,
    InputObject,
}

pub(crate) fn type_definition_name(definition: &TypeDefinition) -> WithSpan<EntityNameWrapper> {
    match definition {
        TypeDefinition::Scalar(scalar) => scalar.name,
        TypeDefinition::Object(object) => object.name,
        TypeDefinition::Interface(interface) => interface.name,
        TypeDefinition::Union(union) => union.name,
        TypeDefinition::Enum(enum_definition) => enum_definition.name,
        TypeDefinition::InputObject(input_object) => input_object.name,
    }
}

pub(crate) fn type_definition_kind(definition: &TypeDefinition) -> TypeKind {
    match definition {
        TypeDefinition::Scalar(_) => TypeKind::Scalar,
        TypeDefinition::Object(_) => TypeKind::Object,
        TypeDefinition::Interface(_) => TypeKind::Interface,
        TypeDefinition::Union(_) => TypeKind::Union,
        TypeDefinition::Enum(_) => TypeKind::Enum,
        TypeDefinition::InputObject(_) => TypeKind::InputObject,
    }
}

pub(crate) fn type_extension_name(extension: &TypeExtension) -> WithSpan<EntityNameWrapper> {
    match extension {
        TypeExtension::Scalar(scalar) => scalar.name,
        TypeExtension::Object(object) => object.name,
        TypeExtension::Interface(interface) => interface.name,
        TypeExtension::Union(union) => union.name,
        TypeExtension::Enum(enum_extension) => enum_extension.name,
        TypeExtension::InputObject(input_object) => input_object.name,
    }
}

pub(crate) fn type_extension_kind(extension: &TypeExtension) -> TypeKind {
    match extension {
        TypeExtension::Scalar(_) => TypeKind::Scalar,
        TypeExtension::Object(_) => TypeKind::Object,
        TypeExtension::Interface(_) => TypeKind::Interface,
        TypeExtension::Union(_) => TypeKind::Union,
        TypeExtension::Enum(_) => TypeKind::Enum,
        TypeExtension::InputObject(_) => TypeKind::InputObject,
    }
}

/// Every definition of the type named `name` as `client` reads the schema, each with the
/// extensions of its kind, in schema file path order then source order. A definition or
/// extension that did not parse is not in it.
#[memo]
pub fn entities_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<SchemaEntity> {
    let extensions = extensions_named(db, client, name);
    definitions_named(db, client, name)
        .into_iter()
        .map(|definition| {
            let kind = type_definition_kind(definition.item.item.reference());
            SchemaEntity {
                definition,
                extensions: extensions
                    .iter()
                    .filter(|extension| {
                        type_extension_kind(extension.item.item.reference()) == kind
                    })
                    .cloned()
                    .collect(),
            }
        })
        .collect()
}

/// The type named `name` when the schema defines it exactly once.
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<&SchemaEntity> {
    match entities_named(db, client, name).as_slice() {
        [schema_entity] => schema_entity.wrap_some(),
        [] | [_, _, ..] => None,
    }
}

/// Every parsed definition of the type named `name`, with its file.
pub(crate) fn definitions_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<InSchemaFile<TypeDefinition>> {
    schema_entries(db, client)
        .filter_map(|schema_entry| {
            let entry = schema_entry.entry.as_ref().ok()?;
            match entry.item.reference() {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                    definition,
                )) => (type_definition_name(definition).item.0 == name).then(|| InSchemaFile {
                    path: schema_entry.path,
                    item: definition.clone().with_span(entry.location),
                }),
                TypeSystemDefinitionOrExtension::Definition(
                    TypeSystemDefinition::Schema(_) | TypeSystemDefinition::Directive(_),
                )
                | TypeSystemDefinitionOrExtension::Extension(_) => None,
            }
        })
        .collect()
}

/// Every parsed extension of the type named `name`, with its file.
fn extensions_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<InSchemaFile<TypeExtension>> {
    schema_entries(db, client)
        .filter_map(|schema_entry| {
            let entry = schema_entry.entry.as_ref().ok()?;
            match entry.item.reference() {
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                    extension,
                )) => (type_extension_name(extension).item.0 == name).then(|| InSchemaFile {
                    path: schema_entry.path,
                    item: extension.clone().with_span(entry.location),
                }),
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(_))
                | TypeSystemDefinitionOrExtension::Definition(_) => None,
            }
        })
        .collect()
}

/// Every field named `selectable` of the type `entity`, when the schema defines the type
/// exactly once.
#[memo]
pub fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Vec<InSchemaFile<FieldDefinition>> {
    entity_named(db, client, entity)
        .into_iter()
        .flat_map(schema_entity_fields)
        .filter(|field| field.item.item.name.item.0 == selectable)
        .collect()
}

/// Every field of `schema_entity`: the definition's then each extension's, with its file.
pub(crate) fn schema_entity_fields(
    schema_entity: &SchemaEntity,
) -> impl Iterator<Item = InSchemaFile<FieldDefinition>> + '_ {
    let definition_fields = match schema_entity.definition.item.item.reference() {
        TypeDefinition::Object(object) => object.fields.as_slice(),
        TypeDefinition::Interface(interface) => interface.fields.as_slice(),
        TypeDefinition::Scalar(_)
        | TypeDefinition::Union(_)
        | TypeDefinition::Enum(_)
        | TypeDefinition::InputObject(_) => &[],
    }
    .iter()
    .map(|field| InSchemaFile {
        path: schema_entity.definition.path,
        item: field.clone(),
    });
    let extension_fields = schema_entity.extensions.iter().flat_map(|extension| {
        match extension.item.item.reference() {
            TypeExtension::Object(object) => object.fields.as_slice(),
            TypeExtension::Interface(interface) => interface.fields.as_slice(),
            TypeExtension::Scalar(_)
            | TypeExtension::Union(_)
            | TypeExtension::Enum(_)
            | TypeExtension::InputObject(_) => &[],
        }
        .iter()
        .map(|field| InSchemaFile {
            path: extension.path,
            item: field.clone(),
        })
    });
    definition_fields.chain(extension_fields)
}
