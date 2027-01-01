use iso_types::{EntityName, EntityType, FieldType, Parameter, VariableName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    Message(String),
    UndeclaredVariable(VariableName),
    VariableTypeMismatch((Parameter, FieldType)),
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
