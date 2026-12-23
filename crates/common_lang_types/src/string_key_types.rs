use pico::{Key, Singleton, Source};
use string_key_newtype::{string_key_newtype, string_key_one_way_conversion};

use prelude::Postfix;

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

string_key_newtype!(CanonicalTypeArguments);

// The text of a top-level `loadable` literal, with LF line ends.
string_key_newtype!(LoadableText);

string_key_newtype!(CurrentWorkingDirectory);

impl Singleton for CurrentWorkingDirectory {
    fn get_singleton_key() -> Key {
        use ::std::hash::{DefaultHasher, Hash, Hasher};
        let mut s = DefaultHasher::new();
        ::core::any::TypeId::of::<CurrentWorkingDirectory>().hash(&mut s);
        s.finish().to()
    }
}

impl Source for CurrentWorkingDirectory {
    fn get_key(&self) -> Key {
        CurrentWorkingDirectory::get_singleton_key()
    }
}

string_key_newtype!(RelativePathToSourceFile);

string_key_newtype!(RelativePathToArtifactFolder);
