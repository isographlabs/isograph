use std::collections::BTreeSet;

use common_lang_types::{Diagnostic, IsographDirectiveName};
use iso_value_check::ArgumentDefinition;
use isograph_parser::{
    IsographFieldDirectiveList, IsographFieldDirectiveListParent, IsographFieldDirectiveListPath,
};
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};

use super::DirectiveTarget;
use crate::check_value::{Callee, check_arguments};
use crate::directive_set::Directive;
use crate::schema::keyword_of_declaration;
use crate::{ClientId, CompilationProfile, EntityKeyword, IsographDb, LiteralSpan};

impl DirectiveTarget {
    fn accepted_directives(self) -> &'static [Directive] {
        match self {
            Self::Field => &[
                Directive::Description,
                Directive::Disposable,
                Directive::Source,
            ],
            Self::RecordKey => &[Directive::Description, Directive::Id],
            Self::Entity(EntityKeyword::Entity) => &[
                Directive::Description,
                Directive::Provided,
                Directive::Readonly,
                Directive::Source,
            ],
            Self::Entity(EntityKeyword::Struct) => &[
                Directive::Description,
                Directive::Readonly,
                Directive::Source,
            ],
            Self::Entity(EntityKeyword::Enum) => &[
                Directive::Description,
                Directive::Readonly,
                Directive::Source,
                Directive::Unwrappable,
            ],
            Self::Variant => &[Directive::Description, Directive::Source],
            Self::Parameter => &[Directive::Description, Directive::Global],
            Self::Loadable | Self::Selection => &[],
        }
    }
}

/// `@provided` is left out, because each use in a project is an error.
pub fn directives_to_add(
    list: &IsographFieldDirectiveListPath<'_>,
) -> impl Iterator<Item = IsographDirectiveName> {
    let target = match list.parent.reference() {
        IsographFieldDirectiveListParent::EntityDeclaration(entity) => {
            DirectiveTarget::Entity(keyword_of_declaration(entity.inner))
        }
        IsographFieldDirectiveListParent::RecordKeyDeclaration(_) => DirectiveTarget::RecordKey,
        IsographFieldDirectiveListParent::SelectableDeclaration(_) => DirectiveTarget::Field,
        IsographFieldDirectiveListParent::VariableDeclaration(_) => DirectiveTarget::Parameter,
        IsographFieldDirectiveListParent::VariantDeclaration(_) => DirectiveTarget::Variant,
        IsographFieldDirectiveListParent::Selection(_)
        | IsographFieldDirectiveListParent::VariantSelection(_) => DirectiveTarget::Selection,
    };
    let directives = list.inner.0.iter().flatten();
    let written = directives
        .map(|directive| directive.item.name.item.0)
        .collect::<BTreeSet<_>>();
    target
        .accepted_directives()
        .iter()
        .copied()
        .filter(|directive| directive.dereference() != Directive::Provided)
        .map(Directive::name)
        .filter(move |name| !written.contains(name))
}

pub(crate) fn check_directives<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: DirectiveTarget,
    directives: &IsographFieldDirectiveList,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let accepted = target.accepted_directives();
    let mut seen = BTreeSet::new();
    directives.0.iter().flatten().for_each(|directive| {
        let name = directive.item.name.item.0;
        let Some(accepted) = accepted.iter().find(|accepted| accepted.name() == name) else {
            report(Diagnostic::new(
                format!("{target} do not accept the directive `@{name}`."),
                LiteralSpan(directive.location),
            ));
            return;
        };
        if let Err(DuplicateKey(duplicate)) = insert_into_set_if_unique(&mut seen, name) {
            report(Diagnostic::new(
                format!("The directive `@{duplicate}` is written more than once."),
                LiteralSpan(directive.location),
            ));
        }
        let parameters = accepted.parameters().into_iter();
        let parameters = parameters.map(ArgumentDefinition::from);
        check_arguments(
            db,
            client,
            Callee::Directive(name),
            parameters.collect::<Vec<_>>().as_slice(),
            directive.item.name.location,
            directive.item.arguments.as_ref(),
            report,
        );
    });
}

#[cfg(test)]
mod tests {
    use iso_value_check::ArgumentDefinition;
    use isograph_parser::{IsoLiteralItem, parse_iso_literal};
    use prelude::Postfix;

    use crate::check_value::{Callee, check_arguments};
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::{LiteralId, field_argument_definitions, iso_literal_validation_errors};

    fn errors_of_field(directives: &str) -> Vec<(String, String)> {
        errors_of_literal(format!("field String.a(size: Number) {directives}").as_str())
    }

    fn errors_of_literal(text: &str) -> Vec<(String, String)> {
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
    }

    #[test]
    fn a_description_has_one_string() {
        for directives in [
            r#"@description("a")"#,
            r#"@disposable @description("a")"#,
            r#"@description("a") @disposable"#,
        ] {
            assert_eq!(errors_of_field(directives), vec![], "{directives}");
        }
        for (directives, error) in [
            (
                "@description",
                ("description", "Missing argument `text` for `@description`."),
            ),
            (
                "@description(1)",
                ("1", "A value of type `Number` does not fit `String`."),
            ),
            (
                r#"@description("a", 1)"#,
                (
                    "1",
                    "Too many arguments for `@description`. Expected 1, got 2.",
                ),
            ),
            (
                r#"@description("a") @description("b")"#,
                (
                    r#"@description("b")"#,
                    "The directive `@description` is written more than once.",
                ),
            ),
        ] {
            assert_eq!(errors_of_field(directives), expected(&[error]));
        }
    }

    #[test]
    fn a_declaration_and_a_variant_accept_a_source() {
        let source = r#"@source("a.txt", Option.None)"#;
        for text in [
            format!("entity A {source}"),
            format!("struct A {source} {{}}"),
            format!("struct A(Number) {source}"),
            format!("enum A {source} {{ B {source}, C(Number) {source} }}"),
            format!("field String.a {source}"),
        ] {
            assert_eq!(errors_of_literal(text.as_str()), vec![], "{text}");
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
                parameters
                    .iter()
                    .cloned()
                    .map(ArgumentDefinition::from)
                    .collect::<Vec<_>>()
                    .as_slice(),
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
