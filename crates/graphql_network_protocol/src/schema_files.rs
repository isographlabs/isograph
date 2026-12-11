use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use graphql_schema_parser::{
    DefinitionError, FieldDefinition, InputValueDefinition, ParsedSchema, TypeDefinition,
    TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension, TypeSystemExtension,
    parse_schema,
};
use isograph_compiler::{
    ClientId, CompilationProfile, IsographDb, SelectableKey, file_contents, schema_file_paths,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::protocol_data::{input_fields, refinement_candidates, refinement_name};
use crate::schema_lookup::{
    definitions_named, entity_named, fields_named, type_definition_kind, type_definition_name,
    type_extension_kind, type_extension_name,
};

/// The parse of one schema file as `client` reads it; `None` when the file has no text.
#[memo]
pub fn parsed_schema_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<ParsedSchema> {
    file_contents(db, client, path).as_deref().map(parse_schema)
}

/// One top-level entry of a schema file.
pub(crate) struct SchemaEntry<'db> {
    pub path: RelativePathToSourceFile,
    pub entry: &'db Result<WithSpan<TypeSystemDefinitionOrExtension>, WithSpan<DefinitionError>>,
}

/// Every parsed entry of every schema file `client` reads, with its file.
pub(crate) fn schema_entries<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SchemaEntry<'_>> {
    schema_file_paths(db, client).iter().flat_map(move |path| {
        parsed_schema_file(db, client, path.dereference())
            .iter()
            .flat_map(|parsed| parsed.definitions.iter())
            .map(move |entry| SchemaEntry {
                path: path.dereference(),
                entry,
            })
    })
}

/// An error the GraphQL protocol reports for a schema file.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GraphQLSchemaFileError {
    #[error("{0}")]
    Parse(graphql_schema_parser::ParseError),
    #[error("Type `{0}` is defined more than once in the schema.")]
    DuplicateDefinition(EntityName),
    #[error("Type `{0}` is extended but never defined.")]
    ExtensionWithoutDefinition(EntityName),
    #[error("An extension of `{0}` is not the kind of type `{0}` is defined as.")]
    ExtensionKindMismatch(EntityName),
    #[error("Field `{0}` is defined more than once in the schema.")]
    DuplicateField(SelectableKey),
    #[error("Input field `{0}` is defined more than once in the schema.")]
    DuplicateInputField(SelectableKey),
    #[error("Field `{0}` is defined in the schema and is also a refinement.")]
    RefinementCollision(SelectableKey),
}

/// The errors of the schema file `path` as `client` reads it, file-absolute; `None` when the
/// file has no text.
#[memo]
pub fn graphql_schema_file_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithSpan<GraphQLSchemaFileError>>> {
    let parsed = parsed_schema_file(db, client, path).as_ref()?;
    parsed
        .definitions
        .iter()
        .flat_map(|entry| match entry {
            Err(failed) => GraphQLSchemaFileError::Parse(failed.item.error.item)
                .with_span(failed.item.error.location)
                .wrap_vec(),
            Ok(entry) => match entry.item.reference() {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                    definition,
                )) => definition_errors(db, client, definition),
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                    extension,
                )) => extension_errors(db, client, extension),
                TypeSystemDefinitionOrExtension::Definition(
                    TypeSystemDefinition::Schema(_) | TypeSystemDefinition::Directive(_),
                )
                | TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(_)) => {
                    Vec::new()
                }
            },
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

/// `DuplicateDefinition` on the name of `definition` when the schema defines the name more
/// than once, and the errors of its fields.
fn definition_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: &TypeDefinition,
) -> Vec<WithSpan<GraphQLSchemaFileError>> {
    let name = type_definition_name(definition);
    let duplicate = (definitions_named(db, client, name.item.0).len() > 1)
        .then(|| GraphQLSchemaFileError::DuplicateDefinition(name.item.0).with_span(name.location));
    let (fields, input_fields): (&[_], &[_]) = match definition {
        TypeDefinition::Object(object) => (object.fields.as_slice(), &[]),
        TypeDefinition::Interface(interface) => (interface.fields.as_slice(), &[]),
        TypeDefinition::InputObject(input_object) => (&[], input_object.fields.as_slice()),
        TypeDefinition::Scalar(_) | TypeDefinition::Union(_) | TypeDefinition::Enum(_) => {
            (&[], &[])
        }
    };
    duplicate
        .into_iter()
        .chain(field_errors(db, client, name.item.0, fields))
        .chain(input_field_errors(db, client, name.item.0, input_fields))
        .collect()
}

/// `ExtensionWithoutDefinition` or `ExtensionKindMismatch` on the name of `extension`, and
/// the errors of its fields.
fn extension_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    extension: &TypeExtension,
) -> Vec<WithSpan<GraphQLSchemaFileError>> {
    let name = type_extension_name(extension);
    let orphaned = match definitions_named(db, client, name.item.0).as_slice() {
        [] => GraphQLSchemaFileError::ExtensionWithoutDefinition(name.item.0).wrap_some(),
        [definition] => (type_definition_kind(definition.item.item.reference())
            != type_extension_kind(extension))
        .then_some(GraphQLSchemaFileError::ExtensionKindMismatch(name.item.0)),
        [_, _, ..] => None,
    }
    .map(|error| error.with_span(name.location));
    let (fields, input_fields): (&[_], &[_]) = match extension {
        TypeExtension::Object(object) => (object.fields.as_slice(), &[]),
        TypeExtension::Interface(interface) => (interface.fields.as_slice(), &[]),
        TypeExtension::InputObject(input_object) => (&[], input_object.fields.as_slice()),
        TypeExtension::Scalar(_) | TypeExtension::Union(_) | TypeExtension::Enum(_) => (&[], &[]),
    };
    orphaned
        .into_iter()
        .chain(field_errors(db, client, name.item.0, fields))
        .chain(input_field_errors(db, client, name.item.0, input_fields))
        .collect()
}

/// For each of `fields`, written on the type `entity`: `DuplicateField` on its name when the
/// type has more than one field of that name, and `RefinementCollision` when the type has a
/// refinement of that name.
fn field_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    fields: &'a [WithSpan<FieldDefinition>],
) -> impl Iterator<Item = WithSpan<GraphQLSchemaFileError>> + 'a {
    let refinements: Vec<SelectableName> = entity_named(db, client, entity)
        .map(|schema_entity| refinement_candidates(db, client, entity, schema_entity))
        .unwrap_or_default()
        .into_iter()
        .map(refinement_name)
        .collect();
    fields.iter().flat_map(move |field| {
        let name = field.item.name;
        let key = SelectableKey {
            entity,
            selectable: name.item.0,
        };
        let duplicate = (fields_named(db, client, entity, name.item.0).len() > 1)
            .then_some(GraphQLSchemaFileError::DuplicateField(key));
        let collision = refinements
            .contains(name.item.0.reference())
            .then_some(GraphQLSchemaFileError::RefinementCollision(key));
        duplicate
            .into_iter()
            .chain(collision)
            .map(move |error| error.with_span(name.location))
    })
}

/// `DuplicateInputField` on the name of each of `fields`, written on the input object
/// `entity`, when the input object has more than one field of that name.
fn input_field_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    fields: &'a [WithSpan<InputValueDefinition>],
) -> impl Iterator<Item = WithSpan<GraphQLSchemaFileError>> + 'a {
    let names: Vec<_> = entity_named(db, client, entity)
        .into_iter()
        .flat_map(input_fields)
        .map(|field| field.item.item.name.item.0)
        .collect();
    fields.iter().filter_map(move |field| {
        let name = field.item.name;
        (names.iter().filter(|other| **other == name.item.0).count() > 1).then(|| {
            GraphQLSchemaFileError::DuplicateInputField(SelectableKey {
                entity,
                selectable: name.item.0.to(),
            })
            .with_span(name.location)
        })
    })
}
