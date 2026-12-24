use intern::string_key::{Intern, StringKey};

use crate::{LiteralId, LiteralSpan, Location};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic<L = Option<Location>> {
    pub message: StringKey,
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

impl<L> Diagnostic<L> {
    pub fn new(message: impl Intern, location: L) -> Self {
        Self {
            message: message.intern(),
            location,
            code_actions: Vec::new(),
            related_information: Vec::new(),
        }
    }

    pub fn map_location<T>(self, map: impl FnOnce(L) -> T) -> Diagnostic<T> {
        Diagnostic {
            message: self.message,
            location: map(self.location),
            code_actions: self.code_actions,
            related_information: self.related_information,
        }
    }
}

pub type DiagnosticResult<T> = Result<T, Diagnostic>;
