use prelude::Postfix;

use crate::{RecordKey, VariableName, VariantName, WrittenValueType};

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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StringLiteral(pub String);

/// A number without a fraction and without an exponent, as written with its
/// sign, `5`, `-0` or `9007199254740992`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl IntegerLiteral {
    /// `None` when `text` is not an optional `-` and digits without a
    /// leading zero.
    pub fn new(text: String) -> Option<IntegerLiteral> {
        let digits = text.strip_prefix('-').unwrap_or(text.as_str());
        let is_integer = !digits.is_empty()
            && digits.bytes().all(|byte| byte.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'));
        if !is_integer {
            return None;
        }
        let value = text.parse::<f64>().ok()?.to_bits();
        IntegerLiteral { text, value }.wrap_some()
    }

    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    pub fn value(&self) -> f64 {
        f64::from_bits(self.value)
    }
}

/// A number with a fraction, an exponent or both, as written with its sign,
/// `1.5`, `-0.25`, `1e10` or `-2E+4`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl FloatLiteral {
    /// `None` when `text` has a character other than a digit, `.`, `e`,
    /// `E`, `+` and `-`, or is not a number.
    pub fn new(text: String) -> Option<FloatLiteral> {
        if !text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || b".eE+-".contains(&byte))
        {
            return None;
        }
        let value = text.parse::<f64>().ok()?.to_bits();
        FloatLiteral { text, value }.wrap_some()
    }

    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    pub fn value(&self) -> f64 {
        f64::from_bits(self.value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
