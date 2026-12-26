use std::collections::{BTreeMap, BTreeSet};

use crate::{DefinitionLocation, Diagnostic, EntityName, RelativePathToSourceFile, SelectableName};

/// A plugin that is compiled into the binary.
#[derive(Clone, Copy, Debug)]
pub struct Plugin<TLibrary> {
    /// The key of the plugin in the section `plugins` of the config.
    pub name: PluginName,
    /// What the generator of the host language needs to import the library.
    pub library: TLibrary,
    /// Reads the value under the key of the plugin, and returns the files that
    /// the compiler loads and watches for the plugin.
    pub files: fn(&serde_json::Value) -> Result<Vec<PluginPath>, PluginConfigError>,
    /// Returns what the plugin declares when it reads these files. The names
    /// are those of the built-in entities, which the text cannot declare again.
    pub declarations:
        fn(&serde_json::Value, &[PluginFile<'_>], &BTreeSet<EntityName>) -> ProvidedDeclarations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct PluginName(pub &'static str);

/// The path of a file, relative to the folder of the config file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginPath(pub String);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct PluginConfigError(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PluginFile<'a> {
    pub path: RelativePathToSourceFile,
    pub contents: &'a str,
}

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
