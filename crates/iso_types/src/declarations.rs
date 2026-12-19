use std::collections::BTreeMap;

use indexmap::IndexMap;
use nonempty::NonEmpty;
use prelude::Postfix;

use crate::{
    EntityDeclaration, EntityName, EntityType, IsoType, RecordKey, Scope, TypeParameterName,
    VariantName, WrittenType,
};

/// A set of entity declarations in which every name is declared once and
/// every written type resolves. It holds the built-in enums `Option`,
/// `Result` and `Never` with the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations(pub(crate) BTreeMap<EntityName, Entity>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) shape: Shape,
}

impl Entity {
    pub fn type_parameters(&self) -> &[TypeParameterName] {
        self.type_parameters.as_slice()
    }

    pub fn shape(&self) -> &Shape {
        self.shape.reference()
    }
}

/// The types in a shape may be the entity's type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Opaque,
    Payload(Payload),
    /// Each variant in declaration order, and the type of its payload when
    /// it has one.
    Enum(IndexMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key in declaration order.
    Record(IndexMap<RecordKey, IsoType>),
}

/// `declarations` with the built-in enums, or every error of every
/// declaration.
#[expect(unused_variables, reason = "the body is unimplemented")]
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
) -> Result<Declarations, NonEmpty<DeclarationError>> {
    unimplemented!()
}

impl Declarations {
    /// `written` with each name resolved to a type parameter of `scope`, to
    /// a built-in type or to an entity of `self`, in that order.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>> {
        unimplemented!()
    }

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare, a built-in type other than an enum included.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn entity(&self, name: &EntityName) -> Option<&Entity> {
        unimplemented!()
    }

    /// The shape of the entity that `entity` names, with its type parameters
    /// replaced by the type arguments of `entity`. `None` for an entity that
    /// `self` does not declare.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn applied_shape(&self, entity: &EntityType) -> Option<Shape> {
        unimplemented!()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct DeclarationError {
    /// The index of the declaration in the input.
    pub declaration: usize,
    pub problem: DeclarationProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclarationProblem {
    #[error(
        "This name is a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or `Never`) and cannot be declared."
    )]
    ReservedName,
    #[error("An earlier declaration declares this name.")]
    Redeclared,
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("This declaration declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
    #[error("This enum declares the variant `{0}` more than once.")]
    DuplicateVariant(VariantName),
    #[error("{0}")]
    Type(Box<DeclaredTypeError>),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct DeclaredTypeError {
    pub position: TypePosition,
    pub error: TypeError,
}

/// The written type of a declaration that has the error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypePosition {
    /// The type of a wrapper's payload.
    Wrapped(PayloadPosition),
    /// The type of a key of a record.
    Key(RecordKey),
}

/// The entity itself, or one variant of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadPosition {
    Entity,
    Variant(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct TypeError {
    /// The index of each type argument from the written type to the name
    /// that has the error. Empty for the outermost name.
    pub path: Vec<usize>,
    pub problem: TypeProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeProblem {
    #[error("No type is named `{0}`.")]
    UnknownName(EntityName),
    #[error("{0}")]
    ArgumentCount(ArgumentCountMismatch),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{name}` takes {expected} type arguments, and this type writes {written}.")]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}
