use std::collections::BTreeMap;

use indexmap::set::Slice;

use crate::{IsoType, TypeParameterName, ValueKeyName, VariantName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity {
    pub type_parameters: Box<Slice<TypeParameterName>>,
    pub shape: Shape,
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
