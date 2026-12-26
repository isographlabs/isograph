use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, EntityName, FileSpan, RelativePathToSourceFile, SelectableName, VariantName,
};
use graphql_schema_parser::{
    Description, EnumTypeDefinition, FieldDefinition, NullableTypeAnnotation, ObjectTypeDefinition,
    TypeAnnotation, TypeDefinition, UnionTypeDefinition,
};
use intern::string_key::Intern;
use line_index::LineIndex;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan};

use crate::LibraryFunction;
use crate::iso_text::{
    EnumDeclaration, FieldDeclaration, IsoType, Member, Origin, PayloadVariant, StructDeclaration,
    UnitVariant, formatted,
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

impl DeclarationReader<'_> {
    pub fn read(mut self, types: &[&TypeDefinition]) -> Declarations {
        self.add_root_query();
        for type_ in types {
            match type_ {
                TypeDefinition::Object(object) => self.add_object(object),
                TypeDefinition::Enum(enum_) => self.add_enum(enum_),
                TypeDefinition::Union(union) => self.add_union(union),
                // The author declares a custom scalar.
                TypeDefinition::Scalar(_)
                | TypeDefinition::Interface(_)
                | TypeDefinition::InputObject(_) => {}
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
        let schema = self.schema;
        let fields = object.fields.iter().map(|field| {
            let field = field.item.reference();
            (field.name.map(|name| name.0), field)
        });
        let fields = by_iso_name::<_, SelectableName, _>(fields, NameKind::Selectable, |name| {
            self.errors.push(repeated_field_error(type_, name));
        });
        let (members, fields) = fields
            .into_iter()
            .filter(|(_, field)| schema.is_declared(field))
            .filter_map(|(name, field)| {
                let entity = self.entity(field.type_.reference())?;
                (name, field, entity).wrap_some()
            })
            .partition::<Vec<_>, _>(|(_, field, _)| is_member(object, field));
        let struct_ = StructDeclaration {
            name: parent,
            origin: self.origin(object.name.location, object.description),
            members: members
                .into_iter()
                .map(|(name, field, entity)| Member {
                    name,
                    type_: IsoType::new(field.type_.item.reference(), entity),
                    origin: self.origin(field.name.location, field.description),
                })
                .collect(),
        };
        self.declarations
            .texts
            .insert((parent, None), formatted(struct_.reference()));
        for (name, field, entity) in fields {
            self.add_field((parent, name), field, entity);
        }
    }

    fn add_field(
        &mut self,
        key: (EntityName, SelectableName),
        field: &FieldDefinition,
        entity: EntityName,
    ) {
        let (parent, name) = key;
        let (target, function) = target_and_function(field.type_.item.reference(), entity);
        let declaration = FieldDeclaration {
            parent,
            name,
            target,
            origin: self.origin(field.name.location, field.description),
        };
        self.declarations.texts.insert(
            (parent, name.wrap_some()),
            formatted(declaration.reference()),
        );
        self.declarations.functions.insert(key, function);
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
            } else if let Some(entity) = self.names.entity(self.schema, member, self.errors) {
                variants.insert(entity, member.location);
            }
        }
        let declaration = EnumDeclaration {
            name,
            origin: self.origin(union.name.location, union.description),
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

    fn entity(&mut self, annotation: &WithSpan<TypeAnnotation>) -> Option<EntityName> {
        self.names
            .entity(self.schema, innermost_type(annotation), self.errors)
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

/// Whether the struct of `object` has `field` as a member. Each other field is
/// a `field` declaration.
fn is_member(object: &ObjectTypeDefinition, field: &FieldDefinition) -> bool {
    field.name.item.0 == "id"
        && object
            .interfaces
            .iter()
            .any(|interface| interface.item.0 == "Node")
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
