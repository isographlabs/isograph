use std::collections::BTreeMap;

use indexmap::set::Slice;

use crate::{IsoType, TypeParameterName, ValueKeyName, VariantName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity<S = Shape> {
    pub type_parameters: Box<Slice<TypeParameterName>>,
    pub shape: S,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Opaque,
    Struct(Payload),
    Enum(BTreeMap<VariantName, IsoType>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    Record(BTreeMap<ValueKeyName, IsoType>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Key(ValueKeyName),
    Variant(VariantName),
}
