use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityHead, EntityName, IsoType, NamedEntity, Shape};

/// A named entity that no literal declares.
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltIn {
    pub name: &'static str,
    pub description: &'static str,
    pub type_parameters: &'static [&'static str],
    pub shape: BuiltInShape,
    pub literal_kinds: &'static [LiteralKind],
    pub typescript: TypeScriptForm,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BuiltInShape {
    Opaque,
    /// Each variant, with the type parameter that its payload is.
    Enum(&'static [(&'static str, Option<&'static str>)]),
}

/// The TypeScript type of a value of a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeScriptForm {
    /// `string`, `number` or `boolean`. A wrapper of it is the primitive
    /// with the brand.
    Primitive(Primitive),
    /// `ReadonlyArray<T>`, applied to the converted type argument.
    ReadonlyArray,
    /// The alias that `types.ts` declares for the entity.
    Alias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    String,
    Number,
    Boolean,
}

/// The kind of a literal value, whose type is a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralKind {
    String,
    Integer,
    Float,
    Boolean,
    /// A list, `Array[1, 2]`. Its items have the entity's one type argument.
    List,
}

impl LiteralKind {
    pub fn built_in(self) -> &'static BuiltIn {
        BUILT_INS
            .iter()
            .find(|entry| entry.literal_kinds.contains(self.reference()))
            .expect("every literal kind belongs to a built-in entity")
    }
}

pub const BUILT_INS: [BuiltIn; 7] = [
    BuiltIn {
        name: "String",
        description: "The built-in type of text.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::String],
        typescript: TypeScriptForm::Primitive(Primitive::String),
    },
    BuiltIn {
        name: "Number",
        description: "The built-in number type, an IEEE double.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::Integer, LiteralKind::Float],
        typescript: TypeScriptForm::Primitive(Primitive::Number),
    },
    BuiltIn {
        name: "Boolean",
        description: "The built-in type of `true` and `false`.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::Boolean],
        typescript: TypeScriptForm::Primitive(Primitive::Boolean),
    },
    BuiltIn {
        name: "Array",
        description: "The built-in list of items of type `T`.",
        type_parameters: &["T"],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::List],
        typescript: TypeScriptForm::ReadonlyArray,
    },
    BuiltIn {
        name: "Option",
        description: "The built-in enum of `Some(T)` and `None`.",
        type_parameters: &["T"],
        shape: BuiltInShape::Enum(&[("Some", Some("T")), ("None", None)]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
    BuiltIn {
        name: "Result",
        description: "The built-in enum of `Ok(T)` and `Err(E)`.",
        type_parameters: &["T", "E"],
        shape: BuiltInShape::Enum(&[("Ok", Some("T")), ("Err", Some("E"))]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
    BuiltIn {
        name: "Never",
        description: "The built-in enum without variants, which has no values.",
        type_parameters: &[],
        shape: BuiltInShape::Enum(&[]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
];

pub fn built_in(name: EntityName) -> Option<&'static BuiltIn> {
    let name = name.lookup();
    BUILT_INS.iter().find(|entry| entry.name == name)
}

impl BuiltIn {
    pub fn entity_name(&self) -> EntityName {
        self.name.intern().to()
    }

    pub fn head(&self) -> EntityHead {
        EntityHead {
            name: self.entity_name(),
            arity: self.type_parameters.len(),
        }
    }

    pub fn named_entity(&self) -> NamedEntity {
        NamedEntity {
            type_parameters: self
                .type_parameters
                .iter()
                .map(|name| name.intern().to())
                .collect(),
            shape: match self.shape {
                BuiltInShape::Opaque => Shape::Opaque,
                BuiltInShape::Enum(variants) => Shape::Enum(
                    variants
                        .iter()
                        .map(|(name, parameter)| {
                            (
                                name.intern().to(),
                                parameter.map(|p| IsoType::parameter(p.intern().to())),
                            )
                        })
                        .collect(),
                ),
            },
        }
    }
}

pub fn typescript_form(name: EntityName) -> TypeScriptForm {
    built_in(name).map_or(TypeScriptForm::Alias, |entry| entry.typescript)
}

#[cfg(test)]
mod tests {
    use super::{
        BUILT_INS, BuiltIn, LiteralKind, Primitive, TypeScriptForm, built_in, typescript_form,
    };
    use crate::test_types::{entity_name, number, string, type_parameter};
    use crate::{NamedEntity, Shape};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use std::collections::BTreeMap;

    fn entry(name: &str) -> &'static BuiltIn {
        built_in(entity_name(name)).expect("the fixture names a built-in entity")
    }

    #[test]
    fn each_literal_kind_has_one_definition() {
        let names = [
            LiteralKind::String,
            LiteralKind::Integer,
            LiteralKind::Float,
            LiteralKind::Boolean,
            LiteralKind::List,
        ]
        .map(|kind| kind.built_in().name);
        assert_eq!(names, ["String", "Number", "Number", "Boolean", "Array"]);
        assert_eq!(
            BUILT_INS
                .iter()
                .map(|entry| entry.literal_kinds.len())
                .sum::<usize>(),
            names.len()
        );
    }

    #[test]
    fn primitive_types_and_arrays_are_opaque() {
        let names = ["String", "Number", "Boolean", "Array"];
        assert_eq!(names.map(|name| entry(name).head().arity), [0, 0, 0, 1]);
        assert_eq!(
            names.map(|name| entry(name).named_entity().shape),
            [const { Shape::Opaque }; 4]
        );
        assert_eq!(
            entry("Array").named_entity().type_parameters,
            [type_parameter("T")]
        );
        assert_eq!(
            names.map(|name| typescript_form(entity_name(name))),
            [
                TypeScriptForm::Primitive(Primitive::String),
                TypeScriptForm::Primitive(Primitive::Number),
                TypeScriptForm::Primitive(Primitive::Boolean),
                TypeScriptForm::ReadonlyArray,
            ]
        );
    }

    #[test]
    fn result_applies_its_arguments_in_declaration_order() {
        assert_eq!(
            entry("Result")
                .named_entity()
                .applied_shape([string(), number()].as_slice()),
            Shape::Enum(BTreeMap::from([
                ("Ok".intern().to(), string().wrap_some()),
                ("Err".intern().to(), number().wrap_some()),
            ]))
        );
    }

    #[test]
    fn only_some_has_a_payload() {
        assert_eq!(
            entry("Option")
                .named_entity()
                .applied_shape([number()].as_slice()),
            Shape::Enum(BTreeMap::from([
                ("None".intern().to(), None),
                ("Some".intern().to(), number().wrap_some()),
            ]))
        );
    }

    #[test]
    fn never_has_no_variants() {
        assert_eq!(
            entry("Never").named_entity(),
            NamedEntity {
                type_parameters: Vec::new(),
                shape: Shape::Enum(BTreeMap::new())
            }
        );
    }

    #[test]
    fn enums_and_declared_entities_use_typescript_aliases() {
        assert_eq!(
            ["Option", "Result", "Never", "Cursor"].map(|name| typescript_form(entity_name(name))),
            [TypeScriptForm::Alias; 4]
        );
    }
}
