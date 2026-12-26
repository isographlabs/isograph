use iso_types::{EntityName, OpaqueBuiltIn};

use crate::module::Expression;

/// A type that TypeScript already has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeType {
    String,
    Number,
    Boolean,
    /// `ReadonlyArray<T>`
    Array,
    Null,
}

/// The value of `Root`, whose type is `NativeType::Null`.
pub(crate) const ROOT_VALUE: Expression = Expression::Null;

/// `None` when `types.ts` has a generated type for the entity.
pub(crate) fn native_type(name: EntityName) -> Option<NativeType> {
    OpaqueBuiltIn::of_entity(name).map(|entity| match entity {
        OpaqueBuiltIn::String => NativeType::String,
        OpaqueBuiltIn::Number => NativeType::Number,
        OpaqueBuiltIn::Boolean => NativeType::Boolean,
        OpaqueBuiltIn::Array => NativeType::Array,
        OpaqueBuiltIn::Root | OpaqueBuiltIn::Unit => NativeType::Null,
    })
}
