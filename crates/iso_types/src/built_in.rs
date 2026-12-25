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

pub static ARRAY: LazyLock<EntityName> = LazyLock::new(|| "Array".intern().to());
pub static ROOT: LazyLock<EntityName> = LazyLock::new(|| "Root".intern().to());

pub static UNIT: LazyLock<EntityName> = LazyLock::new(|| "Unit".intern().to());

pub const STRING: &str = "String";
pub const NUMBER: &str = "Number";
pub const BOOLEAN: &str = "Boolean";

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
        define("String", "A piece of text.", IndexSet::new(), Shape::Opaque),
        define(
            "Number",
            "A 64-bit floating-point number.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            "Boolean",
            "`true` or `false`.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            ARRAY.lookup(),
            "A list. Every item has the type `T`.",
            IndexSet::from([t]),
            Shape::Opaque,
        ),
        define(
            "Option",
            "A value that can be missing. It is `Some` with a value of type `T`, or `None`.",
            IndexSet::from([t]),
            Shape::Enum(BTreeMap::from([
                ("Some".intern().to(), IsoType::Parameter(t)),
                ("None".intern().to(), unit_type()),
            ])),
        ),
        define(
            "Result",
            "The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err` with an error of type `E`.",
            IndexSet::from([t, e]),
            Shape::Enum(BTreeMap::from([
                ("Ok".intern().to(), IsoType::Parameter(t)),
                ("Err".intern().to(), IsoType::Parameter(e)),
            ])),
        ),
        define(
            "Never",
            "An enum without variants. It has no values.",
            IndexSet::new(),
            Shape::Enum(BTreeMap::new()),
        ),
        define(
            UNIT.lookup(),
            "A type with only one value. A variant that declares no type, such as `None`, holds this value.",
            IndexSet::new(),
            Shape::Opaque,
        ),
        define(
            ROOT.lookup(),
            "The start of an application. A `fn` literal selects a field of `Root`.",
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
    use crate::test_types::{entity_name, parameter, type_parameter};
    use crate::{NamedEntity, Shape, unit_type};
    use indexmap::IndexSet;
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
    fn result_has_a_payload_for_each_variant() {
        assert_eq!(
            entry("Result").entity,
            NamedEntity {
                type_parameters: IndexSet::from([type_parameter("T"), type_parameter("E")])
                    .into_boxed_slice(),
                shape: Shape::Enum(BTreeMap::from([
                    ("Ok".intern().to(), parameter("T")),
                    ("Err".intern().to(), parameter("E")),
                ])),
            }
        );
    }

    #[test]
    fn the_payload_of_none_is_unit() {
        assert_eq!(
            entry("Option").entity.shape,
            Shape::Enum(BTreeMap::from([
                ("None".intern().to(), unit_type()),
                ("Some".intern().to(), parameter("T")),
            ]))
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
