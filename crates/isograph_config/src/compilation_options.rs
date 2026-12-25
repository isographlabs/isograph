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
    /// Glob patterns relative to the config file's directory.
    pub source_files: Vec<String>,
    /// The directory, relative to the config file's directory, whose
    /// `__isograph` folder holds the generated artifacts. If this is not set, the
    /// compiler writes no artifacts, and the Babel and SWC plugins look for
    /// `__isograph` in the config file's directory.
    ///
    /// Each config needs a directory of its own. The compiler deletes every file
    /// in the `__isograph` folder that it did not generate from this config.
    ///
    /// `.` and `..` are resolved from the text of the path. `link/../gen` is
    /// `gen` next to `link`, also if `link` is a link to another directory.
    #[schemars(with = "Option<PathBuf>", default = "Option::<PathBuf>::default")]
    pub output_directory: Option<OutputDirectory>,
}

/// A directory that is relative to the config file's directory, stored as the
/// path of its `__isograph` folder.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "PathBuf")]
pub struct OutputDirectory(String);

impl OutputDirectory {
    /// The path of the `__isograph` folder relative to the config file's
    /// directory. It has no `.`, and `..` only at the start.
    pub fn artifact_folder(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum InvalidOutputDirectory {
    #[error("`output_directory` must be relative to the folder of the config, but `{}` has a root or a drive letter", .0.display())]
    NotRelative(PathBuf),
    #[error("`output_directory` must be UTF-8, but `{}` is not", .0.display())]
    NotUtf8(PathBuf),
}

impl TryFrom<PathBuf> for OutputDirectory {
    type Error = InvalidOutputDirectory;

    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        if path
            .components()
            .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
        {
            return InvalidOutputDirectory::NotRelative(path).wrap_err();
        }
        normalize_lexically(path.join(ISOGRAPH_FOLDER).as_path())
            .into_os_string()
            .into_string()
            .map(OutputDirectory)
            .map_err(|_| InvalidOutputDirectory::NotUtf8(path))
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
    use std::path::PathBuf;

    use prelude::Postfix;

    use super::{ISOGRAPH_FOLDER, InvalidOutputDirectory, IsographProjectConfig, OutputDirectory};

    #[test]
    fn isograph_folder_is_the_generated_directory_name() {
        assert_eq!(ISOGRAPH_FOLDER, "__isograph");
    }

    #[cfg(not(windows))]
    #[test]
    fn the_path_of_the_artifact_folder_is_normalized() {
        for (directory, folder) in [
            ("./src/./a", "src/a/__isograph"),
            ("src/../gen", "gen/__isograph"),
            ("a/../../gen", "../gen/__isograph"),
            ("", "__isograph"),
        ] {
            assert_eq!(
                OutputDirectory::try_from(PathBuf::from(directory))
                    .as_ref()
                    .map(OutputDirectory::artifact_folder),
                folder.wrap_ok()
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
                OutputDirectory::try_from(path.clone()),
                InvalidOutputDirectory::NotRelative(path).wrap_err()
            );
        }
    }

    #[test]
    fn a_config_without_an_output_directory_has_none() {
        let config = serde_json::from_str::<IsographProjectConfig>(r#"{"source_files":[]}"#)
            .expect("the config is valid");
        assert_eq!(config.output_directory, None);
    }

    #[test]
    fn a_config_with_an_unknown_key_is_an_error() {
        let error =
            serde_json::from_str::<IsographProjectConfig>(r#"{"source_files":[],"schemas":[]}"#)
                .expect_err("deny_unknown_fields rejects schemas");
        assert!(error.to_string().contains("schemas"), "{error}");
    }
}
