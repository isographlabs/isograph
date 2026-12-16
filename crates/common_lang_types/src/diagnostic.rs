use prelude::Postfix;
use serde::{Deserialize, Serialize};

use crate::{EntityNameAndSelectableName, Location};

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic(pub Box<DiagnosticData>);

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct DiagnosticData {
    /// A human-readable message.
    pub message: String,

    /// The primary location where the message originated.
    pub location: Option<Location>,

    /// Any associated code actions
    pub code_actions: Vec<IsographCodeAction>,
}

impl Diagnostic {
    pub fn new(message: String, location: Option<Location>) -> Diagnostic {
        Diagnostic(
            DiagnosticData {
                message,
                location,
                code_actions: vec![],
            }
            .boxed(),
        )
    }
}

pub type DiagnosticResult<T> = Result<T, Diagnostic>;

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Copy, Serialize, Deserialize)]
pub enum IsographCodeAction {
    CreateNewScalarSelectable(EntityNameAndSelectableName),
    CreateNewObjectSelectable(EntityNameAndSelectableName),
}
