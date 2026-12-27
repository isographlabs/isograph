use std::collections::BTreeSet;

use iso_types::IsoType;

use crate::{
    DefinitionLocation, DescriptionValue, Diagnostic, EntityName, RelativePathToSourceFile,
    SelectableName, ValueKeyName, VariableName, VariantName,
};

/// A plugin that is compiled into the binary.
#[derive(Clone, Copy, Debug)]
pub struct Plugin {
    /// The key of the plugin in the section `plugins` of the config.
    pub name: PluginName,
    pub library: LibraryName,
    /// Reads the value under the key of the plugin, and returns the files that
    /// the compiler loads and watches for the plugin.
    pub files: fn(&serde_json::Value) -> Result<Vec<PluginPath>, Diagnostic<()>>,
    /// Returns what the plugin declares when it reads these files. The names
    /// are those of the built-in entities, which no provided entity can have.
    pub declarations:
        fn(&serde_json::Value, &[PluginFile<'_>], &BTreeSet<EntityName>) -> ProvidedDeclarations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct PluginName(pub &'static str);

/// The name under which generated code imports the library of a plugin, such as
/// the name of an npm package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryName(pub &'static str);

/// The path of a file, relative to the folder of the config file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginPath(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PluginFile<'a> {
    pub path: RelativePathToSourceFile,
    pub contents: &'a str,
}

/// What a plugin provides, and the errors of its files. Every name is an iso
/// identifier, and a struct or an enum has no type parameters. The plugin
/// reports anything else in `errors`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProvidedDeclarations {
    pub entities: Vec<ProvidedEntity>,
    pub fields: Vec<ProvidedField>,
    pub errors: Vec<Diagnostic<DefinitionLocation>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedEntity {
    pub name: EntityName,
    pub body: ProvidedEntityBody,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProvidedEntityBody {
    Struct(ProvidedStruct),
    Enum(Vec<ProvidedVariant>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProvidedStruct {
    /// The member with `@id`.
    pub id: Option<ProvidedMember>,
    pub other_members: Vec<ProvidedMember>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedMember {
    pub name: ValueKeyName,
    pub type_: IsoType,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedVariant {
    pub name: VariantName,
    pub payload: Option<IsoType>,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedField {
    /// A type parameter is every type, as in `field<T> T.json`.
    pub parent: IsoType,
    pub name: SelectableName,
    /// In the order in which a selection passes the arguments.
    pub parameters: Vec<ProvidedParameter>,
    /// The type after `to`.
    pub target: Option<IsoType>,
    pub function: LibraryFunction,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedParameter {
    pub name: VariableName,
    pub type_: IsoType,
    pub description: Option<DescriptionValue>,
}

/// The name of a function that the library exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryFunction(pub &'static str);
