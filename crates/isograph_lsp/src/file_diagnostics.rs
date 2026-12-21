use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, CompilerError, DefinitionLocation, DuplicateDefinitionError,
    IsographDb, LiteralSpan, ValidationError, compiler_errors_in_file, entity_named,
    parsed_iso_literal, selectable_named,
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

impl FileDiagnostic {
    pub fn into_lsp(
        self,
        location: impl FnOnce(DefinitionLocation) -> Option<lsp_types::Location>,
    ) -> lsp_types::Diagnostic {
        lsp_types::Diagnostic {
            range: self.range,
            severity: lsp_types::DiagnosticSeverity::ERROR.wrap_some(),
            source: DIAGNOSTIC_SOURCE.to_owned().wrap_some(),
            message: self.message,
            related_information: self.related_definition.and_then(location).map(|location| {
                lsp_types::DiagnosticRelatedInformation {
                    location,
                    message: "The earlier declaration.".to_owned(),
                }
                .wrap_vec()
            }),
            ..Default::default()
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
            message: error.item.to_string(),
            related_definition: match error.item.reference() {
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
        DuplicateDefinitionError::Entity(name) => entity_named(db, client, name.dereference())
            .as_ref()
            .ok()
            .and_then(|entity| entity.definition),
        DuplicateDefinitionError::Selectable(field) => {
            selectable_named(db, client, field.0.entity, field.0.selectable)
                .as_ref()
                .ok()
                .map(|field| field.definition)
        }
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

    const SOURCE_FILE: isograph_compiler::FileMembership = isograph_compiler::FileMembership {
        source_file: isograph_compiler::IncludeFile::Include,
    };

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn diagnostics_of(contents: &str) -> Vec<super::FileDiagnostic> {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, contents.to_owned());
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
    fn a_plan_error_is_published_at_the_selection_in_the_declaring_file() {
        let mut db = IsographDb::<TestProfile>::default();
        let schema = intern_path("src/a.ts");
        let page = intern_path("src/b.ts");
        db.insert_disk_file(
            schema,
            SOURCE_FILE,
            "export const Query = iso(`entity Query`) export const User = iso(`entity User`) export const user = iso(`field Query.user(id: String) to User`)(() => null) iso(`entrypoint Query.Page`)".to_owned(),
        );
        db.insert_disk_file(
            page,
            SOURCE_FILE,
            "export const Page = iso(`field Query.Page {\n  user(missing)\n}`)(() => null)"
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
                "`Query.Page` uses the variable `missing`, which it does not declare.",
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
        db.insert_disk_file(path, SOURCE_FILE, "iso(`entrypoint`)".to_owned());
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
        for contents in [
            "const a = 1;\r\niso(`entrypoint`)",
            "const a = 1;\riso(`entrypoint`)",
        ] {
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
        let plain = diagnostics_of("iso(`entrypoint`)");
        let wide = diagnostics_of("😀iso(`entrypoint`)");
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
        ClientId, DuplicateDefinitionError, DuplicateSelectableError, FileMembership, IncludeFile,
        IsoSyntax, IsographDb, SelectableKey, SelectionSetOnFieldWithoutTargetError,
        UnknownEntityError, UnknownSelectableError, ValidationError,
        iso_literal_validation_errors_in_file,
    };
    use prelude::Postfix;

    use super::lsp_diagnostics_for_file;
    use crate::hover::hover_for_position;
    use crate::test_profile::TestProfile;

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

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
        SelectableKey {
            entity: entity(entity_name),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (file, contents) in files {
            db.insert_disk_file(path(file), SOURCE_FILE, contents.dereference().to_owned());
        }
        db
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
                    error.item,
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
            .map(|error| (error.item, error.location.0.start as usize))
            .collect()
    }

    fn unknown_entity(name: &str) -> ValidationError {
        ValidationError::UnknownEntity(UnknownEntityError(entity(name)))
    }

    fn unknown_selectable(entity_name: &str, selectable: &str) -> ValidationError {
        ValidationError::UnknownSelectable(UnknownSelectableError(key(entity_name, selectable)))
    }

    fn directive_set_texts(errors: &[(ValidationError, String)]) -> Vec<&str> {
        errors
            .iter()
            .filter(|(error, _)| matches!(error, ValidationError::DirectiveSet(_)))
            .map(|(_, text)| text.as_str())
            .collect()
    }

    #[test]
    fn type_arguments_after_to_are_unsupported_at_the_list() {
        assert_eq!(
            errors_in("iso(`field Owner.first to Owner<Owner>`)", &[]),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::TargetTypeArguments),
                "<Owner>".to_owned()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn type_arguments_in_a_parameter_type_are_unsupported_at_the_list() {
        assert_eq!(
            errors_in("iso(`field Owner.pages(after: Option<Cursor>)`)", &[]),
            vec![
                (
                    ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference),
                    "Option".to_owned(),
                ),
                (
                    ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParameterTypeArguments),
                    "<Cursor>".to_owned(),
                ),
            ]
        );
    }

    #[test]
    fn type_arguments_in_a_declaration_are_unsupported_at_each_list() {
        let unsupported = |text: &str| {
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::DeclarationTypeArguments),
                text.to_owned(),
            )
        };
        assert_eq!(
            errors_in(
                "iso(`struct A(Option<Number>)`) iso(`struct B { x: Array<Side> }`) \
                 iso(`enum C { D(Result<E, F>) }`)",
                &[]
            ),
            vec![
                unsupported("<Number>"),
                unsupported("<Side>"),
                unsupported("<E, F>"),
            ]
        );
    }

    #[test]
    fn the_type_parameters_of_a_declaration_are_unsupported_at_the_list() {
        assert_eq!(
            errors_in("iso(`struct Handle<T>(T)`)", &[]),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::DeclarationTypeParameters),
                "<T>".to_owned()
            )
                .wrap_vec()
        );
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
        assert_eq!(
            errors_in(
                "iso(`field Owner.x { nope { deeper }, displayName, nickname }`)",
                &[]
            ),
            vec![
                (unknown_selectable("Owner", "nope"), "nope".to_owned()),
                (
                    unknown_selectable("Owner", "nickname"),
                    "nickname".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn an_aliased_selection_is_checked_by_its_field_name() {
        assert_eq!(
            errors_in("iso(`field Owner.x { alias: displayName }`)", &[]),
            vec![]
        );
        assert_eq!(
            errors_in("iso(`field Owner.x { alias: nope }`)", &[]),
            (unknown_selectable("Owner", "nope"), "nope".to_owned()).wrap_vec()
        );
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
        let fields = ("src/Fields.ts", "iso(`field Owner.whole(x: Int)`)");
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
            "iso(`field Owner.whole(x: Int)`) iso(`field Owner.empty()`) iso(`field Owner.partial(x: Int, y Int)`) iso(`field Owner.failed(y Int)`)",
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
        let fields = ("src/Fields.ts", "iso(`field Owner.both(x: Int, y: Int)`)");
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
                        field: key("Owner", "x"),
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
    fn arguments_are_counted_against_the_first_definition_of_each_name() {
        let fields = ("src/Fields.ts", "iso(`field Owner.twice(a: Int, a: Int)`)");
        assert_eq!(
            errors_in("iso(`field Owner.x { twice(1, 2) }`)", &[fields]),
            too_many("twice", 1, 2, "2").wrap_vec()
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

    const ARGUMENT_FIELDS: (&str, &str) =
        ("src/Arguments.ts", "iso(`field Owner.limited(limit: Int)`)");

    /// Returns the validation errors of `field Owner.x` with the selection
    /// set `body`, in a database that also holds `ARGUMENT_FIELDS`.
    fn argument_value_errors(body: &str) -> Vec<(ValidationError, String)> {
        errors_in(
            format!("iso(`field Owner.x {{ {body} }}`)").as_str(),
            &[ARGUMENT_FIELDS],
        )
    }

    #[test]
    fn a_string_integer_boolean_or_object_literal_has_no_value_error() {
        for value in ["5", "\"x\"", "true", "{ a: 1 }", "[1]"] {
            assert_eq!(
                argument_value_errors(format!("limited({value})").as_str()),
                vec![],
                "{value}"
            );
        }
    }

    #[test]
    fn an_undeclared_variable_has_no_diagnostic_and_its_selection_has_a_hover() {
        let contents = "export const x = iso(`field Owner.x { limited(missing) }`)(() => 1)";
        let db = db_with(&[
            ("src/Owner.ts", OWNER),
            ARGUMENT_FIELDS,
            ("src/a.ts", contents),
        ]);
        assert_eq!(
            lsp_diagnostics_for_file(&db, client(), path("src/a.ts")).clone(),
            Vec::new().wrap_some()
        );
        let limited = lsp_types::Position::new(
            0,
            contents
                .find("limited")
                .expect("the fixture selects limited") as u32,
        );
        assert_eq!(
            hover_for_position(&db, client(), path("src/a.ts"), limited).map(|hover| {
                match hover.contents {
                    lsp_types::HoverContents::Markup(markup) => markup.value,
                    contents => panic!("expected markup contents, got {contents:?}"),
                }
            }),
            "field **Owner.limited**".to_owned().wrap_some()
        );
    }

    #[test]
    fn a_repeated_key_of_an_object_is_an_error_on_the_later_key() {
        let contents = "iso(`field Owner.x { displayName({ first: 10, first: 20 }) }`)";
        let db = db_with(&[("src/Owner.ts", OWNER), ("src/a.ts", contents)]);
        let duplicates = iso_literal_validation_errors_in_file(&db, client(), path("src/a.ts"))
            .clone()
            .expect("the test inserted src/a.ts")
            .into_iter()
            .filter(|error| matches!(error.item, ValidationError::DuplicateObjectKey(_)))
            .map(|error| (error.item, error.location.0.start as usize))
            .collect::<Vec<_>>();
        assert_eq!(
            duplicates,
            (
                ValidationError::DuplicateObjectKey("first".intern().to()),
                contents
                    .rfind("first")
                    .expect("the fixture writes the key first")
            )
                .wrap_vec()
        );
    }

    #[test]
    fn an_integer_that_does_not_fit_an_i64_is_an_error_on_the_integer() {
        let errors = errors_in(
            "iso(`field Owner.x { displayName(99999999999999999999) }`)",
            &[],
        )
        .into_iter()
        .filter(|(error, _)| matches!(error, ValidationError::IntegerDoesNotFitI64))
        .collect::<Vec<_>>();
        assert_eq!(
            errors,
            (
                ValidationError::IntegerDoesNotFitI64,
                "99999999999999999999".to_owned()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn an_integer_in_a_directive_that_does_not_fit_an_i64_is_an_error_on_the_integer() {
        assert_eq!(
            errors_in(
                "iso(`field Owner.x @disposable(99999999999999999999)`)",
                &[]
            ),
            (
                ValidationError::IntegerDoesNotFitI64,
                "99999999999999999999".to_owned()
            )
                .wrap_vec()
        );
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
        assert_eq!(
            errors_in(
                "iso(`field Pet.card { owner { displayName, nope } }`)",
                &[("src/Pet.ts", pet)]
            ),
            (unknown_selectable("Owner", "nope"), "nope".to_owned()).wrap_vec()
        );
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
        let duplicate = ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
            DuplicateSelectableError(key("Owner", "d")),
        ));
        let twice = "iso(`field Owner.d`) iso(`field Owner.d`)";
        assert_eq!(
            error_starts(
                &db_with(&[("src/Owner.ts", OWNER), ("src/a.ts", twice)]),
                "src/a.ts"
            ),
            (
                duplicate.clone(),
                twice.rfind(".d").expect("the fixture writes Owner.d") + 1
            )
                .wrap_vec()
        );
        let once = "iso(`field Owner.d`)";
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
    }

    #[test]
    fn an_entrypoint_checks_its_entity_then_its_field() {
        assert_eq!(
            errors_in("iso(`entrypoint Owner.missing`)", &[]),
            (unknown_selectable("Owner", "missing"), "missing".to_owned()).wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`entrypoint Ownr.missing`)", &[]),
            (unknown_entity("Ownr"), "Ownr".to_owned()).wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`entrypoint Owner.displayName`)", &[]),
            vec![]
        );
    }

    #[test]
    fn a_wrapper_declaration_resolves_its_payload() {
        assert_eq!(errors_in("iso(`struct Cursor(String)`)", &[]), vec![]);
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
    fn an_enum_named_in_a_field_header_is_unsupported_at_the_name() {
        assert_eq!(
            errors_in(
                "iso(`field Owner.paint(size: Size)`)",
                &[("src/Size.ts", "iso(`enum Size { Compact, Full }`)")]
            ),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference),
                "Size".to_owned()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_struct_named_in_a_field_header_or_an_entrypoint_is_unsupported_at_the_name() {
        let contents = "iso(`field Cursor.x(after: Cursor) to Cursor`) iso(`entrypoint Cursor.x`)";
        let db = db_with(&[
            ("src/Cursor.ts", "iso(`struct Cursor(String)`)"),
            ("src/a.ts", contents),
        ]);
        assert_eq!(
            error_starts(&db, "src/a.ts"),
            contents
                .match_indices("Cursor")
                .map(|(start, _)| {
                    (
                        ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference),
                        start,
                    )
                })
                .collect::<Vec<_>>()
        );
    }

    const PAGE: &str = "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name to User`) iso(`field Query.Page { user { name } }`)";

    #[test]
    fn a_page_and_its_entrypoint_have_no_error() {
        assert_eq!(
            errors_in(
                [PAGE, "iso(`entrypoint Query.Page`)"].join(" ").as_str(),
                &[]
            ),
            vec![]
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_declared_with_to_has_no_error() {
        assert_eq!(
            errors_in(
                [PAGE, "iso(`entrypoint Query.user`)"].join(" ").as_str(),
                &[]
            ),
            vec![]
        );
    }

    #[test]
    fn a_field_declared_with_to_is_selected_with_or_without_a_selection_set() {
        assert_eq!(
            errors_in(
                [
                    PAGE,
                    "iso(`field Query.Other { user, user2: user { name { name } } }`)"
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
        for contents in ["iso(`field Ownr.`)", "iso(`entrypoint Ownr.`)", "iso(`  `)"] {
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
    fn a_directive_on_an_entrypoint_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`entrypoint Query.Page @loadable`)", &[]);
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
            hover_for_position(&db, client(), path("src/x.ts"), owner).map(|hover| {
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
        let errors = errors_in("iso(`field Query.Page @updatable { x }`)", &[]);
        assert_eq!(directive_set_texts(&errors), "@updatable".wrap_vec());
        let errors = errors_in("iso(`field Owner.x @loadable { displayName }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@loadable".wrap_vec());
    }

    #[test]
    fn an_unknown_directive_on_a_selection_of_a_defined_field_is_one_error() {
        let errors = errors_in("iso(`field Owner.x { displayName @updatable }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@updatable".wrap_vec());
        let errors = errors_in("iso(`field Owner.x { displayName @loadable }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@loadable".wrap_vec());
    }

    #[test]
    fn two_unknown_directives_on_a_selection_are_one_error_on_the_list() {
        let errors = errors_in("iso(`field Owner.x { displayName @a @b }`)", &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@a @b".wrap_vec());
    }

    #[test]
    fn an_unknown_directive_on_an_undefined_selection_is_reported_with_it() {
        let errors = errors_in("iso(`field Owner.x { missing @updatable }`)", &[]);
        assert_eq!(errors.len(), 2);
        assert_eq!(directive_set_texts(&errors[..1]), "@updatable".wrap_vec());
        assert_eq!(
            errors[1],
            (unknown_selectable("Owner", "missing"), "missing".to_owned())
        );
    }

    #[test]
    fn a_directive_on_a_selection_of_an_undefined_field_is_reported_before_the_unknown_field() {
        let errors = errors_in("iso(`field Owner.x { missing @loadable }`)", &[]);
        assert_eq!(errors.len(), 2);
        assert_eq!(directive_set_texts(&errors[..1]), "@loadable".wrap_vec());
        assert_eq!(
            errors[1],
            (unknown_selectable("Owner", "missing"), "missing".to_owned())
        );
    }

    #[test]
    fn an_invalid_directive_list_is_no_parse_error_and_one_validation_error() {
        let literal = "field Owner.x @updatable { displayName }";
        assert_eq!(isograph_parser::parse_iso_literal(literal).errors, vec![]);
        let errors = errors_in(&format!("iso(`{literal}`)"), &[]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@updatable".wrap_vec());
    }

    const QUERY: (&str, &str) = (
        "src/Query.ts",
        "iso(`entity Query`) iso(`field Query.user`)",
    );

    #[test]
    fn disposable_on_a_field_declaration_has_no_error() {
        assert_eq!(
            errors_in("iso(`field Query.Header @disposable { user }`)", &[QUERY]),
            vec![]
        );
    }

    #[test]
    fn disposable_with_an_argument_is_an_error_on_the_directive_list() {
        let errors = errors_in(
            "iso(`field Query.Header @disposable(1) { user }`)",
            &[QUERY],
        );
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@disposable(1)".wrap_vec());
    }

    #[test]
    fn a_directive_list_is_not_judged_while_an_argument_does_not_parse() {
        for directives in ["@disposable(1, : 2)", "@disposable(: 2)", "@updatable(: 2)"] {
            let errors = errors_in(
                format!("iso(`field Query.Header {directives} {{ user }}`)").as_str(),
                &[QUERY],
            );
            assert_eq!(errors, vec![], "{directives}");
        }
    }

    #[test]
    fn disposable_on_an_entrypoint_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`entrypoint Query.HomePage @disposable`)", &[QUERY]);
        assert_eq!(directive_set_texts(&errors), "@disposable".wrap_vec());
    }

    #[test]
    fn disposable_on_a_selection_is_an_error_on_the_directive_list() {
        let errors = errors_in("iso(`field Query.Header { user @disposable }`)", &[QUERY]);
        assert_eq!(errors.len(), 1);
        assert_eq!(directive_set_texts(&errors), "@disposable".wrap_vec());
    }
}
