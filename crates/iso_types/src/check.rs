use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};

use crate::iso_type::TypeKind;
use crate::{
    Declarations, EntityName, IsoType, Payload, RecordKey, Shape, TypeError, TypeParameterName,
    TypeProblem, VariableName, VariantName, WrittenType, WrittenValueType,
};

/// A value as an iso literal writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Variable(VariableName),
    String(StringLiteral),
    Integer(IntegerLiteral),
    Float(FloatLiteral),
    Boolean(BooleanLiteral),
    /// `Array<Number>[1, 2]` or `[1, 2]`
    List(ListValue),
    /// `Cursor("abc")`, `Box<Number>(1)` or `Range { from: 1, to: 2 }`
    Entity(EntityValue),
    /// `Size.Compact` or `Option<Number>.Some(1)`
    Variant(VariantValue),
}

/// The characters between the quotes of a string, as written, with each
/// escape sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringLiteral(pub String);

/// A number without a fraction and without an exponent, as written with its
/// sign: `5`, `-0`, `9007199254740992`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerLiteral(pub String);

/// A number with a fraction, an exponent or both, as written with its sign:
/// `1.5`, `-0.25`, `1e10`, `-2E+4`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLiteral(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListValue {
    /// `Array<Number>` in `Array<Number>[1, 2]` and `Array` in `Array[1, 2]`.
    /// `None` for `[1, 2]`.
    pub type_: Option<WrittenValueType>,
    pub items: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityValue {
    pub entity: WrittenValueType,
    pub payload: ConstructorPayload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantValue {
    pub variant: QualifiedVariant,
    /// `None` for `Size.Compact`.
    pub payload: Option<Box<Value>>,
}

/// `Size.Compact`, `Option<Number>.Some` or `Option.Some`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorPayload {
    /// `(value)`
    Wrapped(Box<Value>),
    /// `{ key: value }`, in source order.
    Record(Vec<ValueEntry>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueEntry {
    pub key: RecordKey,
    pub value: Value,
}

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

impl<'a> ValueCheck<'a> {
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

    /// The type of a list or a constructed value that writes `written`, when
    /// it is `expected`. A value that leaves its type arguments out has the
    /// expected type's arguments when its name is the expected type's name.
    fn written_type(&mut self, written: &WrittenValueType, expected: &IsoType) -> Option<IsoType> {
        let Some(arguments) = written.arguments.reference() else {
            return self.name_of(written.name.reference(), expected);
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
                let path = self.path.clone();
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

    /// `expected`, when `name` is its name, or the error of a value whose
    /// type is named `name` and whose type arguments are left out.
    fn name_of(&mut self, name: &EntityName, expected: &IsoType) -> Option<IsoType> {
        if name.0 == type_name(expected) {
            return expected.clone().wrap_some();
        }
        let in_scope = self
            .scope
            .type_parameters
            .contains(TypeParameterName(name.0.clone()).reference());
        let problem = if in_scope || self.declarations.names_a_type(name) {
            ValueProblem::NameMismatch(NameMismatch {
                found: name.clone(),
                expected: expected.clone(),
            })
        } else {
            ValueProblem::Type(TypeError {
                path: Vec::new(),
                problem: TypeProblem::UnknownName(name.clone()),
            })
        };
        self.error(problem);
        None
    }

    /// The entity that `type_` names with the substitution of its type
    /// arguments, or the error of a constructed value of `type_`, which
    /// writes `written`.
    fn entity_shape(
        &mut self,
        written: &WrittenValueType,
        type_: &IsoType,
    ) -> Option<(&'a Shape, BTreeMap<TypeParameterName, IsoType>)> {
        let declarations = self.declarations;
        match type_.kind() {
            TypeKind::Entity(entity) => match declarations.entity(entity.name.reference()) {
                Some(declared) => (
                    declared.shape.reference(),
                    declared
                        .type_parameters
                        .iter()
                        .cloned()
                        .zip(entity.arguments.iter().cloned())
                        .collect(),
                )
                    .wrap_some(),
                None => {
                    self.error(ValueProblem::Type(TypeError {
                        path: Vec::new(),
                        problem: TypeProblem::UnknownName(entity.name.clone()),
                    }));
                    None
                }
            },
            TypeKind::Array(_) => {
                self.error(ValueProblem::ConstructorShape(
                    ConstructorShapeMismatch::List(written.clone()),
                ));
                None
            }
            TypeKind::String | TypeKind::Number | TypeKind::Boolean | TypeKind::Parameter(_) => {
                self.error(ValueProblem::ConstructorShape(
                    ConstructorShapeMismatch::Unconstructed(written.clone()),
                ));
                None
            }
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
            if let Some((shape, _)) = self.entity_shape(written, type_.reference()) {
                self.error(ValueProblem::ConstructorShape(shape_mismatch(
                    written, shape,
                )));
            }
            return;
        };
        for (index, item) in list.items.iter().enumerate() {
            self.at(ValueStep::Item(index), item, item_type);
        }
    }

    fn entity(&mut self, value: &EntityValue, expected: &IsoType) {
        let Some(type_) = self.written_type(value.entity.reference(), expected) else {
            return;
        };
        let Some((shape, substitution)) =
            self.entity_shape(value.entity.reference(), type_.reference())
        else {
            return;
        };
        match (shape, value.payload.reference()) {
            (
                Shape::Payload(Payload::Wrapper(payload_type)),
                ConstructorPayload::Wrapped(payload),
            ) => {
                let payload_type = payload_type.substitute(substitution.reference());
                self.at(ValueStep::Payload, payload, payload_type.reference());
            }
            (Shape::Payload(Payload::Record(keys)), ConstructorPayload::Record(entries)) => {
                self.record(entries.as_slice(), keys, substitution.reference());
            }
            (shape, _) => {
                let mismatch = shape_mismatch(value.entity.reference(), shape);
                self.error(ValueProblem::ConstructorShape(mismatch));
            }
        }
    }

    fn record(
        &mut self,
        entries: &[ValueEntry],
        keys: &IndexMap<RecordKey, IsoType>,
        substitution: &BTreeMap<TypeParameterName, IsoType>,
    ) {
        let mut written = BTreeSet::new();
        for entry in entries {
            if let Err(DuplicateKey(key)) =
                insert_into_set_if_unique(&mut written, entry.key.reference())
            {
                self.error(ValueProblem::DuplicateKey(key.clone()));
                continue;
            }
            match keys.get(entry.key.reference()) {
                Some(key_type) => self.at(
                    ValueStep::Key(entry.key.clone()),
                    entry.value.reference(),
                    key_type.substitute(substitution).reference(),
                ),
                None => self.error(ValueProblem::UnknownKey(entry.key.clone())),
            }
        }
        for key in keys.keys().filter(|key| !written.contains(key)) {
            self.error(ValueProblem::MissingKey(key.clone()));
        }
    }

    fn variant(&mut self, value: &VariantValue, expected: &IsoType) {
        let written = value.variant.entity.reference();
        let Some(type_) = self.written_type(written, expected) else {
            return;
        };
        let Some((shape, substitution)) = self.entity_shape(written, type_.reference()) else {
            return;
        };
        let variants = match shape {
            Shape::Enum(variants) => variants,
            Shape::Opaque => {
                return self.error(ValueProblem::ConstructorShape(
                    ConstructorShapeMismatch::Opaque(written.clone()),
                ));
            }
            Shape::Payload(_) => {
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
                let payload_type = payload_type.substitute(substitution.reference());
                self.at(ValueStep::Payload, payload, payload_type.reference());
            }
        }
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

/// The name of `type_` without its type arguments: `Option` for
/// `Option<Number>`, `T` for the type parameter `T`.
fn type_name(type_: &IsoType) -> &str {
    match type_.kind() {
        TypeKind::String => "String",
        TypeKind::Number => "Number",
        TypeKind::Boolean => "Boolean",
        TypeKind::Array(_) => "Array",
        TypeKind::Entity(entity) => entity.name.0.as_str(),
        TypeKind::Parameter(parameter) => parameter.0.as_str(),
    }
}

/// The problem of an integer literal against `Number`: an integer that
/// differs from the nearest `Number`.
fn integer_problem(literal: &IntegerLiteral) -> Option<ValueProblem> {
    let number = literal.0.parse::<f64>().unwrap_or(f64::NAN);
    (format!("{:.0}", number.abs()) != literal.0.trim_start_matches('-'))
        .to_option()
        .map(|()| ValueProblem::InexactInteger)
}

/// The problem of a float literal against `Number`: a literal that rounds
/// to no finite `Number`.
fn float_problem(literal: &FloatLiteral) -> Option<ValueProblem> {
    let number = literal.0.parse::<f64>().unwrap_or(f64::NAN);
    (!number.is_finite())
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
