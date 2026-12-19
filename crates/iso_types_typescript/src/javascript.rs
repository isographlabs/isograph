use std::fmt::Display;

use iso_types::{BooleanLiteral, Declarations, StringLiteral, Value, VariableName};

use crate::typescript::joined;
use crate::{Kind, TypeScriptMemberKey};

/// A JavaScript value as data, with each variable left in place. Its
/// `Display` prints the value as JavaScript.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum JavaScriptValue<V: Display> {
    #[display("{_0}")]
    Variable(V),
    /// The characters between the quotes of an iso string, printed in single
    /// quotes.
    #[display("'{}'", single_quoted(_0.0.as_str()))]
    String(StringLiteral),
    /// A number's text, as written.
    #[display("{_0}")]
    Number(String),
    #[display("{}", boolean_text(*_0))]
    Boolean(BooleanLiteral),
    /// `'Range'`, `'Size.Compact'`
    #[display("{_0}")]
    Kind(Kind),
    /// `{ kind: 'Range', from: 1 }`, with `kind` first and then each key in
    /// declaration order.
    #[display("{}", object_text(_0))]
    Object(Vec<(TypeScriptMemberKey, JavaScriptValue<V>)>),
    #[display("[{}]", joined(_0, ", "))]
    Array(Vec<JavaScriptValue<V>>),
}

/// The JavaScript value of `value`, a value that `Declarations::check_value`
/// accepts. A wrapper of a primitive is its payload, another wrapper is an
/// object of its `kind` and its payload's `value`, a record is an object of
/// its `kind` and its keys, a variant is an object of its `kind` and its
/// payload's `value`, and a list is an array.
#[expect(
    unused_variables,
    reason = "a later commit of the stack writes the body"
)]
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
) -> JavaScriptValue<VariableName> {
    todo!()
}

fn boolean_text(literal: BooleanLiteral) -> &'static str {
    match literal {
        BooleanLiteral::True => "true",
        BooleanLiteral::False => "false",
    }
}

/// `{ a: 1, b: 2 }`, or `{}` without entries.
fn object_text<V: Display>(entries: &[(TypeScriptMemberKey, JavaScriptValue<V>)]) -> String {
    if entries.is_empty() {
        "{}".to_string()
    } else {
        format!(
            "{{ {} }}",
            joined(
                entries.iter().map(|(key, value)| format!("{key}: {value}")),
                ", "
            )
        )
    }
}

/// The characters of a double-quoted iso string, with each quote that
/// would end a single-quoted JavaScript string escaped.
fn single_quoted(characters: &str) -> String {
    let mut escaped = String::with_capacity(characters.len());
    let mut characters = characters.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => {
                escaped.push('\\');
                escaped.extend(characters.next());
            }
            '\'' => escaped.push_str("\\'"),
            character => escaped.push(character),
        }
    }
    escaped
}
