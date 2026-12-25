use std::path::{Component, Path, PathBuf};

use prelude::Postfix;
use schemars::JsonSchema;
use serde::Deserialize;

pub static ISOGRAPH_FOLDER: &str = "__isograph";

/// This struct is deserialized from an isograph.config.json file.
#[derive(Deserialize, JsonSchema, Debug)]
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
    /// `__isograph` folder holds the generated artifacts. If this is not set, the
    /// compiler writes no artifacts, and the Babel and SWC plugins look for
    /// `__isograph` in the config file's directory.
    ///
    /// Each config needs a directory of its own. The compiler deletes every file
    /// in the `__isograph` folder that it did not generate from this config.
    ///
    /// `.` and `..` are resolved from the text of the path. `link/../gen` is
    /// `gen` next to `link`, also if `link` is a link to another directory.
    #[serde(default)]
    pub output_directory: Option<PathBuf>,
}

/// The path of the `__isograph` folder relative to the config file's directory.
/// It has no `.`, and `..` only at the start.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelativePathToArtifactFolder(PathBuf);

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("the path has a root or a drive letter")]
pub struct NotRelativeError;

impl RelativePathToArtifactFolder {
    /// The `__isograph` folder in `output_directory`.
    pub fn in_output_directory(output_directory: &Path) -> Result<Self, NotRelativeError> {
        if output_directory
            .components()
            .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
        {
            return NotRelativeError.wrap_err();
        }
        RelativePathToArtifactFolder(normalize_lexically(
            output_directory.join(ISOGRAPH_FOLDER).as_path(),
        ))
        .wrap_ok()
    }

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
    use std::path::{Path, PathBuf};

    use prelude::Postfix;

    use super::{
        ISOGRAPH_FOLDER, IsographProjectConfig, NotRelativeError, RelativePathToArtifactFolder,
    };

    #[test]
    fn isograph_folder_is_the_generated_directory_name() {
        assert_eq!(ISOGRAPH_FOLDER, "__isograph");
    }

    #[test]
    fn the_path_of_the_artifact_folder_is_normalized() {
        for (directory, folder) in [
            ("./src/./a", "src/a/__isograph"),
            ("src/../gen", "gen/__isograph"),
            ("a/../../gen", "../gen/__isograph"),
            ("", "__isograph"),
        ] {
            assert_eq!(
                RelativePathToArtifactFolder::in_output_directory(Path::new(directory))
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
            assert_eq!(
                RelativePathToArtifactFolder::in_output_directory(Path::new(directory)),
                NotRelativeError.wrap_err(),
                "{directory}"
            );
        }
    }

    #[test]
    fn a_config_with_an_output_directory_has_it() {
        let config = serde_json::from_str::<IsographProjectConfig>(
            r#"{"source_files":[],"output_directory":"src"}"#,
        )
        .expect("the config is valid");
        assert_eq!(config.output_directory, PathBuf::from("src").wrap_some());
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
