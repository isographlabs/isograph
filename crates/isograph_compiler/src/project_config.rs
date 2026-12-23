use common_lang_types::{Diagnostic, DiagnosticResult, RelativePathToArtifactFolder};
use intern::string_key::Intern;
use isograph_config::{ISOGRAPH_FOLDER, IsographProjectConfig};
use pico_macros::{Singleton, memo};
use prelude::{ErrClone, Postfix};

use crate::{CompilationProfile, IsographDb, ProjectGlobs};

/// The config file as the daemon last read it.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub enum ConfigFile {
    /// The text of a `.json` config, or the text that a `.js` or `.ts` config
    /// printed.
    Json(String),
    /// The message of the error that reading or running the config gave.
    Unreadable(String),
}

/// The settings of a valid config.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilerConfig {
    /// The patterns are relative to the config file's directory.
    pub source_files: Vec<String>,
    /// The folder is relative to the config file's directory. It is `None` when
    /// the config has no `output_directory`.
    pub artifact_folder: Option<RelativePathToArtifactFolder>,
}

impl CompilerConfig {
    /// Fails if the file could not be read or is not a valid config.
    pub fn parse(file: &ConfigFile) -> DiagnosticResult<Self> {
        let text = match file {
            ConfigFile::Json(text) => text,
            ConfigFile::Unreadable(message) => {
                return Diagnostic::new(message.clone(), None).wrap_err();
            }
        };
        let config = serde_json::from_str::<IsographProjectConfig>(text)
            .map_err(|error| Diagnostic::new(format!("The config is not valid: {error}"), None))?;
        CompilerConfig {
            source_files: config.source_files,
            artifact_folder: config.output_directory.map(|directory| {
                directory
                    .join(ISOGRAPH_FOLDER)
                    .to_string_lossy()
                    .intern()
                    .to()
            }),
        }
        .wrap_ok()
    }
}

#[memo]
pub fn compiler_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<CompilerConfig> {
    let file = db
        .get_singleton::<ConfigFile>()
        .ok_or_else(|| Diagnostic::new("The database has no config.".to_owned(), None))?;
    CompilerConfig::parse(file)
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ProjectGlobs> {
    ProjectGlobs::new(compiler_config(db).clone_err()?)?.wrap_ok()
}

#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    compiler_config(db)
        .clone_err()?
        .artifact_folder
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.".to_owned(), None))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{DiagnosticResult, RelativePathToArtifactFolder};
    use intern::string_key::Intern;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{ConfigFile, artifact_folder, compiler_config, project_globs};
    use crate::IsographDb;
    use crate::test_profile::TestProfile;

    fn db_with_config(config: ConfigFile) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config);
        db
    }

    fn error_message<T>(result: &DiagnosticResult<T>) -> Option<&str> {
        result
            .as_ref()
            .err()
            .map(|diagnostic| diagnostic.message.as_str())
    }

    #[test]
    fn an_invalid_config_is_an_error_of_every_reader() {
        for (config, message) in [
            (
                ConfigFile::Json("{}".to_owned()),
                "The config is not valid: missing field `source_files` at line 1 column 2",
            ),
            (
                ConfigFile::Unreadable("could not read the config".to_owned()),
                "could not read the config",
            ),
        ] {
            let db = db_with_config(config);
            assert_eq!(
                error_message(compiler_config(db.reference())),
                message.wrap_some()
            );
            assert_eq!(
                error_message(project_globs(db.reference())),
                message.wrap_some()
            );
            assert_eq!(
                error_message(artifact_folder(db.reference())),
                message.wrap_some()
            );
        }
    }

    static GLOBS_READER_RUNS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn globs_are_valid(db: &IsographDb<TestProfile>) -> bool {
        GLOBS_READER_RUNS.fetch_add(1, Ordering::SeqCst);
        project_globs(db).is_ok()
    }

    #[test]
    fn an_edit_of_whitespace_does_not_run_a_reader_of_the_globs_again() {
        let mut db = db_with_config(ConfigFile::Json(
            r#"{"source_files":["src/**"]}"#.to_owned(),
        ));
        globs_are_valid(db.reference());
        db.set(ConfigFile::Json(
            r#"{ "source_files": ["src/**"] }"#.to_owned(),
        ));
        globs_are_valid(db.reference());
        assert_eq!(GLOBS_READER_RUNS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_invalid_glob_is_an_error_of_the_globs_and_not_of_the_artifact_folder() {
        let db = db_with_config(ConfigFile::Json(
            r#"{"source_files":["["],"output_directory":"src"}"#.to_owned(),
        ));
        assert!(
            error_message(project_globs(db.reference()))
                .is_some_and(|message| message.starts_with("invalid source_files glob [: ")),
        );
        assert!(artifact_folder(db.reference()).is_ok());
    }

    #[test]
    fn artifact_folder_of_a_database_without_a_config_is_an_error() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(
            error_message(artifact_folder(db.reference())),
            "The database has no config.".wrap_some()
        );
    }

    #[test]
    fn artifact_folder_of_a_config_without_an_output_directory_is_an_error() {
        let db = db_with_config(ConfigFile::Json(r#"{"source_files":[]}"#.to_owned()));
        assert_eq!(
            error_message(artifact_folder(db.reference())),
            "The config has no `output_directory`.".wrap_some()
        );
    }

    #[test]
    fn artifact_folder_is_the_isograph_folder_of_the_output_directory() {
        let db = db_with_config(ConfigFile::Json(
            r#"{"source_files":[],"output_directory":"src"}"#.to_owned(),
        ));
        assert_eq!(
            artifact_folder(db.reference()),
            "src/__isograph"
                .intern()
                .to::<RelativePathToArtifactFolder>()
                .wrap_ok()
                .reference()
        );
    }
}
