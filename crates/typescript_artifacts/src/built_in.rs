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

#[cfg(test)]
mod tests {
    use super::{Primitive, TypeScriptForm, typescript_form};
    use intern::string_key::Intern;
    use iso_types::built_in;
    use prelude::Postfix;

    #[test]
    fn canonical_built_ins_have_their_typescript_forms() {
        let names = [
            "String", "Number", "Boolean", "Array", "Option", "Result", "Never",
        ];
        assert_eq!(
            names.map(|name| {
                let definition =
                    built_in(name.intern().to()).expect("the fixture names a canonical built-in");
                typescript_form(definition)
            }),
            [
                TypeScriptForm::Primitive(Primitive::String),
                TypeScriptForm::Primitive(Primitive::Number),
                TypeScriptForm::Primitive(Primitive::Boolean),
                TypeScriptForm::ReadonlyArray,
                TypeScriptForm::Alias,
                TypeScriptForm::Alias,
                TypeScriptForm::Alias,
            ]
        );
    }
}
