use common_lang_types::{
    ArtifactFolder, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, FileSpan,
};
use isograph_config::IsographProjectConfig;
use pico_macros::{Singleton, memo};
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use serde_json::value::RawValue;
use span::Span;

use crate::{CompilationProfile, IsographDb, PatternIndex, ProjectGlobs};

/// The config file as the daemon last read it.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub enum ConfigFile {
    Readable(ConfigText),
    /// The message of the error that reading, running or checking the config
    /// gave.
    Unreadable(String),
}

/// The last version of the config for which `config_errors` was empty. The
/// database has none if every version had an error.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub struct LastValidConfig(pub ConfigText);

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

impl ConfigFile {
    /// Fails if the file could not be read or is not a valid config.
    pub fn parse(&self) -> ConfigResult<IsographProjectConfig> {
        match self {
            ConfigFile::Readable(text) => text.parse(),
            ConfigFile::Unreadable(message) => Diagnostic::new(message, None).wrap_err(),
        }
    }

    /// The location of a pattern of `source_files`. `None` if the text of the
    /// config is not in the file.
    pub fn pattern_span(&self, PatternIndex(index): PatternIndex) -> Option<FileSpan> {
        let ConfigFile::Readable(ConfigText::Json(text)) = self else {
            return None;
        };
        let written = serde_json::from_str::<WrittenPatterns>(text).ok()?;
        let range = text.substr_range(written.source_files.get(index)?.get())?;
        FileSpan(Span::from_usize(range.start, range.end)).wrap_some()
    }
}

/// The part of a config that has the patterns, as slices of its text.
#[derive(Deserialize)]
struct WrittenPatterns<'a> {
    #[serde(borrow)]
    source_files: Vec<&'a RawValue>,
}

impl ConfigText {
    /// Fails if the text is not a valid config.
    pub fn parse(&self) -> ConfigResult<IsographProjectConfig> {
        match self {
            ConfigText::Json(text) => {
                parse_settings(text, |error| error_span(text, error).wrap_some())
            }
            ConfigText::ScriptOutput(text) => parse_settings(text, |_| None),
        }
    }
}

fn parse_settings(
    text: &str,
    location: impl FnOnce(&serde_json::Error) -> Option<FileSpan>,
) -> ConfigResult<IsographProjectConfig> {
    IsographProjectConfig::from_json(text)
        .map_err(|error| Diagnostic::new(error.to_string(), location(error.0.reference())))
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

/// The settings of `LastValidConfig`, or of `ConfigFile` if there is none.
#[memo]
pub(crate) fn compiler_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<IsographProjectConfig> {
    match db.get_singleton::<LastValidConfig>() {
        Some(LastValidConfig(text)) => text.parse(),
        None => db
            .get_singleton::<ConfigFile>()
            .ok_or_else(|| Diagnostic::new("The database has no config.", None))?
            .parse(),
    }
    .map_err(|error| error.map_location(|_| None))
}

pub fn config_globs(config: &ConfigFile) -> ConfigResult<ProjectGlobs> {
    config.parse().and_then(|settings| {
        ProjectGlobs::new(settings.reference())
            .map_err(|error| error.map_location(|pattern| config.pattern_span(pattern)))
    })
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ProjectGlobs> {
    ProjectGlobs::new(compiler_config(db).clone_err()?)
        .map_err(|error| error.map_location(|_| None))
}

/// Fails if the config is not valid and no earlier version was.
#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ArtifactFolder> {
    let config = compiler_config(db).clone_err()?;
    db.get_singleton::<CurrentWorkingDirectory>()
        .ok_or_else(|| Diagnostic::new("The database has no config directory.", None))?
        .join_artifact_folder(config.artifact_folder.reference())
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

    use super::{ConfigFile, ConfigText, artifact_folder, compiler_config, project_globs};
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
            let error = ConfigText::Json(text.clone())
                .parse()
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
        let error = ConfigText::ScriptOutput("{}".to_owned())
            .parse()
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
            "The config is not valid: `output_directory` must be relative to the folder of the config: `/project/out` has a root or a drive letter at line 1 column 53".wrap_some()
        );
    }
}
