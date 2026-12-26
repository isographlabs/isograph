use std::collections::BTreeMap;

use common_lang_types::RelativePathToSourceFile;
use intern::string_key::StringKey;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, IsographDb, compiler_errors_in_file,
    file_contents, name_location, parsed_iso_literal, plugin_file_errors,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::markdown::document_iso_literals;
use crate::{LineIndex, iso_literal_line_index};

const DIAGNOSTIC_SOURCE: &str = "isograph";

#[derive(Clone, Debug, PartialEq)]
pub struct FileDiagnostic {
    range: lsp_types::Range,
    message: StringKey,
    related_information: Vec<(&'static str, DefinitionLocation)>,
}

pub fn diagnostic(range: lsp_types::Range, message: String) -> lsp_types::Diagnostic {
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
        location: impl Fn(DefinitionLocation) -> Option<lsp_types::Location>,
    ) -> lsp_types::Diagnostic {
        let related_information = self
            .related_information
            .into_iter()
            .filter_map(|(message, definition)| {
                lsp_types::DiagnosticRelatedInformation {
                    location: location(definition)?,
                    message: message.to_owned(),
                }
                .wrap_some()
            })
            .collect::<Vec<_>>();
        lsp_types::Diagnostic {
            related_information: (!related_information.is_empty())
                .to_option()
                .map(|()| related_information),
            ..diagnostic(self.range, self.message.to_string())
        }
    }
}

#[memo]
pub fn lsp_diagnostics_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic>> {
    let errors = match compiler_errors_in_file(db, client, path).as_ref()? {
        Ok(errors) => errors,
        Err(error) => {
            return FileDiagnostic {
                // LSP has no diagnostic without a range.
                range: lsp_types::Range::default(),
                message: error.message,
                related_information: Vec::new(),
            }
            .wrap_vec()
            .wrap_some();
        }
    };
    if errors.is_empty() {
        return Vec::new().wrap_some();
    }
    // An error can be after the last literal, where `iso_literal_line_index`
    // ends.
    let line_index = LineIndex::new(file_contents(db, client, path).as_ref()?);
    errors
        .iter()
        .map(|error| FileDiagnostic {
            range: line_index.range(error.location),
            message: error.message,
            related_information: error
                .related_information
                .iter()
                .map(|related| {
                    let location = name_location(db, related.literal, related.span.0)
                        .expect("an error names only literals that exist");
                    (related.message, location)
                })
                .collect(),
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

/// Returns the errors that the plugins found in their files.
#[memo]
pub fn lsp_diagnostics_for_plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<FileDiagnostic>> {
    plugin_file_errors(db, client)
        .iter()
        .map(|(path, errors)| {
            let text = file_contents(db, client, path.dereference());
            let line_index = LineIndex::new(text.as_deref().unwrap_or_default());
            let diagnostics = errors
                .iter()
                .map(|error| FileDiagnostic {
                    range: line_index.range(error.location),
                    message: error.message,
                    related_information: Vec::new(),
                })
                .collect();
            (path.dereference(), diagnostics)
        })
        .collect()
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
                    range: line_index
                        .range(error.location.in_file(literal.iso_literal_start_index)),
                    message: error.message,
                    related_information: Vec::new(),
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use crate::test_profile::{db_with, source_path};
    use common_lang_types::RelativePathToSourceFile;
    use intern::Lookup;
    use isograph_compiler::{ClientId, iso_literal_parse_errors_in_file};
    use prelude::Postfix;

    use super::lsp_diagnostics_for_file;

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn diagnostics_of(contents: &str) -> Vec<super::FileDiagnostic> {
        let mut db = db_with(&[]);
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, contents.to_owned());
        lsp_diagnostics_for_file(&db, client(), path)
            .clone()
            .expect("the test interned this path")
    }

    #[test]
    fn missing_file_has_no_diagnostics() {
        let db = db_with(&[]);
        let path = intern_path("src/a.ts");
        assert_eq!(lsp_diagnostics_for_file(&db, client(), path).as_ref(), None);
    }

    #[test]
    fn a_variable_error_is_published_at_the_selection_in_the_declaring_file() {
        let mut db = db_with(&[]);
        let schema = intern_path("src/a.ts");
        let page = intern_path("src/b.ts");
        db.insert_disk_file(
            schema,
            "export const User = iso(`entity User`)(); export const user = iso(`field Root.user(id: String) to User`)(() => null); iso(`fn() => Page`)".to_owned(),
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
                .map(|diagnostic| (diagnostic.message.lookup(), diagnostic.range))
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
        let mut db = db_with(&[]);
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
                .map(|diagnostic| diagnostic.message)
                .collect::<Vec<_>>(),
            errors.iter().map(|error| error.message).collect::<Vec<_>>()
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
            "export const x = iso(`field Pet.x { id ) }`)(() => 1); export const Pet = iso(`entity Pet`)(); export const id = iso(`field Pet.id`)(() => 1)",
        );
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.lookup())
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
    fn an_error_after_the_last_literal_is_on_its_line() {
        let diagnostics = diagnostics_of("iso(`struct X(String)`);\n/*");
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.range)
                .collect::<Vec<_>>(),
            lsp_types::Range::new(
                lsp_types::Position::new(1, 2),
                lsp_types::Position::new(1, 2)
            )
            .wrap_vec()
        );
    }

    #[test]
    fn an_unknown_directive_is_reported_on_its_directive_list() {
        let contents = "export const Pet = iso(`entity Pet`)(); export const id = iso(`field Pet.id`)(() => 1); export const f = iso(`field Pet.f @component { id }`)(() => 1)";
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
        let plain = diagnostics_of("'';iso(`fn`)");
        let wide = diagnostics_of("'😀';iso(`fn`)");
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
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{
        ClientId, IsographDb, LiteralId, iso_literal_validation_errors_in_file,
    };
    use prelude::Postfix;

    use super::lsp_diagnostics_for_file;
    use crate::hover::hover_for_position;
    use crate::test_profile::{TestProfile, db_with, source_path};

    const OWNER: &str = "iso(`entity Owner`) iso(`field Owner.displayName`)";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    /// Returns each validation error of `src/a.ts`, whose text is `contents`,
    /// and the text that the error's span covers. The database also holds
    /// `OWNER` in `src/Owner.ts` and the files in `others`.
    fn errors_in(contents: &str, others: &[(&str, &str)]) -> Vec<(String, String)> {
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
    ) -> Vec<(String, String)> {
        iso_literal_validation_errors_in_file(db, client(), path(file))
            .clone()
            .expect("the test inserted the file")
            .into_iter()
            .map(|error| {
                (
                    error.message.to_string(),
                    contents[error.location.0.as_usize_range()].to_owned(),
                )
            })
            .collect()
    }

    /// Returns each validation error of `file` and the start of its span.
    fn error_starts(db: &IsographDb<TestProfile>, file: &str) -> Vec<(String, usize)> {
        iso_literal_validation_errors_in_file(db, client(), path(file))
            .clone()
            .expect("the test inserted the file")
            .into_iter()
            .map(|error| (error.message.to_string(), error.location.0.start as usize))
            .collect()
    }

    fn unknown_entity(name: &str) -> String {
        format!("Entity `{name}` is not defined.")
    }

    fn assert_unknown_selectables(errors: &[(String, String)], names: &[&str]) {
        assert!(
            errors.iter().cloned().eq(names.iter().map(|name| (
                format!("Field `Owner.{name}` is not defined."),
                name.to_string()
            ))),
            "{errors:?}"
        );
    }

    fn directive_set_texts(errors: &[(String, String)]) -> Vec<&str> {
        errors
            .iter()
            .filter(|(error, _)| error.contains(" do not accept the directive "))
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

    fn too_many(field: &str, declared: usize, passed: usize, text: &str) -> (String, String) {
        (
            format!("Too many arguments for `Owner.{field}`. Expected {declared}, got {passed}."),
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
                format!("Missing argument `{variable}` for `Owner.both`."),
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
                "`Owner.x` declares `a` more than once.".to_owned(),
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
        let literal = |name: &str| {
            (
                "Naming variables `true` or `false` is not allowed.".to_owned(),
                name.to_owned(),
            )
        };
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
    fn argument_value_errors(body: &str) -> Vec<(String, String)> {
        errors_in(
            format!("iso(`field Owner.x {{ {body} }}`)").as_str(),
            &[ARGUMENT_FIELDS],
        )
    }

    #[test]
    fn a_literal_mismatch_is_at_the_literal() {
        for (value, found) in [("\"x\"", "String"), ("true", "Boolean"), ("[1]", "Array")] {
            assert_eq!(
                argument_value_errors(format!("limited({value})").as_str()),
                [(
                    format!("A value of type `{found}` does not fit `Number`."),
                    value.to_owned()
                )]
            );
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
                "Field `Owner.displayName` has no target to select into.".to_owned(),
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
        let duplicate = "Entity `Pet` is defined more than once.".to_owned();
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
        let duplicate = "Field `Owner.d` is defined more than once.".to_owned();
        let earlier_literals = |db: &IsographDb<TestProfile>, file: &str| {
            iso_literal_validation_errors_in_file(db, client(), path(file))
                .iter()
                .flatten()
                .flat_map(|error| error.related_information.iter())
                .map(|related| related.literal)
                .collect::<Vec<_>>()
        };
        let first_of = |file| LiteralId {
            client: client(),
            path: path(file),
            index: 0,
        };
        let twice = "iso(`field Owner.d`) iso(`field Owner.d`)";
        let db = db_with(&[("src/Owner.ts", OWNER), ("src/a.ts", twice)]);
        assert_eq!(
            error_starts(&db, "src/a.ts"),
            (
                duplicate.clone(),
                twice.rfind(".d").expect("the fixture writes Owner.d") + 1
            )
                .wrap_vec()
        );
        assert_eq!(
            earlier_literals(&db, "src/a.ts"),
            first_of("src/a.ts").wrap_vec()
        );
        let db = db_with(&[
            ("src/z.ts", once),
            ("src/b.ts", once),
            ("src/Owner.ts", OWNER),
        ]);
        assert_eq!(errors_of(&db, "src/b.ts", once), vec![]);
        assert_eq!(
            errors_of(&db, "src/z.ts", once),
            (duplicate, "d".to_owned()).wrap_vec()
        );
        assert_eq!(
            earlier_literals(&db, "src/z.ts"),
            first_of("src/b.ts").wrap_vec()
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
            assert_eq!(
                errors
                    .iter()
                    .map(|(error, text)| (error.as_str(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected,
                "{loadable}"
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
            );
            errors.sort();
            assert_eq!(
                errors
                    .iter()
                    .map(|(error, text)| (error.as_str(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected,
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
        for (selection, error, text) in [
            (
                "fn<T>(key: T) => both<T>(value, key)",
                "The type parameter `T` is declared more than once.",
                "T",
            ),
            (
                "fn<U>(key: U) => fn<U>(other: U) => { a: both<U>(value, key), b: both<U>(value, other) }",
                "The type parameter `U` is declared more than once.",
                "U",
            ),
            (
                "fn<U>() => both<T>(value, value)",
                "The type parameter `U` is not used.",
                "U",
            ),
        ] {
            assert!(
                errors(selection).contains(&(error.to_owned(), text.to_owned())),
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
        let duplicate = "This enum declares the variant `Compact` more than once.";
        assert_eq!(
            error_starts(db.reference(), "src/a.ts"),
            contents
                .match_indices("Compact")
                .skip(1)
                .map(|(start, _)| (duplicate.to_owned(), start))
                .collect::<Vec<_>>()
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
                    .map(|(error, text)| (error.as_str(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected,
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
                    .map(|(error, text)| (error.as_str(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected,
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
                    .map(|(error, text)| (error.as_str(), text.as_str()))
                    .collect::<Vec<_>>(),
                expected,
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
        .map(|(error, _)| error)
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
                "export const Owner = iso(`entity Owner`)()\nexport const displayName = iso(`field Owner.displayName @description(\"How the owner signs.\")`)(() => 1)\nexport const OwnerBadge = iso(`field Owner.OwnerBadge { displayName }`)(() => 1)",
            ),
            (
                "src/Pet.ts",
                "export const Pet = iso(`entity Pet`)()\nexport const id = iso(`field Pet.id`)(() => 1)\nexport const owner = iso(`field Pet.owner to Owner { id }`)(() => 1)",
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
            .collect::<Vec<_>>();
        assert_eq!(
            messages,
            ["Unexpected ')'", "Entity `Ownr` is not defined."]
        );
    }

    #[test]
    fn a_declaration_that_does_not_parse_has_no_validation_errors() {
        for contents in ["iso(`field Ownr.`)", "iso(`fn`)"] {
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
    fn every_place_of_a_description_accepts_the_directive() {
        for literal in [
            r#"field Owner.x @description("d")"#,
            r#"entity Pet @description("d")"#,
            r#"struct User @description("d") { a: Number }"#,
            r#"struct Name(String) @description("d")"#,
            r#"enum Size @description("d") { Compact }"#,
            r#"struct User { a: Number @description("d") @id }"#,
            r#"enum Size { Compact @description("d") }"#,
            r#"field Owner.x(size: Number @description("d"))"#,
        ] {
            let errors = errors_in(format!("iso(`{literal}`)").as_str(), &[]);
            assert_eq!(errors, vec![], "{literal}");
        }
    }

    #[test]
    fn a_selection_and_a_fn_accept_no_description() {
        for literal in [
            r#"field Owner.x { displayName @description("d") }"#,
            r#"fn(owner: Owner) => displayName @description("d")"#,
        ] {
            let errors = errors_in(format!("iso(`{literal}`)").as_str(), &[]);
            assert_eq!(
                directive_set_texts(&errors),
                r#"@description("d")"#.wrap_vec(),
                "{literal}"
            );
        }
    }

    #[test]
    fn a_file_of_the_project_accepts_the_readonly_directive() {
        for (file, contents) in [
            ("src/a.iso", "enum Choice<T> @readonly { None, Some(T) }"),
            ("src/a.ts", "iso(`entity Page @readonly`)"),
            ("src/a.ts", "iso(`field String.page @readonly`)"),
        ] {
            let db = db_with(&[(file, contents)]);
            assert_eq!(errors_of(&db, file, contents), [], "{file}");
        }
    }

    #[test]
    fn a_built_in_entity_is_defined_before_an_entity_in_a_file_with_an_earlier_path() {
        let (_, built_ins) = isograph_compiler::built_ins_file();
        for (name, message) in [
            ("String", "Entity `String` is defined more than once."),
            (
                "STRING",
                "The names of the entities `STRING` and `String` differ only in case.",
            ),
        ] {
            let text = format!("struct {name}(Number)");
            // `A` sorts before `_`.
            let db = db_with(&[("A.iso", text.as_str())]);
            assert_eq!(
                errors_of(&db, "A.iso", text.as_str()),
                (message.to_owned(), name.to_owned()).wrap_vec()
            );
            assert_eq!(
                errors_of(&db, "__isograph/sources/built_ins.iso", built_ins.as_str()),
                []
            );
        }
    }

    #[test]
    fn the_readonly_directive_is_used_once_and_without_arguments() {
        assert_eq!(
            errors_in("iso(`entity Page @readonly(1) @readonly`)", &[]),
            [
                (
                    "Too many arguments for `@readonly`. Expected 0, got 1.",
                    "1",
                ),
                (
                    "The directive `@readonly` is written more than once.",
                    "@readonly",
                ),
            ]
            .map(|(message, text)| (message.to_owned(), text.to_owned()))
        );
    }

    #[test]
    fn an_entity_whose_type_the_host_language_does_not_provide_cannot_be_provided() {
        for (file, text, message) in [
            (
                "src/a.iso",
                "entity Foo @provided",
                "The host language does not provide a type for `Foo`.",
            ),
            (
                "src/a.ts",
                "export const Foo = iso(`entity Foo @provided`)<string>();",
                "The iso call gives `Foo` its type, so the directive `@provided` cannot be used here.",
            ),
            (
                "src/a.iso",
                "struct Foo @provided { a: Number }",
                "`struct` declarations do not accept the directive `@provided`.",
            ),
        ] {
            let db = db_with(&[(file, text)]);
            assert_eq!(
                errors_of(&db, file, text),
                (message.to_owned(), "@provided".to_owned()).wrap_vec(),
                "{text}"
            );
        }
    }

    #[test]
    fn only_an_entity_and_a_field_accept_the_readonly_directive() {
        for (literal, target) in [
            ("field Owner.x(size: Number @readonly)", "Parameters"),
            ("struct Page { a: Number @readonly }", "Record keys"),
            ("enum Page { Small @readonly }", "Enum variants"),
        ] {
            let errors = errors_in(format!("iso(`{literal}`)").as_str(), &[]);
            assert_eq!(
                errors,
                (
                    format!("{target} do not accept the directive `@readonly`."),
                    "@readonly".to_owned(),
                )
                    .wrap_vec(),
                "{literal}"
            );
        }
    }

    #[test]
    fn a_record_key_accepts_the_id_directive() {
        let errors = errors_in("iso(`struct User { a: Number @foo, b: Number @id }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].1, "@foo");
        assert_eq!(
            errors[0].0,
            "Record keys do not accept the directive `@foo`."
        );
    }

    #[test]
    fn a_variant_rejects_an_unknown_directive() {
        let errors = errors_in("iso(`enum Size { Compact @foo, Full }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].1, "@foo");
        assert_eq!(
            errors[0].0,
            "Enum variants do not accept the directive `@foo`."
        );
    }

    #[test]
    fn a_parameter_rejects_an_unknown_directive() {
        for literal in [
            "field Owner.avatar(size: Number @foo)",
            "fn(size: Number @foo) => at(size)",
            "field Root.x { load: fn(size: Number @foo) => at(size) }",
        ] {
            let errors = errors_in(
                format!("iso(`{literal}`)").as_str(),
                &[("src/at.ts", "iso(`field Root.at(size: Number)`)")],
            );
            assert_eq!(errors.len(), 1, "{literal}");
            assert_eq!(errors[0].1, "@foo");
            assert_eq!(
                errors[0].0,
                "Parameters do not accept the directive `@foo`."
            );
        }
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
    fn each_unknown_directive_on_a_selection_is_an_error() {
        let errors = errors_in("iso(`field Owner.x { displayName @a @b }`)", &[]);
        assert_eq!(errors.len(), 2);
        assert_eq!(directive_set_texts(&errors), vec!["@a", "@b"]);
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
    fn the_arguments_of_a_directive_are_not_counted_while_one_does_not_parse() {
        for directives in ["@disposable(1, : 2)", "@disposable(: 2)"] {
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
