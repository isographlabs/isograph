use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    ArtifactFolder, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, FileSpan,
    RelativePathToSourceFile,
};
use isograph_config::IsographProjectConfig;
use pico::Database;
use pico_macros::{Singleton, memo};
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use serde_json::value::RawValue;
use span::Span;

use crate::plugin::{
    plugin_conflicts, plugin_names, plugin_type_errors, plugin_with_config, resolved_plugin_files,
    unreadable_plugin_files,
};
use crate::{ClientId, CompilationProfile, IsographDb, PatternIndex, Plugins, ProjectGlobs};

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
    fn pattern_span(&self, PatternIndex(index): PatternIndex) -> Option<FileSpan> {
        self.value_span(|written| written.source_files.get(index).copied())
    }

    /// The location of the value under the key of a plugin. `None` if the text
    /// of the config is not in the file.
    fn plugin_config_span(&self, name: &str) -> Option<FileSpan> {
        self.value_span(|written| written.plugins.get(name).copied())
    }

    fn value_span(
        &self,
        value: impl for<'a> FnOnce(&WrittenConfig<'a>) -> Option<&'a RawValue>,
    ) -> Option<FileSpan> {
        let ConfigFile::Readable(ConfigText::Json(text)) = self else {
            return None;
        };
        let written = serde_json::from_str::<WrittenConfig>(text).ok()?;
        let range = text.substr_range(value(written.reference())?.get())?;
        FileSpan(Span::from_usize(range.start, range.end)).wrap_some()
    }
}

/// The parts of a config that an error can be at, as slices of its text.
#[derive(Deserialize)]
struct WrittenConfig<'a> {
    #[serde(borrow)]
    source_files: Vec<&'a RawValue>,
    #[serde(borrow, default)]
    plugins: BTreeMap<String, &'a RawValue>,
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

fn config_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfigResult<&ConfigFile> {
    db.get_singleton::<ConfigFile>()
        .ok_or_else(|| Diagnostic::new("The database has no config.", None))
}

#[memo]
pub(crate) fn compiler_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfigResult<IsographProjectConfig> {
    config_file(db)?.parse()
}

pub fn config_globs(file: &ConfigFile) -> ConfigResult<ProjectGlobs> {
    file.parse().and_then(|config| {
        ProjectGlobs::new(config.reference())
            .map_err(|error| error.map_location(|pattern| file.pattern_span(pattern)))
    })
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfigResult<ProjectGlobs> {
    config_globs(config_file(db)?)
}

/// The name of each plugin in the config, with its files or with the messages
/// of the errors in its value.
fn files_by_plugin<TProfile: CompilationProfile>(
    config: &IsographProjectConfig,
    directory: CurrentWorkingDirectory,
    plugins: Plugins<TProfile>,
) -> impl Iterator<Item = (&str, Result<Vec<RelativePathToSourceFile>, Vec<String>>)> {
    config.plugins.iter().map(move |(name, value)| {
        let files = plugin_with_config(plugins, name, value)
            .and_then(|plugin| resolved_plugin_files(plugin.as_ref(), name, directory));
        (name.as_str(), files)
    })
}

/// The files of each plugin whose value in the config has no error.
pub fn plugin_files<TProfile: CompilationProfile>(
    file: &ConfigFile,
    directory: CurrentWorkingDirectory,
    plugins: Plugins<TProfile>,
) -> BTreeSet<RelativePathToSourceFile> {
    file.parse()
        .iter()
        .flat_map(|config| files_by_plugin(config, directory, plugins))
        .filter_map(|(_, files)| files.ok())
        .flatten()
        .collect()
}

/// The error of the config as a whole or of `source_files`, and then the errors
/// of the section `plugins`.
pub fn errors_in_config<TProfile: CompilationProfile>(
    file: &ConfigFile,
    directory: CurrentWorkingDirectory,
    plugins: Plugins<TProfile>,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    let config = file.parse();
    let plugin_errors = config
        .iter()
        .flat_map(|config| files_by_plugin(config, directory, plugins))
        .filter_map(|(name, files)| (name, files.err()?).wrap_some())
        .flat_map(|(name, errors)| {
            errors
                .into_iter()
                .map(|message| Diagnostic::new(message, file.plugin_config_span(name)))
        });
    config_globs(file)
        .err()
        .into_iter()
        .chain(plugin_errors)
        .collect()
}

/// The errors of `errors_in_config`, then an error for each file of a plugin
/// that cannot be read from disk, then the errors in the types of the fields of
/// plugins, and then the conflicts between these fields. A conflict is at the
/// value of the plugin that is later in the config.
#[memo]
pub fn config_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    let (file, directory) = match (config_file(db), config_directory(db)) {
        (Ok(file), Ok(directory)) => (file, directory),
        (Err(error), _) => return error.wrap_vec(),
        (_, Err(error)) => return error.map_location(|_| None).wrap_vec(),
    };
    let spans = plugin_names(db)
        .filter_map(|plugin| (plugin, file.plugin_config_span(plugin.0)?).wrap_some())
        .collect::<BTreeMap<_, _>>();
    let unreadable = plugin_names(db).flat_map(|plugin| {
        let span = spans.get(plugin.reference()).copied();
        unreadable_plugin_files(db, plugin)
            .iter()
            .map(move |message| Diagnostic::new(message, span))
    });
    let types = plugin_type_errors(db, client)
        .map(|(plugin, message)| Diagnostic::new(message, spans.get(plugin.reference()).copied()));
    let conflicts = plugin_conflicts(db, client)
        .iter()
        .map(|(message, plugins)| {
            let spans = plugins.iter().filter_map(|plugin| spans.get(plugin));
            let latest = spans.copied().max_by_key(|span| span.0.start);
            Diagnostic::new(message, latest)
        });
    errors_in_config(file, directory, db.plugins())
        .into_iter()
        .chain(unreadable)
        .chain(types)
        .chain(conflicts)
        .collect()
}

pub(crate) fn config_directory<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<CurrentWorkingDirectory> {
    db.get_singleton::<CurrentWorkingDirectory>()
        .copied()
        .ok_or_else(|| Diagnostic::new("The database has no config directory.", None))
}

/// Fails if the config is not valid.
#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ArtifactFolder> {
    let config = compiler_config(db)
        .clone_err()
        .map_err(|error| error.map_location(|_| None))?;
    config_directory(db)?
        .join_artifact_folder(config.artifact_folder.reference())
        .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{
        ArtifactFolder, ConstExportName, Diagnostic, FileSpan, RelativePathToSourceFile,
        SelectableName,
    };
    use intern::Lookup;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;
    use serde::Deserialize;

    use super::{
        ConfigFile, ConfigText, artifact_folder, compiler_config, config_errors, errors_in_config,
        project_globs,
    };
    use crate::test_profile::{
        CLIENT, TestHostLanguage, TestProfile, config_directory, source_path,
    };
    use crate::{ClientId, CompilationProfile, Field, FieldOwner, IsographDb, Plugin};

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

    /// Each key of the config is a file.
    #[derive(Debug)]
    struct TestPlugin;

    #[derive(Deserialize)]
    struct TestConfig {}

    impl Plugin<TestHostLanguage> for TestPlugin {
        const NAME: &'static str = "test";

        type Config = BTreeMap<PathBuf, Vec<TestConfig>>;

        fn files(config: &Self::Config) -> Vec<PathBuf> {
            config.keys().cloned().collect()
        }

        fn field<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
            _: &IsographDb<TProfile>,
            _: ClientId,
            _: &Self::Config,
            _: FieldOwner,
            _: SelectableName,
        ) -> Option<Field> {
            None
        }

        fn field_names<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
            _: &IsographDb<TProfile>,
            _: ClientId,
            _: &Self::Config,
            _: FieldOwner,
        ) -> Vec<SelectableName> {
            Vec::new()
        }

        fn artifact<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
            _: &IsographDb<TProfile>,
            _: ClientId,
            _: &Self::Config,
            _: ConstExportName,
        ) -> Option<()> {
            None
        }

        fn errors<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
            _: &IsographDb<TProfile>,
            _: ClientId,
            _: &Self::Config,
            _: RelativePathToSourceFile,
        ) -> Vec<Diagnostic<FileSpan>> {
            Vec::new()
        }
    }

    fn assert_plugin_errors(plugin: &str, value: &str, messages: &[&str]) {
        let text = format!(r#"{{ "source_files": [], "plugins": {{ "{plugin}": {value} }} }}"#);
        let file = ConfigFile::Readable(ConfigText::Json(text.clone()));
        let errors =
            errors_in_config::<TestProfile>(file.reference(), config_directory(), &[&TestPlugin])
                .into_iter()
                .map(|error| {
                    let span = error.location.expect("the text is the file").0;
                    assert_eq!(&text[span.as_usize_range()], value);
                    error.message.lookup()
                })
                .collect::<Vec<_>>();
        assert_eq!(errors, messages);
    }

    #[test]
    fn an_unknown_plugin_is_an_error() {
        assert_plugin_errors("é", "{}", &["This compiler has no plugin `é`."]);
    }

    #[test]
    fn a_value_that_a_plugin_cannot_deserialize_is_an_error() {
        assert_plugin_errors(
            "test",
            "1",
            &[
                "The config of the plugin `test` is not valid: invalid type: integer `1`, expected a map",
            ],
        );
    }

    #[test]
    fn a_file_of_a_plugin_that_cannot_be_read_is_an_error() {
        let value = r#"{ "a.txt": [] }"#;
        let text = format!(r#"{{ "source_files": [], "plugins": {{ "test": {value} }} }}"#);
        let mut db = IsographDb::<TestProfile>::new(&[&TestPlugin]);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(text.clone())));
        let errors = |db: &IsographDb<TestProfile>| {
            config_errors(db, CLIENT)
                .iter()
                .map(|error| {
                    let span = error.location.expect("the text is the file").0;
                    (&text[span.as_usize_range()], error.message.lookup())
                })
                .collect::<Vec<_>>()
        };
        let path = source_path("a.txt");
        db.set_disk_file(path, Diagnostic::new("It is a folder.", None).wrap_err());
        assert_eq!(
            errors(db.reference()),
            [(
                value,
                "The plugin `test` cannot read `a.txt`. It is a folder."
            )]
        );
        db.insert_disk_file(path, String::new());
        assert_eq!(errors(db.reference()), []);
    }

    #[test]
    fn each_key_that_the_config_of_a_plugin_does_not_read_is_an_error() {
        assert_plugin_errors(
            "test",
            r#"{ "list": [{}, { "a": 1, "b": 2 }] }"#,
            &[
                "The config of the plugin `test` is not valid: unknown key `list.1.a`.",
                "The config of the plugin `test` is not valid: unknown key `list.1.b`.",
            ],
        );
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
