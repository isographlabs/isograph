use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, EntityName, LibraryFunction, ProvidedEntity, ProvidedEntityBody,
    ProvidedField, ProvidedMember, ProvidedParameter, ProvidedStruct, ProvidedVariant,
    SelectableName,
};
use graphql_schema_parser::{
    Description, EnumTypeDefinition, FieldDefinition, InputObjectTypeDefinition,
    InterfaceTypeDefinition, NullableTypeAnnotation, ObjectTypeDefinition, TypeAnnotation,
    TypeDefinition, UnionTypeDefinition,
};
use intern::string_key::Intern;
use iso_types::{EntityType, IsoType, array_type, option_type, root_type};
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::names::{NameKind, by_iso_name};
use crate::schema::Schema;

/// The functions of the library that read one kind of value.
struct ReadFunctions {
    of_record: LibraryFunction,
    of_root: LibraryFunction,
}

const ONE: ReadFunctions = ReadFunctions {
    of_record: LibraryFunction("readRecord"),
    of_root: LibraryFunction("readRootRecord"),
};
const LIST: ReadFunctions = ReadFunctions {
    of_record: LibraryFunction("readRecords"),
    of_root: LibraryFunction("readRootRecords"),
};
const NULLABLE_LIST: ReadFunctions = ReadFunctions {
    of_record: LibraryFunction("readNullableRecords"),
    of_root: LibraryFunction("readNullableRootRecords"),
};

/// Returns the entities and the fields that `schema` declares, and adds its
/// errors to `errors`. `names` has the name of the entity for each type.
pub(crate) fn read_declarations(
    schema: &Schema,
    names: &BTreeMap<EntityName, EntityName>,
    errors: &mut Vec<Diagnostic<Span>>,
) -> (Vec<ProvidedEntity>, Vec<ProvidedField>) {
    let mut reader = DeclarationReader {
        schema,
        names,
        errors,
        entities: Vec::new(),
        fields: Vec::new(),
    };
    reader.read();
    (reader.entities, reader.fields)
}

struct DeclarationReader<'a> {
    schema: &'a Schema,
    /// The name of the entity for each type.
    names: &'a BTreeMap<EntityName, EntityName>,
    errors: &'a mut Vec<Diagnostic<Span>>,
    entities: Vec<ProvidedEntity>,
    fields: Vec<ProvidedField>,
}

impl DeclarationReader<'_> {
    fn read(&mut self) {
        let query_type = self.query_type();
        let names = self.names;
        let types = self.schema.types.iter().filter_map(|(type_, definition)| {
            (names.get(type_)?.dereference(), definition.as_ref()?).wrap_some()
        });
        for (name, definition) in types {
            match definition {
                TypeDefinition::Object(object) => self.add_object(name, object, query_type),
                TypeDefinition::Enum(enum_) => self.add_enum(name, enum_),
                TypeDefinition::Union(union) => self.add_union(name, union),
                TypeDefinition::InputObject(input) => self.add_input_object(name, input),
                TypeDefinition::Interface(interface) => self.add_interface(name, interface),
                // The author declares a custom scalar.
                TypeDefinition::Scalar(_) => {}
            }
        }
    }

    fn query_type(&mut self) -> Option<EntityName> {
        if let Some(type_) = self.schema.query_type {
            return self.entity(type_).wrap_some();
        }
        let default = "Query".intern().to::<EntityName>();
        let query_type = self.names.get(default.reference()).copied();
        if query_type.is_none() {
            self.errors.push(Diagnostic::new(
                "The schema has no query type.",
                Span::new(0, 0),
            ));
        }
        query_type
    }

    /// Each field of the query type is also a field of `Root`.
    fn add_object(
        &mut self,
        name: EntityName,
        object: &ObjectTypeDefinition,
        query_type: Option<EntityName>,
    ) {
        let definitions = object.fields.iter().map(|field| {
            let field = field.item.reference();
            (field.name.map(|name| name.0), field)
        });
        let mut id = None;
        for (field_name, definition) in by_iso_name(definitions, NameKind::Selectable, self.errors)
        {
            let field = self.field(name, field_name, definition);
            if query_type == name.wrap_some() {
                let (_, functions) = target_and_functions(definition.type_.reference());
                self.fields.push(ProvidedField {
                    parent: root_type(),
                    function: functions.of_root,
                    ..field.clone()
                });
            }
            if self.is_member(object, definition) {
                id = field.target.map(|type_| ProvidedMember {
                    name: field_name.unchecked_conversion(),
                    type_,
                    description: field.description,
                });
            } else {
                self.fields.push(field);
            }
        }
        self.entities.push(ProvidedEntity {
            name,
            body: ProvidedEntityBody::Struct(ProvidedStruct {
                id,
                other_members: Vec::new(),
            }),
            description: description_value(object.description),
        });
    }

    fn add_input_object(&mut self, name: EntityName, input: &InputObjectTypeDefinition) {
        let members = input.fields.iter().map(|member| {
            let member = member.item.reference();
            (member.name.map(|name| name.0), member)
        });
        let other_members = by_iso_name(members, NameKind::Selectable, self.errors)
            .into_iter()
            .map(|(name, member)| ProvidedMember {
                name,
                type_: self.iso_type(member.type_.reference()),
                description: description_value(member.description),
            })
            .collect();
        self.entities.push(ProvidedEntity {
            name,
            body: ProvidedEntityBody::Struct(ProvidedStruct {
                id: None,
                other_members,
            }),
            description: description_value(input.description),
        });
    }

    fn add_enum(&mut self, name: EntityName, enum_: &EnumTypeDefinition) {
        let values = enum_.values.iter().map(|value| {
            let value = value.item.reference();
            (value.value.map(|name| name.0), value)
        });
        let variants = by_iso_name(values, NameKind::Variant, self.errors)
            .into_iter()
            .map(|(name, value)| ProvidedVariant {
                name,
                payload: None,
                description: description_value(value.description),
            })
            .collect();
        self.entities.push(ProvidedEntity {
            name,
            body: ProvidedEntityBody::Enum(variants),
            description: description_value(enum_.description),
        });
    }

    fn add_union(&mut self, name: EntityName, union: &UnionTypeDefinition) {
        let types = union
            .member_types
            .iter()
            .map(|member| self.entity(member.map(|name| name.0)))
            .collect();
        self.entities.push(ProvidedEntity {
            name,
            body: enum_of_types(types),
            description: description_value(union.description),
        });
    }

    /// An interface is an enum of the object types that implement it. Its
    /// fields are fields of the enum.
    fn add_interface(&mut self, name: EntityName, interface: &InterfaceTypeDefinition) {
        let schema = self.schema;
        let types = schema
            .types
            .values()
            .flatten()
            .filter_map(|definition| match definition {
                TypeDefinition::Object(object) => object.wrap_some(),
                _ => None,
            })
            .filter(|object| {
                let mut implemented = object.interfaces.iter();
                implemented.any(|implemented| implemented.item == interface.name.item)
            })
            .map(|object| self.entity(object.name.map(|name| name.0)))
            .collect();
        self.entities.push(ProvidedEntity {
            name,
            body: enum_of_types(types),
            description: description_value(interface.description),
        });
        let definitions = interface.fields.iter().map(|field| {
            let field = field.item.reference();
            (field.name.map(|name| name.0), field)
        });
        for (field_name, definition) in by_iso_name(definitions, NameKind::Selectable, self.errors)
        {
            let field = self.field(name, field_name, definition);
            self.fields.push(field);
        }
    }

    fn field(
        &mut self,
        parent: EntityName,
        name: SelectableName,
        definition: &FieldDefinition,
    ) -> ProvidedField {
        let (target, functions) = target_and_functions(definition.type_.reference());
        let parameters = self.parameters(definition);
        ProvidedField {
            parent: named_type(parent),
            name,
            parameters,
            target: self.iso_type(target).wrap_some(),
            function: functions.of_record,
            description: description_value(definition.description),
        }
    }

    /// The parameters are in the order of the schema.
    fn parameters(&mut self, field: &FieldDefinition) -> Vec<ProvidedParameter> {
        let arguments = field.arguments.iter().map(|argument| {
            let argument = argument.item.reference();
            (argument.name.map(|name| name.0), argument)
        });
        let mut arguments = by_iso_name(arguments, NameKind::Argument, self.errors)
            .into_iter()
            .collect::<Vec<_>>();
        arguments.sort_unstable_by_key(|(_, argument)| argument.name.location);
        arguments
            .into_iter()
            .map(|(name, argument)| ProvidedParameter {
                name,
                type_: self.iso_type(argument.type_.reference()),
                description: description_value(argument.description),
            })
            .collect()
    }

    fn iso_type(&mut self, annotation: &WithSpan<TypeAnnotation>) -> IsoType {
        match annotation.item.reference() {
            TypeAnnotation::Named(named) => {
                let entity = self.entity(named.0.0.with_span(annotation.location));
                option_type(named_type(entity))
            }
            TypeAnnotation::List(list) => {
                option_type(array_type(self.iso_type(list.0.reference())))
            }
            TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
                NullableTypeAnnotation::Named(named) => {
                    named_type(self.entity(named.0.0.with_span(non_null.0.location)))
                }
                NullableTypeAnnotation::List(list) => array_type(self.iso_type(list.0.reference())),
            },
        }
    }

    /// Whether the struct of `object` has `field` as a member. Each other field
    /// is a `field` declaration.
    fn is_member(&self, object: &ObjectTypeDefinition, field: &FieldDefinition) -> bool {
        let node = "Node".intern().to::<EntityName>();
        let is_id = |field: &FieldDefinition| field.name.item.0 == "id";
        is_id(field)
            && object
                .interfaces
                .iter()
                .any(|interface| interface.item.0 == node)
            && matches!(
                self.schema.types.get(node.reference()),
                Some(Some(TypeDefinition::Interface(interface)))
                    if interface.fields.iter().any(|field| is_id(field.item.reference()))
            )
    }

    /// A type that does not exist is an error, and keeps its name.
    fn entity(&mut self, type_: WithSpan<EntityName>) -> EntityName {
        let entity = self.names.get(type_.item.reference()).copied();
        entity.unwrap_or_else(|| {
            self.errors.push(Diagnostic::new(
                format!("Type `{}` is not defined.", type_.item),
                type_.location,
            ));
            type_.item
        })
    }
}

fn named_type(name: EntityName) -> IsoType {
    IsoType::Entity(EntityType::declared(name, Default::default()))
}

/// An enum with a variant for each of `types`.
fn enum_of_types(types: BTreeSet<EntityName>) -> ProvidedEntityBody {
    let variants = types.into_iter().map(|type_| ProvidedVariant {
        name: type_.unchecked_conversion(),
        payload: named_type(type_).wrap_some(),
        description: None,
    });
    ProvidedEntityBody::Enum(variants.collect())
}

fn description_value(description: Option<WithSpan<Description>>) -> Option<DescriptionValue> {
    description.map(|description| description.item.0)
}

/// The type of a field leaves out the outermost list, because a selection set
/// applies to each item.
fn target_and_functions(
    annotation: &WithSpan<TypeAnnotation>,
) -> (&WithSpan<TypeAnnotation>, ReadFunctions) {
    match annotation.item.reference() {
        TypeAnnotation::List(list) => (list.0.reference(), NULLABLE_LIST),
        TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
            NullableTypeAnnotation::List(list) => (list.0.reference(), LIST),
            NullableTypeAnnotation::Named(_) => (annotation, ONE),
        },
        TypeAnnotation::Named(_) => (annotation, ONE),
    }
}
