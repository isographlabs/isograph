use std::collections::btree_map::VacantEntry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use common_lang_types::{Diagnostic, EntityName};
use graphql_schema_parser::{
    DefinitionError, DefinitionName, EntityNameWrapper, EnumTypeDefinition, FieldDefinition,
    InputObjectTypeDefinition, InterfaceTypeDefinition, NullableTypeAnnotation,
    ObjectTypeDefinition, OperationType, ParsedSchema, RootOperationTypeDefinition, TypeAnnotation,
    TypeDefinition, TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension,
    TypeSystemExtension, UnionTypeDefinition, parse_schema,
};
use intern::string_key::Intern;
use prelude::{DuplicateKey, Postfix, vacant_entry_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

const DEFAULT_QUERY_TYPE: &str = "Query";

/// The types of a schema, each with its extensions.
pub(crate) struct Schema {
    pub types: BTreeMap<EntityName, TypeDefinition>,
    /// The names of the types with a definition that did not parse.
    pub unparsed_types: BTreeSet<EntityName>,
    /// The object types that implement each interface, also through another
    /// interface. The span is the name of the interface in `implements`, or of
    /// the interface that leads to it. An interface without such a type is not
    /// a key. A type that did not parse counts as an interface.
    pub implementations: BTreeMap<EntityName, BTreeMap<EntityName, Span>>,
    pub query_type: Option<EntityName>,
}

pub(crate) fn read_schema(text: &str, errors: &mut Vec<Diagnostic<Span>>) -> Schema {
    let ParsedSchema(definitions) = parse_schema(text);
    let mut types = BTreeMap::new();
    let mut unparsed_types = BTreeSet::new();
    let mut extensions = Vec::new();
    let mut query_types = Vec::new();
    for definition in definitions {
        match definition {
            Ok(definition) => match definition.item {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(type_)) => {
                    add_type(&mut types, type_, errors);
                }
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Schema(
                    schema,
                )) => query_types.extend(names_of_query_types(schema.root_operation_types)),
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Directive(_)) => {
                }
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(type_)) => {
                    extensions.push(type_);
                }
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(schema)) => {
                    query_types.extend(names_of_query_types(schema.root_operation_types));
                }
            },
            Err(error) => {
                let DefinitionError { name, error } = error.item;
                errors.push(Diagnostic::new(error.item.to_string(), error.location));
                match name {
                    Some(DefinitionName::Entity(name)) => {
                        unparsed_types.insert(name);
                    }
                    Some(DefinitionName::Schema) => query_types.push(None),
                    Some(DefinitionName::Directive(_)) | None => {}
                }
            }
        }
    }
    let mut schema = Schema {
        types,
        unparsed_types,
        implementations: BTreeMap::new(),
        query_type: None,
    };
    for extension in extensions {
        schema.extend(extension, errors);
    }
    schema.check_implemented_interfaces(errors);
    schema.implementations = schema.find_implementations();
    schema.query_type = schema.find_query_type(query_types, errors);
    schema
}

fn add_type(
    types: &mut BTreeMap<EntityName, TypeDefinition>,
    type_: TypeDefinition,
    errors: &mut Vec<Diagnostic<Span>>,
) {
    let name = name_of_type(type_.reference());
    match vacant_entry_if_unique(types, name.item).map(|entry| VacantEntry::insert(entry, type_)) {
        Ok(_) => {}
        Err(DuplicateKey(duplicate)) => errors.push(Diagnostic::new(
            format!("Type `{duplicate}` is defined more than once."),
            name.location,
        )),
    }
}

fn names_of_query_types(
    operations: Vec<WithSpan<RootOperationTypeDefinition>>,
) -> impl Iterator<Item = Option<WithSpan<EntityName>>> {
    operations
        .into_iter()
        .filter(|operation| operation.item.operation_type.item.0 == OperationType::Query)
        .map(|operation| entity_name(operation.item.type_name).wrap_some())
}

impl Schema {
    /// Returns `None` after it reports that the type does not exist.
    pub fn type_named(
        &self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&TypeDefinition> {
        let type_ = self.types.get(name.item.reference());
        if type_.is_none() && !self.unparsed_types.contains(name.item.reference()) {
            errors.push(Diagnostic::new(
                format!("Type `{}` is not defined.", name.item),
                name.location,
            ));
        }
        type_
    }

    /// The query type, and each type that it reaches. They are in the order of
    /// the schema.
    pub fn reachable_types(&self) -> Vec<&TypeDefinition> {
        let mut reached = BTreeMap::new();
        let mut pending = self.query_type.into_iter().collect::<Vec<_>>();
        while let Some(name) = pending.pop() {
            if let Some(type_) = self.types.get(name.reference())
                && let Ok(entry) = vacant_entry_if_unique(&mut reached, name)
            {
                entry.insert(type_);
                pending.extend(self.types_named_by(type_));
            }
        }
        let mut types = reached.into_values().collect::<Vec<_>>();
        types.sort_unstable_by_key(|type_| name_of_type(type_).location);
        types
    }

    fn types_named_by(&self, type_: &TypeDefinition) -> Vec<EntityName> {
        match type_ {
            TypeDefinition::Object(object) => types_of_fields(object.fields.as_slice()).collect(),
            TypeDefinition::Interface(interface) => types_of_fields(interface.fields.as_slice())
                .chain(
                    self.implementations
                        .get(interface.name.item.0.reference())
                        .into_iter()
                        .flat_map(|types| types.keys().copied()),
                )
                .collect(),
            TypeDefinition::InputObject(input) => input
                .fields
                .iter()
                .map(|member| innermost_type(member.item.type_.reference()).item)
                .collect(),
            TypeDefinition::Union(union) => union
                .member_types
                .iter()
                .map(|member| member.item.0)
                .collect(),
            TypeDefinition::Scalar(_) | TypeDefinition::Enum(_) => Vec::new(),
        }
    }

    /// Reports each name after `implements` that is not an interface.
    fn check_implemented_interfaces(&mut self, errors: &mut Vec<Diagnostic<Span>>) {
        let names = self
            .types
            .values()
            .flat_map(|type_| match type_ {
                TypeDefinition::Object(object) => object.interfaces.as_slice(),
                TypeDefinition::Interface(interface) => interface.interfaces.as_slice(),
                TypeDefinition::Scalar(_)
                | TypeDefinition::Union(_)
                | TypeDefinition::Enum(_)
                | TypeDefinition::InputObject(_) => &[],
            })
            .copied()
            .map(entity_name)
            .collect::<Vec<_>>();
        for name in names {
            self.interface_type(name, errors);
        }
    }

    fn find_implementations(&self) -> BTreeMap<EntityName, BTreeMap<EntityName, Span>> {
        let mut implementations = BTreeMap::<_, BTreeMap<_, _>>::new();
        for type_ in self.types.values() {
            let TypeDefinition::Object(object) = type_ else {
                continue;
            };
            let mut pending = object
                .interfaces
                .iter()
                .copied()
                .map(entity_name)
                .collect::<VecDeque<_>>();
            while let Some(name) = pending.pop_front() {
                let interfaces = match self.types.get(name.item.reference()) {
                    Some(TypeDefinition::Interface(interface)) => interface.interfaces.as_slice(),
                    None if self.unparsed_types.contains(name.item.reference()) => &[],
                    _ => continue,
                };
                if let Ok(entry) = vacant_entry_if_unique(
                    implementations.entry(name.item).or_default(),
                    object.name.item.0,
                ) {
                    entry.insert(name.location);
                    pending.extend(
                        interfaces
                            .iter()
                            .map(|interface| interface.item.0.with_span(name.location)),
                    );
                }
            }
        }
        implementations
    }

    fn extend(&mut self, extension: TypeExtension, errors: &mut Vec<Diagnostic<Span>>) {
        match extension {
            TypeExtension::Object(extension) => {
                let name = entity_name(extension.name);
                if let Some(object) = self.object_type(name, errors) {
                    object.interfaces.extend(extension.interfaces);
                    object.fields.extend(extension.fields);
                }
            }
            TypeExtension::Enum(extension) => {
                if let Some(enum_) = self.enum_type(entity_name(extension.name), errors) {
                    enum_.values.extend(extension.values);
                }
            }
            TypeExtension::Union(extension) => {
                if let Some(union) = self.union_type(entity_name(extension.name), errors) {
                    union.member_types.extend(extension.member_types);
                }
            }
            TypeExtension::InputObject(extension) => {
                if let Some(input) = self.input_object_type(entity_name(extension.name), errors) {
                    input.fields.extend(extension.fields);
                }
            }
            TypeExtension::Interface(extension) => {
                let name = entity_name(extension.name);
                if let Some(interface) = self.interface_type(name, errors) {
                    interface.interfaces.extend(extension.interfaces);
                    interface.fields.extend(extension.fields);
                }
            }
            // The iso text does not depend on this extension.
            TypeExtension::Scalar(_) => {}
        }
    }

    /// Returns `None` after it reports that `name` is not an object type.
    fn object_type(
        &mut self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&mut ObjectTypeDefinition> {
        self.type_of_kind("an object type", name, errors, |type_| match type_ {
            TypeDefinition::Object(object) => object.wrap_some(),
            _ => None,
        })
    }

    /// Returns `None` after it reports that `name` is not an interface.
    fn interface_type(
        &mut self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&mut InterfaceTypeDefinition> {
        self.type_of_kind("an interface", name, errors, |type_| match type_ {
            TypeDefinition::Interface(interface) => interface.wrap_some(),
            _ => None,
        })
    }

    /// Returns `None` after it reports that `name` is not an enum.
    fn enum_type(
        &mut self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&mut EnumTypeDefinition> {
        self.type_of_kind("an enum", name, errors, |type_| match type_ {
            TypeDefinition::Enum(enum_) => enum_.wrap_some(),
            _ => None,
        })
    }

    /// Returns `None` after it reports that `name` is not a union.
    fn union_type(
        &mut self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&mut UnionTypeDefinition> {
        self.type_of_kind("a union", name, errors, |type_| match type_ {
            TypeDefinition::Union(union) => union.wrap_some(),
            _ => None,
        })
    }

    /// Returns `None` after it reports that `name` is not an input object.
    fn input_object_type(
        &mut self,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<&mut InputObjectTypeDefinition> {
        self.type_of_kind("an input object", name, errors, |type_| match type_ {
            TypeDefinition::InputObject(input) => input.wrap_some(),
            _ => None,
        })
    }

    fn type_of_kind<T>(
        &mut self,
        kind: &'static str,
        name: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
        select: impl FnOnce(&mut TypeDefinition) -> Option<&mut T>,
    ) -> Option<&mut T> {
        self.type_named(name, errors)?;
        let selected = select(self.types.get_mut(name.item.reference())?);
        if selected.is_none() {
            errors.push(Diagnostic::new(
                format!("Type `{}` is not {kind}.", name.item),
                name.location,
            ));
        }
        selected
    }

    /// `written` has the types that `schema { query: … }` and its extensions
    /// name, and `None` for a `schema` that did not parse. Without a name, the
    /// query type is `Query`.
    fn find_query_type(
        &mut self,
        written: Vec<Option<WithSpan<EntityName>>>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<EntityName> {
        let mut names = written.iter().flatten().copied();
        let Some(first) = names.next() else {
            let default = DEFAULT_QUERY_TYPE.intern().to::<EntityName>();
            if let Some(TypeDefinition::Object(_)) = self.types.get(default.reference()) {
                return default.wrap_some();
            }
            if written.is_empty() && !self.unparsed_types.contains(default.reference()) {
                errors.push(Diagnostic::new(
                    "The schema has no query type.",
                    Span::new(0, 0),
                ));
            }
            return None;
        };
        errors.extend(names.map(|later| {
            Diagnostic::new("The schema has more than one query type.", later.location)
        }));
        self.object_type(first, errors).map(|_| first.item)
    }
}

/// The types of the fields and of their arguments.
fn types_of_fields(fields: &[WithSpan<FieldDefinition>]) -> impl Iterator<Item = EntityName> + '_ {
    fields
        .iter()
        .flat_map(|field| {
            field
                .item
                .arguments
                .iter()
                .map(|argument| argument.item.type_.reference())
                .chain(std::iter::once(field.item.type_.reference()))
        })
        .map(|type_| innermost_type(type_).item)
}

pub(crate) fn name_of_type(type_: &TypeDefinition) -> WithSpan<EntityName> {
    entity_name(match type_ {
        TypeDefinition::Scalar(scalar) => scalar.name,
        TypeDefinition::Object(object) => object.name,
        TypeDefinition::Interface(interface) => interface.name,
        TypeDefinition::Union(union) => union.name,
        TypeDefinition::Enum(enum_) => enum_.name,
        TypeDefinition::InputObject(input) => input.name,
    })
}

pub(crate) fn entity_name(name: WithSpan<EntityNameWrapper>) -> WithSpan<EntityName> {
    name.map(|EntityNameWrapper(name)| name)
}

/// The type in `annotation` without its lists and exclamation marks.
pub(crate) fn innermost_type(annotation: &WithSpan<TypeAnnotation>) -> WithSpan<EntityName> {
    match annotation.item.reference() {
        TypeAnnotation::Named(named) => named.0.0.with_span(annotation.location),
        TypeAnnotation::List(list) => innermost_type(list.0.reference()),
        TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
            NullableTypeAnnotation::Named(named) => named.0.0.with_span(non_null.0.location),
            NullableTypeAnnotation::List(list) => innermost_type(list.0.reference()),
        },
    }
}
