use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use prelude::Postfix;
use schemars::JsonSchema;
use serde::Deserialize;

pub static ISOGRAPH_FOLDER: &str = "__isograph";

/// This struct is deserialized from an isograph.config.json file.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IsographProjectConfig {
    /// The user may hard-code the JSON Schema for their version of the config.
    #[serde(rename = "$schema")]
    pub json_schema: Option<String>,
    /// Glob patterns relative to the config file's directory. `*` and `?` do
    /// not match a `/`. `**` as a whole path segment, as in `src/**/*.ts`,
    /// matches any number of folders. Any other `**` is an error. A pattern
    /// cannot start with `./` or `/`, and `..` cannot come after the name of a
    /// folder.
    pub source_files: Vec<String>,
    /// The directory, relative to the config file's directory, whose
    /// `__isograph` folder holds the generated artifacts. If this is not set,
    /// it is the config file's directory.
    ///
    /// Each config needs a directory of its own. The compiler deletes every file
    /// in the `__isograph` folder that it did not generate from this config.
    ///
    /// `.` and `..` are resolved from the text of the path. `link/../gen` is
    /// `gen` next to `link`, also if `link` is a link to another directory.
    #[serde(default, rename = "output_directory")]
    #[schemars(with = "PathBuf")]
    pub artifact_folder: RelativePathToArtifactFolder,
    /// The plugins that the project uses. Each key is the name of a plugin that
    /// is compiled into the compiler. The plugin decides what the value can be.
    #[serde(default)]
    pub plugins: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
#[error("The config is not valid: {0}")]
pub struct InvalidConfigError(pub serde_json::Error);

impl IsographProjectConfig {
    pub fn from_json(text: &str) -> Result<Self, InvalidConfigError> {
        serde_json::from_str(text).map_err(InvalidConfigError)
    }
}

/// The path of the `__isograph` folder relative to the config file's directory.
/// It has no `.`, and `..` only at the start.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "PathBuf")]
pub struct RelativePathToArtifactFolder(PathBuf);

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("`output_directory` must be relative to the folder of the config: {0}")]
pub struct InvalidOutputDirectoryError(pub NotRelativeError);

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("`{}` has a root or a drive letter", .0.display())]
pub struct NotRelativeError(pub PathBuf);

impl TryFrom<PathBuf> for RelativePathToArtifactFolder {
    type Error = InvalidOutputDirectoryError;

    /// The `__isograph` folder in `output_directory`.
    fn try_from(output_directory: PathBuf) -> Result<Self, Self::Error> {
        if output_directory
            .components()
            .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
        {
            return InvalidOutputDirectoryError(NotRelativeError(output_directory)).wrap_err();
        }
        RelativePathToArtifactFolder(normalize_lexically(
            output_directory.join(ISOGRAPH_FOLDER).as_path(),
        ))
        .wrap_ok()
    }
}

/// The folder in the config file's directory.
impl Default for RelativePathToArtifactFolder {
    fn default() -> Self {
        RelativePathToArtifactFolder(PathBuf::from(ISOGRAPH_FOLDER))
    }
}

impl RelativePathToArtifactFolder {
    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }
}

/// Resolves `.` and `..` from the text of the path, without the disk. A `..` at
/// the start of a relative path stays.
pub fn normalize_lexically(path: &Path) -> PathBuf {
    path.components()
        .fold(PathBuf::new(), |mut normalized, component| {
            match component {
                Component::CurDir => {}
                Component::ParentDir => match normalized.components().next_back() {
                    Some(Component::Normal(_)) => {
                        normalized.pop();
                    }
                    Some(Component::ParentDir) | None => normalized.push(component),
                    // The root is its own parent.
                    Some(Component::RootDir | Component::Prefix(_) | Component::CurDir) => {}
                },
                Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                    normalized.push(component);
                }
            }
            normalized
        })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    use prelude::Postfix;

    use super::{
        ISOGRAPH_FOLDER, InvalidOutputDirectoryError, IsographProjectConfig, NotRelativeError,
        RelativePathToArtifactFolder,
    };

    #[test]
    fn isograph_folder_is_the_generated_directory_name() {
        assert_eq!(ISOGRAPH_FOLDER, "__isograph");
    }

    #[test]
    fn the_path_of_the_artifact_folder_is_normalized() {
        let folders = serde_json::from_str::<BTreeMap<String, String>>(include_str!(
            "../tests/fixtures/artifact_folders.json"
        ))
        .expect("the fixture maps directories to folders");
        for (directory, folder) in folders.reference() {
            assert_eq!(
                RelativePathToArtifactFolder::try_from(PathBuf::from(directory))
                    .as_ref()
                    .map(RelativePathToArtifactFolder::as_path),
                Path::new(folder).wrap_ok()
            );
        }
    }

    #[test]
    fn an_output_directory_with_a_root_or_a_drive_is_an_error() {
        let directories: &[&str] = if cfg!(windows) {
            &[r"C:\out", "C:out", r"\out"]
        } else {
            &["/out"]
        };
        for directory in directories {
            let path = PathBuf::from(directory);
            assert_eq!(
                RelativePathToArtifactFolder::try_from(path.clone()),
                InvalidOutputDirectoryError(NotRelativeError(path)).wrap_err()
            );
        }
    }

    #[test]
    fn without_an_output_directory_the_artifact_folder_is_next_to_the_config() {
        let config = serde_json::from_str::<IsographProjectConfig>(r#"{"source_files":[]}"#)
            .expect("the config is valid");
        assert_eq!(config.artifact_folder.as_path(), Path::new("__isograph"));
    }

    #[test]
    fn a_null_output_directory_is_an_error() {
        serde_json::from_str::<IsographProjectConfig>(
            r#"{"source_files":[],"output_directory":null}"#,
        )
        .expect_err("a missing key is the only way to ask for the default");
    }

    #[test]
    fn a_config_with_an_unknown_key_is_an_error() {
        let error =
            serde_json::from_str::<IsographProjectConfig>(r#"{"source_files":[],"schemas":[]}"#)
                .expect_err("deny_unknown_fields rejects schemas");
        assert!(error.to_string().contains("schemas"), "{error}");
    }
}
