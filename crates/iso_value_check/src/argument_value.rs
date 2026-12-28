use common_lang_types::DiagnosticResult;
use iso_types::{EntityName, IsoType, StringLiteralValue, ValueKeyName, VariableName, VariantName};
use isograph_parser::Boolean;
use std::collections::BTreeMap;

use crate::number::FiniteNumber;

/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    /// The value that the app passes under this name where it starts the page.
    Global(VariableName),
    String(StringLiteralValue),
    Number(FiniteNumber),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    /// The entity of the declared payload. `None` for a type parameter, so
    /// `Box<T>(T)` applied to `String` differs from a wrapper declared with
    /// `String`.
    pub declared_payload: Option<EntityName>,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

/// One argument definition of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: DiagnosticResult<IsoType>,
    pub source: DiagnosticResult<ParameterSource>,
}

/// Who passes the value of a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterSource {
    /// The selection of the field, or the call of the `fn`.
    Caller,
    /// The app, in the object of globals.
    Global,
}
