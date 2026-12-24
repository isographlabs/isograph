use std::collections::BTreeSet;

use common_lang_types::{Diagnostic, IsographDirectiveName, VariableName};
use isograph_parser::IsographFieldDirectiveList;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};

use super::{DirectiveTarget, UnknownDirective, ValidationError};
use crate::check_value::{Callee, check_arguments};
use crate::directive_set::{DirectiveDefinition, disposable_directive, id_directive};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralDiagnostic, LiteralSpan};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Too many arguments for `@{directive}`. Expected {declared}, got {passed}.")]
pub struct TooManyDirectiveArguments {
    pub directive: IsographDirectiveName,
    pub declared: usize,
    pub passed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Missing argument `{parameter}` for `@{directive}`.")]
pub struct MissingDirectiveArgument {
    pub directive: IsographDirectiveName,
    pub parameter: VariableName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`@{directive}` does not accept the variable `{variable}`. A directive has no variables.")]
pub struct VariableInDirective {
    pub directive: IsographDirectiveName,
    pub variable: VariableName,
}

impl DirectiveTarget {
    fn accepted_directives(self) -> Vec<DirectiveDefinition> {
        match self {
            Self::Field => disposable_directive().wrap_vec(),
            Self::RecordKey => id_directive().wrap_vec(),
            Self::Entity(_) | Self::Loadable | Self::Selection => vec![],
        }
    }
}

pub(crate) fn check_directives<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: DirectiveTarget,
    directives: &IsographFieldDirectiveList,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) {
    let accepted = target.accepted_directives();
    let mut seen = BTreeSet::new();
    directives.0.iter().flatten().for_each(|directive| {
        let name = directive.item.name.item.0;
        let Some(definition) = accepted.iter().find(|definition| definition.name == name) else {
            let unknown = UnknownDirective {
                target,
                directive: name,
            };
            report(Diagnostic::new(
                ValidationError::UnknownDirective(unknown),
                LiteralSpan(directive.location),
            ));
            return;
        };
        if let Err(DuplicateKey(duplicate)) = insert_into_set_if_unique(&mut seen, name) {
            report(Diagnostic::new(
                ValidationError::DuplicateDirective(duplicate),
                LiteralSpan(directive.location),
            ));
        }
        check_arguments(
            db,
            client,
            Callee::Directive(name),
            definition.parameters.as_slice().wrap_some(),
            directive.item.name.location,
            directive.item.arguments.as_ref(),
            report,
        );
    });
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use isograph_parser::{IsoLiteralItem, parse_iso_literal};
    use prelude::Postfix;

    use crate::check_value::{Callee, check_arguments};
    use crate::test_profile::{CLIENT, db_with, key};
    use crate::{LiteralId, field_argument_definitions, iso_literal_validation_errors};

    fn errors_of_field(directives: &str) -> Vec<(String, String)> {
        let text = format!("field String.a(size: Number) {directives}");
        let db = db_with(&[("src/a.ts", format!("iso(`{text}`)").as_str())]);
        let literal = LiteralId {
            client: CLIENT,
            path: "src/a.ts".intern().to(),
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
    }

    #[test]
    fn each_mistake_in_a_list_of_directives_is_an_error() {
        assert_eq!(
            errors_of_field("@disposable @first @disposable(1) @ @second(: 2)"),
            expected(&[
                (
                    "@first",
                    "`field` declarations do not accept the directive `@first`."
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
                    "`field` declarations do not accept the directive `@second`."
                ),
            ])
        );
    }

    #[test]
    fn the_arguments_of_a_directive_are_checked_like_those_of_a_field() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`field String.example(label: String, count: Number)`)",
        )]);
        let parameters =
            field_argument_definitions(db.reference(), CLIENT, key("String", "example"))
                .as_ref()
                .expect("the fixture declares the field");
        for (arguments, errors) in [
            (r#"("a", 1)"#, expected(&[])),
            (
                r#"("a", true)"#,
                expected(&[("true", "A value of type `Boolean` does not fit `Number`.")]),
            ),
            (
                "",
                expected(&[
                    ("example", "Missing argument `label` for `@example`."),
                    ("example", "Missing argument `count` for `@example`."),
                ]),
            ),
            (
                r#"("a", 1, 2)"#,
                expected(&[("2", "Too many arguments for `@example`. Expected 2, got 3.")]),
            ),
            (
                r#"("a", size)"#,
                expected(&[(
                    "size",
                    "`@example` does not accept the variable `size`. A directive has no variables.",
                )]),
            ),
        ] {
            let text = format!("field String.a(size: Number) @example{arguments}");
            let parsed = parse_iso_literal(text.as_str());
            let Ok(IsoLiteralItem::Selectable(declaration)) =
                parsed.item.map(|item| item.item.item.item)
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
                .expect("the directive of the fixture parses");
            let mut found = Vec::new();
            check_arguments(
                db.reference(),
                CLIENT,
                Callee::Directive(directive.item.name.item.0),
                parameters.as_slice().wrap_some(),
                directive.item.name.location,
                directive.item.arguments.as_ref(),
                &mut |error| {
                    found.push((
                        text[error.location.0.as_usize_range()].to_owned(),
                        error.message.to_string(),
                    ));
                },
            );
            assert_eq!(found, errors, "{arguments}");
        }
    }
}
