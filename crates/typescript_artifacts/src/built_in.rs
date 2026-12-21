use intern::Lookup;
use iso_types::BuiltIn;

use crate::module::TypeScriptKeyword;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptForm {
    Primitive(Primitive),
    ReadonlyArray,
    Alias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Primitive {
    String,
    Number,
    Boolean,
}

impl Primitive {
    pub(crate) fn keyword(self) -> TypeScriptKeyword {
        match self {
            Self::String => TypeScriptKeyword::String,
            Self::Number => TypeScriptKeyword::Number,
            Self::Boolean => TypeScriptKeyword::Boolean,
        }
    }
}

pub(crate) fn typescript_form(entry: &BuiltIn) -> TypeScriptForm {
    match entry.name.lookup() {
        "String" => TypeScriptForm::Primitive(Primitive::String),
        "Number" => TypeScriptForm::Primitive(Primitive::Number),
        "Boolean" => TypeScriptForm::Primitive(Primitive::Boolean),
        "Array" => TypeScriptForm::ReadonlyArray,
        "Option" | "Result" | "Never" => TypeScriptForm::Alias,
        name => panic!("the TypeScript backend must define a form for built-in {name}"),
    }
}
