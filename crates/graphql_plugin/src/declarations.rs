use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, EntityName, FileSpan, RelativePathToSourceFile, SelectableName, VariableName,
    VariantName,
};
use graphql_schema_parser::{
    Description, EnumTypeDefinition, FieldDefinition, InputObjectTypeDefinition,
    InterfaceTypeDefinition, NullableTypeAnnotation, ObjectTypeDefinition, TypeAnnotation,
    TypeDefinition, UnionTypeDefinition,
};
use intern::string_key::Intern;
use line_index::LineIndex;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan};

use crate::LibraryFunction;
use crate::iso_text::{
    EnumDeclaration, FieldDeclaration, IsoType, Member, MemberKind, Origin, Parameter,
    PayloadVariant, StructDeclaration, UnitVariant, formatted,
};
use crate::names::{EntityNames, NameKind, by_iso_name};
use crate::schema::{Schema, entity_name, innermost_type};

const REQUEST: LibraryFunction = LibraryFunction("request");
const READ_RECORD: LibraryFunction = LibraryFunction("readRecord");
const READ_RECORDS: LibraryFunction = LibraryFunction("readRecords");
const READ_NULLABLE_RECORDS: LibraryFunction = LibraryFunction("readNullableRecords");

/// The declarations of the iso text, ordered by name.
#[derive(Default)]
pub(crate) struct Declarations {
    /// The formatted text of each declaration. `None` is the declaration of the
    /// entity, which is before its fields.
    pub texts: BTreeMap<(EntityName, Option<SelectableName>), String>,
    pub functions: BTreeMap<(EntityName, SelectableName), LibraryFunction>,
}

/// Reads the declarations from a schema and adds its errors to `errors`.
pub(crate) struct DeclarationReader<'a> {
    pub path: RelativePathToSourceFile,
    pub index: LineIndex,
    pub schema: &'a Schema,
    pub names: EntityNames,
    pub errors: &'a mut Vec<Diagnostic<Span>>,
    pub declarations: Declarations,
}

/// A field of an object type or of an interface, without an error in its types.
struct DeclaredField<'a> {
    name: SelectableName,
    definition: &'a FieldDefinition,
    parameters: Vec<Parameter>,
    entity: EntityName,
}

impl DeclarationReader<'_> {
    pub fn read(mut self, types: &[&TypeDefinition]) -> Declarations {
        self.add_root_query();
        for type_ in types {
            match type_ {
                TypeDefinition::Object(object) => self.add_object(object),
                TypeDefinition::Interface(interface) => self.add_interface(interface),
                TypeDefinition::Enum(enum_) => self.add_enum(enum_),
                TypeDefinition::Union(union) => self.add_union(union),
                TypeDefinition::InputObject(input) => self.add_input_object(input),
                // The author declares a custom scalar.
                TypeDefinition::Scalar(_) => {}
            }
        }
        self.declarations
    }

    fn add_root_query(&mut self) {
        let query_type = self
            .schema
            .query_type
            .and_then(|type_| self.names.get(type_));
        let Some(query_type) = query_type else {
            return;
        };
        let key = (
            "Root".intern().to::<EntityName>(),
            "query".intern().to::<SelectableName>(),
        );
        let (parent, name) = key;
        let text = format!("field {parent}.{name} to {query_type} @readonly @provided @disposable");
        self.declarations
            .texts
            .insert((parent, name.wrap_some()), formatted(text.reference()));
        self.declarations.functions.insert(key, REQUEST);
    }

    fn add_object(&mut self, object: &ObjectTypeDefinition) {
        let type_ = object.name.item.0;
        let Some(parent) = self.names.get(type_) else {
            return;
        };
        let (members, fields) = self
            .declared_fields(type_, object.fields.as_slice())
            .into_iter()
            .partition::<Vec<_>, _>(|field| is_member(self.schema, type_, field.definition));
        let struct_ = StructDeclaration {
            name: parent,
            origin: self.origin(object.name.location, object.description),
            members: members
                .into_iter()
                .map(|field| Member {
                    name: field.name,
                    type_: IsoType::new(field.definition.type_.item.reference(), field.entity),
                    kind: MemberKind::Id,
                    origin: self
                        .origin(field.definition.name.location, field.definition.description),
                })
                .collect(),
        };
        self.declarations
            .texts
            .insert((parent, None), formatted(struct_.reference()));
        for field in fields {
            self.add_field(parent, field);
        }
    }

    /// An interface is an enum with a variant for each object type that
    /// implements it. The fields of the interface are fields of the enum.
    fn add_interface(&mut self, interface: &InterfaceTypeDefinition) {
        let type_ = interface.name.item.0;
        let Some(name) = self.names.get(type_) else {
            return;
        };
        let variants = self
            .schema
            .implementations
            .get(type_.reference())
            .into_iter()
            .flatten()
            .filter_map(|(object, location)| {
                (
                    self.names.get(object.dereference())?,
                    location.dereference(),
                )
                    .wrap_some()
            })
            .collect();
        let origin = self.origin(interface.name.location, interface.description);
        self.add_enum_of_types(name, origin, variants);
        for field in self.declared_fields(type_, interface.fields.as_slice()) {
            self.add_field(name, field);
        }
    }

    fn declared_fields<'a>(
        &mut self,
        type_: EntityName,
        fields: &'a [WithSpan<FieldDefinition>],
    ) -> Vec<DeclaredField<'a>> {
        let fields = fields.iter().map(|field| {
            let field = field.item.reference();
            (field.name.map(|name| name.0), field)
        });
        let fields = by_iso_name::<_, SelectableName, _>(fields, NameKind::Selectable, |name| {
            self.errors.push(repeated_field_error(type_, name));
        });
        fields
            .into_iter()
            .filter_map(|(name, definition)| {
                let parameters = self.parameters(type_, definition);
                let entity = self.names.entity(
                    self.schema,
                    innermost_type(definition.type_.reference()),
                    self.errors,
                )?;
                DeclaredField {
                    name,
                    definition,
                    parameters: parameters?,
                    entity,
                }
                .wrap_some()
            })
            .collect()
    }

    /// In the order of the schema. `None` if the type of an argument has an
    /// error.
    fn parameters(&mut self, type_: EntityName, field: &FieldDefinition) -> Option<Vec<Parameter>> {
        let arguments = field.arguments.iter().map(|argument| {
            let argument = argument.item.reference();
            (argument.name.map(|name| name.0), argument)
        });
        let arguments = by_iso_name::<_, VariableName, _>(arguments, NameKind::Argument, |name| {
            self.errors.push(Diagnostic::new(
                format!(
                    "Field `{type_}.{}` has the argument `{}` more than once.",
                    field.name.item.0, name.item
                ),
                name.location,
            ));
        });
        let mut arguments = arguments.into_iter().collect::<Vec<_>>();
        arguments.sort_unstable_by_key(|(_, argument)| argument.name.location);
        // Each argument reports its errors.
        let parameters = arguments
            .into_iter()
            .map(|(name, argument)| {
                let entity =
                    self.entity_unless_interface(innermost_type(argument.type_.reference()))?;
                Parameter {
                    name,
                    type_: IsoType::new(argument.type_.item.reference(), entity),
                    description: argument.description.map(|description| description.item.0),
                }
                .wrap_some()
            })
            .collect::<Vec<_>>();
        parameters.into_iter().collect::<Option<Vec<_>>>()
    }

    fn add_field(&mut self, parent: EntityName, field: DeclaredField<'_>) {
        let DeclaredField {
            name,
            definition,
            parameters,
            entity,
        } = field;
        let (target, function) = target_and_function(definition.type_.item.reference(), entity);
        let declaration = FieldDeclaration {
            parent,
            name,
            parameters,
            target,
            origin: self.origin(definition.name.location, definition.description),
        };
        self.declarations.texts.insert(
            (parent, name.wrap_some()),
            formatted(declaration.reference()),
        );
        self.declarations.functions.insert((parent, name), function);
    }

    fn add_input_object(&mut self, input: &InputObjectTypeDefinition) {
        let type_ = input.name.item.0;
        let Some(parent) = self.names.get(type_) else {
            return;
        };
        let members = input.fields.iter().map(|member| {
            let member = member.item.reference();
            let name = member
                .name
                .map(|name| name.0.unchecked_conversion::<SelectableName>());
            (name, member)
        });
        let members = by_iso_name::<_, SelectableName, _>(members, NameKind::Selectable, |name| {
            self.errors.push(repeated_field_error(type_, name));
        });
        let members = members
            .into_iter()
            .filter_map(|(name, member)| {
                let entity =
                    self.entity_unless_interface(innermost_type(member.type_.reference()))?;
                Member {
                    name,
                    type_: IsoType::new(member.type_.item.reference(), entity),
                    kind: MemberKind::Value,
                    origin: self.origin(member.name.location, member.description),
                }
                .wrap_some()
            })
            .collect::<Vec<_>>();
        let struct_ = StructDeclaration {
            name: parent,
            origin: self.origin(input.name.location, input.description),
            members,
        };
        self.declarations
            .texts
            .insert((parent, None), formatted(struct_.reference()));
    }

    fn add_enum(&mut self, enum_: &EnumTypeDefinition) {
        let type_ = enum_.name.item.0;
        let Some(name) = self.names.get(type_) else {
            return;
        };
        let values = enum_.values.iter().map(|value| {
            let value = value.item.reference();
            (value.value.map(|name| name.0), value)
        });
        let variants = by_iso_name::<_, VariantName, _>(values, NameKind::Variant, |value| {
            self.errors.push(Diagnostic::new(
                format!(
                    "The enum value `{type_}.{}` is defined more than once.",
                    value.item
                ),
                value.location,
            ));
        });
        let declaration = EnumDeclaration {
            name,
            origin: self.origin(enum_.name.location, enum_.description),
            variants: variants
                .into_iter()
                .map(|(name, value)| UnitVariant {
                    name,
                    origin: self.origin(value.value.location, value.description),
                })
                .collect(),
        };
        self.declarations
            .texts
            .insert((name, None), formatted(declaration.reference()));
    }

    fn add_union(&mut self, union: &UnionTypeDefinition) {
        let type_ = union.name.item.0;
        let Some(name) = self.names.get(type_) else {
            return;
        };
        let mut seen = BTreeSet::new();
        let mut variants = BTreeMap::new();
        for member in union.member_types.iter().copied().map(entity_name) {
            if let Err(DuplicateKey(member_type)) =
                insert_into_set_if_unique(&mut seen, member.item)
            {
                self.errors.push(Diagnostic::new(
                    format!("Union `{type_}` has the type `{member_type}` more than once."),
                    member.location,
                ));
            } else if let Some(entity) = self.entity_unless_interface(member) {
                variants.insert(entity, member.location);
            }
        }
        let origin = self.origin(union.name.location, union.description);
        self.add_enum_of_types(name, origin, variants);
    }

    /// `variants` are the entities, each with the place of its `@source`.
    fn add_enum_of_types(
        &mut self,
        name: EntityName,
        origin: Origin,
        variants: BTreeMap<EntityName, Span>,
    ) {
        let declaration = EnumDeclaration {
            name,
            origin,
            variants: variants
                .into_iter()
                .map(|(entity, location)| PayloadVariant {
                    entity,
                    origin: self.origin(location, None),
                })
                .collect(),
        };
        self.declarations
            .texts
            .insert((name, None), formatted(declaration.reference()));
    }

    /// The entity for the type of an argument or of a member, or for a type of
    /// a union. GraphQL does not allow an interface there.
    fn entity_unless_interface(&mut self, type_: WithSpan<EntityName>) -> Option<EntityName> {
        if let Some(TypeDefinition::Interface(_)) = self.schema.types.get(type_.item.reference()) {
            self.errors.push(Diagnostic::new(
                format!(
                    "`{}` is an interface. Only a field can have it as its type.",
                    type_.item
                ),
                type_.location,
            ));
            return None;
        }
        self.names.entity(self.schema, type_, self.errors)
    }

    fn origin(&self, name: Span, description: Option<WithSpan<Description>>) -> Origin {
        Origin {
            path: self.path,
            range: self.index.range(FileSpan(name)),
            description: description.map(|description| description.item.0),
        }
    }
}

fn repeated_field_error(type_: EntityName, field: WithSpan<SelectableName>) -> Diagnostic<Span> {
    Diagnostic::new(
        format!("Field `{type_}.{}` is defined more than once.", field.item),
        field.location,
    )
}

/// Whether the struct of the object type `object` has `field` as a member. Each
/// other field is a `field` declaration.
fn is_member(schema: &Schema, object: EntityName, field: &FieldDefinition) -> bool {
    field.name.item.0 == "id"
        && schema
            .implementations
            .get("Node".intern().to::<EntityName>().reference())
            .is_some_and(|types| types.contains_key(object.reference()))
}

/// The type of a field leaves out the outermost list, because a selection set
/// applies to each item.
fn target_and_function(
    annotation: &TypeAnnotation,
    entity: EntityName,
) -> (IsoType, LibraryFunction) {
    match annotation {
        TypeAnnotation::List(list) => (
            IsoType::new(list.0.item.reference(), entity),
            READ_NULLABLE_RECORDS,
        ),
        TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
            NullableTypeAnnotation::List(list) => {
                (IsoType::new(list.0.item.reference(), entity), READ_RECORDS)
            }
            NullableTypeAnnotation::Named(_) => (IsoType::new(annotation, entity), READ_RECORD),
        },
        TypeAnnotation::Named(_) => (IsoType::new(annotation, entity), READ_RECORD),
    }
}
