use pico::{Key, Singleton, Source};
use string_key_newtype::{string_key_equality, string_key_newtype, string_key_one_way_conversion};

use crate::SelectableName;
use prelude::Postfix;

string_key_newtype!(DirectiveName);

string_key_newtype!(InputValueName);
string_key_one_way_conversion!(from: InputValueName, to: VariableName);
string_key_one_way_conversion!(from: InputValueName, to: ArgumentName);
string_key_one_way_conversion!(from: InputValueName, to: SelectableName);

string_key_newtype!(EnumLiteralValue);
string_key_newtype!(StringLiteralValue);
string_key_newtype!(NumberLiteralText);
string_key_newtype!(TypeParameterName);
string_key_newtype!(VariantName);
// The type arguments of a field's parent in the encoding of the artifact
// names: `$Cursor` for `Option<Cursor>`.
string_key_newtype!(CanonicalTypeArguments);
string_key_equality!(StringLiteralValue, VariableName);
string_key_equality!(StringLiteralValue, SelectableName);
string_key_newtype!(DescriptionValue);
string_key_newtype!(VariableName);
string_key_newtype!(ValueKeyName);
string_key_equality!(ValueKeyName, SelectableName);

// A string that is supposed to be a typename (of some sort), but we haven't
// confirmed that the type exists and is the proper type yet (e.g. input,
// object, output, type with fields, etc.)
//
// Client field parent types and field types are the only places where this
// should be used.
//
// It can also be used in error messages a sort of top type name type, i.e. any
// type name can be converted into this type name.
string_key_newtype!(EntityName);

string_key_newtype!(ConstExportName);

// *Not* a GraphQL directive, @component or @eager or whatnot
// This is really poorly named.
// TODO we should have different types for field directives and fragment
// directives
string_key_newtype!(IsographDirectiveName);

string_key_equality!(SelectableName, VariableName);

string_key_newtype!(ArgumentName);
string_key_equality!(ArgumentName, VariableName);

string_key_newtype!(SelectionName);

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
