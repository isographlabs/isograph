use std::collections::BTreeMap;
use std::fmt::{self, Display};

use prelude::Postfix;

use crate::{EntityName, TypeParameterName};

/// A resolved type in an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind {
        self.0.reference()
    }

    pub fn apply(
        head: EntityHead,
        arguments: Vec<IsoType>,
    ) -> Result<IsoType, TypeArgumentCountError> {
        if head.arity != arguments.len() {
            return TypeArgumentCountError {
                entity: head.name,
                declared: head.arity,
                passed: arguments.len(),
            }
            .wrap_err();
        }
        IsoType(TypeKind::Entity(EntityType {
            name: head.name,
            arguments,
        }))
        .wrap_ok()
    }

    pub fn parameter(name: TypeParameterName) -> IsoType {
        IsoType(TypeKind::Parameter(name))
    }

    /// Each replacement keeps its own type parameters.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType {
        match self.kind() {
            TypeKind::Entity(entity) => IsoType(TypeKind::Entity(EntityType {
                name: entity.name,
                arguments: entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute(substitution))
                    .collect(),
            })),
            TypeKind::Parameter(name) => substitution
                .get(name)
                .cloned()
                .unwrap_or_else(|| self.clone()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeKind {
    /// A named entity, built-in or declared, with its type arguments.
    #[display("{_0}")]
    Entity(EntityType),
    #[display("{_0}")]
    Parameter(TypeParameterName),
}

/// An entity with its type arguments.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType {
    pub(crate) name: EntityName,
    pub(crate) arguments: Vec<IsoType>,
}

impl EntityType {
    pub fn name(&self) -> EntityName {
        self.name
    }

    pub fn arguments(&self) -> &[IsoType] {
        self.arguments.as_slice()
    }
}

fn type_arguments_text(arguments: &[IsoType]) -> impl Display + '_ {
    fmt::from_fn(move |f| {
        if let Some((first, rest)) = arguments.split_first() {
            write!(f, "<{first}")?;
            rest.iter()
                .try_for_each(|argument| write!(f, ", {argument}"))?;
            f.write_str(">")?;
        }
        ().wrap_ok()
    })
}

/// The name and arity of an entity's first definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityHead {
    pub name: EntityName,
    pub arity: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Wrong number of type arguments: `{entity}` takes {declared}, and this type passes {passed}."
)]
pub struct TypeArgumentCountError {
    pub entity: EntityName,
    pub declared: usize,
    pub passed: usize,
}

#[cfg(test)]
mod tests {
    use super::{EntityHead, IsoType, TypeArgumentCountError, TypeKind};
    use crate::test_types::{
        array, entity, entity_name, number, parameter, string, type_parameter,
    };
    use prelude::Postfix;
    use std::collections::BTreeMap;

    #[test]
    fn a_type_prints_as_written() {
        let type_ = entity(
            "Either",
            vec![
                array(entity("Option", number().wrap_vec())),
                entity("Result", vec![string(), entity("Cursor", Vec::new())]),
            ],
        );
        assert_eq!(
            type_.to_string(),
            "Either<Array<Option<Number>>, Result<String, Cursor>>"
        );
    }

    #[test]
    fn applying_an_entity_checks_the_number_of_arguments() {
        let head = EntityHead {
            name: entity_name("Box"),
            arity: 1,
        };
        let mismatch = |passed| {
            TypeArgumentCountError {
                entity: head.name,
                declared: 1,
                passed,
            }
            .wrap_err()
        };
        assert_eq!(IsoType::apply(head, Vec::new()), mismatch(0));
        assert_eq!(IsoType::apply(head, vec![string(), number()]), mismatch(2));
        let box_type = IsoType::apply(head, number().wrap_vec()).expect("Box takes one argument");
        let TypeKind::Entity(applied) = box_type.kind() else {
            panic!("applying an entity must produce an entity type")
        };
        assert_eq!(applied.name(), head.name);
        assert_eq!(applied.arguments(), [number()]);
    }

    #[test]
    fn substitution_replaces_only_bound_parameters_and_does_so_simultaneously() {
        let substitutions = BTreeMap::from([
            (type_parameter("T"), parameter("U")),
            (type_parameter("U"), number()),
        ]);
        let ty = entity(
            "Triple",
            vec![array(parameter("T")), parameter("U"), parameter("V")],
        );
        assert_eq!(
            ty.substitute(substitutions.reference()),
            entity(
                "Triple",
                vec![array(parameter("U")), number(), parameter("V")]
            )
        );
    }
}
