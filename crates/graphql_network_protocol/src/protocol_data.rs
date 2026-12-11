use std::collections::BTreeSet;

use common_lang_types::{EntityName, SelectableName};
use graphql_schema_parser::{
    FieldDefinition, InputValueDefinition, NullableTypeAnnotation, TypeAnnotation, TypeDefinition,
    TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension, TypeSystemExtension,
};
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, Entity, IsographDb, Selectable,
    SelectableTarget, UnionWrapper, Wrapper, WrapperVariant,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::schema_files::schema_entries;
use crate::schema_lookup::{
    InSchemaFile, SchemaEntity, definitions_named, entity_named, schema_entity_fields,
    type_definition_name,
};

/// The selectable GraphQL selects in every selection set on a composite type.
pub(crate) const TYPENAME: &str = "__typename";
const STRING: &str = "String";

/// Every definition the schema has of the type named `name`, as `client` reads it.
#[memo]
pub fn graphql_entities<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<Entity> {
    definitions_named(db, client, name)
        .into_iter()
        .map(|definition| Entity {
            name,
            definition: DefinitionLocation {
                path: definition.path,
                span: type_definition_name(definition.item.item.reference()).location,
            },
        })
        .collect()
}

/// Every definition the schema has of the selectable named `selectable` on the type `entity`.
#[memo]
pub fn graphql_selectables_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Vec<Selectable> {
    graphql_selectables(db, client, entity)
        .iter()
        .filter(|defined| defined.name == selectable)
        .cloned()
        .collect()
}

/// Every field of an input object's definition and its input object extensions, with its
/// file. Empty for every other kind of type.
pub(crate) fn input_fields(
    schema_entity: &SchemaEntity,
) -> impl Iterator<Item = InSchemaFile<InputValueDefinition>> + '_ {
    let definition_fields = match schema_entity.definition.item.item.reference() {
        TypeDefinition::InputObject(input_object) => input_object.fields.as_slice(),
        TypeDefinition::Scalar(_)
        | TypeDefinition::Object(_)
        | TypeDefinition::Interface(_)
        | TypeDefinition::Union(_)
        | TypeDefinition::Enum(_) => &[],
    }
    .iter()
    .map(|field| InSchemaFile {
        path: schema_entity.definition.path,
        item: field.clone(),
    });
    let extension_fields = schema_entity.extensions.iter().flat_map(|extension| {
        match extension.item.item.reference() {
            TypeExtension::InputObject(input_object) => input_object.fields.as_slice(),
            TypeExtension::Scalar(_)
            | TypeExtension::Object(_)
            | TypeExtension::Interface(_)
            | TypeExtension::Union(_)
            | TypeExtension::Enum(_) => &[],
        }
        .iter()
        .map(|field| InSchemaFile {
            path: extension.path,
            item: field.clone(),
        })
    });
    definition_fields.chain(extension_fields)
}

/// The selectable a field of the input object `entity` defines.
fn input_field_selectable(
    entity: EntityName,
    field: InSchemaFile<InputValueDefinition>,
) -> Selectable {
    Selectable {
        name: field.item.item.name.item.0.to(),
        parent_entity: entity,
        description: field
            .item
            .item
            .description
            .map(|description| description.item.0),
        definition: DefinitionLocation {
            path: field.path,
            span: field.item.item.name.location,
        }
        .wrap_some(),
        target: SelectableTarget::Parsed(wrapper_of_graphql_type(
            field.item.item.type_.item.reference(),
        ))
        .wrap_some(),
    }
}

const REFINEMENT_PREFIX: &str = "as";

/// The refinement of `entity` to `target`, when the schema defines `target` exactly once and
/// as an object type.
fn refinement_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    target: EntityName,
) -> Option<Selectable> {
    let schema_entity = entity_named(db, client, target)?;
    match schema_entity.definition.item.item.reference() {
        TypeDefinition::Object(object) => Selectable {
            name: refinement_name(target),
            parent_entity: entity,
            description: None,
            definition: DefinitionLocation {
                path: schema_entity.definition.path,
                span: object.name.location,
            }
            .wrap_some(),
            target: SelectableTarget::Parsed(Wrapper::Union(UnionWrapper(vec![
                WrapperVariant::Inner(target),
                WrapperVariant::Null,
            ])))
            .wrap_some(),
        }
        .wrap_some(),
        TypeDefinition::Scalar(_)
        | TypeDefinition::Interface(_)
        | TypeDefinition::Union(_)
        | TypeDefinition::Enum(_)
        | TypeDefinition::InputObject(_) => None,
    }
}

/// The member types of a union's definition and its union extensions, sorted, each once.
pub(crate) fn union_members(schema_entity: &SchemaEntity) -> BTreeSet<EntityName> {
    let definition_members = match schema_entity.definition.item.item.reference() {
        TypeDefinition::Union(union) => union.member_types.as_slice(),
        TypeDefinition::Scalar(_)
        | TypeDefinition::Object(_)
        | TypeDefinition::Interface(_)
        | TypeDefinition::Enum(_)
        | TypeDefinition::InputObject(_) => &[],
    };
    definition_members
        .iter()
        .chain(schema_entity.extensions.iter().flat_map(|extension| {
            match extension.item.item.reference() {
                TypeExtension::Union(union) => union.member_types.as_slice(),
                TypeExtension::Scalar(_)
                | TypeExtension::Object(_)
                | TypeExtension::Interface(_)
                | TypeExtension::Enum(_)
                | TypeExtension::InputObject(_) => &[],
            }
        }))
        .map(|member| member.item.0)
        .collect()
}

/// The selectable a field of the type `entity` defines.
fn field_selectable(entity: EntityName, field: InSchemaFile<FieldDefinition>) -> Selectable {
    Selectable {
        name: field.item.item.name.item.0,
        parent_entity: entity,
        description: field
            .item
            .item
            .description
            .map(|description| description.item.0),
        definition: DefinitionLocation {
            path: field.path,
            span: field.item.item.name.location,
        }
        .wrap_some(),
        target: SelectableTarget::Parsed(wrapper_of_graphql_type(
            field.item.item.type_.item.reference(),
        ))
        .wrap_some(),
    }
}

/// A GraphQL type annotation as a wrapper: `Foo!` is `Inner(Foo)`, `Foo` is
/// `Union([Inner(Foo), Null])`.
fn wrapper_of_graphql_type(type_annotation: &TypeAnnotation) -> Wrapper<EntityName> {
    match type_annotation {
        TypeAnnotation::Named(named) => nullable(WrapperVariant::Inner(named.0.item.0)),
        TypeAnnotation::List(list) => nullable(WrapperVariant::List(
            wrapper_of_graphql_type(list.0.item.reference()).boxed(),
        )),
        TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
            NullableTypeAnnotation::Named(named) => Wrapper::Inner(named.0.item.0),
            NullableTypeAnnotation::List(list) => {
                Wrapper::List(wrapper_of_graphql_type(list.0.item.reference()).boxed())
            }
        },
    }
}

fn nullable(variant: WrapperVariant<EntityName>) -> Wrapper<EntityName> {
    Wrapper::Union(UnionWrapper(vec![variant, WrapperVariant::Null]))
}

/// Every selectable of the GraphQL type `entity`: its fields, its input fields, its
/// refinements, then `__typename`. A name may repeat. Empty when the schema does not define
/// the type exactly once.
#[memo]
pub fn graphql_selectables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Vec<Selectable> {
    let Some(schema_entity) = entity_named(db, client, entity) else {
        return Vec::new();
    };
    let refinements = refinement_candidates(db, client, entity, schema_entity)
        .into_iter()
        .filter_map(|target| refinement_to(db, client, entity, target));
    let input_fields =
        input_fields(schema_entity).map(|field| input_field_selectable(entity, field));
    let typename = match typename_selectable(schema_entity) {
        TypenameSelectable::Present => typename(entity).wrap_some(),
        TypenameSelectable::Absent => None,
    };
    schema_entity_fields(schema_entity)
        .map(|field| field_selectable(entity, field))
        .chain(input_fields)
        .chain(refinements)
        .chain(typename)
        .collect()
}

/// The types `entity` has a refinement to when they are object types: the members of a
/// union, and the object types that implement an interface.
pub(crate) fn refinement_candidates<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    schema_entity: &SchemaEntity,
) -> Vec<EntityName> {
    match schema_entity.definition.item.item.reference() {
        TypeDefinition::Union(_) => union_members(schema_entity).into_iter().collect(),
        TypeDefinition::Interface(_) => object_types_implementing(db, client, entity).clone(),
        TypeDefinition::Scalar(_)
        | TypeDefinition::Object(_)
        | TypeDefinition::Enum(_)
        | TypeDefinition::InputObject(_) => Vec::new(),
    }
}

/// Whether a type has the `__typename` selectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TypenameSelectable {
    Present,
    Absent,
}

/// Every object, interface, and union has `__typename` (upstream's
/// `parse_nested_server_schema.rs`, which adds it to each).
fn typename_selectable(schema_entity: &SchemaEntity) -> TypenameSelectable {
    match schema_entity.definition.item.item.reference() {
        TypeDefinition::Object(_) | TypeDefinition::Interface(_) | TypeDefinition::Union(_) => {
            TypenameSelectable::Present
        }
        TypeDefinition::Scalar(_) | TypeDefinition::Enum(_) | TypeDefinition::InputObject(_) => {
            TypenameSelectable::Absent
        }
    }
}

/// `__typename` on `entity`: a field of type `String!` that the schema text does not define.
fn typename(entity: EntityName) -> Selectable {
    Selectable {
        name: TYPENAME.intern().to(),
        parent_entity: entity,
        description: None,
        definition: None,
        target: SelectableTarget::Parsed(Wrapper::Inner(STRING.intern().to())).wrap_some(),
    }
}

/// `as<target>`.
pub(crate) fn refinement_name(target: EntityName) -> SelectableName {
    format!("{REFINEMENT_PREFIX}{target}").intern().to()
}

/// Every object type whose definition or an object extension lists `interface` in
/// `implements`, sorted, each once.
#[memo]
pub fn object_types_implementing<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    interface: EntityName,
) -> Vec<EntityName> {
    schema_entries(db, client)
        .filter_map(|schema_entry| {
            let (name, interfaces) = match schema_entry.entry.as_ref().ok()?.item.reference() {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                    TypeDefinition::Object(object),
                )) => (object.name, object.interfaces.as_slice()),
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                    TypeExtension::Object(object),
                )) => (object.name, object.interfaces.as_slice()),
                TypeSystemDefinitionOrExtension::Definition(_)
                | TypeSystemDefinitionOrExtension::Extension(_) => return None,
            };
            interfaces
                .iter()
                .any(|implemented| implemented.item.0 == interface)
                .then_some(name.item.0)
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
