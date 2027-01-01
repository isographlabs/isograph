use iso_types::{EntityName, OpaqueBuiltIn};

use crate::module::Expression;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeType {
    String,
    Number,
    Boolean,
    Array,
    Cell,
    InfalliblePromise,
    Null,
}

pub(crate) const ROOT_VALUE: Expression = Expression::Null;

pub(crate) fn native_type(name: EntityName) -> Option<NativeType> {
    OpaqueBuiltIn::of_entity(name).map(|entity| match entity {
        OpaqueBuiltIn::String => NativeType::String,
        OpaqueBuiltIn::Number => NativeType::Number,
        OpaqueBuiltIn::Boolean => NativeType::Boolean,
        OpaqueBuiltIn::Array => NativeType::Array,
        OpaqueBuiltIn::Cell => NativeType::Cell,
        OpaqueBuiltIn::InfalliblePromise => NativeType::InfalliblePromise,
        OpaqueBuiltIn::Root | OpaqueBuiltIn::Unit => NativeType::Null,
    })
}
