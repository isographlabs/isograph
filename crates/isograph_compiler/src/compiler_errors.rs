use common_lang_types::RelativePathToSourceFile;
use isograph_parser::ParseError;
use pico_macros::memo;
use prelude::Postfix;

use crate::{
    AddressedPlanError, ClientId, CompilationProfile, DefinitionLocation, HostLanguage,
    IsoTypeError, IsographDb, ValidationError, WithFileSpan, iso_literal_host_errors_in_file,
    iso_literal_parse_errors_in_file, iso_literal_validation_errors_in_file,
    iso_type_errors_in_file, plan_errors_in_file,
};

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
    #[error("{0}")]
    IsoType(IsoTypeError),
}

impl<THostError: std::fmt::Display> CompilerError<THostError> {
    /// A definition that the error refers to, other than the one at its
    /// span.
    pub fn related_definition<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<DefinitionLocation> {
        match self {
            CompilerError::IsoType(error) => error.related_definition(db, client),
            CompilerError::Parse(_)
            | CompilerError::Host(_)
            | CompilerError::Validation(_)
            | CompilerError::Plan(_) => None,
        }
    }
}

pub type ProfileCompilerError<TProfile> =
    CompilerError<<<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::Error>;

#[memo]
pub fn compiler_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ProfileCompilerError<TProfile>>>> {
    let parse_errors = iso_literal_parse_errors_in_file(db, client, path).as_ref()?;
    let host_errors = iso_literal_host_errors_in_file(db, client, path).as_ref()?;
    let validation_errors = iso_literal_validation_errors_in_file(db, client, path).as_ref()?;
    let iso_type_errors = iso_type_errors_in_file(db, client, path).as_ref()?;
    let plan_errors = plan_errors_in_file(db, client, path);
    parse_errors
        .iter()
        .map(|error| error.clone().map(CompilerError::Parse))
        .chain(
            host_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Host)),
        )
        .chain(
            validation_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Validation)),
        )
        .chain(
            iso_type_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::IsoType)),
        )
        .chain(
            plan_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Plan)),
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

    use super::{CompilerError, ProfileCompilerError, compiler_errors_in_file};
    use crate::test_profile::{CLIENT, SOURCE_FILE, TestProfile};
    use crate::{
        IsographDb, WithFileSpan, iso_literal_parse_errors_in_file,
        iso_literal_validation_errors_in_file,
    };

    fn path() -> RelativePathToSourceFile {
        "src/a.ts".intern().to()
    }

    fn errors(
        db: &IsographDb<TestProfile>,
    ) -> Option<Vec<WithFileSpan<ProfileCompilerError<TestProfile>>>> {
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
        db.insert_disk_file(path(), SOURCE_FILE, "iso(`entrypoint`)".to_owned());
        let parse_errors = iso_literal_parse_errors_in_file(db.reference(), CLIENT, path())
            .clone()
            .expect("the file has text");
        assert!(!parse_errors.is_empty());
        assert_eq!(
            errors(db.reference()),
            parse_errors
                .into_iter()
                .map(|error| error.map(CompilerError::Parse))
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
                .map(|error| error.item)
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
            "iso(`entity Query`) iso(`field Query.y`) iso(`field Query.x { y, y }`)".to_owned(),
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
    fn parse_errors_precede_validation_errors() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path(),
            SOURCE_FILE,
            "iso(`entrypoint Query.Missing`) iso(` `)".to_owned(),
        );
        let errors = errors(db.reference()).expect("the file has text");
        assert!(matches!(
            errors
                .iter()
                .map(|error| error.item.reference())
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
            "iso(`entity Query`) iso(`field Query.x { y }`) iso(`field Query.y`)".to_owned(),
        );
        assert_eq!(errors(db.reference()), Vec::new().wrap_some());
    }
}
