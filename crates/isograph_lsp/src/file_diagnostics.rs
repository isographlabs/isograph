use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, CompilerError, DefinitionLocation, DuplicateDefinitionError,
    IsographDb, LiteralSpan, ValidationError, compiler_errors_in_file, entity_definition_locations,
    parsed_iso_literal, selectable_name_location,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::iso_literal_line_index;
use crate::markdown::document_iso_literals;

const DIAGNOSTIC_SOURCE: &str = "isograph";

#[derive(Clone, Debug, PartialEq)]
pub struct FileDiagnostic {
    range: lsp_types::Range,
    message: String,
    related_definition: Option<DefinitionLocation>,
}

pub(crate) fn diagnostic(range: lsp_types::Range, message: String) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range,
        severity: lsp_types::DiagnosticSeverity::ERROR.wrap_some(),
        source: DIAGNOSTIC_SOURCE.to_owned().wrap_some(),
        message,
        ..Default::default()
    }
}

impl FileDiagnostic {
    pub fn into_lsp(
        self,
        location: impl FnOnce(DefinitionLocation) -> Option<lsp_types::Location>,
    ) -> lsp_types::Diagnostic {
        lsp_types::Diagnostic {
            related_information: self.related_definition.and_then(location).map(|location| {
                lsp_types::DiagnosticRelatedInformation {
                    location,
                    message: "The earlier declaration.".to_owned(),
                }
                .wrap_vec()
            }),
            ..diagnostic(self.range, self.message)
        }
    }
}

#[memo]
pub fn lsp_diagnostics_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic>> {
    let errors = compiler_errors_in_file(db, client, path).as_ref()?;
    if errors.is_empty() {
        return Vec::new().wrap_some();
    }
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    errors
        .iter()
        .map(|error| FileDiagnostic {
            range: line_index.range(error.location),
            message: error.message.to_string(),
            related_definition: match error.message.reference() {
                CompilerError::Validation(ValidationError::DuplicateDefinition(duplicate)) => {
                    earlier_definition(db, client, duplicate)
                }
                _ => None,
            },
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

fn earlier_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    duplicate: &DuplicateDefinitionError,
) -> Option<DefinitionLocation> {
    match duplicate {
        DuplicateDefinitionError::Entity(name) => {
            entity_definition_locations(db, client, name.dereference())
                .next()
                .flatten()
        }
        DuplicateDefinitionError::Selectable(field) => selectable_name_location(db, field.earlier),
    }
}

/// Returns the parse errors of the iso literals of a Markdown document.
#[memo]
pub fn lsp_diagnostics_for_markdown_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic>> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|literal| {
            parsed_iso_literal(db, literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(|error| FileDiagnostic {
                    range: line_index.range(
                        LiteralSpan(error.location).in_file(literal.iso_literal_start_index),
                    ),
                    message: error.item.to_string(),
                    related_definition: None,
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use crate::test_profile::TestProfile;
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{ClientId, IsographDb, iso_literal_parse_errors_in_file};
    use prelude::Postfix;

    use super::lsp_diagnostics_for_file;

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn diagnostics_of(contents: &str) -> Vec<super::FileDiagnostic> {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, contents.to_owned());
        lsp_diagnostics_for_file(&db, client(), path)
            .clone()
            .expect("the test interned this path")
    }

    #[test]
    fn missing_file_has_no_diagnostics() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert_eq!(lsp_diagnostics_for_file(&db, client(), path).as_ref(), None);
    }

    #[test]
    fn a_variable_error_is_published_at_the_selection_in_the_declaring_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let schema = intern_path("src/a.ts");
        let page = intern_path("src/b.ts");
        db.insert_disk_file(
            schema,
            "export const User = iso(`entity User`) export const user = iso(`field Root.user(id: String) to User`)(() => null) iso(`fn() => Page`)".to_owned(),
        );
        db.insert_disk_file(
            page,
            "export const Page = iso(`field Root.Page {\n  user(missing)\n}`)(() => null)"
                .to_owned(),
        );
        let diagnostics = lsp_diagnostics_for_file(&db, client(), page)
            .clone()
            .expect("the test interned this path");
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| (diagnostic.message.as_str(), diagnostic.range))
                .collect::<Vec<_>>(),
            (
                "Undeclared variable `missing` in `Root.Page`.",
                lsp_types::Range::new(
                    lsp_types::Position::new(1, 7),
                    lsp_types::Position::new(1, 14)
                )
            )
                .wrap_vec()
        );
        assert_eq!(
            lsp_diagnostics_for_file(&db, client(), schema).clone(),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn file_with_no_literals_has_empty_diagnostics() {
        assert_eq!(diagnostics_of("const a = 1;"), Vec::new());
    }

    #[test]
    fn each_diagnostic_is_an_error_from_isograph_with_the_parse_error_message() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "iso(`fn`)".to_owned());
        let errors = iso_literal_parse_errors_in_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        let diagnostics = lsp_diagnostics_for_file(&db, client(), path)
            .clone()
            .expect("the test interned this path");
        assert!(!errors.is_empty());
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>(),
            errors
                .iter()
                .map(|error| error.item.to_string())
                .collect::<Vec<_>>()
        );
        assert!(diagnostics.into_iter().all(|diagnostic| {
            let diagnostic = diagnostic.into_lsp(|_| None);
            diagnostic.severity == lsp_types::DiagnosticSeverity::ERROR.wrap_some()
                && diagnostic.source == "isograph".to_owned().wrap_some()
                && diagnostic.code.is_none()
        }));
    }

    #[test]
    fn a_stray_close_parenthesis_is_reported_as_unexpected_close_parenthesis() {
        let diagnostics = diagnostics_of(
            "export const x = iso(`field Pet.x { id ) }`)(() => 1) export const Pet = iso(`entity Pet`) export const id = iso(`field Pet.id`)(() => 1)",
        );
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.as_str())
                .collect::<Vec<_>>(),
            "Unexpected ')'".wrap_vec()
        );
        assert_eq!(
            diagnostics[0].range,
            lsp_types::Range::new(
                lsp_types::Position::new(0, 39),
                lsp_types::Position::new(0, 40)
            )
        );
    }

    #[test]
    fn an_unknown_directive_is_reported_on_its_directive_list() {
        let contents = "export const Pet = iso(`entity Pet`) export const id = iso(`field Pet.id`)(() => 1) export const f = iso(`field Pet.f @component { id }`)(() => 1)";
        let diagnostics = diagnostics_of(contents);
        assert_eq!(diagnostics.len(), 1);
        let start = contents
            .find("@component")
            .expect("the fixture writes @component") as u32;
        assert_eq!(
            diagnostics[0].range,
            lsp_types::Range::new(
                lsp_types::Position::new(0, start),
                lsp_types::Position::new(0, start + "@component".len() as u32)
            )
        );
    }

    #[test]
    fn crlf_and_lone_cr_before_the_literal_put_the_range_on_line_one() {
        for contents in ["const a = 1;\r\niso(`fn`)", "const a = 1;\riso(`fn`)"] {
            let diagnostics = diagnostics_of(contents);
            assert!(!diagnostics.is_empty());
            assert!(
                diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.range.start.line == 1),
                "{contents:?}"
            );
        }
    }

    #[test]
    fn a_surrogate_pair_before_the_literal_adds_two_to_the_start_character() {
        let plain = diagnostics_of("iso(`fn`)");
        let wide = diagnostics_of("😀iso(`fn`)");
        assert!(!plain.is_empty());
        assert_eq!(
            wide.iter()
                .map(|diagnostic| diagnostic.range.start.character)
                .collect::<Vec<_>>(),
            plain
                .iter()
                .map(|diagnostic| diagnostic.range.start.character + 2)
                .collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod validation_tests {
    use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
    use intern::string_key::Intern;
    use isograph_compiler::{
        ClientId, DuplicateDefinitionError, DuplicateSelectableError, IsographDb, LiteralId,
        SelectableKey, SelectionSetOnFieldWithoutTargetError, UnknownEntityError, ValidationError,
        iso_literal_validation_errors_in_file,
    };
    use prelude::Postfix;

    use super::lsp_diagnostics_for_file;
    use crate::hover::hover_for_position;
    use crate::test_profile::{TestProfile, db_with};

    const OWNER: &str = "iso(`entity Owner`) iso(`field Owner.displayName`)";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn entity(s: &str) -> EntityName {
        s.intern().to()
    }

    fn key(entity_name: &str, selectable: &str) -> SelectableKey {
        SelectableKey::bare(
            entity(entity_name),
            selectable.intern().to::<SelectableName>(),
        )
    }

    /// Returns each validation error of `src/a.ts`, whose text is `contents`,
    /// and the text that the error's span covers. The database also holds
    /// `OWNER` in `src/Owner.ts` and the files in `others`.
    fn errors_in(contents: &str, others: &[(&str, &str)]) -> Vec<(ValidationError, String)> {
        let db = db_with(
            &[
                [("src/Owner.ts", OWNER), ("src/a.ts", contents)].as_slice(),
                others,
            ]
            .concat(),
        );
        errors_of(&db, "src/a.ts", contents)
    }

    /// Returns each validation error of `file`, whose text is `contents`, and
    /// the text that the error's span covers.
    fn errors_of(
        db: &IsographDb<TestProfile>,
        file: &str,
        contents: &str,
    ) -> Vec<(ValidationError, String)> {
        iso_literal_validation_errors_in_file(db, client(), path(file))
            .clone()
            .expect("the test inserted the file")
            .into_iter()
            .map(|error| {
                (
                    error.message,
                    contents[error.location.0.as_usize_range()].to_owned(),
                )
            })
            .collect()
    }

    /// Returns each validation error of `file` and the start of its span.
    fn error_starts(db: &IsographDb<TestProfile>, file: &str) -> Vec<(ValidationError, usize)> {
        iso_literal_validation_errors_in_file(db, client(), path(file))
            .clone()
            .expect("the test inserted the file")
            .into_iter()
            .map(|error| (error.message, error.location.0.start as usize))
            .collect()
    }

    fn unknown_entity(name: &str) -> ValidationError {
        ValidationError::UnknownEntity(UnknownEntityError(entity(name)))
    }

    fn assert_unknown_selectables(errors: &[(ValidationError, String)], names: &[&str]) {
        assert_eq!(errors.len(), names.len());
        errors.iter().zip(names).for_each(|((error, text), name)| {
            assert!(
                matches!(
                    error,
                    ValidationError::UnknownSelectable(missing) if missing.record.to_string() == "Owner" && missing.field == name.intern().to::<SelectableName>()
                ),
                "{error:?}"
            );
            assert_eq!(text, name.dereference());
        });
    }

    fn directive_set_texts(errors: &[(ValidationError, String)]) -> Vec<&str> {
        errors
            .iter()
            .filter(|(error, _)| {
                matches!(
                    error,
                    ValidationError::DirectiveSet(_) | ValidationError::UnknownDirective(_)
                )
            })
            .map(|(_, text)| text.as_str())
            .collect()
    }

    #[test]
    fn an_unknown_type_argument_after_to_is_reported_at_its_name() {
        assert_eq!(
            errors_in("iso(`field Owner.first to Option<Missing>`)", &[]),
            (unknown_entity("Missing"), "Missing".to_owned()).wrap_vec()
        );
    }

    #[test]
    fn a_missing_type_in_a_parameter_is_reported_at_its_name() {
        assert_eq!(
            errors_in("iso(`field Owner.pages(after: Option<Cursor>)`)", &[]),
            (unknown_entity("Cursor"), "Cursor".to_owned()).wrap_vec()
        );
    }

    #[test]
    fn unresolved_type_arguments_in_declarations_are_reported_at_their_names() {
        assert_eq!(
            errors_in(
                "iso(`struct A(Option<Number>)`) iso(`struct B { x: Array<Side> }`) \
                 iso(`enum C { D(Result<E, F>) }`)",
                &[]
            ),
            vec![
                (unknown_entity("Side"), "Side".to_owned()),
                (unknown_entity("E"), "E".to_owned()),
                (unknown_entity("F"), "F".to_owned()),
            ]
        );
    }

    #[test]
    fn a_type_parameter_resolves_in_the_body_of_its_declaration() {
        assert!(errors_in("iso(`struct Handle<T>(T)`)", &[]).is_empty());
    }

    #[test]
    fn an_undefined_parent_entity_is_one_error_on_its_name() {
        assert_eq!(
            errors_in("iso(`field Ownr.x { a { b }, c }`)", &[]),
            (unknown_entity("Ownr"), "Ownr".to_owned()).wrap_vec()
        );
    }

    #[test]
    fn an_undefined_selection_is_an_error_on_its_field_name_and_stops_its_branch() {
        let errors = errors_in(
            "iso(`field Owner.x { nope { deeper }, displayName, nickname }`)",
            &[],
        );
        assert_unknown_selectables(errors.as_slice(), &["nope", "nickname"]);
    }

    #[test]
    fn an_aliased_selection_is_checked_by_its_field_name() {
        assert_eq!(
            errors_in("iso(`field Owner.x { alias: displayName }`)", &[]),
            vec![]
        );
        let errors = errors_in("iso(`field Owner.x { alias: nope }`)", &[]);
        assert_unknown_selectables(errors.as_slice(), &["nope"]);
    }

    fn too_many(
        field: &str,
        declared: usize,
        passed: usize,
        text: &str,
    ) -> (ValidationError, String) {
        (
            ValidationError::TooManyFieldArguments(isograph_compiler::TooManyFieldArguments {
                field: key("Owner", field),
                declared,
                passed,
            }),
            text.to_owned(),
        )
    }

    #[test]
    fn each_argument_past_the_last_definition_is_an_error_on_that_argument() {
        let fields = ("src/Fields.ts", "iso(`field Owner.whole(x: Number)`)");
        assert_eq!(
            errors_in("iso(`field Owner.a { whole(1, 2, 3) }`)", &[fields]),
            vec![too_many("whole", 1, 3, "2"), too_many("whole", 1, 3, "3")]
        );
    }

    #[test]
    fn an_argument_to_a_field_without_definitions_is_an_error_on_that_argument() {
        assert_eq!(
            errors_in("iso(`field Owner.x { displayName(1) }`)", &[]),
            too_many("displayName", 0, 1, "1").wrap_vec()
        );
    }

    #[test]
    fn too_many_arguments_are_not_reported_while_a_declared_variable_does_not_parse() {
        let fields = (
            "src/Fields.ts",
            "iso(`field Owner.whole(x: Number)`) iso(`field Owner.empty()`) iso(`field Owner.partial(x: Number, y Number)`) iso(`field Owner.failed(y Number)`)",
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { whole(1, 2) }`)", &[fields]),
            too_many("whole", 1, 2, "2").wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { empty(2) }`)", &[fields]),
            too_many("empty", 0, 1, "2").wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { partial(1, 2, 3) }`)", &[fields]),
            vec![]
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { failed(2, 3) }`)", &[fields]),
            vec![]
        );
    }

    #[test]
    fn a_missing_argument_is_not_reported_while_a_passed_argument_does_not_parse() {
        let missing = |variable: &str| {
            (
                ValidationError::MissingFieldArgument(isograph_compiler::MissingFieldArgument {
                    field: key("Owner", "both"),
                    variable: variable.intern().to(),
                }),
                "both".to_owned(),
            )
        };
        let fields = (
            "src/Fields.ts",
            "iso(`field Owner.both(x: Number, y: Number)`)",
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { both(1, 2) }`)", &[fields]),
            vec![]
        );
        assert_eq!(
            errors_in("iso(`field Owner.a { both(1) }`)", &[fields]),
            missing("y").wrap_vec()
        );
        for selection in ["both", "both()"] {
            assert_eq!(
                errors_in(
                    format!("iso(`field Owner.a {{ {selection} }}`)").as_str(),
                    &[fields]
                ),
                vec![missing("x"), missing("y")],
                "{selection}"
            );
        }
        for selection in ["both(1, : 2)", "both(: 2)"] {
            assert_eq!(
                errors_in(
                    format!("iso(`field Owner.a {{ {selection} }}`)").as_str(),
                    &[fields]
                ),
                vec![],
                "{selection}"
            );
        }
    }

    #[test]
    fn each_later_argument_definition_with_one_name_is_an_error_on_that_definition() {
        let duplicate = || {
            (
                ValidationError::DuplicateArgumentDefinition(
                    isograph_compiler::DuplicateArgumentDefinition {
                        owner: isograph_compiler::SelectionOwner::Field(key("Owner", "x")),
                        variable: "a".intern().to(),
                    },
                ),
                "a".to_owned(),
            )
        };
        assert_eq!(
            errors_in("iso(`field Owner.x(a: Number, b: Number)`)", &[]),
            vec![]
        );
        assert_eq!(
            errors_in("iso(`field Owner.x(a: Number, b: Number, a: String)`)", &[]),
            duplicate().wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`field Owner.x(a: Number, a: Number, a: Number)`)", &[]),
            vec![duplicate(), duplicate()]
        );
        assert_eq!(
            errors_in("iso(`field Owner.x(a: Number, a Number)`)", &[]),
            vec![]
        );
    }

    #[test]
    fn an_argument_definition_named_as_a_literal_is_an_error_on_its_name() {
        let literal = |name: &str| (ValidationError::LiteralArgumentName, name.to_owned());
        assert_eq!(
            errors_in(
                "iso(`field Owner.x(true: Number, a: Number, false: Number)`)",
                &[]
            ),
            vec![literal("true"), literal("false")]
        );
        assert_eq!(errors_in("iso(`field Owner.x(a: Number)`)", &[]), vec![]);
        assert_eq!(errors_in("iso(`field Owner.x(null: Number)`)", &[]), vec![]);
    }

    const ARGUMENT_FIELDS: (&str, &str) = (
        "src/Arguments.ts",
        "iso(`field Owner.limited(limit: Number)`)",
    );

    /// Returns the validation errors of `field Owner.x` with the selection
    /// set `body`, in a database that also holds `ARGUMENT_FIELDS`.
    fn argument_value_errors(body: &str) -> Vec<(ValidationError, String)> {
        errors_in(
            format!("iso(`field Owner.x {{ {body} }}`)").as_str(),
            &[ARGUMENT_FIELDS],
        )
    }

    #[test]
    fn a_literal_mismatch_is_at_the_literal() {
        for value in ["\"x\"", "true", "[1]"] {
            let errors = argument_value_errors(format!("limited({value})").as_str());
            assert_eq!(errors.len(), 1);
            assert!(matches!(errors[0].0, ValidationError::LiteralMismatch(_)));
            assert_eq!(errors[0].1, value);
        }
    }

    #[test]
    fn an_undeclared_variable_has_a_diagnostic_and_its_selection_has_a_hover() {
        let contents = "export const x = iso(`field Owner.x { limited(missing) }`)(() => 1)";
        let db = db_with(&[
            ("src/Owner.ts", OWNER),
            ARGUMENT_FIELDS,
            ("src/a.ts", contents),
        ]);
        let diagnostics = lsp_diagnostics_for_file(&db, client(), path("src/a.ts"))
            .as_ref()
            .expect("the fixture writes src/a.ts");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            diagnostics[0].message,
            "Undeclared variable `missing` in `Owner.x`."
        );
        let limited = lsp_types::Position::new(
            0,
            contents
                .find("limited")
                .expect("the fixture selects limited") as u32,
        );
        assert_eq!(
            hover_for_position(&db, client(), path("src/a.ts"), limited, |_| None).map(|hover| {
                match hover.contents {
                    lsp_types::HoverContents::Markup(markup) => markup.value,
                    contents => panic!("expected markup contents, got {contents:?}"),
                }
            }),
            "`field Owner.limited(limit: Number)`"
                .to_owned()
                .wrap_some()
        );
    }

    #[test]
    fn an_integer_larger_than_i64_fits_a_number_parameter() {
        assert!(argument_value_errors("limited(99999999999999999999)").is_empty());
    }

    #[test]
    fn a_selection_set_under_a_field_without_a_target_is_an_error_on_the_set() {
        assert_eq!(
            errors_in("iso(`field Owner.x { displayName { id } }`)", &[]),
            (
                ValidationError::SelectionSetOnFieldWithoutTarget(
                    SelectionSetOnFieldWithoutTargetError(key("Owner", "displayName"))
                ),
                "{ id }".to_owned()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_selection_through_to_selects_on_the_target() {
        let pet = "iso(`entity Pet`) iso(`field Pet.owner to Owner { id }`) iso(`field Pet.id`)";
        let errors = errors_in(
            "iso(`field Pet.card { owner { displayName, nope } }`)",
            &[("src/Pet.ts", pet)],
        );
        assert_unknown_selectables(errors.as_slice(), &["nope"]);
    }

    #[test]
    fn nothing_is_checked_under_an_undefined_target() {
        let pet = "iso(`entity Pet`) iso(`field Pet.owner to Ownr { id }`) iso(`field Pet.id`)";
        assert_eq!(
            errors_in(
                "iso(`field Pet.card { owner { nope }, id }`)",
                &[("src/Pet.ts", pet)]
            ),
            vec![]
        );
    }

    #[test]
    fn a_duplicated_entity_is_an_error_on_each_later_definition() {
        let duplicate =
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(entity("Pet")));
        let once = "iso(`entity Pet`)";
        let twice = "iso(`entity Pet`) iso(`entity Pet`)";
        assert_eq!(
            error_starts(&db_with(&[("src/a.ts", twice)]), "src/a.ts"),
            (
                duplicate.clone(),
                twice.rfind("Pet").expect("the fixture writes Pet")
            )
                .wrap_vec()
        );
        let db = db_with(&[("src/z.ts", twice), ("src/b.ts", once)]);
        assert_eq!(errors_of(&db, "src/b.ts", once), vec![]);
        assert_eq!(
            errors_of(&db, "src/z.ts", twice),
            vec![
                (duplicate.clone(), "Pet".to_owned()),
                (duplicate, "Pet".to_owned()),
            ]
        );
    }

    #[test]
    fn a_duplicated_field_is_an_error_on_each_later_definition() {
        let once = "iso(`field Owner.d`)";
        let duplicate = |file| {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
                DuplicateSelectableError {
                    key: key("Owner", "d"),
                    earlier: LiteralId {
                        client: client(),
                        path: path(file),
                        index: 0,
                    },
                    record: None,
                },
            ))
        };
        let twice = "iso(`field Owner.d`) iso(`field Owner.d`)";
        assert_eq!(
            error_starts(
                &db_with(&[("src/Owner.ts", OWNER), ("src/a.ts", twice)]),
                "src/a.ts"
            ),
            (
                duplicate("src/a.ts"),
                twice.rfind(".d").expect("the fixture writes Owner.d") + 1
            )
                .wrap_vec()
        );
        let db = db_with(&[
            ("src/z.ts", once),
            ("src/b.ts", once),
            ("src/Owner.ts", OWNER),
        ]);
        assert_eq!(errors_of(&db, "src/b.ts", once), vec![]);
        assert_eq!(
            errors_of(&db, "src/z.ts", once),
            (duplicate("src/b.ts"), "d".to_owned()).wrap_vec()
        );
    }

    #[test]
    fn a_loadable_checks_its_parameters_and_its_selection() {
        for (loadable, expected) in [
            (
                "() => missing",
                [("Field `Root.missing` is not defined.", "missing")].as_slice(),
            ),
            (
                "() => Root.page",
                [("Field `Root.Root` is not defined.", "Root")].as_slice(),
            ),
            (
                "() => page",
                [("Missing argument `size` for `Root.page`.", "page")].as_slice(),
            ),
            (
                "() => page(n)",
                [("Undeclared variable `n` in `fn`.", "n")].as_slice(),
            ),
            (" => page(n)", [].as_slice()),
            (
                "(n: Number, n: Number) => page(n)",
                [("`fn` declares `n` more than once.", "n")].as_slice(),
            ),
            (
                "(n: Missing) => page(n)",
                [("Entity `Missing` is not defined.", "Missing")].as_slice(),
            ),
            (
                "(true: Boolean) => page(1)",
                [
                    ("Naming variables `true` or `false` is not allowed.", "true"),
                    ("The parameter `true` is not used.", "true"),
                ]
                .as_slice(),
            ),
            (
                "(n: String ]) => page(n)",
                [(
                    "`Root.page` expects `Number`, but `fn` declares `n` as `String`.",
                    "n",
                )]
                .as_slice(),
            ),
            (
                "(n: Number) => page(1)",
                [("The parameter `n` is not used.", "n")].as_slice(),
            ),
            (
                "(n: Number) => page(1 n)",
                [("The parameter `n` is not used.", "n")].as_slice(),
            ),
            ("(n: Number) => page(n)", [].as_slice()),
        ] {
            let contents = format!("iso(`fn{loadable}`)");
            let errors = errors_in(
                contents.as_str(),
                &[("src/page.ts", "iso(`field Root.page(size: Number)`)")],
            );
            assert!(
                errors
                    .iter()
                    .map(|(error, text)| (error.to_string(), text.as_str()))
                    .eq(expected
                        .iter()
                        .map(|(message, text)| (message.to_string(), text.dereference()))),
                "{loadable}: {errors:?}"
            );
        }
    }

    #[test]
    fn a_loadable_in_a_field_checks_its_parameters_and_its_selection() {
        for (selections, expected) in [
            (
                "fn() => missing",
                [("Field `Root.missing` is not defined.", "missing")].as_slice(),
            ),
            (
                "fn(n: Number) => terms",
                [
                    ("Missing argument `size` for `Root.terms`.", "terms"),
                    ("The parameter `n` is not used.", "n"),
                ]
                .as_slice(),
            ),
            (
                "fn() => terms(n)",
                [("Undeclared variable `n` in `Root.page`.", "n")].as_slice(),
            ),
            (
                "fn(count: Number) => terms(count)",
                [("`Root.page` declares `count` more than once.", "count")].as_slice(),
            ),
            (
                "fn(count: String) => named(count, 1)",
                [("`Root.page` declares `count` more than once.", "count")].as_slice(),
            ),
            (
                "fn(n: Number, n: Number) => terms(n)",
                [("`Root.page` declares `n` more than once.", "n")].as_slice(),
            ),
            (
                "fn(n: String) => terms(n)",
                [(
                    "`Root.terms` expects `Number`, but `Root.page` declares `n` as `String`.",
                    "n",
                )]
                .as_slice(),
            ),
            (
                "fn(n: Missing) => terms(1)",
                [
                    ("Entity `Missing` is not defined.", "Missing"),
                    ("The parameter `n` is not used.", "n"),
                ]
                .as_slice(),
            ),
            (
                "fn(true: Boolean) => terms(1)",
                [
                    ("Naming variables `true` or `false` is not allowed.", "true"),
                    ("The parameter `true` is not used.", "true"),
                ]
                .as_slice(),
            ),
            (
                "terms(1), fn() => terms(count)",
                [(
                    "A field with name or alias `terms` has already been defined",
                    "terms",
                )]
                .as_slice(),
            ),
            ("fn(n: Number) =>", [].as_slice()),
            ("later: fn(n: Number) => { terms(n) }", [].as_slice()),
            ("later: fn() => { terms(count) }", [].as_slice()),
            (
                "fn(n: Number) => { terms(n) }",
                [(
                    "This selection needs an alias, like `details: ...`.",
                    "fn(n: Number) => { terms(n) }",
                )]
                .as_slice(),
            ),
            (
                "fn(n: Number) => home { terms(n), named(\"a\", count) }",
                [].as_slice(),
            ),
            (
                "fn(n: Number) => terms(n), later: fn(n: String) => named(n, count)",
                [].as_slice(),
            ),
            (
                "fn(n: Number) => terms(n), later: fn(n: Number) => terms(count)",
                [("The parameter `n` is not used.", "n")].as_slice(),
            ),
        ] {
            let contents = format!("iso(`field Root.page(count: Number) {{ {selections} }}`)");
            let mut errors = errors_in(
                contents.as_str(),
                &[(
                    "src/terms.ts",
                    "iso(`field Root.terms(size: Number)`) iso(`field Root.named(name: String, size: Number)`) iso(`field Root.home to Root`)",
                )],
            )
            .into_iter()
            .map(|(error, text)| (error.to_string(), text))
            .collect::<Vec<_>>();
            errors.sort();
            assert_eq!(
                errors,
                expected
                    .iter()
                    .map(|(message, text)| (message.to_string(), text.to_string()))
                    .collect::<Vec<_>>(),
                "{selections}"
            );
        }
    }

    #[test]
    fn a_loadable_reads_the_record_and_the_type_parameters_around_it() {
        assert_eq!(
            errors_in(
                "iso(`field<T> Box<T>.page(value: T) { some: fn(other: T) => both<T>(value, other) }`)",
                &[(
                    "src/box.ts",
                    "iso(`struct Box<T> { value: T }`) iso(`field<T> Box<T>.both<U>(a: T, b: U)`)",
                )],
            ),
            vec![]
        );
    }

    #[test]
    fn a_function_in_a_field_declares_type_parameters() {
        let errors = |selection: &str| {
            errors_in(
                format!("iso(`field<T> Box<T>.page(value: T) {{ load: {selection} }}`)").as_str(),
                &[(
                    "src/box.ts",
                    "iso(`struct Box<T> { value: T }`) iso(`field<T> Box<T>.both<U>(a: T, b: U)`)",
                )],
            )
        };
        for selection in [
            "fn<U>(key: U) => both<U>(value, key)",
            "fn<U>(key: U) => fn() => { both<U>(value, key) }",
            "fn() => fn<U>(key: U) => both<U>(value, key)",
            "fn<U>(key: U) => both<U>(value, key), other: fn<U>(key: U) => both<U>(value, key)",
        ] {
            assert_eq!(errors(selection), vec![], "{selection}");
        }
        let name = |name: &str| name.intern().to();
        for (selection, error, text) in [
            (
                "fn<T>(key: T) => both<T>(value, key)",
                ValidationError::DuplicateTypeParameter(name("T")),
                "T",
            ),
            (
                "fn<U>(key: U) => fn<U>(other: U) => { a: both<U>(value, key), b: both<U>(value, other) }",
                ValidationError::DuplicateTypeParameter(name("U")),
                "U",
            ),
            (
                "fn<U>() => both<T>(value, value)",
                ValidationError::UnusedLoadableTypeParameter(name("U")),
                "U",
            ),
        ] {
            assert!(
                errors(selection).contains(&(error, text.to_owned())),
                "{selection}: {:?}",
                errors(selection)
            );
        }
    }

    #[test]
    fn a_record_struct_declaration_resolves_its_keys() {
        assert_eq!(
            errors_in("iso(`struct Range { from: Number }`)", &[]),
            vec![]
        );
    }

    #[test]
    fn each_later_variant_is_a_duplicate_even_when_the_first_has_trailing_text() {
        let contents = "iso(`enum Size { Compact Full, Compact, Compact }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let duplicate = ValidationError::DuplicateVariant("Compact".intern().to());
        assert_eq!(
            error_starts(db.reference(), "src/a.ts"),
            contents
                .match_indices("Compact")
                .skip(1)
                .map(|(start, _)| (duplicate.clone(), start))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            duplicate.to_string(),
            "This enum declares the variant `Compact` more than once."
        );
    }

    #[test]
    fn an_enum_can_name_a_field_parameter_type() {
        assert!(
            errors_in(
                "iso(`field Owner.paint(size: Size)`)",
                &[("src/Size.ts", "iso(`enum Size { Compact, Full }`)")]
            )
            .is_empty()
        );
    }

    #[test]
    fn a_struct_is_a_valid_target_and_parent() {
        assert!(
            errors_in(
                "iso(`field Cursor.x to Cursor`)",
                &[("src/Cursor.ts", "iso(`struct Cursor(String)`)")]
            )
            .is_empty()
        );
    }

    const PAGE: &str = "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name to User`) iso(`field Root.Page { user { name } }`)";

    #[test]
    fn the_braces_of_a_loadable_are_checked_as_in_a_field() {
        for (body, expected) in [
            ("{ friend(n) }", [].as_slice()),
            (
                "{ friend(m), missing }",
                [
                    ("Undeclared variable `m` in `fn`.", "m"),
                    ("Field `User.missing` is not defined.", "missing"),
                    ("The parameter `n` is not used.", "n"),
                ]
                .as_slice(),
            ),
            (
                "{ friend(n), friend(n) }",
                [(
                    "A field with name or alias `friend` has already been defined",
                    "friend",
                )]
                .as_slice(),
            ),
            (
                "{ friend(n), { name } }",
                [(
                    "This selection needs an alias, like `details: ...`.",
                    "{ name }",
                )]
                .as_slice(),
            ),
        ] {
            let contents = format!("iso(`fn(n: Number) => user {body}`)");
            let errors = errors_in(
                contents.as_str(),
                &[(
                    "src/user.ts",
                    "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field User.friend(n: Number)`)",
                )],
            );
            assert_eq!(
                errors
                    .iter()
                    .map(|(error, text)| (error.to_string(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .map(|(message, text)| ((*message).to_owned(), *text))
                    .collect::<Vec<_>>(),
                "{body}"
            );
        }
    }

    #[test]
    fn a_loadable_checks_its_type_parameters() {
        for (loadable, expected) in [
            ("<T>(item: T) => keep<T>(item)", [].as_slice()),
            ("<T>() => empty<T>", [].as_slice()),
            (
                "<T>() => page",
                [("The type parameter `T` is not used.", "T")].as_slice(),
            ),
            (
                "<T, T>() => empty<T>",
                [("The type parameter `T` is declared more than once.", "T")].as_slice(),
            ),
            (
                "<User>() => empty<User>",
                [("The type parameter `User` has the name of a type, so the name would refer to two types.", "User")].as_slice(),
            ),
        ] {
            let contents = format!("iso(`fn{loadable}`)");
            let errors = errors_in(
                contents.as_str(),
                &[(
                    "src/page.ts",
                    "iso(`entity User`) iso(`field Root.page`) iso(`field Root.empty<T> to Array<T>`) iso(`field Root.keep<T>(item: T)`)",
                )],
            );
            assert_eq!(
                errors
                    .iter()
                    .map(|(error, text)| (error.to_string(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .map(|(message, text)| ((*message).to_owned(), *text))
                    .collect::<Vec<_>>(),
                "{loadable}"
            );
        }
    }

    #[test]
    fn the_set_of_a_loadable_selects_from_root() {
        for (selection, expected) in [
            ("{}", [].as_slice()),
            ("{ page, details: { page } }", [].as_slice()),
            (
                "{ missing }",
                [("Field `Root.missing` is not defined.", "missing")].as_slice(),
            ),
            (
                "{ page, { page } }",
                [(
                    "This selection needs an alias, like `details: ...`.",
                    "{ page }",
                )]
                .as_slice(),
            ),
            (
                "when Some { page }",
                [(
                    "`Root` is an opaque entity, so it has no variant `Some`.",
                    "Some",
                )]
                .as_slice(),
            ),
        ] {
            let contents = format!("iso(`fn() => {selection}`)");
            let errors = errors_in(
                contents.as_str(),
                &[("src/page.ts", "iso(`field Root.page`)")],
            );
            assert_eq!(
                errors
                    .iter()
                    .map(|(error, text)| (error.to_string(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .map(|(message, text)| ((*message).to_owned(), *text))
                    .collect::<Vec<_>>(),
                "{selection}"
            );
        }
    }

    #[test]
    fn a_page_and_its_loadable_have_no_error() {
        assert_eq!(
            errors_in([PAGE, "iso(`fn() => Page`)"].join(" ").as_str(), &[]),
            vec![]
        );
    }

    #[test]
    fn a_loadable_on_a_field_declared_with_to_has_no_error() {
        assert_eq!(
            errors_in([PAGE, "iso(`fn() => user`)"].join(" ").as_str(), &[]),
            vec![]
        );
    }

    #[test]
    fn a_field_declared_with_to_is_selected_with_or_without_a_selection_set() {
        assert_eq!(
            errors_in(
                [
                    PAGE,
                    "iso(`field Root.Other { user, user2: user { name { name } } }`)"
                ]
                .join(" ")
                .as_str(),
                &[]
            ),
            vec![]
        );
    }

    #[test]
    fn each_message_names_the_reference() {
        let messages = errors_in(
            "iso(`field Ownr.a`) iso(`field Owner.b { nope, displayName { id } }`) iso(`entity Owner`)",
            &[],
        )
        .into_iter()
        .map(|(error, _)| error.to_string())
        .collect::<Vec<String>>();
        assert_eq!(
            messages,
            vec![
                "Entity `Ownr` is not defined.",
                "Field `Owner.nope` is not defined.",
                "Field `Owner.displayName` has no target to select into.",
                "Entity `Owner` is defined more than once.",
            ]
        );
    }

    #[test]
    fn pet_demo_like_source_only_literals_have_no_diagnostics() {
        let files = [
            (
                "src/Owner.ts",
                "export const Owner = iso(`entity Owner`)\nexport const displayName = iso(`field Owner.displayName \"How the owner signs.\"`)(() => 1)\nexport const OwnerBadge = iso(`field Owner.OwnerBadge { displayName }`)(() => 1)",
            ),
            (
                "src/Pet.ts",
                "export const Pet = iso(`entity Pet`)\nexport const id = iso(`field Pet.id`)(() => 1)\nexport const owner = iso(`field Pet.owner to Owner { id }`)(() => 1)",
            ),
            (
                "src/Card.ts",
                "export const card = iso(`field Pet.card(id: String) { owner { displayName, OwnerBadge }, id }`)(() => 1)",
            ),
        ];
        let db = db_with(&files);
        for (file, _) in files {
            assert_eq!(
                lsp_diagnostics_for_file(&db, client(), path(file)).clone(),
                Vec::new().wrap_some(),
                "{file}"
            );
        }
    }

    #[test]
    fn parse_errors_come_before_validation_errors() {
        let db = db_with(&[(
            "src/a.ts",
            "export const x = iso(`field Ownr.x { ) }`)(() => 1)",
        )]);
        let messages = lsp_diagnostics_for_file(&db, client(), path("src/a.ts"))
            .clone()
            .expect("the test inserted src/a.ts")
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect::<Vec<String>>();
        assert_eq!(
            messages,
            vec![
                "Unexpected ')'".to_owned(),
                "Entity `Ownr` is not defined.".to_owned(),
            ]
        );
    }

    #[test]
    fn a_declaration_that_does_not_parse_has_no_validation_errors() {
        for contents in ["iso(`field Ownr.`)", "iso(`fn`)", "iso(`  `)"] {
            assert_eq!(errors_in(contents, &[]), Vec::new(), "{contents:?}");
            let db = db_with(&[("src/a.ts", contents)]);
            assert!(
                !isograph_compiler::iso_literal_parse_errors_in_file(
                    &db,
                    client(),
                    path("src/a.ts")
                )
                .as_ref()
                .expect("the test inserted src/a.ts")
                .is_empty(),
                "{contents:?}"
            );
        }
    }

    #[test]
    fn a_directive_on_a_loadable_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`fn() => Page @loadable`)", &[]);
        assert_eq!(directive_set_texts(&errors), "@loadable".wrap_vec());
    }

    #[test]
    fn a_directive_on_an_entity_is_a_directive_set_error() {
        let contents = "iso(`entity Owner @bar`)";
        let db = db_with(&[("src/Owner.ts", contents)]);
        let errors = errors_of(&db, "src/Owner.ts", contents);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@bar".wrap_vec());
    }

    #[test]
    fn a_record_key_accepts_only_the_id_directive() {
        let errors = errors_in("iso(`struct User { a: Number @foo, b: Number @id }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].1, "@foo");
        assert_eq!(
            errors[0].0.to_string(),
            "Record keys do not accept the directive `@foo`."
        );
    }

    #[test]
    fn an_entity_with_an_invalid_directive_is_still_defined() {
        let selecting = "iso(`field Owner.x`)";
        let db = db_with(&[
            ("src/Owner.ts", "iso(`entity Owner @bar`)"),
            ("src/x.ts", selecting),
        ]);
        assert_eq!(errors_of(&db, "src/x.ts", selecting), vec![]);
        let owner = lsp_types::Position::new(
            0,
            selecting.find("Owner").expect("the fixture names Owner") as u32,
        );
        assert_eq!(
            hover_for_position(&db, client(), path("src/x.ts"), owner, |_| None).map(|hover| {
                match hover.contents {
                    lsp_types::HoverContents::Markup(markup) => markup.value,
                    contents => panic!("expected markup contents, got {contents:?}"),
                }
            }),
            "entity **Owner**".to_owned().wrap_some()
        );
    }

    #[test]
    fn a_directive_on_a_field_declaration_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`field Root.Page @updatable { x }`)", &[]);
        assert_eq!(directive_set_texts(&errors), "@updatable".wrap_vec());
        let errors = errors_in("iso(`field Owner.x @loadable { displayName }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@loadable".wrap_vec());
    }

    #[test]
    fn an_unknown_directive_on_a_selection_of_a_defined_field_is_one_error() {
        let errors = errors_in("iso(`field Owner.x { displayName @loadable }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@loadable".wrap_vec());
    }

    #[test]
    fn two_unknown_directives_on_a_selection_are_one_error_on_the_first() {
        let errors = errors_in("iso(`field Owner.x { displayName @a @b }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@a".wrap_vec());
    }

    #[test]
    fn a_directive_on_a_selection_of_an_undefined_field_is_reported_before_the_unknown_field() {
        let errors = errors_in("iso(`field Owner.x { missing @loadable }`)", &[]);
        assert_eq!(errors.len(), 2);
        assert_eq!(directive_set_texts(&errors[..1]), "@loadable".wrap_vec());
        assert_unknown_selectables(&errors[1..], &["missing"]);
    }

    #[test]
    fn an_invalid_directive_list_is_no_parse_error_and_one_validation_error() {
        let literal = "field Owner.x @updatable { displayName }";
        assert_eq!(isograph_parser::parse_iso_literal(literal).errors, vec![]);
        let errors = errors_in(&format!("iso(`{literal}`)"), &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@updatable".wrap_vec());
    }

    const ROOT: (&str, &str) = ("src/Root.ts", "iso(`field Root.user`)");

    #[test]
    fn disposable_on_a_field_declaration_has_no_error() {
        assert_eq!(
            errors_in("iso(`field Root.Header @disposable { user }`)", &[ROOT]),
            vec![]
        );
    }

    #[test]
    fn disposable_with_an_argument_is_an_error_on_the_directive_list() {
        let expected = errors_in("iso(`field Owner.x @disposable(true)`)", &[]);
        assert_eq!(
            directive_set_texts(&expected),
            "@disposable(true)".wrap_vec()
        );
        for argument in ["1", "1.0", "1e0", "99999999999999999999"] {
            let directive = format!("@disposable({argument})");
            let errors = errors_in(format!("iso(`field Owner.x {directive}`)").as_str(), &[]);
            assert_eq!(errors, (expected[0].0.clone(), directive).wrap_vec());
        }
    }

    #[test]
    fn a_directive_list_is_not_judged_while_an_argument_does_not_parse() {
        for directives in ["@disposable(1, : 2)", "@disposable(: 2)", "@updatable(: 2)"] {
            let errors = errors_in(
                format!("iso(`field Root.Header {directives} {{ user }}`)").as_str(),
                &[ROOT],
            );
            assert_eq!(errors, vec![], "{directives}");
        }
    }

    #[test]
    fn disposable_on_a_loadable_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`fn() => HomePage @disposable`)", &[ROOT]);
        assert_eq!(directive_set_texts(&errors), "@disposable".wrap_vec());
    }

    #[test]
    fn disposable_on_a_selection_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`field Root.Header { user @disposable }`)", &[ROOT]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@disposable".wrap_vec());
    }
}
