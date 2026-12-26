use std::collections::BTreeMap;

use common_lang_types::{
    ArtifactFolder, CurrentWorkingDirectory, Diagnostic, FileSpan, Plugin, PluginConfigError,
    PluginName, PluginPath, RelativePathToSourceFile,
};
use isograph_config::IsographProjectConfig;
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde_json::value::RawValue;
use span::Span;

use crate::database::file_read_error;
use crate::project_config::{artifact_folder, compiler_config, config_globs};
use crate::{ClientId, CompilationProfile, ConfigFile, ConfigText, IsographDb, file_contents};

/// A plugin that the config names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredPlugin {
    pub plugin: PluginName,
    /// The value under the key of the plugin.
    pub config: serde_json::Value,
    pub files: Vec<RelativePathToSourceFile>,
}

/// An error of the value under a key of the section `plugins`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginSectionError<'a> {
    pub key: &'a str,
    pub message: String,
}

/// The plugins of the last config without an error. If there was none, a plugin
/// with an error in its section is not in the list, and the list is empty if
/// the config as a whole is not valid.
#[memo]
pub fn configured_plugins<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> Vec<ConfiguredPlugin> {
    match (compiler_config(db), artifact_folder(db)) {
        (Ok(config), Ok(artifact_folder)) => {
            read_plugin_sections(config, artifact_folder, db.plugins())
                .filter_map(Result::ok)
                .collect()
        }
        (Err(_), _) | (_, Err(_)) => Vec::new(),
    }
}

#[memo]
pub(crate) fn configured_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    name: PluginName,
) -> Option<ConfiguredPlugin> {
    configured_plugins(db)
        .iter()
        .find(|configured| configured.plugin == name)
        .cloned()
}

/// The errors of `ConfigFile`.
#[memo]
pub fn config_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    match (
        db.get_singleton::<ConfigFile>(),
        db.get_singleton::<CurrentWorkingDirectory>(),
    ) {
        (Some(file), Some(directory)) => {
            errors_in_config(file, directory.dereference(), db.plugins())
        }
        (None, _) | (_, None) => {
            Diagnostic::new("The database has no config or no config directory.", None).wrap_vec()
        }
    }
}

/// The error of the config as a whole or of `source_files`, and then those of
/// the section `plugins`.
pub fn errors_in_config<TLibrary>(
    file: &ConfigFile,
    config_directory: CurrentWorkingDirectory,
    plugins: &[Plugin<TLibrary>],
) -> Vec<Diagnostic<Option<FileSpan>>> {
    let of_plugins = file.parse().map_or_default(|config| {
        let folder = config_directory.join_artifact_folder(config.artifact_folder.reference());
        read_plugin_sections(config.reference(), folder.reference(), plugins)
            .filter_map(Result::err)
            .map(|PluginSectionError { key, message }| {
                Diagnostic::new(message, section_span(file, key))
            })
            .collect::<Vec<_>>()
    });
    config_globs(file)
        .err()
        .into_iter()
        .chain(of_plugins)
        .collect()
}

/// An error for each file that a plugin needs and that `client` cannot read. It
/// has no location if `ConfigFile` has another value under the key of the
/// plugin than the config that names the file.
#[memo]
pub fn unreadable_plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    configured_plugins(db)
        .iter()
        .flat_map(|configured| {
            configured
                .files
                .iter()
                .map(move |file| (configured, file.dereference()))
        })
        .filter_map(|(configured, file)| {
            let name = configured.plugin;
            if file_contents(db, client, file).is_some() {
                return None;
            }
            let message = match file_read_error(db, client, file) {
                Some(error) => {
                    format!(
                        "The plugin `{name}` cannot read `{file}`. {}",
                        error.message
                    )
                }
                None => {
                    format!("The plugin `{name}` needs the file `{file}`, which does not exist.")
                }
            };
            let span = db
                .get_singleton::<ConfigFile>()
                .and_then(|current| written_section(current, name.0))
                .filter(|(_, written)| *written == configured.config)
                .map(|(span, _)| span);
            Diagnostic::new(message, span).wrap_some()
        })
        .collect()
}

/// The plugin or the error of each key of the section `plugins`.
pub fn read_plugin_sections<'a, TLibrary>(
    config: &'a IsographProjectConfig,
    artifact_folder: &'a ArtifactFolder,
    plugins: &'a [Plugin<TLibrary>],
) -> impl Iterator<Item = Result<ConfiguredPlugin, PluginSectionError<'a>>> {
    config.plugins.iter().map(move |(key, section)| {
        let error = |message| PluginSectionError { key, message };
        let plugin = plugins
            .iter()
            .find(|plugin| plugin.name.0 == key)
            .ok_or_else(|| error(unknown_plugin(key, plugins)))?;
        let files = plugin_files(plugin, section, artifact_folder).map_err(error)?;
        ConfiguredPlugin {
            plugin: plugin.name,
            config: section.clone(),
            files,
        }
        .wrap_ok()
    })
}

fn unknown_plugin<TLibrary>(name: &str, plugins: &[Plugin<TLibrary>]) -> String {
    let known = plugins
        .iter()
        .map(|plugin| format!("`{}`", plugin.name))
        .collect::<Vec<_>>();
    if known.is_empty() {
        format!("This compiler has no plugin `{name}`. It has no plugins.")
    } else {
        format!(
            "This compiler has no plugin `{name}`. It has {}.",
            known.join(", ")
        )
    }
}

fn plugin_files<TLibrary>(
    plugin: &Plugin<TLibrary>,
    section: &serde_json::Value,
    artifact_folder: &ArtifactFolder,
) -> Result<Vec<RelativePathToSourceFile>, String> {
    let name = plugin.name;
    (plugin.files)(section)
        .map_err(|PluginConfigError(message)| {
            format!("The config of the plugin `{name}` is not valid: {message}")
        })?
        .into_iter()
        .map(|PluginPath(path)| {
            let file =
                RelativePathToSourceFile::in_config_directory(path.as_str()).ok_or_else(|| {
                    format!(
                        "The plugin `{name}` cannot read `{path}`, because it is not in the \
                         folder of the config file."
                    )
                })?;
            let absolute = artifact_folder.config_directory().join(file);
            if absolute.as_path().starts_with(artifact_folder.as_path()) {
                return format!(
                    "The plugin `{name}` cannot read `{path}`, because it is in the folder of the \
                     generated files."
                )
                .wrap_err();
            }
            file.wrap_ok()
        })
        .collect()
}

fn section_span(file: &ConfigFile, key: &str) -> Option<FileSpan> {
    written_section(file, key).map(|(span, _)| span)
}

/// The value under a key of the section `plugins` with its location. `None` for
/// the output of a script.
fn written_section(file: &ConfigFile, key: &str) -> Option<(FileSpan, serde_json::Value)> {
    #[derive(Deserialize)]
    struct Sections<'a> {
        #[serde(borrow)]
        plugins: BTreeMap<String, &'a RawValue>,
    }
    let ConfigFile::Readable(ConfigText::Json(text)) = file else {
        return None;
    };
    let sections = serde_json::from_str::<Sections<'_>>(text).ok()?;
    let section = sections.plugins.get(key)?.get();
    let range = text.substr_range(section)?;
    let span = FileSpan(Span::from_usize(range.start, range.end));
    (span, serde_json::from_str(section).ok()?).wrap_some()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, Plugin, RelativePathToSourceFile};
    use intern::Lookup;
    use pico::Database;
    use prelude::Postfix;
    use serde_json::json;

    use super::{
        ConfiguredPlugin, config_errors, configured_plugins, errors_in_config,
        unreadable_plugin_files,
    };
    use crate::test_profile::{CLIENT, FILES, TestProfile, config_directory};
    use crate::{ConfigFile, ConfigText, IsographDb, LastValidConfig, project_globs};

    fn path(path: &str) -> RelativePathToSourceFile {
        RelativePathToSourceFile::in_config_directory(path).expect("the path is in the directory")
    }

    /// The message of each error, and the text at its location.
    fn errors(text: &str, plugins: &[Plugin<()>]) -> Vec<(String, String)> {
        let file = ConfigFile::Readable(ConfigText::Json(text.to_owned()));
        errors_in_config(file.reference(), config_directory(), plugins)
            .into_iter()
            .map(|error| {
                let span = error.location.expect("the text is the file").0;
                (
                    error.message.lookup().to_owned(),
                    text[span.as_usize_range()].to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn an_error_is_at_the_section_of_its_plugin() {
        let expected = |message: &str, text: &str| (message.to_owned(), text.to_owned()).wrap_vec();
        for (section, message) in [
            (
                "{ \"a\": 1 }",
                "The config of the plugin `files` is not valid: invalid type: map, expected a \
                 sequence",
            ),
            (
                "[\"a.txt\", \"../b.txt\"]",
                "The plugin `files` cannot read `../b.txt`, because it is not in the folder of the \
                 config file.",
            ),
            (
                "[\"__isograph/a.txt\"]",
                "The plugin `files` cannot read `__isograph/a.txt`, because it is in the folder of \
                 the generated files.",
            ),
        ] {
            let text = format!(
                "{{\n  \"source_files\": [],\n  \"plugins\": {{ \"files\": {section} }}\n}}"
            );
            assert_eq!(errors(text.as_str(), &[FILES]), expected(message, section));
        }
        let text = r#"{ "source_files": [], "plugins": { "é": {}, "files": [] } }"#;
        assert_eq!(
            errors(text, &[FILES]),
            expected("This compiler has no plugin `é`. It has `files`.", "{}")
        );
        let text = r#"{ "source_files": [], "plugins": { "files": [] } }"#;
        assert_eq!(
            errors(text, &[]),
            expected(
                "This compiler has no plugin `files`. It has no plugins.",
                "[]"
            )
        );
    }

    #[test]
    fn an_error_of_one_plugin_does_not_affect_the_rest_of_the_project() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(
            json!({ "source_files": [], "plugins": { "files": ["a.txt"], "other": {} } })
                .to_string(),
        )));
        assert_eq!(
            configured_plugins(db.reference()).as_slice(),
            [ConfiguredPlugin {
                plugin: FILES.name,
                config: json!(["a.txt"]),
                files: path("a.txt").wrap_vec(),
            }]
        );
        assert_eq!(config_errors(db.reference()).len(), 1);
        assert!(project_globs(db.reference()).is_ok());
    }

    #[test]
    fn a_file_that_a_plugin_cannot_read_is_an_error_of_the_config() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": [], "plugins": { "files": ["a.txt", "b.txt", "c.txt"] } }"#
                .to_owned(),
        )));
        db.insert_disk_file(path("a.txt"), "A".to_owned());
        db.set_disk_file(
            path("b.txt"),
            Diagnostic::new("The file could not be read: denied", None).wrap_err(),
        );
        let errors = unreadable_plugin_files(db.reference(), CLIENT);
        assert_eq!(
            errors
                .iter()
                .map(|error| error.message.lookup())
                .collect::<Vec<_>>(),
            [
                "The plugin `files` cannot read `b.txt`. The file could not be read: denied",
                "The plugin `files` needs the file `c.txt`, which does not exist.",
            ]
        );
    }

    #[test]
    fn a_missing_file_has_a_location_only_if_the_section_did_not_change() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(config_directory());
        db.set(LastValidConfig(ConfigText::Json(
            r#"{ "source_files": [], "plugins": { "files": ["a.txt"] } }"#.to_owned(),
        )));
        for (section, location) in [
            (r#"["a.txt"]"#, r#"["a.txt"]"#.wrap_some()),
            (r#"[ "a.txt" ]"#, r#"[ "a.txt" ]"#.wrap_some()),
            (r#"["b.txt"]"#, None),
        ] {
            let text =
                format!(r#"{{ "source_files": ["["], "plugins": {{ "files": {section} }} }}"#);
            db.set(ConfigFile::Readable(ConfigText::Json(text.clone())));
            let [error] = unreadable_plugin_files(db.reference(), CLIENT).as_slice() else {
                panic!("the plugin needs one file");
            };
            assert_eq!(
                error.message.lookup(),
                "The plugin `files` needs the file `a.txt`, which does not exist."
            );
            assert_eq!(
                error.location.map(|span| &text[span.0.as_usize_range()]),
                location
            );
        }
    }

    #[test]
    fn a_plugin_that_the_config_does_not_name_is_not_configured() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": [] }"#.to_owned(),
        )));
        db.set(config_directory());
        assert_eq!(configured_plugins(db.reference()).as_slice(), []);
        assert_eq!(config_errors(db.reference()).as_slice(), []);
    }
}
