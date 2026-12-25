use std::collections::BTreeMap;

use indexmap::set::Slice;
use prelude::Postfix;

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

impl<S> NamedEntity<S> {
    /// `None` when the number of `arguments` is wrong.
    fn bindings(&self, arguments: &[IsoType]) -> Option<BTreeMap<TypeParameterName, IsoType>> {
        if arguments.len() != self.type_parameters.len() {
            return None;
        }
        self.type_parameters
            .iter()
            .copied()
            .zip(arguments.iter().cloned())
            .collect::<BTreeMap<_, _>>()
            .wrap_some()
    }

    pub fn applied_type(&self, ty: &IsoType, arguments: &[IsoType]) -> Option<IsoType> {
        ty.substitute(self.bindings(arguments)?.reference())
    }
}

impl NamedEntity {
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Option<Shape> {
        let bindings = self.bindings(arguments)?;
        let substitute = |ty: &IsoType| ty.substitute(bindings.reference());
        match self.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Struct(Payload::Wrapper(ty)) => Shape::Struct(Payload::Wrapper(substitute(ty)?)),
            Shape::Struct(Payload::Record(keys)) => Shape::Struct(Payload::Record(
                keys.iter()
                    .map(|(key, ty)| (key.dereference(), substitute(ty)?).wrap_some())
                    .collect::<Option<_>>()?,
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(name, ty)| (name.dereference(), substitute(ty)?).wrap_some())
                    .collect::<Option<_>>()?,
            ),
        }
        .wrap_some()
    }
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
            type_parameters: indexmap::IndexSet::from([type_parameter("T")]).into_boxed_slice(),
            shape: Shape::Struct(Payload::Wrapper(parameter("T"))),
        };
        assert_eq!(
            wrapper.applied_shape([number()].as_slice()),
            Shape::Struct(Payload::Wrapper(number())).wrap_some()
        );
    }

    #[test]
    fn applied_shape_substitutes_inside_record_members() {
        let items = "items".intern().to();
        let page = NamedEntity {
            type_parameters: indexmap::IndexSet::from([type_parameter("T")]).into_boxed_slice(),
            shape: Shape::Struct(Payload::Record(BTreeMap::from([(
                items,
                array(parameter("T")),
            )]))),
        };
        assert_eq!(
            page.applied_shape([number()].as_slice()),
            Shape::Struct(Payload::Record(BTreeMap::from([(items, array(number()))]))).wrap_some()
        );
    }
}
