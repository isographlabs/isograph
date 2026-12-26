use std::collections::BTreeMap;

use common_lang_types::{DefinitionLocation, Diagnostic, EntityName, SelectableName};

/// What a plugin provides, and the errors of its files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProvidedDeclarations {
    /// The text of an iso file. It starts with a comment for the reader, and
    /// each declaration has `@readonly`.
    pub iso_text: String,
    /// The function of each `field` in the text.
    pub functions: BTreeMap<(EntityName, SelectableName), LibraryFunction>,
    pub errors: Vec<Diagnostic<DefinitionLocation>>,
}

/// The name of a function that the library exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryFunction(pub &'static str);
