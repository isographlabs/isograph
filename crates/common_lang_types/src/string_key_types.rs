use std::path::Path;

use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;
use string_key_newtype::{string_key_newtype, string_key_one_way_conversion};

pub use iso_types::{
    DescriptionValue, EntityName, NumberLiteralText, SelectableName, StringLiteralValue,
    TypeParameterName, ValueKeyName, VariableName, VariantName,
};

string_key_newtype!(DirectiveName);

string_key_newtype!(InputValueName);
string_key_one_way_conversion!(from: InputValueName, to: ArgumentName);

string_key_newtype!(EnumLiteralValue);

string_key_newtype!(ConstExportName);

// *Not* a GraphQL directive, @component or @eager or whatnot
// This is really poorly named.
// TODO we should have different types for field directives and fragment
// directives
string_key_newtype!(IsographDirectiveName);

string_key_newtype!(ArgumentName);

string_key_newtype!(SelectionName);

// The text of a top-level `fn` literal, with LF line ends.
string_key_newtype!(LoadableText);

string_key_newtype!(RelativePathToSourceFile);

impl RelativePathToSourceFile {
    /// The empty path, which names the config directory itself.
    pub fn config_directory() -> Self {
        "".intern().to()
    }

    /// This path, then the path without its last segment, and so on until the
    /// empty path. For `../x` these are `../x`, `..` and the empty path, although
    /// the config directory is not above `../x`.
    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        Path::new(self.lookup())
            .ancestors()
            .filter_map(Path::to_str)
            .map(|path| path.intern().to())
    }
}
