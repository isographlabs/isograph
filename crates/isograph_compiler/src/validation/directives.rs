use std::collections::BTreeSet;

use common_lang_types::Diagnostic;
use isograph_parser::IsographFieldDirectiveList;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use serde::Deserialize;

use crate::LiteralSpan;
use crate::directive_set::{DeserializationError, deserialize_directive};

/// Reports each directive that is not a value of `T`, that repeats a name or
/// that has too many arguments.
pub(crate) fn check_directives<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let mut seen = BTreeSet::new();
    directives.0.iter().flatten().for_each(|directive| {
        let location = LiteralSpan(directive.location);
        let name = directive.item.name.item.0;
        let read = match deserialize_directive::<T>(directive.item.reference()) {
            Ok((_, read)) => read.wrap_ok().wrap_some(),
            Err(DeserializationError::Arguments(error)) => error.wrap_err().wrap_some(),
            Err(DeserializationError::UnparsedArgument) => None,
            Err(DeserializationError::NotAllowed(message)) => {
                report(Diagnostic::new(message, location));
                return;
            }
        };
        if let Err(DuplicateKey(duplicate)) = insert_into_set_if_unique(&mut seen, name) {
            report(Diagnostic::new(
                format!("The directive `@{duplicate}` is written more than once."),
                location,
            ));
        }
        match read {
            Some(Ok(read)) => {
                let arguments = directive.item.arguments.iter();
                let surplus = arguments
                    .flat_map(|list| list.item.surplus(read))
                    .collect::<Vec<_>>();
                let passed = read + surplus.len();
                for argument in surplus {
                    report(Diagnostic::new(
                        format!("Too many arguments for `@{name}`. Expected {read}, got {passed}."),
                        LiteralSpan(argument.location),
                    ));
                }
            }
            Some(Err(error)) => report(Diagnostic::new(
                error.message,
                error.location.unwrap_or(location),
            )),
            None => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use isograph_parser::{IsoLiteralItem, parse_iso_literal};
    use prelude::Postfix;
    use serde::Deserialize;

    use super::check_directives;
    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{LiteralId, iso_literal_validation_errors};

    fn errors_of_field(directives: &str) -> Vec<(String, String)> {
        let text = format!("field String.a(size: Number) {directives}");
        let db = db_with(&[("src/a.ts", format!("iso(`{text}`)").as_str())]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/a.ts"),
            index: 0,
        };
        iso_literal_validation_errors(db.reference(), literal)
            .iter()
            .map(|error| {
                (
                    text[error.location.0.as_usize_range()].to_owned(),
                    error.message.to_string(),
                )
            })
            .collect()
    }

    fn expected(errors: &[(&str, &str)]) -> Vec<(String, String)> {
        errors
            .iter()
            .map(|(text, message)| {
                (
                    text.dereference().to_owned(),
                    message.dereference().to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn a_directive_without_parameters_accepts_no_argument() {
        for directives in ["@disposable", "@disposable()"] {
            assert_eq!(errors_of_field(directives), vec![], "{directives}");
        }
        for argument in ["true", "size", "[1]"] {
            assert_eq!(
                errors_of_field(format!("@disposable({argument})").as_str()),
                expected(&[(
                    argument,
                    "Too many arguments for `@disposable`. Expected 0, got 1."
                )])
            );
        }
        let message = "Too many arguments for `@disposable`. Expected 0, got 2.";
        assert_eq!(
            errors_of_field("@disposable(1, 2)"),
            expected(&[("1", message), ("2", message)])
        );
    }

    #[test]
    fn each_mistake_in_a_list_of_directives_is_an_error() {
        assert_eq!(
            errors_of_field("@disposable @first @disposable(1) @ @second(: 2)"),
            expected(&[
                (
                    "@first",
                    "`@first` is not allowed here. Expected `@disposable`."
                ),
                (
                    "@disposable(1)",
                    "The directive `@disposable` is written more than once."
                ),
                (
                    "1",
                    "Too many arguments for `@disposable`. Expected 0, got 1."
                ),
                (
                    "@second(: 2)",
                    "`@second` is not allowed here. Expected `@disposable`."
                ),
            ])
        );
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    enum RetryDirective {
        #[expect(dead_code, reason = "the test reads only the errors")]
        Retry((String, f64)),
    }

    #[test]
    fn an_argument_in_text_that_did_not_parse_causes_no_second_error() {
        for (arguments, errors) in [
            (r#", 2"#, vec![]),
            (r#""a" 2"#, vec![]),
            (r#""a", : 2"#, vec![]),
            (
                r#"true 2"#,
                vec!["invalid type: boolean `true`, expected a string"],
            ),
            (r#""a""#, vec!["Argument 2 is missing."]),
        ] {
            let text = format!("field Root.a @retry({arguments})");
            let Ok(IsoLiteralItem::Selectable(declaration)) = parse_iso_literal(text.as_str())
                .item
                .map(|item| item.item.item.item)
            else {
                panic!("the fixture is a field declaration");
            };
            let directives = declaration
                .directive_set
                .expect("the fixture writes a directive");
            let mut messages = Vec::new();
            check_directives::<RetryDirective>(directives.item.reference(), &mut |error| {
                messages.push(error.message.to_string());
            });
            assert_eq!(messages, errors, "{text}");
        }
    }
}
