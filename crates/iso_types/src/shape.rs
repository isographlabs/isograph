use std::collections::BTreeMap;

use prelude::Postfix;

use crate::{IsoType, TypeParameterName, ValueKeyName, VariantName};

/// A built-in entity or a successfully resolved declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity {
    pub type_parameters: Vec<TypeParameterName>,
    pub shape: Shape,
}

impl NamedEntity {
    /// The shape of `self` with its type parameters replaced by
    /// `arguments`.
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Shape {
        assert_eq!(
            arguments.len(),
            self.type_parameters.len(),
            "the type and shape must come from the same entity definition"
        );
        let substitution = self
            .type_parameters
            .iter()
            .copied()
            .zip(arguments.iter().cloned())
            .collect::<BTreeMap<_, _>>();
        let substitute = |type_: &IsoType| type_.substitute(substitution.reference());
        match self.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Struct(Payload::Wrapper(payload)) => {
                Shape::Struct(Payload::Wrapper(substitute(payload)))
            }
            Shape::Struct(Payload::Record(keys)) => Shape::Struct(Payload::Record(
                keys.iter()
                    .map(|(key, type_)| (key.dereference(), substitute(type_)))
                    .collect(),
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(variant, payload)| {
                        (variant.dereference(), payload.as_ref().map(substitute))
                    })
                    .collect(),
            ),
        }
    }
}

/// The types in a shape may be the entity's type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `entity Clock`, and `String`, `Number`, `Boolean` and `Array`. The
    /// host gives the self type of a declared opaque entity.
    Opaque,
    /// `struct Cursor(String)` or `struct Range { from: Number, to: Number }`
    Struct(Payload),
    /// Each variant, by name, and the type of its payload when it has one.
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key, by name.
    Record(BTreeMap<ValueKeyName, IsoType>),
}

#[cfg(test)]
mod tests {
    use super::{NamedEntity, Payload, Shape};
    use crate::test_types::{array, number, parameter, type_parameter};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use std::collections::BTreeMap;

    #[test]
    fn applied_shape_replaces_the_type_parameter_in_a_wrapper() {
        let wrapper = NamedEntity {
            type_parameters: type_parameter("T").wrap_vec(),
            shape: Shape::Struct(Payload::Wrapper(parameter("T"))),
        };
        assert_eq!(
            wrapper.applied_shape([number()].as_slice()),
            Shape::Struct(Payload::Wrapper(number()))
        );
    }

    #[test]
    fn applied_shape_substitutes_inside_record_members() {
        let items = "items".intern().to();
        let page = NamedEntity {
            type_parameters: type_parameter("T").wrap_vec(),
            shape: Shape::Struct(Payload::Record(BTreeMap::from([(
                items,
                array(parameter("T")),
            )]))),
        };
        assert_eq!(
            page.applied_shape([number()].as_slice()),
            Shape::Struct(Payload::Record(BTreeMap::from([(items, array(number()))])))
        );
    }
}
