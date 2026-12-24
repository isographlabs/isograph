use common_lang_types::Diagnostic;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use prelude::Postfix;

/// A path inside the `__isograph` folder, `/`-separated, with no empty, `.` or
/// `..` segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ArtifactPath(StringKey);

impl TryFrom<String> for ArtifactPath {
    type Error = Diagnostic;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        if path
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
        {
            Diagnostic::new(
                format!("The artifact path `{path}` has an empty, `.` or `..` segment."),
                None,
            )
            .wrap_err()
        } else {
            ArtifactPath(path.intern()).wrap_ok()
        }
    }
}

impl ArtifactPath {
    pub fn as_str(&self) -> &'static str {
        self.0.lookup()
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::Diagnostic;
    use prelude::Postfix;

    use super::ArtifactPath;

    #[test]
    fn an_artifact_path_has_no_empty_current_or_parent_segment() {
        for path in ["", "/a.ts", "a//b.ts", "a/", "./a.ts", "a/../b.ts", ".."] {
            assert_eq!(
                ArtifactPath::try_from(path.to_owned()),
                Diagnostic::new(
                    format!("The artifact path `{path}` has an empty, `.` or `..` segment."),
                    None,
                )
                .wrap_err()
            );
        }
        assert_eq!(
            ArtifactPath::try_from("Root/loadables/A/loadable.ts".to_owned())
                .map(|path| path.as_str().to_owned()),
            "Root/loadables/A/loadable.ts".to_owned().wrap_ok()
        );
    }
}
