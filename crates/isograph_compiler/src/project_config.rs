use common_lang_types::{
    ArtifactFolder, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, FileSpan,
};
use isograph_config::{IsographProjectConfig, RelativePathToArtifactFolder};
use pico_macros::{Singleton, memo};
use prelude::{ErrClone, Postfix};
use span::Span;

use crate::{CompilationProfile, IsographDb, ProjectGlobs};

/// The config file as the daemon last read it.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub enum ConfigFile {
    Readable(ConfigText),
    /// The message of the error that reading, running or checking the config
    /// gave.
    Unreadable(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigText {
    /// The text of a `.json` config.
    Json(String),
    /// The JSON that a `.js` or `.ts` config printed.
    ScriptOutput(String),
}

/// The location of an error is in the config file. It is `None` for an error
/// without a known position, such as an error in the output of a script.
pub type ConfigResult<T> = Result<T, Diagnostic<Option<FileSpan>>>;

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
    pub fn parse(file: &ConfigFile) -> ConfigResult<Self> {
        match file {
            ConfigFile::Readable(text) => Self::parse_text(text),
            ConfigFile::Unreadable(message) => Diagnostic::new(message, None).wrap_err(),
        }
    }

    /// Fails if the text is not a valid config.
    pub fn parse_text(text: &ConfigText) -> ConfigResult<Self> {
        let config = match text {
            ConfigText::Json(text) => {
                parse_settings(text, |error| error_span(text, error).wrap_some())
            }
            ConfigText::ScriptOutput(text) => parse_settings(text, |_| None),
        }?;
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

fn parse_settings(
    text: &str,
    location: impl FnOnce(&serde_json::Error) -> Option<FileSpan>,
) -> ConfigResult<IsographProjectConfig> {
    serde_json::from_str::<IsographProjectConfig>(text).map_err(|error| {
        Diagnostic::new(
            format!("The config is not valid: {error}"),
            location(error.reference()),
        )
    })
}

/// The last character that `serde_json` read before it stopped.
fn error_span(text: &str, error: &serde_json::Error) -> FileSpan {
    let line_start = text
        .split_inclusive('\n')
        .take(error.line().saturating_sub(1))
        .map(str::len)
        .sum::<usize>();
    // The column is the number of bytes of the line that were read.
    let end = line_start + error.column();
    let start = end.saturating_sub(1).max(line_start);
    FileSpan(Span::from_usize(
        text.floor_char_boundary(start),
        text.ceil_char_boundary(end),
    ))
}

#[memo]
pub fn compiler_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfigResult<CompilerConfig> {
    let file = db
        .get_singleton::<ConfigFile>()
        .ok_or_else(|| Diagnostic::new("The database has no config.", None))?;
    CompilerConfig::parse(file)
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfigResult<ProjectGlobs> {
    ProjectGlobs::new(compiler_config(db).clone_err()?)
}

/// Fails if the config is not valid or has no `output_directory`.
#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ArtifactFolder> {
    let folder = compiler_config(db)
        .clone_err()
        .map_err(|error| error.map_location(|_| None))?
        .artifact_folder
        .as_ref()
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.", None))?;
    db.get_singleton::<CurrentWorkingDirectory>()
        .ok_or_else(|| Diagnostic::new("The database has no config directory.", None))?
        .join_artifact_folder(folder)
        .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{ArtifactFolder, Diagnostic};
    use intern::Lookup;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{
        CompilerConfig, ConfigFile, ConfigText, artifact_folder, compiler_config, project_globs,
    };
    use crate::IsographDb;
    use crate::test_profile::{TestProfile, config_directory};

    fn db_with_config(config: ConfigFile) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config_directory());
        db.set(config);
        db
    }

    fn db_with_output_directory(directory: &str) -> IsographDb<TestProfile> {
        db_with_config(ConfigFile::Readable(ConfigText::Json(format!(
            r#"{{"source_files":[],"output_directory":"{directory}"}}"#
        ))))
    }

    fn error_message<T, L>(result: &Result<T, Diagnostic<L>>) -> Option<&str> {
        result
            .as_ref()
            .err()
            .map(|diagnostic| diagnostic.message.lookup())
    }

    #[test]
    fn an_invalid_config_is_an_error_of_every_reader() {
        for (config, message) in [
            (
                ConfigFile::Readable(ConfigText::Json("{}".to_owned())),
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

    #[test]
    fn an_error_is_at_the_last_character_that_was_read() {
        for (before, last, after) in [
            ("", "", ""),
            ("{\n", "", ""),
            ("{\n  \"source_file", "\"", ": []\n}"),
            ("{\r\n  \"source_files\": [],\r\n", "}", "\r\n"),
            ("{\n  \"source_files\": ", "é", "\n}"),
        ] {
            let text = format!("{before}{last}{after}");
            let error = CompilerConfig::parse_text(ConfigText::Json(text.clone()).reference())
                .expect_err("the config is not valid");
            let span = error.location.expect("the text is the file").0;
            assert_eq!(
                (
                    &text[..span.start as usize],
                    &text[span.as_usize_range()],
                    &text[span.end as usize..]
                ),
                (before, last, after)
            );
        }
    }

    #[test]
    fn an_error_in_the_output_of_a_script_has_no_location() {
        let error =
            CompilerConfig::parse_text(ConfigText::ScriptOutput("{}".to_owned()).reference())
                .expect_err("the config has no source files");
        assert_eq!(error.location, None);
    }

    static GLOBS_READER_RUNS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn globs_are_valid(db: &IsographDb<TestProfile>) -> bool {
        GLOBS_READER_RUNS.fetch_add(1, Ordering::SeqCst);
        project_globs(db).is_ok()
    }

    #[test]
    fn an_edit_of_whitespace_does_not_run_a_reader_of_the_globs_again() {
        let mut db = db_with_config(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"]}"#.to_owned(),
        )));
        globs_are_valid(db.reference());
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": ["src/**"] }"#.to_owned(),
        )));
        globs_are_valid(db.reference());
        assert_eq!(GLOBS_READER_RUNS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_invalid_glob_is_an_error_of_the_globs_and_not_of_the_artifact_folder() {
        let db = db_with_config(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["["],"output_directory":"src"}"#.to_owned(),
        )));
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
        let db = db_with_config(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":[]}"#.to_owned(),
        )));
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
                    .map(ArtifactFolder::as_path)
                    .ok(),
                Path::new("/tmp/proj/src/__isograph").wrap_some(),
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
