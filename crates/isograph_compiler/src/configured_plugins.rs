use std::collections::BTreeMap;

use common_lang_types::{
    ArtifactFolder, Diagnostic, FileSpan, Plugin, PluginConfigError, PluginName, PluginPath,
    RelativePathToSourceFile,
};
use isograph_config::IsographProjectConfig;
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde_json::value::RawValue;
use span::Span;

use crate::database::file_read_error;
use crate::project_config::{artifact_folder, compiler_config};
use crate::{ClientId, CompilationProfile, ConfigFile, ConfigText, IsographDb, file_contents};

/// A plugin that the config names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredPlugin {
    pub plugin: PluginName,
    /// The value under the key of the plugin.
    pub config: serde_json::Value,
    pub files: Vec<RelativePathToSourceFile>,
}

/// The plugins that the config names, and the errors of the section `plugins`.
/// A plugin with an error in its own section is not in the list.
pub type ConfiguredPlugins = (Vec<ConfiguredPlugin>, Vec<Diagnostic<Option<FileSpan>>>);

/// Has no plugins and no errors when the config as a whole is not valid.
#[memo]
pub fn configured_plugins<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> ConfiguredPlugins {
    match (
        db.get_singleton::<ConfigFile>(),
        compiler_config(db),
        artifact_folder(db),
    ) {
        (Some(file), Ok(config), Ok(artifact_folder)) => {
            read_plugin_sections(file, config, artifact_folder, db.plugins())
        }
        (None, _, _) | (_, Err(_), _) | (_, _, Err(_)) => ConfiguredPlugins::default(),
    }
}

#[memo]
pub(crate) fn configured_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    name: PluginName,
) -> Option<ConfiguredPlugin> {
    let (configured, _) = configured_plugins(db);
    configured
        .iter()
        .find(|configured| configured.plugin == name)
        .cloned()
}

/// An error for each file that a plugin needs and that `client` cannot read.
#[memo]
pub fn unreadable_plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    let (configured, _) = configured_plugins(db);
    configured
        .iter()
        .flat_map(|configured| {
            configured
                .files
                .iter()
                .map(|file| (configured.plugin, file.dereference()))
        })
        .filter_map(|(name, file)| {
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
            let span = section_span(db.get_singleton::<ConfigFile>()?, name.0);
            Diagnostic::new(message, span).wrap_some()
        })
        .collect()
}

/// `config` is what `file` contains.
pub fn read_plugin_sections<TLibrary>(
    file: &ConfigFile,
    config: &IsographProjectConfig,
    artifact_folder: &ArtifactFolder,
    plugins: &[Plugin<TLibrary>],
) -> ConfiguredPlugins {
    let error = |name: &str, message| Diagnostic::new(message, section_span(file, name));
    let mut errors = config
        .plugins
        .keys()
        .filter(|name| plugins.iter().all(|plugin| plugin.name.0 != name.as_str()))
        .map(|name| error(name, unknown_plugin(name, plugins)))
        .collect::<Vec<_>>();
    let configured = plugins
        .iter()
        .filter_map(|plugin| {
            let section = config.plugins.get(plugin.name.0)?;
            let files = plugin_files(plugin, section, artifact_folder)
                .map_err(|message| errors.push(error(plugin.name.0, message)))
                .ok()?;
            ConfiguredPlugin {
                plugin: plugin.name,
                config: section.clone(),
                files,
            }
            .wrap_some()
        })
        .collect();
    (configured, errors)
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

/// The value under the key of a plugin. `None` for the output of a script.
fn section_span(file: &ConfigFile, name: &str) -> Option<FileSpan> {
    #[derive(Deserialize)]
    struct Sections<'a> {
        #[serde(borrow)]
        plugins: BTreeMap<String, &'a RawValue>,
    }
    let ConfigFile::Readable(ConfigText::Json(text)) = file else {
        return None;
    };
    let sections = serde_json::from_str::<Sections<'_>>(text).ok()?;
    let range = text.substr_range(sections.plugins.get(name)?.get())?;
    FileSpan(Span::from_usize(range.start, range.end)).wrap_some()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, Plugin, RelativePathToSourceFile};
    use intern::Lookup;
    use pico::Database;
    use prelude::Postfix;
    use serde_json::json;

    use super::{
        ConfiguredPlugin, configured_plugins, read_plugin_sections, unreadable_plugin_files,
    };
    use crate::test_profile::{CLIENT, FILES, TestProfile, config_directory};
    use crate::{ConfigFile, ConfigText, IsographDb, project_globs};

    fn path(path: &str) -> RelativePathToSourceFile {
        RelativePathToSourceFile::in_config_directory(path).expect("the path is in the directory")
    }

    /// The message of each error, and the text at its location.
    fn errors(text: &str, plugins: &[Plugin<()>]) -> Vec<(String, String)> {
        let file = ConfigFile::Readable(ConfigText::Json(text.to_owned()));
        let config = file.parse().expect("the rest of the config is valid");
        let folder = config_directory().join_artifact_folder(config.artifact_folder.reference());
        let (_, errors) = read_plugin_sections(
            file.reference(),
            config.reference(),
            folder.reference(),
            plugins,
        );
        errors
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
        let (configured, errors) = configured_plugins(db.reference());
        assert_eq!(
            configured.as_slice(),
            [ConfiguredPlugin {
                plugin: FILES.name,
                config: json!(["a.txt"]),
                files: path("a.txt").wrap_vec(),
            }]
        );
        assert_eq!(errors.len(), 1);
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
    fn a_plugin_that_the_config_does_not_name_is_not_configured() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": [] }"#.to_owned(),
        )));
        assert_eq!(
            configured_plugins(db.reference()).clone(),
            (Vec::new(), Vec::new())
        );
    }
}
