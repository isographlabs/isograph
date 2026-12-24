use iso_types::{EntityName, EntityType, IsoType, Parameter, VariableName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    /// An error whose text does not depend on what receives the arguments.
    Message(String),
    UndeclaredVariable(VariableName),
    VariableTypeMismatch((Parameter, IsoType)),
    MissingFieldArgument(VariableName),
    TooManyFieldArguments((usize, usize)),
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum WrittenValueType {
    #[strum(transparent)]
    Name(EntityName),
    #[strum(transparent)]
    Applied(EntityType),
}
