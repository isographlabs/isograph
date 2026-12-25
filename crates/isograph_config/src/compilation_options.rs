use std::path::PathBuf;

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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use prelude::Postfix;

    use super::{ISOGRAPH_FOLDER, IsographProjectConfig};

    #[test]
    fn isograph_folder_is_the_generated_directory_name() {
        assert_eq!(ISOGRAPH_FOLDER, "__isograph");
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
