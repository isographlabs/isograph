use intern::string_key::{Intern, StringKey};

use crate::{DeclarationId, EntityName, LiteralSpan, Location, SelectableName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic<L = Option<Location>> {
    pub message: StringKey,
    pub location: L,
    pub code_actions: Vec<QuickFix>,
    pub related_information: Vec<RelatedInformation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickFix {
    EditLiteral(LiteralEdit),
    /// A new literal that declares the field.
    CreateField(EntityNameAndSelectableName),
}

/// An edit of the literal that holds the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralEdit {
    pub title: StringKey,
    pub span: LiteralSpan,
    pub replacement: StringKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityNameAndSelectableName {
    pub parent_entity_name: EntityName,
    pub selectable_name: SelectableName,
}

/// Another place that explains the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelatedInformation {
    pub message: &'static str,
    pub literal: DeclarationId,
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
