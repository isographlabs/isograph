use std::iter::once;

use common_lang_types::{Diagnostic, DiagnosticResult, LiteralSpan};
use intern::Lookup;
use isograph_parser::{Boolean, IsographFieldDirective, NonConstantValue, ParsedList};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::{
    MapAccessDeserializer, MapDeserializer, SeqAccessDeserializer, SeqDeserializer,
};
use serde::de::{Deserializer, Error, Expected, IntoDeserializer, Visitor};
use span::WithSpan;

use crate::field_declaration::{field_declaration_diagnostic, field_literal};
use crate::{ClientId, CompilationProfile, IsographDb};

/// A directive of a `field` declaration.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FieldDirective {
    Disposable(NoParameters),
}

/// A directive of a key of a struct.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecordKeyDirective {
    Id(NoParameters),
}

/// A directive of an entity, a `fn` declaration or a selection.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum NoDirective {}

/// The arguments of a directive without parameters.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
pub struct NoParameters {}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable,
    None,
}

/// `Err` when the field is not defined, or when no directive is `@disposable`
/// and the name of one did not parse.
#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: crate::SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(list) = literal.item.directive_set() else {
        return SelectableDeclarationDirectiveSet::None.wrap_ok();
    };
    let directives = list.item.0.reference();
    let is_disposable = directives.iter().flatten().any(|directive| {
        matches!(
            deserialize_directive(directive.item.reference()),
            Ok((FieldDirective::Disposable(_), _))
        )
    });
    if is_disposable {
        SelectableDeclarationDirectiveSet::Disposable.wrap_ok()
    } else if directives.iter().any(Result::is_err) {
        Diagnostic::new("A directive name did not parse.", None).wrap_err()
    } else {
        SelectableDeclarationDirectiveSet::None.wrap_ok()
    }
}

/// Why a written directive is not a value of the enum for its place.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeserializationError {
    /// The place does not accept a directive with this name.
    #[error("{0}")]
    NotAllowed(String),
    #[error("{0}")]
    Arguments(DirectiveArgumentsError),
    /// The variant needs an argument that is in text that did not parse.
    #[error("An argument did not parse.")]
    UnparsedArgument,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct DirectiveArgumentsError {
    pub message: String,
    /// `None` when the mistake is not in one of the arguments.
    pub location: Option<LiteralSpan>,
}

impl Error for DeserializationError {
    fn custom<T: std::fmt::Display>(message: T) -> Self {
        DeserializationError::Arguments(DirectiveArgumentsError {
            message: message.to_string(),
            location: None,
        })
    }

    fn unknown_variant(name: &str, expected: &'static [&'static str]) -> Self {
        let expected = if expected.is_empty() {
            "no directive".to_owned()
        } else {
            format!("`@{}`", expected.join("` or `@"))
        };
        DeserializationError::NotAllowed(format!(
            "`@{name}` is not allowed here. Expected {expected}."
        ))
    }

    fn invalid_length(passed: usize, _: &dyn Expected) -> Self {
        Error::custom(format!("Argument {} is missing.", passed + 1))
    }
}

/// The variant of `T` with the name of the directive, whose payload is the
/// arguments in order, and the number of arguments that the variant read.
pub fn deserialize_directive<'de, T: Deserialize<'de>>(
    directive: &'de IsographFieldDirective,
) -> Result<(T, usize), DeserializationError> {
    let mut read = 0;
    let arguments = directive
        .arguments
        .as_ref()
        .map(|list| list.item.reference());
    let unparsed = arguments
        .filter(|list| list.complete().is_none())
        .map(|_| None);
    let values = arguments
        .into_iter()
        .flat_map(ParsedList::positioned)
        .map(|argument| argument.item.0.reference().wrap_some())
        .chain(unparsed)
        .inspect(|_| read += 1)
        .map(ValueDeserializer);
    let entry = (
        directive.name.item.0.lookup(),
        SeqAccessDeserializer::new(SeqDeserializer::new(values)),
    );
    let value = T::deserialize(MapAccessDeserializer::new(MapDeserializer::new(once(
        entry,
    ))))?;
    (value, read).wrap_ok()
}

/// `None` stands for the arguments whose position is not known.
struct ValueDeserializer<'de>(Option<&'de WithSpan<NonConstantValue>>);

impl<'de> IntoDeserializer<'de, DeserializationError> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        let Some(value) = self.0 else {
            return DeserializationError::UnparsedArgument.wrap_err();
        };
        let visited = match value.item.reference() {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Number(value) => {
                let number = value
                    .0
                    .lookup()
                    .parse()
                    .map_err(DeserializationError::custom)?;
                visitor.visit_f64(number)
            }
            NonConstantValue::Boolean(value) => visitor.visit_bool(match value.0 {
                Boolean::True => true,
                Boolean::False => false,
            }),
            NonConstantValue::Variable(_) => {
                DeserializationError::custom("A directive argument cannot be a variable.")
                    .wrap_err()
            }
            NonConstantValue::Entity(_) | NonConstantValue::Variant(_) => {
                DeserializationError::custom("A directive argument cannot be a constructed value.")
                    .wrap_err()
            }
            NonConstantValue::List(_) => {
                DeserializationError::custom("A directive argument cannot be a list.").wrap_err()
            }
        };
        visited.map_err(|error: DeserializationError| {
            DeserializationError::Arguments(DirectiveArgumentsError {
                message: error.to_string(),
                location: LiteralSpan(value.location).wrap_some(),
            })
        })
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::Diagnostic;
    use isograph_parser::{IsoLiteralItem, parse_iso_literal};
    use prelude::Postfix;

    use serde::Deserialize;

    use super::{
        DeserializationError, NoParameters, SelectableDeclarationDirectiveSet,
        deserialize_directive, field_directive_set,
    };
    use crate::test_profile::{TestProfile, source_path};
    use crate::{ClientId, IsographDb};

    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(rename_all = "camelCase")]
    enum ExampleDirective {
        Example(ExampleArguments),
        Other(NoParameters),
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct ExampleArguments {
        label: String,
        count: f64,
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        exact: bool,
    }

    /// The directive and the number of arguments that it read.
    /// The error is the text at the mistake and the message.
    fn example(directive: &str) -> Result<(ExampleDirective, usize), (String, String)> {
        let text = format!("field Root.a {directive}");
        let Ok(IsoLiteralItem::Selectable(declaration)) = parse_iso_literal(text.as_str())
            .item
            .map(|item| item.item.item.item)
        else {
            panic!("the fixture is a field declaration");
        };
        let list = declaration
            .directive_set
            .expect("the fixture writes a directive");
        let directive = list
            .item
            .0
            .first()
            .as_ref()
            .expect("the name of the directive parses");
        let read = deserialize_directive(directive.item.reference());
        read.map_err(|error| {
            let location = match error.reference() {
                DeserializationError::NotAllowed(_) | DeserializationError::UnparsedArgument => {
                    None
                }
                DeserializationError::Arguments(error) => error.location,
            };
            let span = location.map_or(directive.location, |location| location.0);
            (text[span.as_usize_range()].to_owned(), error.to_string())
        })
    }

    #[test]
    fn a_directive_is_the_variant_with_its_name_and_its_arguments_in_order() {
        for (directive, note, exact, read) in [
            (r#"@example("a", 1)"#, None, false, 2),
            (r#"@example("a", 1, "b")"#, "b".wrap_some(), false, 3),
            (r#"@example("a", 1, "b", true)"#, "b".wrap_some(), true, 4),
            (
                r#"@example("a", 1, "b", true, 2)"#,
                "b".wrap_some(),
                true,
                4,
            ),
        ] {
            let arguments = ExampleArguments {
                label: "a".to_owned(),
                count: 1.0,
                note: note.map(str::to_owned),
                exact,
            };
            assert_eq!(
                example(directive),
                (ExampleDirective::Example(arguments), read).wrap_ok()
            );
        }
        for directive in ["@other", "@other()", "@other(1)"] {
            assert_eq!(
                example(directive),
                (ExampleDirective::Other(NoParameters {}), 0).wrap_ok()
            );
        }
    }

    #[test]
    fn a_directive_that_is_not_a_value_of_the_type_has_one_error() {
        for (directive, text, message) in [
            (
                "@first",
                "@first",
                "`@first` is not allowed here. Expected `@example` or `@other`.",
            ),
            (
                r#"@example("a")"#,
                r#"@example("a")"#,
                "Argument 2 is missing.",
            ),
            (
                r#"@example(true, 1)"#,
                "true",
                "invalid type: boolean `true`, expected a string",
            ),
            (
                r#"@example("a", size)"#,
                "size",
                "A directive argument cannot be a variable.",
            ),
        ] {
            assert_eq!(
                example(directive),
                (text.to_owned(), message.to_owned()).wrap_err(),
                "{directive}"
            );
        }
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            source_path("src/a.ts"),
            "iso(`entity User`) iso(`field Root.disposable to User @disposable`) iso(`field Root.plain to User`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", selectable),
            )
            .clone()
        };
        assert_eq!(
            set_of("disposable"),
            SelectableDeclarationDirectiveSet::Disposable.wrap_ok()
        );
        assert_eq!(
            set_of("plain"),
            SelectableDeclarationDirectiveSet::None.wrap_ok()
        );
        assert_eq!(
            set_of("missing"),
            Diagnostic::new("Field `Root.missing` is not defined.", None).wrap_err()
        );
    }

    #[test]
    fn a_mistake_in_a_directive_does_not_hide_which_directives_a_field_has() {
        let set_of = |directives: &str| {
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(
                source_path("src/a.ts"),
                format!("iso(`field Root.a {directives}`)"),
            );
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", "a"),
            )
            .clone()
        };
        let disposable = SelectableDeclarationDirectiveSet::Disposable;
        let none = SelectableDeclarationDirectiveSet::None;
        for (directives, expected) in [
            ("@disposable(1)", disposable),
            ("@disposable(: 2)", disposable),
            ("@disposable @disposable", disposable),
            ("@updatable @disposable", disposable),
            ("@ @disposable", disposable),
            ("@updatable(: 2)", none),
        ] {
            assert_eq!(set_of(directives), expected.wrap_ok(), "{directives}");
        }
        assert_eq!(
            set_of("@updatable @"),
            Diagnostic::new("A directive name did not parse.", None).wrap_err()
        );
    }
}
