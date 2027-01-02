use std::collections::BTreeMap;

use common_lang_types::{
    DefinitionLocation, DescriptionValue, EntityName, FileSpan, RelativePathToSourceFile,
    SelectableName, ValueKeyName, VariableName,
};
use graphql_schema_parser::{
    Description, EntityNameWrapper, EnumTypeDefinition, EnumValueDefinition, FieldDefinition,
    InputObjectTypeDefinition, InputValueDefinition, ListTypeAnnotation, NamedTypeAnnotation,
    NonNullTypeAnnotation, NullableTypeAnnotation, ObjectTypeDefinition, OperationType,
    ParsedSchema, TypeAnnotation, TypeDefinition, TypeExtension, TypeSystemDefinition,
    TypeSystemDefinitionOrExtension, TypeSystemExtension, parse_schema,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::ROOT;
use isograph_compiler::{
    ClientId, CompilationProfile, IsographDb, file_contents, plugin_file, variant_name_error,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::GraphQLConfig;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ObjectField {
    pub(crate) arguments: Vec<ObjectFieldArgument>,
    pub(crate) type_: GraphQLType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ObjectFieldArgument {
    pub(crate) name: VariableName,
    pub(crate) type_: GraphQLType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ObjectFieldDescriptions {
    pub(crate) field: Option<DescriptionValue>,
    /// In the order of `ObjectField::arguments`.
    pub(crate) arguments: Vec<Option<DescriptionValue>>,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum GraphQLType {
    #[strum(to_string = "{0}!")]
    NonNull(NonNullType),
    #[strum(to_string = "{0}")]
    Nullable(NonNullType),
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum NonNullType {
    #[strum(to_string = "{0}")]
    Named(EntityName),
    #[strum(to_string = "[{0}]")]
    List(Box<GraphQLType>),
}

pub(crate) fn nullability(type_: &GraphQLType) -> Vec<bool> {
    std::iter::successors(type_.wrap_some(), |type_| {
        let (GraphQLType::Nullable(inner) | GraphQLType::NonNull(inner)) = type_;
        match inner {
            NonNullType::Named(_) => None,
            NonNullType::List(item) => item.as_ref().wrap_some(),
        }
    })
    .map(|type_| matches!(type_, GraphQLType::Nullable(_)))
    .collect()
}

pub(crate) fn named_type(type_: &GraphQLType) -> EntityName {
    let (GraphQLType::Nullable(inner) | GraphQLType::NonNull(inner)) = type_;
    match inner {
        NonNullType::Named(name) => name.dereference(),
        NonNullType::List(item) => named_type(item),
    }
}

pub(crate) fn list_depth(type_: &GraphQLType) -> usize {
    let (GraphQLType::Nullable(inner) | GraphQLType::NonNull(inner)) = type_;
    match inner {
        NonNullType::Named(_) => 0,
        NonNullType::List(item) => 1 + list_depth(item),
    }
}

impl From<&TypeAnnotation> for GraphQLType {
    fn from(type_: &TypeAnnotation) -> Self {
        match type_ {
            TypeAnnotation::Named(name) => Self::Nullable(name.dereference().to()),
            TypeAnnotation::List(list) => Self::Nullable(list.as_ref().to()),
            TypeAnnotation::NonNull(NonNullTypeAnnotation(type_)) => {
                Self::NonNull(match type_.item.reference() {
                    NullableTypeAnnotation::Named(name) => name.dereference().to(),
                    NullableTypeAnnotation::List(list) => list.as_ref().to(),
                })
            }
        }
    }
}

impl From<NamedTypeAnnotation> for NonNullType {
    fn from(NamedTypeAnnotation(name): NamedTypeAnnotation) -> Self {
        Self::Named(name.0)
    }
}

impl From<&ListTypeAnnotation> for NonNullType {
    fn from(ListTypeAnnotation(item): &ListTypeAnnotation) -> Self {
        Self::List(GraphQLType::from(item.item.reference()).boxed())
    }
}

impl From<&FieldDefinition> for ObjectField {
    fn from(field: &FieldDefinition) -> Self {
        Self {
            arguments: field
                .arguments
                .iter()
                .map(|argument| ObjectFieldArgument {
                    name: argument.item.name.item.0.unchecked_conversion(),
                    type_: GraphQLType::from(argument.item.type_.item.reference()),
                })
                .collect(),
            type_: GraphQLType::from(field.type_.item.reference()),
        }
    }
}

#[memo]
pub(crate) fn parsed_schema<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<ParsedSchema> {
    file_contents(db, client, path).as_deref().map(parse_schema)
}

fn definitions_in_files<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
) -> impl Iterator<
    Item = (
        RelativePathToSourceFile,
        &'a TypeSystemDefinitionOrExtension,
    ),
> {
    config
        .files()
        .map(|file| plugin_file(db, file))
        .filter_map(move |path| (path, parsed_schema(db, client, path).as_ref()?).wrap_some())
        .flat_map(|(path, ParsedSchema(definitions))| {
            let definitions = definitions.iter().flatten();
            definitions.map(move |definition| (path, definition.item.reference()))
        })
}

fn definitions<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
) -> impl Iterator<Item = &'a TypeSystemDefinitionOrExtension> {
    definitions_in_files(db, client, config).map(|(_, definition)| definition)
}

struct TypeHeader<'a> {
    path: RelativePathToSourceFile,
    name: &'a WithSpan<EntityNameWrapper>,
    description: Option<&'a WithSpan<Description>>,
}

fn type_headers<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
) -> impl Iterator<Item = TypeHeader<'a>> + use<'a, TProfile> {
    definitions_in_files(db, client, config).filter_map(|(path, definition)| match definition {
        TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
            TypeDefinition::Object(ObjectTypeDefinition {
                name, description, ..
            })
            | TypeDefinition::Enum(EnumTypeDefinition {
                name, description, ..
            })
            | TypeDefinition::InputObject(InputObjectTypeDefinition {
                name, description, ..
            }),
        )) => TypeHeader {
            path,
            name,
            description: description.as_ref(),
        }
        .wrap_some(),
        _ => None,
    })
}

fn type_header<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    name: EntityName,
) -> Option<TypeHeader<'a>> {
    type_headers(db, client, config).find(|header| header.name.item.0 == name)
}

pub(crate) fn type_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<DefinitionLocation> {
    type_header(db, client, config, name).map(|header| DefinitionLocation {
        path: header.path,
        span: FileSpan(header.name.location),
    })
}

pub(crate) fn object_field_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> Option<DefinitionLocation> {
    field_definition(db, client, config, object, name).map(|(path, field)| DefinitionLocation {
        path,
        span: FileSpan(field.name.location),
    })
}

pub(crate) fn type_names<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
) -> impl Iterator<Item = EntityName> + use<'a, TProfile> {
    type_headers(db, client, config).map(|header| header.name.item.0)
}

pub(crate) fn enum_values<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    name: EntityName,
) -> impl Iterator<Item = &'a EnumValueDefinition> {
    definitions(db, client, config)
        .filter_map(|definition| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Enum(definition),
            )) => (definition.name.item.0, definition.values.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Enum(extension),
            )) => (extension.name.item.0, extension.values.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(definition, _)| *definition == name)
        .flat_map(|(_, values)| values)
        .map(|value| value.item.reference())
}

#[memo]
pub(crate) fn is_supported_enum<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> bool {
    let is_variant_name = |value: &EnumValueDefinition| {
        variant_name_error(value.value.item.0.unchecked_conversion()).is_none()
    };
    let mut values = enum_values(db, client, config, name);
    values.next().is_some_and(is_variant_name) && values.all(is_variant_name)
}

pub(crate) fn input_member_definitions<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    input: EntityName,
) -> impl Iterator<Item = (RelativePathToSourceFile, &'a InputValueDefinition)> {
    definitions_in_files(db, client, config)
        .filter_map(|(path, definition)| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::InputObject(input),
            )) => (path, input.name.item.0, input.fields.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::InputObject(extension),
            )) => (path, extension.name.item.0, extension.fields.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(_, name, _)| *name == input)
        .flat_map(|(path, _, members)| {
            let members = members.iter();
            members.map(move |member| (path, member.item.reference()))
        })
}

#[memo]
pub(crate) fn input_members<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    input: EntityName,
) -> BTreeMap<ValueKeyName, GraphQLType> {
    input_member_definitions(db, client, config, input)
        .map(|(_, member)| {
            let name = member.name.item.0.unchecked_conversion();
            (name, member.type_.item.reference().to())
        })
        .collect()
}

pub(crate) fn input_member_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    input: EntityName,
    name: ValueKeyName,
) -> Option<DefinitionLocation> {
    input_member_definitions(db, client, config, input)
        .filter(|(_, member)| member.name.item.0.unchecked_conversion::<ValueKeyName>() == name)
        .last()
        .map(|(path, member)| DefinitionLocation {
            path,
            span: FileSpan(member.name.location),
        })
}

fn field_definitions<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    object: EntityName,
) -> impl Iterator<Item = (RelativePathToSourceFile, &'a FieldDefinition)> {
    definitions_in_files(db, client, config)
        .filter_map(|(path, definition)| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Object(object),
            )) => (path, object.name.item.0, object.fields.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Object(extension),
            )) => (path, extension.name.item.0, extension.fields.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(_, name, _)| *name == object)
        .flat_map(|(path, _, fields)| {
            let fields = fields.iter();
            fields.map(move |field| (path, field.item.reference()))
        })
}

fn field_definition<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> Option<(RelativePathToSourceFile, &'a FieldDefinition)> {
    field_definitions(db, client, config, object)
        .filter(|(_, field)| field.name.item.0 == name)
        .last()
}

#[memo]
pub(crate) fn object_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
) -> BTreeMap<SelectableName, ObjectField> {
    field_definitions(db, client, config, object)
        .map(|(_, field)| (field.name.item.0, field.to()))
        .collect()
}

/// An `ObjectField` has no description, so that an edit of one does not create
/// a request or a file again.
#[memo]
fn object_field_descriptions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
) -> BTreeMap<SelectableName, ObjectFieldDescriptions> {
    field_definitions(db, client, config, object)
        .map(|(_, field)| {
            let arguments = field.arguments.iter();
            let descriptions = ObjectFieldDescriptions {
                field: description_value(field.description.as_ref()),
                arguments: arguments
                    .map(|argument| description_value(argument.item.description.as_ref()))
                    .collect(),
            };
            (field.name.item.0, descriptions)
        })
        .collect()
}

#[memo]
pub(crate) fn object_field_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> Option<ObjectFieldDescriptions> {
    object_field_descriptions(db, client, config, object)
        .get(name.reference())
        .cloned()
}

#[memo]
pub(crate) fn type_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<DescriptionValue> {
    description_value(type_header(db, client, config, name)?.description)
}

pub(crate) fn description_value(
    description: Option<&WithSpan<Description>>,
) -> Option<DescriptionValue> {
    description.map(|description| description.item.0)
}

#[memo]
pub(crate) fn object_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> Option<ObjectField> {
    object_fields(db, client, config, object)
        .get(name.reference())
        .cloned()
}

#[memo]
pub(crate) fn has_id<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> bool {
    object_field(db, client, config, name, "id".intern().to())
        .as_ref()
        .is_some_and(|field| {
            matches!(
                field.type_,
                GraphQLType::NonNull(NonNullType::Named(type_)) if type_.lookup() == "ID"
            )
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum Identity {
    Id,
    Path,
    Query,
}

#[memo]
pub(crate) fn object_identity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<Identity> {
    if has_id(db, client, config, name).dereference() {
        return Identity::Id.wrap_some();
    }
    let is_object = definitions(db, client, config).any(|definition| {
        matches!(
            definition,
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Object(object),
            )) if object.name.item.0 == name
        )
    });
    is_object.to_option()?;
    if name != *query_type(db, client, config) {
        return Identity::Path.wrap_some();
    }
    (name != *ROOT).to_option().map(|()| Identity::Query)
}

#[memo]
pub(crate) fn is_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> bool {
    if !has_id(db, client, config, name).dereference() {
        return false;
    }
    let node = "Node".intern().to::<EntityName>();
    let is_named = |type_: &TypeAnnotation, name| {
        let (GraphQLType::NonNull(type_) | GraphQLType::Nullable(type_)) = type_.to();
        type_ == NonNullType::Named(name)
    };
    let query_type = query_type(db, client, config).dereference();
    field_definition(db, client, config, query_type, "node".intern().to()).is_some_and(
        |(_, field)| {
            is_named(field.type_.item.reference(), node)
                && field.arguments.iter().any(|argument| {
                    argument.item.name.item.0 == "id"
                        && is_named(argument.item.type_.item.reference(), "ID".intern().to())
                })
                && field.arguments.iter().all(|argument| {
                    argument.item.name.item.0 == "id"
                        || argument.item.default_value.is_some()
                        || !matches!(argument.item.type_.item, TypeAnnotation::NonNull(_))
                })
        },
    ) && definitions(db, client, config).any(|definition| {
        let (object, interfaces) = match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Object(object),
            )) => (object.name.item.0, object.interfaces.reference()),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Object(extension),
            )) => (extension.name.item.0, extension.interfaces.reference()),
            _ => return false,
        };
        object == name && interfaces.iter().any(|interface| interface.item.0 == node)
    })
}

#[memo]
pub(crate) fn query_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
) -> EntityName {
    definitions(db, client, config)
        .filter_map(|definition| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Schema(schema)) => {
                schema.root_operation_types.reference().wrap_some()
            }
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(extension)) => {
                extension.root_operation_types.reference().wrap_some()
            }
            _ => None,
        })
        .flatten()
        .find(|root| root.item.operation_type.item.0 == OperationType::Query)
        .map_or_else(|| "Query".intern().to(), |root| root.item.type_name.item.0)
}
