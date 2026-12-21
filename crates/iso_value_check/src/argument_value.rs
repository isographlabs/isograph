use common_lang_types::Diagnostic;
use iso_types::{
    EntityName, IsoType, NumberLiteralText, StringLiteralValue, ValueKeyName, VariableName,
    VariantName,
};
use isograph_parser::Boolean;
use std::collections::BTreeMap;

/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Number(NumberLiteralText),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    /// The declared type before substitution distinguishes `Box<T>(T)`
    /// applied to `String` from a wrapper declared with `String`.
    pub declared_payload: IsoType,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

/// One argument definition of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, ParameterTypeError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParameterTypeError {
    #[error("The parameter type did not parse.")]
    Unparsed,
    #[error("The parameter type has an error.")]
    Invalid,
}

impl From<ParameterTypeError> for Diagnostic {
    fn from(error: ParameterTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
