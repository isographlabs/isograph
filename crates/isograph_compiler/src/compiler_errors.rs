use common_lang_types::RelativePathToSourceFile;
use intern::string_key::StringKey;
use isograph_parser::ParseError;
use pico_macros::memo;
use prelude::Postfix;

use crate::{
    AddressedPlanError, ClientId, CompilationProfile, FileSpan, HostLanguage, IsographDb,
    ValidationError, editable_calls, iso_literal_host_errors_in_file,
    iso_literal_parse_errors_in_file, iso_literal_validation_errors_in_file, plan_errors_in_file,
};

pub type FileDiagnostic<E> = common_lang_types::Diagnostic<E, FileSpan, QuickFix>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: StringKey,
    pub(crate) span: FileSpan,
    pub replacement: StringKey,
    pub(crate) call: LiteralSite,
    pub(crate) declaration: LiteralSite,
}

impl QuickFix {
    // Recovered host syntax can support diagnostics without being safe to edit.
    pub fn editable_span<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<FileSpan> {
        [self.call, self.declaration]
            .into_iter()
            .try_for_each(|site| {
                editable_calls(db, client, site.path)
                    .as_ref()?
                    .binary_search_by_key(site.span.0.reference(), |range| range.0)
                    .ok()
                    .map(|_| ())
            })?;
        self.span.wrap_some()
    }
}

/// The literal that holds an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LiteralSite {
    pub(crate) path: RelativePathToSourceFile,
    pub(crate) span: FileSpan,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CompilerError<THostError: std::fmt::Display> {
    #[error("{0}")]
    Parse(ParseError),
    #[error("{0}")]
    Host(THostError),
    #[error("{0}")]
    Validation(ValidationError),
    #[error("{0}")]
    Plan(AddressedPlanError),
}

pub type ProfileCompilerError<TProfile> =
    CompilerError<<<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::Error>;

#[memo]
pub fn compiler_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic<ProfileCompilerError<TProfile>>>> {
    let parse_errors = iso_literal_parse_errors_in_file(db, client, path).as_ref()?;
    let host_errors = iso_literal_host_errors_in_file(db, client, path).as_ref()?;
    let validation_errors = iso_literal_validation_errors_in_file(db, client, path).as_ref()?;
    let plan_errors = plan_errors_in_file(db, client, path);
    parse_errors
        .iter()
        .map(|error| error.clone().map(CompilerError::Parse).to())
        .chain(
            host_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Host).to()),
        )
        .chain(
            validation_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Validation)),
        )
        .chain(
            plan_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Plan).to()),
        )
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_parser::{AstError, ParseError};
    use prelude::Postfix;
    use span::Span;

    use super::{CompilerError, ProfileCompilerError, compiler_errors_in_file};
    use crate::test_profile::{CLIENT, SOURCE_FILE, TestProfile};
    use crate::{
        FileDiagnostic, FileSpan, IsographDb, iso_literal_parse_errors_in_file,
        iso_literal_validation_errors_in_file,
    };

    fn path() -> RelativePathToSourceFile {
        "src/a.ts".intern().to()
    }

    fn errors(
        db: &IsographDb<TestProfile>,
    ) -> Option<Vec<FileDiagnostic<ProfileCompilerError<TestProfile>>>> {
        compiler_errors_in_file(db, CLIENT, path()).clone()
    }

    #[test]
    fn missing_file_has_no_errors() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(errors(db.reference()), None);
    }

    #[test]
    fn a_file_with_no_literals_has_no_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), SOURCE_FILE, "export const a = 1;\n".to_owned());
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }

    #[test]
    fn parse_errors_are_compiler_errors_with_the_same_spans() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), SOURCE_FILE, "iso(`loadable`)".to_owned());
        let parse_errors = iso_literal_parse_errors_in_file(db.reference(), CLIENT, path())
            .clone()
            .expect("the file has text");
        assert!(!parse_errors.is_empty());
        assert_eq!(
            errors(db.reference()),
            parse_errors
                .into_iter()
                .map(|error| error.map(CompilerError::Parse).to::<FileDiagnostic<_>>())
                .collect::<Vec<_>>()
                .wrap_some()
        );
    }

    #[test]
    fn a_whitespace_only_literal_is_the_empty_literal_error() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path(), SOURCE_FILE, "iso(` `)".to_owned());
        let errors = errors(db.reference()).expect("the file has text");
        assert_eq!(
            errors
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>(),
            CompilerError::Parse(ParseError::Ast(AstError::EmptyLiteral)).wrap_vec()
        );
    }

    #[test]
    fn validation_errors_are_compiler_errors_with_the_same_spans() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path(),
            SOURCE_FILE,
            "iso(`field Root.x { nope }`)".to_owned(),
        );
        let validation_errors =
            iso_literal_validation_errors_in_file(db.reference(), CLIENT, path())
                .clone()
                .expect("the file has text");
        assert!(!validation_errors.is_empty());
        assert_eq!(
            errors(db.reference()),
            validation_errors
                .into_iter()
                .map(|error| error.map(CompilerError::Validation))
                .collect::<Vec<_>>()
                .wrap_some()
        );
    }

    #[test]
    fn a_selection_set_without_an_alias_is_one_error_with_the_first_field_as_the_example() {
        for (selection_set, example) in [
            ("{ first, second }", "first"),
            ("{ first\n second }", "first"),
            ("{ renamed: first }", "first"),
            ("{ sized(1) }", "sized"),
            ("{ user { second } }", "user"),
            ("{ as Some { second }, first }", "first"),
            ("{ inner: { second }, first }", "first"),
            ("{ match option { _ => {} } }", "option"),
            ("{ }", "name"),
            ("{ inner: { second } }", "name"),
        ] {
            let source = format!(
                "iso(`field<T> T.first`) iso(`field<T> T.second`) \
                 iso(`field<T> T.sized(size: Number)`) iso(`field<T> T.user to String`) \
                 iso(`field<T> T.option to Option<String>`) \
                 iso(`field Option<String>.x {{ {selection_set} }}`) \
                 iso(`field Option<String>.reader {{ x }}`) \
                 iso(`field Root.A {{ option {{ x }} }}`) iso(`loadable Root.A`) \
                 iso(`field Root.B {{ option {{ reader }} }}`) iso(`loadable Root.B`)"
            );
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(path(), SOURCE_FILE, source.clone());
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
                    format!("A selection set needs an alias, like `details: {{ {example} }}`."),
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
        db.insert_disk_file(path(), SOURCE_FILE, source);
        errors(db.reference())
            .expect("the file has text")
            .iter()
            .map(|error| error.message.to_string())
            .collect::<Vec<_>>()
    }

    #[test]
    fn the_example_skips_a_selection_that_did_not_parse() {
        assert!(
            messages_of_page("{ 1, first }").contains(
                "A selection set needs an alias, like `details: { first }`."
                    .to_owned()
                    .reference()
            )
        );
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
        db.insert_disk_file(
            path(),
            SOURCE_FILE,
            "iso(`loadable Root.Missing`) iso(` `)".to_owned(),
        );
        let errors = errors(db.reference()).expect("the file has text");
        assert!(matches!(
            errors
                .iter()
                .map(|error| error.message.reference())
                .collect::<Vec<_>>()
                .as_slice(),
            [CompilerError::Parse(_), CompilerError::Validation(_)]
        ));
    }

    #[test]
    fn a_file_whose_declarations_resolve_has_no_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path(),
            SOURCE_FILE,
            "iso(`field Root.x { y }`) iso(`field Root.y`)".to_owned(),
        );
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }
}
