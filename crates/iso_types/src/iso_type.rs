use prelude::Postfix;

use crate::written::type_arguments_text;
use crate::{EntityName, TypeParameterName};

/// A type whose names all refer to the built-in types, to entities of the
/// `Declarations` that resolved it, each with the number of type arguments
/// that it takes, or to type parameters in scope. Printed in the syntax of
/// an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind {
        self.0.reference()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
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
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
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
