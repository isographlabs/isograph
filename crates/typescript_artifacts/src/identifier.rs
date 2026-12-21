use common_lang_types::Diagnostic;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use prelude::Postfix;
use swc_ecma_ast::{EsReserved, Ident};
use thiserror::Error;

/// An IdentifierName that a module can bind. It is not a reserved word of
/// strict module code, and it is not `eval` or `arguments`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Identifier(StringKey);

/// An IdentifierName, reserved words included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PropertyName(StringKey);

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("`{0}` is not an identifier name.")]
pub struct NotIdentifierNameError(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ReservedWordError {
    #[error("`{0}` is a reserved word.")]
    Reserved(String),
    #[error("`{0}` is a reserved word in a module.")]
    ReservedInModule(String),
    #[error("`{0}` cannot name a binding in a module.")]
    StrictModeBinding(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Error, derive_more::From)]
pub enum IdentifierError {
    #[error("{0}")]
    NotIdentifierName(NotIdentifierNameError),
    #[error("{0}")]
    ReservedWord(ReservedWordError),
}

pub fn reserved_type_name(name: &str) -> Option<&str> {
    if name.is_reserved()
        || name.is_reserved_in_strict_mode(true)
        || matches!(
            name,
            "any"
                | "unknown"
                | "never"
                | "number"
                | "bigint"
                | "boolean"
                | "string"
                | "symbol"
                | "object"
                | "undefined"
        )
    {
        name.wrap_some()
    } else {
        None
    }
}

impl TryFrom<String> for Identifier {
    type Error = IdentifierError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let PropertyName(name) = PropertyName::try_from(name)?;
        let name = name.lookup();
        let reserved = if name.is_reserved() {
            ReservedWordError::Reserved
        } else if name.is_reserved_in_strict_mode(true) {
            ReservedWordError::ReservedInModule
        } else if name.is_reserved_in_strict_bind() {
            ReservedWordError::StrictModeBinding
        } else {
            return Identifier(name.intern()).wrap_ok();
        };
        reserved(name.to_owned()).to::<IdentifierError>().wrap_err()
    }
}

impl TryFrom<&str> for Identifier {
    type Error = IdentifierError;

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        Identifier::try_from(name.to_owned())
    }
}

impl TryFrom<String> for PropertyName {
    type Error = NotIdentifierNameError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let mut chars = name.chars();
        if chars.next().is_some_and(Ident::is_valid_start) && chars.all(Ident::is_valid_continue) {
            PropertyName(name.intern()).wrap_ok()
        } else {
            NotIdentifierNameError(name).wrap_err()
        }
    }
}

impl TryFrom<&str> for PropertyName {
    type Error = NotIdentifierNameError;

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        PropertyName::try_from(name.to_owned())
    }
}

impl Identifier {
    pub(crate) fn as_str(&self) -> &'static str {
        self.0.lookup()
    }
}

impl PropertyName {
    pub(crate) fn as_str(&self) -> &'static str {
        self.0.lookup()
    }
}

impl From<IdentifierError> for Diagnostic {
    fn from(error: IdentifierError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

impl From<NotIdentifierNameError> for Diagnostic {
    fn from(error: NotIdentifierNameError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::{
        Identifier, IdentifierError, NotIdentifierNameError, PropertyName, ReservedWordError,
    };

    #[test]
    fn a_reserved_word_is_not_an_identifier() {
        assert_eq!(
            Identifier::try_from("class"),
            IdentifierError::ReservedWord(ReservedWordError::Reserved("class".to_owned()))
                .wrap_err()
        );
    }

    #[test]
    fn a_reserved_word_of_strict_mode_code_is_not_an_identifier() {
        assert_eq!(
            Identifier::try_from("let"),
            IdentifierError::ReservedWord(ReservedWordError::ReservedInModule("let".to_owned()))
                .wrap_err()
        );
    }

    #[test]
    fn await_is_not_an_identifier_in_a_module() {
        assert_eq!(
            Identifier::try_from("await"),
            IdentifierError::ReservedWord(ReservedWordError::ReservedInModule("await".to_owned()))
                .wrap_err()
        );
    }

    #[test]
    fn eval_is_not_an_identifier() {
        assert_eq!(
            Identifier::try_from("eval"),
            IdentifierError::ReservedWord(ReservedWordError::StrictModeBinding("eval".to_owned()))
                .wrap_err()
        );
    }

    #[test]
    fn a_name_that_starts_with_a_digit_is_not_an_identifier() {
        assert_eq!(
            Identifier::try_from("1a"),
            IdentifierError::NotIdentifierName(NotIdentifierNameError("1a".to_owned())).wrap_err()
        );
    }

    #[test]
    fn a_name_that_is_not_reserved_is_an_identifier() {
        assert_eq!(
            Identifier::try_from("width").map(|identifier| identifier.as_str().to_owned()),
            "width".to_owned().wrap_ok()
        );
    }

    #[test]
    fn a_reserved_word_is_a_property_name() {
        assert_eq!(
            PropertyName::try_from("class").map(|name| name.as_str().to_owned()),
            "class".to_owned().wrap_ok()
        );
    }
}
