use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, EntityName};
use graphql_schema_parser::{
    DefinitionError, DefinitionName, EntityNameWrapper, OperationType, ParsedSchema,
    TypeDefinition, TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension,
    TypeSystemExtension, parse_schema,
};
use prelude::Postfix;
use span::{Span, WithSpan};

/// The types of a schema, each with its extensions.
pub(crate) struct Schema {
    /// A type with a definition that did not parse is `None`.
    pub types: BTreeMap<EntityName, Option<TypeDefinition>>,
    /// The type that `schema { query: … }` names.
    pub query_type: Option<WithSpan<EntityName>>,
}

pub(crate) fn read_schema(text: &str, errors: &mut Vec<Diagnostic<Span>>) -> Schema {
    let ParsedSchema(definitions) = parse_schema(text);
    let mut types = BTreeMap::new();
    let mut extensions = Vec::new();
    let mut operations = Vec::new();
    for definition in definitions {
        match definition {
            Ok(definition) => match definition.item {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(type_)) => {
                    add_type(&mut types, type_, errors);
                }
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Schema(
                    schema,
                )) => operations.extend(schema.root_operation_types),
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Directive(_)) => {
                }
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(type_)) => {
                    extensions.push(type_);
                }
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(schema)) => {
                    operations.extend(schema.root_operation_types);
                }
            },
            Err(error) => {
                let DefinitionError { name, error } = error.item;
                errors.push(Diagnostic::new(error.item.to_string(), error.location));
                if let Some(DefinitionName::Entity(name)) = name {
                    types.entry(name).or_insert(None);
                }
            }
        }
    }
    for extension in extensions {
        extend(&mut types, extension, errors);
    }
    Schema {
        types,
        query_type: operations
            .into_iter()
            .find(|operation| operation.item.operation_type.item.0 == OperationType::Query)
            .map(|operation| entity_name(operation.item.type_name)),
    }
}

fn add_type(
    types: &mut BTreeMap<EntityName, Option<TypeDefinition>>,
    type_: TypeDefinition,
    errors: &mut Vec<Diagnostic<Span>>,
) {
    let name = entity_name(match type_.reference() {
        TypeDefinition::Scalar(scalar) => scalar.name,
        TypeDefinition::Object(object) => object.name,
        TypeDefinition::Interface(interface) => interface.name,
        TypeDefinition::Union(union) => union.name,
        TypeDefinition::Enum(enum_) => enum_.name,
        TypeDefinition::InputObject(input) => input.name,
    });
    if let Some(Some(_)) = types.insert(name.item, type_.wrap_some()) {
        errors.push(Diagnostic::new(
            format!("Type `{}` is defined more than once.", name.item),
            name.location,
        ));
    }
}

fn extend(
    types: &mut BTreeMap<EntityName, Option<TypeDefinition>>,
    extension: TypeExtension,
    errors: &mut Vec<Diagnostic<Span>>,
) {
    let name = entity_name(match extension.reference() {
        TypeExtension::Scalar(scalar) => scalar.name,
        TypeExtension::Object(object) => object.name,
        TypeExtension::Interface(interface) => interface.name,
        TypeExtension::Union(union) => union.name,
        TypeExtension::Enum(enum_) => enum_.name,
        TypeExtension::InputObject(input) => input.name,
    });
    match (types.get_mut(name.item.reference()), extension) {
        (Some(Some(TypeDefinition::Object(object))), TypeExtension::Object(extension)) => {
            object.interfaces.extend(extension.interfaces);
            object.fields.extend(extension.fields);
        }
        (Some(Some(TypeDefinition::Interface(interface))), TypeExtension::Interface(extension)) => {
            interface.fields.extend(extension.fields);
        }
        (Some(Some(TypeDefinition::Union(union))), TypeExtension::Union(extension)) => {
            union.member_types.extend(extension.member_types);
        }
        (Some(Some(TypeDefinition::Enum(enum_))), TypeExtension::Enum(extension)) => {
            enum_.values.extend(extension.values);
        }
        (Some(Some(TypeDefinition::InputObject(input))), TypeExtension::InputObject(extension)) => {
            input.fields.extend(extension.fields);
        }
        // The declarations do not depend on the directives of a scalar.
        (_, TypeExtension::Scalar(_)) | (Some(None), _) => {}
        _ => errors.push(Diagnostic::new(
            format!(
                "Type `{}` has no definition that this can extend.",
                name.item
            ),
            name.location,
        )),
    }
}

fn entity_name(name: WithSpan<EntityNameWrapper>) -> WithSpan<EntityName> {
    name.map(|EntityNameWrapper(name)| name)
}
