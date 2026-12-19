use std::collections::BTreeMap;

use prelude::Postfix;

use crate::written::type_arguments_text;
use crate::{EntityName, TypeParameterName};

/// A type whose names all refer to the built-in types, to entities of the
/// `Declarations` that resolved it, each with the number of type arguments
/// that it takes, or to type parameters in scope. Printed in the syntax of
/// an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind {
        self.0.reference()
    }

    pub(crate) fn entity(name: EntityName, arguments: Vec<IsoType>) -> IsoType {
        IsoType(TypeKind::Entity(EntityType { name, arguments }))
    }

    pub(crate) fn parameter(name: TypeParameterName) -> IsoType {
        IsoType(TypeKind::Parameter(name))
    }

    /// `self` with each type parameter that `substitution` holds replaced
    /// by its type.
    pub(crate) fn substitute(
        &self,
        substitution: &BTreeMap<TypeParameterName, IsoType>,
    ) -> IsoType {
        match self.kind() {
            TypeKind::String | TypeKind::Number | TypeKind::Boolean => self.clone(),
            TypeKind::Array(item) => {
                IsoType(TypeKind::Array(item.substitute(substitution).boxed()))
            }
            TypeKind::Entity(entity) => IsoType::entity(
                entity.name.clone(),
                entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute(substitution))
                    .collect(),
            ),
            TypeKind::Parameter(name) => substitution
                .get(name)
                .cloned()
                .unwrap_or_else(|| self.clone()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum TypeKind {
    #[display("String")]
    String,
    #[display("Number")]
    Number,
    #[display("Boolean")]
    Boolean,
    #[display("Array<{_0}>")]
    Array(Box<IsoType>),
    /// A declared entity, `Option`, `Result` or `Never`.
    #[display("{_0}")]
    Entity(EntityType),
    #[display("{_0}")]
    Parameter(TypeParameterName),
}

/// An entity with its type arguments.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType {
    pub(crate) name: EntityName,
    pub(crate) arguments: Vec<IsoType>,
}

impl EntityType {
    pub fn name(&self) -> &EntityName {
        self.name.reference()
    }

    pub fn arguments(&self) -> &[IsoType] {
        self.arguments.as_slice()
    }
}
