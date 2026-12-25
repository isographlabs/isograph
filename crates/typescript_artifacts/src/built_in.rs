use intern::Lookup;
use iso_types::EntityName;
use prelude::Postfix;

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
    match name.lookup() {
        "String" => NativeType::String.wrap_some(),
        "Number" => NativeType::Number.wrap_some(),
        "Boolean" => NativeType::Boolean.wrap_some(),
        "Array" => NativeType::Array.wrap_some(),
        "Root" | "Unit" => NativeType::Null.wrap_some(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use iso_types::{BUILT_INS, Shape};

    use super::native_type;

    #[test]
    fn every_opaque_built_in_entity_has_a_native_type() {
        assert!(
            BUILT_INS
                .iter()
                .filter(|entry| entry.entity.shape == Shape::Opaque)
                .all(|entry| native_type(entry.name).is_some())
        );
    }
}
