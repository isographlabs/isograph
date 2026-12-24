use std::fmt;
use std::path::{Component, Path, PathBuf};

use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum InvalidRelativePathError {
    #[error("the path has a root or a drive letter")]
    NotRelative,
    #[error("the path is not UTF-8")]
    NotUtf8,
}

/// The path of the `__isograph` folder relative to the config directory. It has
/// no `.`, and `..` only at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePathToArtifactFolder(StringKey);

impl RelativePathToArtifactFolder {
    /// The `__isograph` folder in `output_directory`.
    pub fn in_output_directory(output_directory: &Path) -> Result<Self, InvalidRelativePathError> {
        interned_relative_path(output_directory.join(ISOGRAPH_FOLDER).as_path()).map(Self)
    }
}

impl Lookup for RelativePathToArtifactFolder {
    fn lookup(self) -> &'static str {
        self.0.lookup()
    }
}

impl fmt::Display for RelativePathToArtifactFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.lookup())
    }
}

fn interned_relative_path(path: &Path) -> Result<StringKey, InvalidRelativePathError> {
    if path
        .components()
        .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
    {
        return InvalidRelativePathError::NotRelative.wrap_err();
    }
    interned(path).ok_or(InvalidRelativePathError::NotUtf8)
}

/// `None` when the path is not UTF-8.
fn interned(path: &Path) -> Option<StringKey> {
    normalize_lexically(path).to_str().map(Intern::intern)
}

/// A `..` at the start of a relative path stays.
fn normalize_lexically(path: &Path) -> PathBuf {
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
    use std::path::Path;

    use prelude::Postfix;

    use super::{InvalidRelativePathError, RelativePathToArtifactFolder};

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
                InvalidRelativePathError::NotRelative.wrap_err(),
                "{directory}"
            );
        }
    }
}
