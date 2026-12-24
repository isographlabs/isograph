use intern::string_key::StringKey;
use span::WithGenericLocation;

use crate::{LiteralId, LiteralSpan, Location};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic<E = String, L = Option<Location>> {
    pub message: E,
    pub location: L,
    pub code_actions: Vec<QuickFix>,
    pub related_information: Vec<RelatedInformation>,
}

/// An edit of the literal that holds the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: StringKey,
    pub span: LiteralSpan,
    pub replacement: StringKey,
    /// The declaration that the edit relies on.
    pub declaration: LiteralId,
}

/// Another place that explains the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelatedInformation {
    pub message: &'static str,
    pub literal: LiteralId,
    pub span: LiteralSpan,
}

impl<E, L> Diagnostic<E, L> {
    pub fn new(message: E, location: L) -> Self {
        Self {
            message,
            location,
            code_actions: Vec::new(),
            related_information: Vec::new(),
        }
    }

    pub fn map<T>(self, map: impl FnOnce(E) -> T) -> Diagnostic<T, L> {
        Diagnostic {
            message: map(self.message),
            location: self.location,
            code_actions: self.code_actions,
            related_information: self.related_information,
        }
    }

    pub fn map_location<T>(self, map: impl FnOnce(L) -> T) -> Diagnostic<E, T> {
        Diagnostic {
            message: self.message,
            location: map(self.location),
            code_actions: self.code_actions,
            related_information: self.related_information,
        }
    }
}

impl<E, L> From<WithGenericLocation<E, L>> for Diagnostic<E, L> {
    fn from(error: WithGenericLocation<E, L>) -> Self {
        Self::new(error.item, error.location)
    }
}

pub type DiagnosticResult<T> = Result<T, Diagnostic>;
