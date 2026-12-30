use std::collections::BTreeSet;

use common_lang_types::{Diagnostic, DiagnosticResult, RelativePathToSourceFile};
use pico_macros::memo;
use prelude::Postfix;

use crate::database::file_read_error;
use crate::plugin::{files_with_plugin_errors, plugin_errors_in_file};
use crate::{
    ClientId, CompilationProfile, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralId,
    editable_calls, errors_around_iso_literals_in_file, iso_literal,
    iso_literal_host_errors_in_file, iso_literal_parse_errors_in_file,
    iso_literal_validation_errors_in_file, source_file_paths,
};

/// `None` when the text of the file did not parse up to its end. Recovered
/// host syntax can support diagnostics without being safe to edit.
pub fn editable_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    start: IsoLiteralStartIndex,
) -> Option<IsoLiteralStartIndex> {
    let span = iso_literal(db, literal)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its file")
        .span()
        .in_file(start);
    editable_calls(db, literal.client, literal.path)
        .as_ref()?
        .binary_search_by_key(span.0.reference(), |range| range.0)
        .ok()?;
    start.wrap_some()
}

/// The files at whose paths `compiler_errors_in_file` can return errors: the
/// source files, and the files in which a plugin found errors.
#[memo]
pub fn checked_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    source_file_paths(db, client)
        .iter()
        .copied()
        .chain(files_with_plugin_errors(db, client))
        .collect()
}

/// Returns the error of reading the file, or the errors in its text. These are
/// the errors that plugins found in it and, in a source file, the errors of its
/// literals.
#[memo]
pub fn compiler_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<DiagnosticResult<Vec<Diagnostic<FileSpan>>>> {
    if let Some(error) = file_read_error(db, client, path) {
        return error.clone().wrap_err().wrap_some();
    }
    let plugin_errors = plugin_errors_in_file(db, client, path);
    if !source_file_paths(db, client).contains(path.reference()) {
        return (!plugin_errors.is_empty())
            .to_option()
            .map(|()| plugin_errors.clone().wrap_ok());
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
        .chain(plugin_errors)
        .cloned()
        .collect::<Vec<_>>()
        .wrap_ok()
        .wrap_some()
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
    use common_lang_types::{Diagnostic, RelativePathToSourceFile};
    use prelude::Postfix;
    use span::Span;

    use super::compiler_errors_in_file;
    use crate::test_profile::{CLIENT, TestProfile, db_with, source_path};
    use crate::{
        FileSpan, IsographDb, iso_literal_parse_errors_in_file,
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
        let mut db = db_with(&[]);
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
        let db = db_with(&[]);
        assert_eq!(errors(db.reference()), None);
    }

    #[test]
    fn a_file_with_no_literals_has_no_errors() {
        let mut db = db_with(&[]);
        db.insert_disk_file(path(), "export const a = 1;\n".to_owned());
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }

    #[test]
    fn parse_errors_are_compiler_errors_with_the_same_spans() {
        let mut db = db_with(&[]);
        db.insert_disk_file(path(), "iso(`fn`)".to_owned());
        let parse_errors = iso_literal_parse_errors_in_file(db.reference(), CLIENT, path())
            .clone()
            .expect("the file has text");
        assert!(!parse_errors.is_empty());
        assert_eq!(errors(db.reference()), parse_errors.wrap_some());
    }

    #[test]
    fn a_whitespace_only_literal_is_the_empty_literal_error() {
        let mut db = db_with(&[]);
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
        let mut db = db_with(&[]);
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
            let mut db = db_with(&[]);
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
        let mut db = db_with(&[]);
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
                "`first` is already selected here. Give one of them an alias, like `other: first`."
                    .to_owned()
                    .wrap_vec(),
                "{page}"
            );
        }
    }

    #[test]
    fn parse_errors_precede_validation_errors() {
        let mut db = db_with(&[]);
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
        let mut db = db_with(&[]);
        db.insert_disk_file(
            path(),
            "iso(`field Root.x { y }`) iso(`field Root.y`)".to_owned(),
        );
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }
}
