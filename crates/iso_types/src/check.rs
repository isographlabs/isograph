use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use prelude::{Postfix, insert_into_set_if_unique};

use crate::declarations::{Head, head};
use crate::iso_type::TypeKind;
use crate::{
    ConstructorPayload, Declarations, EntityName, EntityType, EntityValue, FloatLiteral,
    IntegerLiteral, IsoType, ListValue, Payload, QualifiedVariant, RecordKey, Shape, TypeError,
    TypeParameterName, TypeProblem, Value, ValueEntry, VariableName, VariantValue, WrittenType,
    WrittenValueType,
};

/// The entity or the variant that a constructed value names.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum Constructor {
    #[display("{_0}")]
    Entity(WrittenValueType),
    #[display("{_0}")]
    Variant(QualifiedVariant),
}

/// The type parameters and the variables that the values and the types in
/// a field's selection set can name: the field's type parameters, and its
/// parameters with their types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}

impl Declarations {
    /// An error for each part of `value` that does not fit `expected`.
    pub fn check_value(&self, scope: &Scope, value: &Value, expected: &IsoType) -> Vec<ValueError> {
        let mut check = ValueCheck {
            declarations: self,
            scope,
            path: Vec::new(),
            errors: Vec::new(),
        };
        check.value(value, expected);
        check.errors
    }
}

/// The errors of a value so far, and the path from the checked value to
/// the part being checked.
struct ValueCheck<'a> {
    declarations: &'a Declarations,
    scope: &'a Scope,
    path: Vec<ValueStep>,
    errors: Vec<ValueError>,
}

impl ValueCheck<'_> {
    fn value(&mut self, value: &Value, expected: &IsoType) {
        match value {
            Value::Variable(name) => match self.scope.variables.get(name) {
                None => self.error(ValueProblem::UnknownVariable(name.clone())),
                Some(variable_type) if variable_type == expected => {}
                Some(variable_type) => {
                    self.error(ValueProblem::VariableMismatch(VariableMismatch {
                        variable_type: variable_type.clone(),
                        expected: expected.clone(),
                    }))
                }
            },
            Value::String(_) => self.literal(TypeKind::String, expected, None),
            Value::Boolean(_) => self.literal(TypeKind::Boolean, expected, None),
            Value::Integer(literal) => {
                self.literal(TypeKind::Number, expected, integer_problem(literal))
            }
            Value::Float(literal) => {
                self.literal(TypeKind::Number, expected, float_problem(literal))
            }
            Value::List(list) => self.list(list, expected),
            Value::Entity(entity) => self.entity(entity, expected),
            Value::Variant(variant) => self.variant(variant, expected),
        }
    }

    fn error(&mut self, problem: ValueProblem) {
        self.errors.push(ValueError {
            path: self.path.clone(),
            problem,
        });
    }

    fn at(&mut self, step: ValueStep, value: &Value, expected: &IsoType) {
        self.path.push(step);
        self.value(value, expected);
        self.path.pop();
    }

    /// Checks a literal of type `found`, which has `problem` when it fits.
    fn literal(&mut self, found: TypeKind, expected: &IsoType, problem: Option<ValueProblem>) {
        let found = IsoType(found);
        if found != *expected {
            self.error(ValueProblem::LiteralMismatch(LiteralMismatch {
                found,
                expected: expected.clone(),
            }));
        } else if let Some(problem) = problem {
            self.error(problem);
        }
    }

    fn list(&mut self, list: &ListValue, expected: &IsoType) {
        let Some(written) = list.type_.reference() else {
            return self.error(ValueProblem::ListWithoutType);
        };
        let Some(type_) = self.written_type(written, expected) else {
            return;
        };
        let TypeKind::Array(item_type) = type_.kind() else {
            if let Some(shape) = self.constructed_shape(written, type_.reference()) {
                self.error(ValueProblem::ConstructorShape(shape_mismatch(
                    written,
                    shape.reference(),
                )));
            }
            return;
        };
        list.items
            .iter()
            .enumerate()
            .for_each(|(index, item)| self.at(ValueStep::Item(index), item, item_type));
    }

    fn entity(&mut self, value: &EntityValue, expected: &IsoType) {
        let Some(type_) = self.written_type(value.entity.reference(), expected) else {
            return;
        };
        let Some(shape) = self.constructed_shape(value.entity.reference(), type_.reference())
        else {
            return;
        };
        match (shape, value.payload.reference()) {
            (
                Shape::Payload(Payload::Wrapper(payload_type)),
                ConstructorPayload::Wrapped(payload),
            ) => self.at(ValueStep::Payload, payload, payload_type.reference()),
            (Shape::Payload(Payload::Record(keys)), ConstructorPayload::Record(entries)) => {
                self.record(entries.as_slice(), keys.reference())
            }
            (shape, _) => {
                let mismatch = shape_mismatch(value.entity.reference(), shape.reference());
                self.error(ValueProblem::ConstructorShape(mismatch));
            }
        }
    }

    fn record(&mut self, entries: &[ValueEntry], keys: &IndexMap<RecordKey, IsoType>) {
        let mut written = BTreeSet::new();
        for entry in entries {
            if insert_into_set_if_unique(&mut written, entry.key.reference()).is_err() {
                self.error(ValueProblem::DuplicateKey(entry.key.clone()));
                continue;
            }
            match keys.get(entry.key.reference()) {
                Some(key_type) => self.at(
                    ValueStep::Key(entry.key.clone()),
                    entry.value.reference(),
                    key_type,
                ),
                None => self.error(ValueProblem::UnknownKey(entry.key.clone())),
            }
        }
        let path = self.path.reference();
        self.errors
            .extend(
                keys.keys()
                    .filter(|key| !written.contains(key))
                    .map(|key| ValueError {
                        path: path.clone(),
                        problem: ValueProblem::MissingKey(key.clone()),
                    }),
            );
    }

    fn variant(&mut self, value: &VariantValue, expected: &IsoType) {
        let written = value.variant.entity.reference();
        let Some(type_) = self.written_type(written, expected) else {
            return;
        };
        let TypeKind::Entity(entity) = type_.kind() else {
            return self.error(ValueProblem::UnknownVariant(value.variant.clone()));
        };
        let variants = match self.entity_shape(entity) {
            None => return,
            Some(Shape::Enum(variants)) => variants,
            Some(Shape::Opaque) => {
                return self.error(ValueProblem::ConstructorShape(
                    ConstructorShapeMismatch::Opaque(written.clone()),
                ));
            }
            Some(Shape::Payload(_)) => {
                return self.error(ValueProblem::UnknownVariant(value.variant.clone()));
            }
        };
        match (
            variants.get(value.variant.variant.reference()),
            value.payload.reference(),
        ) {
            (None, _) => self.error(ValueProblem::UnknownVariant(value.variant.clone())),
            (Some(None), None) => {}
            (Some(None), Some(_)) => self.error(ValueProblem::ConstructorShape(
                ConstructorShapeMismatch::Unit(value.variant.clone()),
            )),
            (Some(Some(_)), None) => self.error(ValueProblem::ConstructorShape(
                ConstructorShapeMismatch::Wrapper(Constructor::Variant(value.variant.clone())),
            )),
            (Some(Some(payload_type)), Some(payload)) => {
                self.at(ValueStep::Payload, payload, payload_type)
            }
        }
    }

    /// The type of a list or a constructed value that writes `written`, when
    /// it is `expected`. A value that leaves its type arguments out has the
    /// expected type's arguments when its name is the expected type's name.
    /// Otherwise records the error and returns `None`.
    fn written_type(&mut self, written: &WrittenValueType, expected: &IsoType) -> Option<IsoType> {
        let Some(arguments) = written.arguments.reference() else {
            return self.named_type(written.name.reference(), expected);
        };
        let written = WrittenType {
            name: written.name.clone(),
            arguments: arguments.iter().cloned().collect(),
        };
        match self
            .declarations
            .resolve_type(self.scope, written.reference())
        {
            Err(errors) => {
                let path = self.path.reference();
                self.errors
                    .extend(errors.into_iter().map(|error| ValueError {
                        path: path.clone(),
                        problem: ValueProblem::Type(error),
                    }));
                None
            }
            Ok(found) if found == *expected => found.wrap_some(),
            Ok(found) => {
                self.error(ValueProblem::LiteralMismatch(LiteralMismatch {
                    found,
                    expected: expected.clone(),
                }));
                None
            }
        }
    }

    /// The type of a value that writes the name `name` without type
    /// arguments: `expected`, when `name` names it. Otherwise records the
    /// error and returns `None`.
    fn named_type(&mut self, name: &EntityName, expected: &IsoType) -> Option<IsoType> {
        let lookup = self.declarations.lookup();
        let problem = match head(
            lookup.reference(),
            self.scope.type_parameters.reference(),
            name,
        ) {
            Ok(head) if is_head_of(head, name, expected) => return expected.clone().wrap_some(),
            Ok(_) => ValueProblem::NameMismatch(NameMismatch {
                found: name.clone(),
                expected: expected.clone(),
            }),
            Err(problem) => ValueProblem::Type(TypeError {
                path: Vec::new(),
                problem,
            }),
        };
        self.error(problem);
        None
    }

    /// The shape of the entity that `type_` names, with its type arguments
    /// substituted. Otherwise records the error of a constructed value of
    /// `type_`, which writes `written`, and returns `None`.
    fn constructed_shape(&mut self, written: &WrittenValueType, type_: &IsoType) -> Option<Shape> {
        let mismatch = match type_.kind() {
            TypeKind::Entity(entity) => return self.entity_shape(entity),
            TypeKind::Array(_) => ConstructorShapeMismatch::List(written.clone()),
            TypeKind::String | TypeKind::Number | TypeKind::Boolean | TypeKind::Parameter(_) => {
                ConstructorShapeMismatch::Unconstructed(written.clone())
            }
        };
        self.error(ValueProblem::ConstructorShape(mismatch));
        None
    }

    /// The shape of `entity` with its type arguments substituted. Otherwise
    /// records that no entity of `self.declarations` has its name and
    /// returns `None`.
    fn entity_shape(&mut self, entity: &EntityType) -> Option<Shape> {
        let shape = self.declarations.applied_shape(entity);
        if shape.is_none() {
            self.error(ValueProblem::Type(TypeError {
                path: Vec::new(),
                problem: TypeProblem::UnknownName(entity.name.clone()),
            }));
        }
        shape
    }
}

/// Whether `type_` is the type that `head`, the head of `name`, gives.
fn is_head_of(head: Head, name: &EntityName, type_: &IsoType) -> bool {
    match (head, type_.kind()) {
        (Head::String, TypeKind::String)
        | (Head::Boolean, TypeKind::Boolean)
        | (Head::Number, TypeKind::Number)
        | (Head::Array, TypeKind::Array(_)) => true,
        (Head::Entity(_), TypeKind::Entity(entity)) => entity.name == *name,
        (Head::Parameter, TypeKind::Parameter(parameter)) => parameter.0 == name.0,
        _ => false,
    }
}

/// The error of a constructed value that writes `written` and whose
/// payload is not the form that `shape` takes.
fn shape_mismatch(written: &WrittenValueType, shape: &Shape) -> ConstructorShapeMismatch {
    match shape {
        Shape::Opaque => ConstructorShapeMismatch::Opaque(written.clone()),
        Shape::Payload(Payload::Wrapper(_)) => {
            ConstructorShapeMismatch::Wrapper(Constructor::Entity(written.clone()))
        }
        Shape::Payload(Payload::Record(_)) => ConstructorShapeMismatch::Record(written.clone()),
        Shape::Enum(_) => ConstructorShapeMismatch::Enum(written.clone()),
    }
}

/// The problem of an integer literal against `Number`: an integer that
/// differs from the nearest `Number`.
fn integer_problem(literal: &IntegerLiteral) -> Option<ValueProblem> {
    (format!("{:.0}", literal.value().abs()) != literal.text().trim_start_matches('-'))
        .to_option()
        .map(|()| ValueProblem::InexactInteger)
}

/// The problem of a float literal against `Number`: a literal that rounds
/// to no finite `Number`.
fn float_problem(literal: &FloatLiteral) -> Option<ValueProblem> {
    (!literal.value().is_finite())
        .to_option()
        .map(|()| ValueProblem::NotFinite)
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct ValueError {
    /// The steps from the checked value to the value that has the error.
    pub path: Vec<ValueStep>,
    pub problem: ValueProblem,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueStep {
    Item(usize),
    Key(RecordKey),
    /// The payload of a wrapper or of a wrapper variant.
    Payload,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueProblem {
    #[error("{0}")]
    LiteralMismatch(LiteralMismatch),
    #[error("{0}")]
    NameMismatch(NameMismatch),
    #[error("{0}")]
    VariableMismatch(VariableMismatch),
    #[error("No variable `{0}` is in scope.")]
    UnknownVariable(VariableName),
    #[error("`{}` declares no variant `{}`.", .0.entity, .0.variant)]
    UnknownVariant(QualifiedVariant),
    #[error("{0}")]
    ConstructorShape(ConstructorShapeMismatch),
    #[error("This record does not write the key `{0}`.")]
    MissingKey(RecordKey),
    #[error("The constructor of this record declares no key `{0}`.")]
    UnknownKey(RecordKey),
    #[error("This record writes the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
    /// The type that a list or a constructed value writes does not resolve.
    #[error("{0}")]
    Type(TypeError),
    #[error("A list is written after its type's name, as in `Array[1, 2]`.")]
    ListWithoutType,
    #[error("This integer has no exact value as a `Number`.")]
    InexactInteger,
    #[error("This number has no finite value as a `Number`.")]
    NotFinite,
}

/// A literal, a list or a constructed value whose type is not the expected
/// type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    pub found: IsoType,
    pub expected: IsoType,
}

/// A list or a constructed value that leaves its type arguments out, and
/// whose type's name is not the expected type's.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A variable of type `{variable_type}` does not fit `{expected}`.")]
pub struct VariableMismatch {
    pub variable_type: IsoType,
    pub expected: IsoType,
}

/// A constructed value whose payload does not have the form that its
/// constructor takes.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}`.")]
    Unit(QualifiedVariant),
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(Constructor),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(WrittenValueType),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(WrittenValueType),
    #[error("`{0}` is a list, so its value is written `{0}[<items>]`.")]
    List(WrittenValueType),
    #[error(
        "`{0}` is declared without a shape, so no literal is a value of it. Pass a variable of type `{0}`."
    )]
    Opaque(WrittenValueType),
    #[error("No constructed value is a `{0}`.")]
    Unconstructed(WrittenValueType),
}
