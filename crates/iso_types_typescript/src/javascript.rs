use std::fmt::Display;

use iso_types::{
    BooleanLiteral, ConstructorPayload, Declarations, Entity, EntityValue, Payload, Shape,
    StringLiteral, Value, VariableName,
};
use prelude::Postfix;

use crate::typescript::{WrapperForm, joined, wrapper_form};
use crate::{Kind, TypeScriptMemberKey};

/// A JavaScript value as data, with each variable left in place. Its
/// `Display` prints the value as JavaScript.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum JavaScriptValue<V> {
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

impl<V> JavaScriptValue<V> {
    /// The value with each variable `v` replaced by `variable(v)`.
    pub fn map_variables<W>(&self, variable: &mut impl FnMut(&V) -> W) -> JavaScriptValue<W> {
        match self {
            JavaScriptValue::Variable(name) => JavaScriptValue::Variable(variable(name)),
            JavaScriptValue::String(literal) => JavaScriptValue::String(literal.clone()),
            JavaScriptValue::Number(text) => JavaScriptValue::Number(text.clone()),
            JavaScriptValue::Boolean(literal) => JavaScriptValue::Boolean(literal.dereference()),
            JavaScriptValue::Kind(kind) => JavaScriptValue::Kind(kind.clone()),
            JavaScriptValue::Object(entries) => JavaScriptValue::Object(
                entries
                    .iter()
                    .map(|(key, entry)| (key.clone(), entry.map_variables(variable)))
                    .collect(),
            ),
            JavaScriptValue::Array(items) => JavaScriptValue::Array(
                items
                    .iter()
                    .map(|item| item.map_variables(variable))
                    .collect(),
            ),
        }
    }
}

/// The JavaScript value of `value`, a value that `Declarations::check_value`
/// accepts. A wrapper of a primitive is its payload, another wrapper is an
/// object of its `kind` and its payload's `value`, a record is an object of
/// its `kind` and its keys, a variant is an object of its `kind` and its
/// payload's `value`, and a list is an array.
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
) -> JavaScriptValue<VariableName> {
    match value {
        Value::Variable(name) => JavaScriptValue::Variable(name.clone()),
        Value::String(literal) => JavaScriptValue::String(literal.clone()),
        Value::Integer(literal) => JavaScriptValue::Number(literal.text().to_string()),
        Value::Float(literal) => JavaScriptValue::Number(literal.text().to_string()),
        Value::Boolean(literal) => JavaScriptValue::Boolean(literal.dereference()),
        Value::List(list) => JavaScriptValue::Array(
            list.items
                .iter()
                .map(|item| javascript_value(declarations, item))
                .collect(),
        ),
        Value::Entity(entity) => entity_value(declarations, entity),
        Value::Variant(variant) => JavaScriptValue::Object(
            std::iter::once((
                TypeScriptMemberKey::Kind,
                JavaScriptValue::Kind(Kind {
                    entity: variant.variant.entity.name.clone(),
                    variant: variant.variant.variant.clone().wrap_some(),
                }),
            ))
            .chain(variant.payload.iter().map(|payload| {
                (
                    TypeScriptMemberKey::Value,
                    javascript_value(declarations, payload),
                )
            }))
            .collect(),
        ),
    }
}

/// The JavaScript value of a wrapper or a record value, in the form that the
/// declaration of its struct gives.
fn entity_value(
    declarations: &Declarations,
    entity: &EntityValue,
) -> JavaScriptValue<VariableName> {
    let kind = (
        TypeScriptMemberKey::Kind,
        JavaScriptValue::Kind(Kind {
            entity: entity.entity.name.clone(),
            variant: None,
        }),
    );
    let shape = declarations
        .entity(entity.entity.name.reference())
        .map(Entity::shape);
    match (entity.payload.reference(), shape) {
        (ConstructorPayload::Wrapped(payload), shape) => {
            let form = match shape {
                Some(Shape::Payload(Payload::Wrapper(payload_type))) => wrapper_form(payload_type),
                _ => WrapperForm::KindAndValue,
            };
            match form {
                WrapperForm::BrandedPrimitive => javascript_value(declarations, payload),
                WrapperForm::KindAndValue => JavaScriptValue::Object(vec![
                    kind,
                    (
                        TypeScriptMemberKey::Value,
                        javascript_value(declarations, payload),
                    ),
                ]),
            }
        }
        (ConstructorPayload::Record(entries), shape) => {
            let mut entries = entries.iter().collect::<Vec<_>>();
            if let Some(Shape::Payload(Payload::Record(keys))) = shape {
                entries.sort_by_key(|entry| keys.get_index_of(entry.key.reference()));
            }
            JavaScriptValue::Object(
                std::iter::once(kind)
                    .chain(entries.into_iter().map(|entry| {
                        (
                            TypeScriptMemberKey::Named(entry.key.clone()),
                            javascript_value(declarations, entry.value.reference()),
                        )
                    }))
                    .collect(),
            )
        }
    }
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
