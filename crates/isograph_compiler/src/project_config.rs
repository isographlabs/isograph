use common_lang_types::{Diagnostic, DiagnosticResult, RelativePathToArtifactFolder};
use isograph_config::IsographProjectConfig;
use pico_macros::{Singleton, memo};
use prelude::{ErrClone, Postfix};

use crate::{CompilationProfile, IsographDb, ProjectGlobs};

/// The config file as the daemon last read it.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub enum ConfigFile {
    /// The text of a `.json` config, or the text that a `.js` or `.ts` config
    /// printed.
    Json(String),
    /// The message of the error that reading, running or checking the config
    /// gave.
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
                return Diagnostic::new(message, None).wrap_err();
            }
        };
        let config = serde_json::from_str::<IsographProjectConfig>(text)
            .map_err(|error| Diagnostic::new(format!("The config is not valid: {error}"), None))?;
        let artifact_folder = config
            .output_directory
            .map(|directory| {
                RelativePathToArtifactFolder::in_output_directory(directory.as_path())
                    .map_err(|error| {
                        Diagnostic::new(
                            format!(
                                "The config is not valid: `output_directory` is `{}`, but it must be relative to the folder of the config: {error}",
                                directory.display()
                            ),
                            None,
                        )
                    })
            })
            .transpose()?;
        CompilerConfig {
            source_files: config.source_files,
            artifact_folder,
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
        .ok_or_else(|| Diagnostic::new("The database has no config.", None))?;
    CompilerConfig::parse(file)
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ProjectGlobs> {
    ProjectGlobs::new(compiler_config(db).clone_err()?)
}

#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    compiler_config(db)
        .clone_err()?
        .artifact_folder
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.", None))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::DiagnosticResult;
    use intern::Lookup;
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

    fn db_with_output_directory(directory: &str) -> IsographDb<TestProfile> {
        db_with_config(ConfigFile::Json(format!(
            r#"{{"source_files":[],"output_directory":"{directory}"}}"#
        )))
    }

    fn error_message<T>(result: &DiagnosticResult<T>) -> Option<&str> {
        result
            .as_ref()
            .err()
            .map(|diagnostic| diagnostic.message.lookup())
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
        for directory in ["src", "./src", "lib/../src"] {
            let db = db_with_output_directory(directory);
            assert_eq!(
                artifact_folder(db.reference())
                    .as_ref()
                    .map(|folder| folder.lookup())
                    .ok(),
                "src/__isograph".wrap_some(),
                "{directory}"
            );
        }
    }

    #[test]
    fn an_absolute_output_directory_is_an_error_of_the_config() {
        let db = db_with_output_directory("/project/out");
        assert_eq!(
            error_message(compiler_config(db.reference())),
            "The config is not valid: `output_directory` is `/project/out`, but it must be relative to the folder of the config: the path has a root or a drive letter".wrap_some()
        );
    }
}
