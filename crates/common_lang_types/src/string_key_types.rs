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
