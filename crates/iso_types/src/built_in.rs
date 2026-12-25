use std::collections::BTreeMap;
use std::sync::LazyLock;

use indexmap::IndexSet;
use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{
    DescriptionValue, EntityName, IsoType, NamedEntity, Shape, TypeParameterName, unit_type,
};

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuiltIn {
    pub name: EntityName,
    pub description: DescriptionValue,
    pub entity: NamedEntity,
}

pub(crate) static ROOT: LazyLock<EntityName> = LazyLock::new(|| "Root".intern().to());

pub(crate) static UNIT: LazyLock<EntityName> = LazyLock::new(|| "Unit".intern().to());

pub static BUILT_INS: LazyLock<[BuiltIn; 9]> = LazyLock::new(|| {
    let t = "T".intern().to::<TypeParameterName>();
    let e = "E".intern().to::<TypeParameterName>();
    let define = |name: &str, description: &str, type_parameters: IndexSet<_>, shape| BuiltIn {
        name: name.intern().to(),
        description: description.intern().to(),
        entity: NamedEntity {
            type_parameters: type_parameters.into_boxed_slice(),
            shape,
        },
    };
    [
        define(
            "String",
            "The built-in type of text.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            "Number",
            "The built-in number type, an IEEE double.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            "Boolean",
            "The built-in type of `true` and `false`.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            "Array",
            "The built-in list of items of type `T`.",
            IndexSet::from([t]),
            Shape::Opaque,
        ),
        define(
            "Option",
            "The built-in enum of `Some(T)` and `None`.",
            IndexSet::from([t]),
            Shape::Enum(BTreeMap::from([
                ("Some".intern().to(), IsoType::Parameter(t)),
                ("None".intern().to(), unit_type()),
            ])),
        ),
        define(
            "Result",
            "The built-in enum of `Ok(T)` and `Err(E)`.",
            IndexSet::from([t, e]),
            Shape::Enum(BTreeMap::from([
                ("Ok".intern().to(), IsoType::Parameter(t)),
                ("Err".intern().to(), IsoType::Parameter(e)),
            ])),
        ),
        define(
            "Never",
            "The built-in enum without variants, which has no values.",
            IndexSet::new(),
            Shape::Enum(BTreeMap::new()),
        ),
        define(
            UNIT.lookup(),
            "The built-in type with one value, the payload of a variant that declares none.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            ROOT.lookup(),
            "The built-in entity where an application starts. Each `fn` literal loads a field of `Root`.",
            IndexSet::new(),
            Shape::Opaque,
        ),
    ]
});

pub fn built_in(name: EntityName) -> Option<&'static BuiltIn> {
    BUILT_INS.iter().find(|entry| entry.name == name)
}

/// The payload that the definition of a built-in variant writes. `Some(T)`
/// writes one, and `None` writes none.
pub fn written_payload(payload: &IsoType) -> Option<&IsoType> {
    payload.wrap_some().filter(|ty| **ty != unit_type())
}

#[cfg(test)]
mod tests {
    use super::{BuiltIn, built_in};
    use crate::test_types::{entity_name, number, string, type_parameter};
    use crate::{NamedEntity, Shape, unit_type};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use std::collections::BTreeMap;

    fn entry(name: &str) -> &'static BuiltIn {
        built_in(entity_name(name)).expect("the fixture names a built-in entity")
    }

    #[test]
    fn primitive_types_and_arrays_are_opaque() {
        let names = ["String", "Number", "Boolean", "Array"];
        assert_eq!(
            names.map(|name| entry(name).entity.type_parameters.len()),
            [0, 0, 0, 1]
        );
        assert_eq!(
            names.map(|name| entry(name).entity.shape.clone()),
            [const { Shape::Opaque }; 4]
        );
        assert_eq!(
            entry("Array").entity.type_parameters.as_ref(),
            [type_parameter("T")].as_slice()
        );
    }

    #[test]
    fn root_and_unit_are_opaque_and_take_no_type_arguments() {
        for name in ["Root", "Unit"] {
            assert_eq!(
                entry(name).entity,
                NamedEntity {
                    type_parameters: Box::default(),
                    shape: Shape::Opaque
                }
            );
        }
    }

    #[test]
    fn result_applies_its_arguments_in_declaration_order() {
        assert_eq!(
            entry("Result")
                .entity
                .applied_shape([string(), number()].as_slice()),
            Shape::Enum(BTreeMap::from([
                ("Ok".intern().to(), string()),
                ("Err".intern().to(), number()),
            ]))
            .wrap_some()
        );
    }

    #[test]
    fn the_payload_of_none_is_unit() {
        assert_eq!(
            entry("Option").entity.applied_shape([number()].as_slice()),
            Shape::Enum(BTreeMap::from([
                ("None".intern().to(), unit_type()),
                ("Some".intern().to(), number()),
            ]))
            .wrap_some()
        );
    }

    #[test]
    fn never_has_no_variants() {
        assert_eq!(
            entry("Never").entity,
            NamedEntity {
                type_parameters: Box::default(),
                shape: Shape::Enum(BTreeMap::new())
            }
        );
    }
}
