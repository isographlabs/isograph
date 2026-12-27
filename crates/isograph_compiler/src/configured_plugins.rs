use std::collections::BTreeMap;

use common_lang_types::{
    Diagnostic, FileSpan, Plugin, PluginName, PluginPath, RelativePathToSourceFile,
};
use isograph_config::IsographProjectConfig;
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde_json::value::RawValue;
use span::Span;

use crate::project_config::{compiler_config, config_globs};
use crate::{CompilationProfile, ConfigFile, ConfigText, IsographDb};

/// A plugin that the config names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredPlugin {
    pub plugin: PluginName,
    /// The value under the key of the plugin.
    pub config: serde_json::Value,
    pub files: Vec<RelativePathToSourceFile>,
}

/// A plugin with an error in its section is not in the list, and the list is
/// empty if the config as a whole is not valid.
#[memo]
pub fn configured_plugins<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> Vec<ConfiguredPlugin> {
    compiler_config(db).as_ref().map_or_default(|config| {
        read_plugin_sections(config, db.plugins())
            .filter_map(Result::ok)
            .collect()
    })
}

#[memo]
pub fn config_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> Vec<Diagnostic<Option<FileSpan>>> {
    match db.get_singleton::<ConfigFile>() {
        Some(file) => errors_in_config(file, db.plugins()),
        None => Diagnostic::new("The database has no config.", None).wrap_vec(),
    }
}

/// The error of the config as a whole or of `source_files`, and then those of
/// the section `plugins`.
pub fn errors_in_config(
    file: &ConfigFile,
    plugins: &[Plugin],
) -> Vec<Diagnostic<Option<FileSpan>>> {
    let of_plugins = file.parse().map_or_default(|config| {
        read_plugin_sections(config.reference(), plugins)
            .filter_map(Result::err)
            .map(|error| error.map_location(|key| section_span(file, key)))
            .collect::<Vec<_>>()
    });
    config_globs(file)
        .err()
        .into_iter()
        .chain(of_plugins)
        .collect()
}

/// The plugin of each key of the section `plugins`. The location of an error is
/// the key.
fn read_plugin_sections<'a>(
    config: &'a IsographProjectConfig,
    plugins: &'a [Plugin],
) -> impl Iterator<Item = Result<ConfiguredPlugin, Diagnostic<&'a str>>> {
    config.plugins.iter().map(move |(key, section)| {
        let plugin = plugins
            .iter()
            .find(|plugin| plugin.name.0 == key)
            .ok_or_else(|| Diagnostic::new(unknown_plugin(key, plugins), key.as_str()))?;
        let files =
            plugin_files(plugin, section).map_err(|error| error.map_location(|()| key.as_str()))?;
        ConfiguredPlugin {
            plugin: plugin.name,
            config: section.clone(),
            files,
        }
        .wrap_ok()
    })
}

fn unknown_plugin(name: &str, plugins: &[Plugin]) -> String {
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

fn plugin_files(
    plugin: &Plugin,
    section: &serde_json::Value,
) -> Result<Vec<RelativePathToSourceFile>, Diagnostic<()>> {
    let name = plugin.name;
    (plugin.files)(section)
        .map_err(|error| {
            let message = error.message;
            Diagnostic::new(
                format!("The config of the plugin `{name}` is not valid: {message}"),
                (),
            )
        })?
        .into_iter()
        .map(|PluginPath(path)| {
            RelativePathToSourceFile::in_config_directory(path.as_str()).ok_or_else(|| {
                Diagnostic::new(
                    format!(
                        "The plugin `{name}` cannot read `{path}`, because it is not in the \
                         folder of the config file."
                    ),
                    (),
                )
            })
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
    use common_lang_types::{Plugin, RelativePathToSourceFile};
    use intern::Lookup;
    use pico::Database;
    use prelude::Postfix;
    use serde_json::json;

    use super::{ConfiguredPlugin, config_errors, configured_plugins, errors_in_config};
    use crate::test_profile::{FILES, TestProfile};
    use crate::{ConfigFile, ConfigText, IsographDb, project_globs};

    fn path(path: &str) -> RelativePathToSourceFile {
        RelativePathToSourceFile::in_config_directory(path).expect("the path is in the directory")
    }

    /// The message of each error, and the text at its location.
    fn errors(text: &str, plugins: &[Plugin]) -> Vec<(String, String)> {
        let file = ConfigFile::Readable(ConfigText::Json(text.to_owned()));
        errors_in_config(file.reference(), plugins)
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
    fn a_plugin_that_the_config_does_not_name_is_not_configured() {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": [] }"#.to_owned(),
        )));
        assert_eq!(configured_plugins(db.reference()).as_slice(), []);
        assert_eq!(config_errors(db.reference()).as_slice(), []);
    }
}
