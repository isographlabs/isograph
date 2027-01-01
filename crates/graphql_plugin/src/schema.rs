use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DefinitionLocation, DescriptionValue, EntityName, FileSpan, RelativePathToSourceFile,
    SelectableName, ValueKeyName, VariableName, VariantName,
};
use graphql_schema_parser::{
    FieldDefinition, InputValueDefinition, ListTypeAnnotation, NamedTypeAnnotation,
    NonNullTypeAnnotation, NullableTypeAnnotation, OperationType, ParsedSchema, TypeAnnotation,
    TypeDefinition, TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension,
    TypeSystemExtension, parse_schema,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{BOOLEAN, NUMBER, STRING};
use isograph_compiler::{ClientId, CompilationProfile, IsographDb, file_contents, plugin_file};
use pico_macros::memo;
use prelude::Postfix;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeKind {
    BuiltInScalar(EntityName),
    CustomScalar,
    Enum,
    Object,
    Interface,
    Union,
    InputObject,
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

impl GraphQLType {
    pub(crate) fn named_type(&self) -> EntityName {
        let (Self::NonNull(type_) | Self::Nullable(type_)) = self;
        match type_ {
            NonNullType::Named(name) => name.dereference(),
            NonNullType::List(item) => item.named_type(),
        }
    }

    pub(crate) fn list_depth(&self) -> usize {
        let (Self::NonNull(type_) | Self::Nullable(type_)) = self;
        match type_ {
            NonNullType::Named(_) => 0,
            NonNullType::List(item) => item.list_depth() + 1,
        }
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

pub(crate) fn type_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<DefinitionLocation> {
    type_definitions(db, client, config)
        .find(|(type_name, _, _)| *type_name == name)
        .map(|(_, location, _)| location)
}

pub(crate) fn object_field_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> Option<DefinitionLocation> {
    field_definitions(db, client, config, object)
        .filter(|(_, field)| field.name.item.0 == name)
        .last()
        .map(|(path, field)| DefinitionLocation {
            path,
            span: FileSpan(field.name.location),
        })
}

pub(crate) fn type_definitions<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
) -> impl Iterator<Item = (EntityName, DefinitionLocation, &'a TypeDefinition)> + use<'a, TProfile>
{
    definitions_in_files(db, client, config).filter_map(|(path, definition)| {
        let TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(type_)) =
            definition
        else {
            return None;
        };
        let name = match type_ {
            TypeDefinition::Scalar(scalar) => scalar.name,
            TypeDefinition::Object(object) => object.name,
            TypeDefinition::Interface(interface) => interface.name,
            TypeDefinition::Union(union) => union.name,
            TypeDefinition::Enum(enum_) => enum_.name,
            TypeDefinition::InputObject(input) => input.name,
        };
        let location = DefinitionLocation {
            path,
            span: FileSpan(name.location),
        };
        (name.item.0, location, type_).wrap_some()
    })
}

#[memo]
pub(crate) fn type_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<TypeKind> {
    let definition = type_definitions(db, client, config)
        .find(|(type_name, _, _)| *type_name == name)
        .map(|(_, _, definition)| definition);
    let scalar = scalar(name).map(TypeKind::BuiltInScalar);
    match definition {
        None => scalar,
        Some(TypeDefinition::Scalar(_)) => scalar.or(TypeKind::CustomScalar.wrap_some()),
        Some(TypeDefinition::Enum(_)) => TypeKind::Enum.wrap_some(),
        Some(TypeDefinition::Object(_)) => TypeKind::Object.wrap_some(),
        Some(TypeDefinition::Interface(_)) => TypeKind::Interface.wrap_some(),
        Some(TypeDefinition::Union(_)) => TypeKind::Union.wrap_some(),
        Some(TypeDefinition::InputObject(_)) => TypeKind::InputObject.wrap_some(),
    }
}

fn scalar(name: EntityName) -> Option<EntityName> {
    let scalar = match name.lookup() {
        "String" | "ID" => STRING,
        "Int" | "Float" => NUMBER,
        "Boolean" => BOOLEAN,
        _ => return None,
    };
    scalar.intern().to::<EntityName>().wrap_some()
}

#[memo]
pub(crate) fn possible_types<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<BTreeSet<EntityName>> {
    match type_kind(db, client, config, name).dereference()? {
        TypeKind::Union => union_members(db, client, config, name)
            .collect::<BTreeSet<_>>()
            .wrap_some(),
        TypeKind::Interface => implementing_types(db, client, config, name)
            .collect::<BTreeSet<_>>()
            .wrap_some(),
        TypeKind::BuiltInScalar(_)
        | TypeKind::CustomScalar
        | TypeKind::Enum
        | TypeKind::Object
        | TypeKind::InputObject => None,
    }
}

fn union_members<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    name: EntityName,
) -> impl Iterator<Item = EntityName> + use<'a, TProfile> {
    definitions(db, client, config)
        .filter_map(|definition| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Union(union),
            )) => (union.name.item.0, union.member_types.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Union(extension),
            )) => (extension.name.item.0, extension.member_types.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(union, _)| *union == name)
        .flat_map(|(_, types)| types)
        .map(|type_| type_.item.0)
}

fn implementing_types<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    interface: EntityName,
) -> impl Iterator<Item = EntityName> + use<'a, TProfile> {
    definitions(db, client, config)
        .filter_map(|definition| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Object(object),
            )) => (object.name.item.0, object.interfaces.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Object(extension),
            )) => (extension.name.item.0, extension.interfaces.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(_, interfaces)| interfaces.iter().any(|item| item.item.0 == interface))
        .map(|(object, _)| object)
}

pub(crate) fn enum_values<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    name: EntityName,
) -> impl Iterator<Item = VariantName> + use<'a, TProfile> {
    definitions(db, client, config)
        .filter_map(|definition| match definition {
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Enum(enum_),
            )) => (enum_.name.item.0, enum_.values.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Enum(extension),
            )) => (extension.name.item.0, extension.values.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(enum_, _)| *enum_ == name)
        .flat_map(|(_, values)| values)
        .map(|value| value.item.value.item.0.unchecked_conversion())
}

fn member_definitions<'a, TProfile: CompilationProfile>(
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
pub(crate) fn input_object_members<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    input: EntityName,
) -> Vec<(ValueKeyName, GraphQLType)> {
    member_definitions(db, client, config, input)
        .map(|(_, member)| {
            (
                member.name.item.0.unchecked_conversion(),
                GraphQLType::from(member.type_.item.reference()),
            )
        })
        .collect()
}

pub(crate) fn input_object_member_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    input: EntityName,
    name: SelectableName,
) -> Option<DefinitionLocation> {
    member_definitions(db, client, config, input)
        .find(|(_, member)| name == member.name.item.0.lookup())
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
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Interface(interface),
            )) => (path, interface.name.item.0, interface.fields.reference()).wrap_some(),
            TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                TypeExtension::Interface(extension),
            )) => (path, extension.name.item.0, extension.fields.reference()).wrap_some(),
            _ => None,
        })
        .filter(move |(_, name, _)| *name == object)
        .flat_map(|(path, _, fields)| {
            let fields = fields.iter();
            fields.map(move |field| (path, field.item.reference()))
        })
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
) -> BTreeMap<SelectableName, Option<DescriptionValue>> {
    field_definitions(db, client, config, object)
        .map(|(_, field)| {
            let description = field.description.as_ref();
            (
                field.name.item.0,
                description.map(|description| description.item.0),
            )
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
) -> Option<DescriptionValue> {
    object_field_descriptions(db, client, config, object)
        .get(name.reference())
        .copied()
        .flatten()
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
    name != *query_type(db, client, config)
        && matches!(type_kind(db, client, config, name), Some(TypeKind::Object))
        && object_field(db, client, config, name, "id".intern().to())
            .as_ref()
            .is_some_and(|field| {
                field.arguments.is_empty()
                    && matches!(
                        field.type_,
                        GraphQLType::NonNull(NonNullType::Named(type_)) if type_.lookup() == "ID"
                    )
            })
}

#[memo]
pub(crate) fn is_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> bool {
    let node = "Node".intern().to::<EntityName>();
    let is_named = |type_: &TypeAnnotation, name| {
        let (GraphQLType::NonNull(type_) | GraphQLType::Nullable(type_)) = type_.to();
        type_ == NonNullType::Named(name)
    };
    let query_type = query_type(db, client, config).dereference();
    field_definitions(db, client, config, query_type)
        .filter(|(_, field)| field.name.item.0 == "node")
        .last()
        .is_some_and(|(_, field)| {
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
        })
        && has_id(db, client, config, name).dereference()
        && possible_types(db, client, config, node)
            .as_ref()
            .is_some_and(|types| types.contains(&name))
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
