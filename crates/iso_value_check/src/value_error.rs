use crate::NotFinite;
use iso_types::{
    EntityName, EntityType, IsoType, Parameter, ValueKeyName, VariableName, VariantName,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    LiteralMismatch(LiteralMismatch),
    NotFinite(NotFinite),
    NameMismatch(NameMismatch),
    WrittenTypeMismatch(WrittenTypeMismatch),
    UnknownVariant(QualifiedVariant),
    ConstructorShape(ConstructorShapeMismatch),
    MissingKey(ValueKeyName),
    UnknownKey(ValueKeyName),
    DuplicateObjectKey(ValueKeyName),
    UndeclaredVariable(VariableName),
    VariableTypeMismatch((Parameter, IsoType)),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgumentError {
    Value(ValueError),
    MissingFieldArgument(VariableName),
    TooManyFieldArguments((usize, usize)),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct WrittenTypeMismatch {
    pub found: EntityType,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum WrittenValueType {
    #[strum(transparent)]
    Name(EntityName),
    #[strum(transparent)]
    Applied(EntityType),
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum Constructor {
    #[strum(to_string = "{0}")]
    Entity(WrittenValueType),
    #[strum(to_string = "{0}")]
    Variant(QualifiedVariant),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}`.")]
    Unit(QualifiedVariant),
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(Constructor),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(WrittenValueType),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(WrittenValueType),
    #[error("`{0}` is a list, so its value is written `[<items>]`.")]
    List(WrittenValueType),
    #[error("`{0}` is an opaque entity, so it has no constructed value.")]
    Opaque(WrittenValueType),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}
