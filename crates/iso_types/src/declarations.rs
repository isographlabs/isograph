use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use nonempty::NonEmpty;
use prelude::Postfix;

use crate::{
    EntityDeclaration, EntityName, EntityType, IsoType, RecordKey, Scope, TypeParameterName,
    VariantName, WrittenType,
};

/// The entities whose declarations have no error, with the built-in enums
/// `Option`, `Result` and `Never`, and the name of each declaration that
/// has an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations {
    pub(crate) valid: BTreeMap<EntityName, Entity>,
    pub(crate) invalid: BTreeSet<EntityName>,
}

/// The declarations without an error, and every error in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedDeclarations {
    pub declarations: Declarations,
    pub errors: Vec<DeclarationError>,
}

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

/// `declarations` with the built-in enums, and every error of every
/// declaration. The first declaration of a name is validated, and each
/// later one has `Redeclared`. `invalid_names` are the names whose first
/// declaration has a parse error: a declaration of `declarations` with one
/// of those names has `Redeclared`, and a type that names one has
/// `InvalidDeclaration`, as a type that names a declaration with an error.
/// An invalid name that is a built-in type has no effect.
#[expect(
    unused_variables,
    reason = "a later commit of the stack writes the body"
)]
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
    invalid_names: &[EntityName],
) -> ValidatedDeclarations {
    todo!()
}

impl Declarations {
    /// `written` with each name resolved to a type parameter of `scope`, to
    /// a built-in type or to an entity of `self`, in that order.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>> {
        todo!()
    }

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare without an error, a built-in type other than an enum
    /// included.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn entity(&self, name: &EntityName) -> Option<&Entity> {
        todo!()
    }

    /// The shape of the entity that `entity` names, with its type parameters
    /// replaced by the type arguments of `entity`. `None` for an entity that
    /// `self` does not declare.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn applied_shape(&self, entity: &EntityType) -> Option<Shape> {
        todo!()
    }
}

/// `1 {noun}`, or `{count} {noun}s` for another count.
pub(crate) fn counted(count: usize, noun: &str) -> String {
    match count {
        1 => format!("1 {noun}"),
        count => format!("{count} {noun}s"),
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
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{name}` takes {}, and this type writes {written}.",
    counted(*expected, "type argument")
)]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}
