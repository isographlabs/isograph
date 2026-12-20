use common_lang_types::Diagnostic;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use prelude::Postfix;

/// A path inside the `__isograph` folder, `/`-separated, with no empty, `.` or
/// `..` segment.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct ArtifactPath(StringKey);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The artifact path `{0}` has an empty, `.` or `..` segment.")]
pub struct InvalidArtifactPathError(pub String);

impl TryFrom<String> for ArtifactPath {
    type Error = InvalidArtifactPathError;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        if path
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
        {
            InvalidArtifactPathError(path).wrap_err()
        } else {
            ArtifactPath(path.intern()).wrap_ok()
        }
    }
}

impl From<InvalidArtifactPathError> for Diagnostic {
    fn from(error: InvalidArtifactPathError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

impl ArtifactPath {
    pub fn as_str(&self) -> &'static str {
        self.0.lookup()
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::{ArtifactPath, InvalidArtifactPathError};

    #[test]
    fn an_artifact_path_has_no_empty_current_or_parent_segment() {
        for path in ["", "/a.ts", "a//b.ts", "a/", "./a.ts", "a/../b.ts", ".."] {
            assert_eq!(
                ArtifactPath::try_from(path.to_owned()),
                InvalidArtifactPathError(path.to_owned()).wrap_err()
            );
        }
        assert_eq!(
            ArtifactPath::try_from("Query/entrypoints/A/entrypoint.ts".to_owned())
                .map(|path| path.as_str().to_owned()),
            "Query/entrypoints/A/entrypoint.ts".to_owned().wrap_ok()
        );
    }
}
