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
    Enum(BTreeMap<VariantName, Option<IsoType>>),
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
    fn substitution<'a>(
        &'a self,
        arguments: &'a [IsoType],
    ) -> Option<impl Fn(&IsoType) -> IsoType + 'a> {
        if arguments.len() != self.type_parameters.len() {
            return None;
        }
        let substitute = move |ty: &IsoType| {
            ty.substitute_with(&|name| {
                self.type_parameters
                    .iter()
                    .position(|p| p == name)
                    .and_then(|i| arguments.get(i))
            })
        };
        substitute.wrap_some()
    }

    pub fn applied_type(&self, ty: &IsoType, arguments: &[IsoType]) -> Option<IsoType> {
        self.substitution(arguments)?(ty).wrap_some()
    }
}

impl NamedEntity {
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Option<Shape> {
        let substitute = self.substitution(arguments)?;
        match self.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Struct(Payload::Wrapper(ty)) => Shape::Struct(Payload::Wrapper(substitute(ty))),
            Shape::Struct(Payload::Record(keys)) => Shape::Struct(Payload::Record(
                keys.iter()
                    .map(|(key, ty)| (key.dereference(), substitute(ty)))
                    .collect(),
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(name, ty)| (name.dereference(), ty.as_ref().map(substitute.reference())))
                    .collect(),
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
