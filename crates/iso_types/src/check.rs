use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Declarations, EntityName, IsoType, RecordKey, TypeError, TypeParameterName, VariableName,
    VariantName, WrittenValueType,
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
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn check_value(&self, scope: &Scope, value: &Value, expected: &IsoType) -> Vec<ValueError> {
        unimplemented!()
    }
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
    #[error("This number is beyond the finite values of a `Number`.")]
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
