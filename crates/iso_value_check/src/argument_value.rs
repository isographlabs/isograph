use common_lang_types::DiagnosticResult;
use iso_types::{
    EntityName, FieldType, IsoType, StringLiteralValue, ValueKeyName, VariableName, VariantName,
};
use isograph_parser::Boolean;
use std::collections::BTreeMap;

use crate::number::FiniteNumber;

/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Number(FiniteNumber),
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
    /// The entity of the declared payload. `None` for a type parameter, so
    /// `Box<T>(T)` applied to `String` differs from a wrapper declared with
    /// `String`.
    pub declared_payload: Option<EntityName>,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition<TType = IsoType> {
    pub name: VariableName,
    pub type_: DiagnosticResult<TType>,
    pub source: DiagnosticResult<ParameterSource>,
}

impl From<ArgumentDefinition> for ArgumentDefinition<FieldType> {
    fn from(definition: ArgumentDefinition) -> Self {
        Self {
            name: definition.name,
            type_: definition.type_.map(FieldType::from),
            source: definition.source,
        }
    }
}

/// Who passes the value of a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterSource {
    /// The selection of the field, or the call of the `fn`.
    Caller,
    /// The app, in the object of globals.
    Global,
}
