use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, RelativePathToSourceFile,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::database::file_read_error;
use crate::provided_declarations::{plugin_file_errors, provided_declarations};
use crate::validation::provided_validation_errors;
use crate::{
    ClientId, CompilationProfile, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralId,
    editable_calls, errors_around_iso_literals_in_file, iso_literal,
    iso_literal_host_errors_in_file, iso_literal_parse_errors_in_file, iso_literal_start,
    iso_literal_validation_errors_in_file, parsed_iso_literal, source_file_paths,
};

/// `None` when the text of the file did not parse up to its end. Recovered
/// host syntax can support diagnostics without being safe to edit.
pub fn editable_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteralStartIndex> {
    let start = iso_literal_start(db, literal)?;
    let span = iso_literal(db, literal).as_ref()?.span().in_file(start);
    editable_calls(db, literal.client, literal.path)
        .as_ref()?
        .binary_search_by_key(span.0.reference(), |range| range.0)
        .ok()?;
    start.wrap_some()
}

/// Returns the error of reading the file, or the errors in its text.
#[memo]
pub fn compiler_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<DiagnosticResult<Vec<Diagnostic<FileSpan>>>> {
    if let Some(error) = file_read_error(db, client, path) {
        return error.clone().wrap_err().wrap_some();
    }
    let parse_errors = iso_literal_parse_errors_in_file(db, client, path).as_ref()?;
    let errors_around_literals = errors_around_iso_literals_in_file(db, client, path).as_ref()?;
    let host_errors = iso_literal_host_errors_in_file(db, client, path).as_ref()?;
    let validation_errors = iso_literal_validation_errors_in_file(db, client, path).as_ref()?;
    parse_errors
        .iter()
        .chain(errors_around_literals)
        .chain(host_errors)
        .chain(validation_errors)
        .cloned()
        .collect::<Vec<_>>()
        .wrap_ok()
        .wrap_some()
}

/// The errors of the files of each plugin, then those of its declarations.
#[memo]
pub fn provided_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<Diagnostic<DefinitionLocation>> {
    let declaration_errors = provided_declarations(db, client).flat_map(|(id, declaration)| {
        let parsed = parsed_iso_literal(db, declaration.iso_literal_text().to_owned());
        parsed
            .errors
            .iter()
            .chain(provided_validation_errors(db, id))
            .map(|error| {
                error
                    .clone()
                    .map_location(|span| declaration.location_of(span))
            })
    });
    let file_errors = plugin_file_errors(db).cloned();
    file_errors.chain(declaration_errors).collect()
}

/// Returns the source files that `client` has no text of, because reading them
/// from disk failed.
#[memo]
pub fn unreadable_source_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<RelativePathToSourceFile> {
    source_file_paths(db, client)
        .iter()
        .copied()
        .filter(|path| file_read_error(db, client, path.dereference()).is_some())
        .collect()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        DefinitionLocation, Diagnostic, Plugin, PluginName, ProvidedDeclaration,
        RelativePathToSourceFile,
    };
    use intern::Lookup;
    use prelude::Postfix;
    use span::Span;

    use super::{compiler_errors_in_file, provided_declaration_errors};
    use crate::test_profile::{
        CLIENT, TestHostLanguage, TestProfile, db_of_profile, provided, source_path,
    };
    use crate::{
        CompilationProfile, FileSpan, IsographDb, LiteralSpan, iso_literal_parse_errors_in_file,
        iso_literal_validation_errors_in_file,
    };

    fn path() -> RelativePathToSourceFile {
        source_path("src/a.ts")
    }

    fn errors(db: &IsographDb<TestProfile>) -> Option<Vec<Diagnostic<FileSpan>>> {
        compiler_errors_in_file(db, CLIENT, path())
            .clone()
            .map(|errors| errors.expect("the test writes a text"))
    }

    #[test]
    fn an_unreadable_file_has_its_read_error_until_an_editor_opens_it() {
        let mut db = IsographDb::<TestProfile>::default();
        let error = Diagnostic::new("The file could not be read.", None);
        db.set_disk_file(path(), error.clone().wrap_err());
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path()),
            &error.wrap_err().wrap_some()
        );
        db.set_editor_buffer(CLIENT, path(), "export const a = 1;".to_owned());
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }

    #[test]
    fn missing_file_has_no_errors() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(errors(db.reference()), None);
    }

    #[test]
    fn a_file_with_no_literals_has_no_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), "export const a = 1;\n".to_owned());
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }

    #[test]
    fn parse_errors_are_compiler_errors_with_the_same_spans() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), "iso(`fn`)".to_owned());
        let parse_errors = iso_literal_parse_errors_in_file(db.reference(), CLIENT, path())
            .clone()
            .expect("the file has text");
        assert!(!parse_errors.is_empty());
        assert_eq!(errors(db.reference()), parse_errors.wrap_some());
    }

    #[test]
    fn a_whitespace_only_literal_is_the_empty_literal_error() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), "iso(` `)".to_owned());
        let errors = errors(db.reference()).expect("the file has text");
        assert_eq!(
            errors
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>(),
            ["Expected a declaration. An isograph literal cannot be empty."]
        );
    }

    #[test]
    fn validation_errors_are_compiler_errors_with_the_same_spans() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), "iso(`field Root.x { nope }`)".to_owned());
        let validation_errors =
            iso_literal_validation_errors_in_file(db.reference(), CLIENT, path())
                .clone()
                .expect("the file has text");
        assert!(!validation_errors.is_empty());
        assert_eq!(errors(db.reference()), validation_errors.wrap_some());
    }

    #[test]
    fn a_selection_set_without_an_alias_is_one_error() {
        for selection_set in ["{ first }", "{ }"] {
            let source = format!(
                "iso(`field<T> T.first`) iso(`field<T> T.option to Option<String>`) \
                 iso(`field Option<String>.x {{ {selection_set} }}`) \
                 iso(`field Option<String>.reader {{ x }}`) \
                 iso(`field Root.A {{ option {{ x }} }}`) iso(`fn() => A`) \
                 iso(`field Root.B {{ option {{ reader }} }}`) iso(`fn() => B`)"
            );
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(path(), source.clone());
            let errors = errors(db.reference()).expect("the file has text");
            let start = source
                .find(selection_set)
                .expect("the source contains the selection set");
            assert_eq!(
                errors
                    .iter()
                    .map(|error| (error.message.to_string(), error.location))
                    .collect::<Vec<_>>(),
                (
                    "This selection needs an alias, like `details: ...`.".to_owned(),
                    FileSpan(Span::from_usize(start, start + selection_set.len()))
                )
                    .wrap_vec(),
                "{selection_set}"
            );
        }
    }

    fn messages_of_page(page: &str) -> Vec<String> {
        let mut db = IsographDb::<TestProfile>::default();
        let source = format!("iso(`field String.first`) iso(`field String.page {{ {page} }}`)");
        db.insert_disk_file(path(), source);
        errors(db.reference())
            .expect("the file has text")
            .iter()
            .map(|error| error.message.to_string())
            .collect::<Vec<_>>()
    }

    #[test]
    fn a_missing_field_in_a_selection_set_on_the_same_record_is_not_defined() {
        assert_eq!(
            messages_of_page("a: { missing }"),
            "Field `String.missing` is not defined."
                .to_owned()
                .wrap_vec()
        );
    }

    #[test]
    fn each_selection_set_has_its_own_aliases() {
        assert_eq!(
            messages_of_page("first, a: { first }, b: { first }"),
            Vec::<String>::new()
        );
        for page in ["a: { first, first }", "first: { }, first"] {
            assert_eq!(
                messages_of_page(page),
                "A field with name or alias `first` has already been defined"
                    .to_owned()
                    .wrap_vec(),
                "{page}"
            );
        }
    }

    #[test]
    fn parse_errors_precede_validation_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), "iso(`fn() => Missing`) iso(` `)".to_owned());
        let errors = errors(db.reference()).expect("the file has text");
        assert_eq!(
            errors.iter().map(|error| error.message).collect::<Vec<_>>(),
            [
                "Expected a declaration. An isograph literal cannot be empty.",
                "Field `Root.Missing` is not defined.",
            ]
        );
    }

    #[test]
    fn a_file_whose_declarations_resolve_has_no_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path(),
            "iso(`field Root.x { y }`) iso(`field Root.y`)".to_owned(),
        );
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }

    const NOTES: &str = "Note Missing loadable cut empty end";

    struct BrokenPluginProfile;

    impl CompilationProfile for BrokenPluginProfile {
        type HostLanguage = TestHostLanguage;

        const PLUGINS: &'static [Plugin] = &[Plugin {
            name: PluginName("notes"),
            declarations: |_| {
                let provide = |parts| provided("notes.txt", NOTES, parts);
                let location = |name| {
                    provided("notes.txt", NOTES, &["", name])
                        .location_of(LiteralSpan(Span::new(0, 1)))
                };
                let at = |name, text| {
                    let mut declaration = ProvidedDeclaration::new(location(name));
                    declaration.push(text);
                    declaration
                };
                let declarations = vec![
                    provide(&["struct ", "Note", "(", "Missing", ")"]),
                    at("loadable", "fn() => Note"),
                    at("cut", "struct"),
                    at("empty", ""),
                ];
                let error = Diagnostic::new("The file has no last line.", location("end"));
                (declarations, error.wrap_vec())
            },
        }];
    }

    #[test]
    fn each_error_of_a_plugin_has_a_location_in_its_file() {
        let db = db_of_profile::<BrokenPluginProfile>(&[]);
        assert_eq!(
            provided_declaration_errors(db.reference(), CLIENT)
                .iter()
                .map(|error| {
                    let DefinitionLocation { path, span } = error.location;
                    assert_eq!(path, source_path("notes.txt"));
                    (error.message.lookup(), &NOTES[span.0.as_usize_range()])
                })
                .collect::<Vec<_>>(),
            [
                ("The file has no last line.", "end"),
                ("Entity `Missing` is not defined.", "Missing"),
                ("A plugin cannot provide a top-level `fn`.", "loadable"),
                (
                    "Expected identifier (e.g. 'x' or 'Foo'), found nothing more.",
                    "cut"
                ),
                (
                    "Expected a declaration. An isograph literal cannot be empty.",
                    "empty"
                ),
            ]
        );
    }
}
