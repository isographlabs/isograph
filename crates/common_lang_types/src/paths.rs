use std::borrow::Cow;
use std::fs::DirEntry;
use std::path::{Component, Path, PathBuf};
use std::{fmt, io};

use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_config::ISOGRAPH_FOLDER;
use pico::{Key, Singleton, Source};
use prelude::Postfix;

use crate::Diagnostic;

/// An absolute path without `.` and `..`. A folder in it can be a link.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "PathBuf")]
pub struct AbsolutePath(PathBuf);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{} is not an absolute path", .0.display())]
pub struct NotAbsoluteError(pub PathBuf);

impl TryFrom<PathBuf> for AbsolutePath {
    type Error = NotAbsoluteError;

    /// Resolves `.` and `..` from the text of the path, without the disk.
    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        if path.is_absolute() {
            AbsolutePath(normalize_lexically(path.as_path())).wrap_ok()
        } else {
            NotAbsoluteError(path).wrap_err()
        }
    }
}

impl AbsolutePath {
    /// Resolves every link of `path`. A relative `path` starts at the current
    /// directory of the process. On Windows the result is `C:\...` and not
    /// `\\?\C:\...`, unless only the second form can name the file.
    pub fn canonicalize(path: &Path) -> io::Result<Self> {
        dunce::canonicalize(path).map(Self)
    }

    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.parent().map(|parent| Self(parent.to_owned()))
    }

    /// The path of an entry of this folder.
    pub fn entry(&self, entry: &DirEntry) -> Self {
        AbsolutePath(self.0.join(entry.file_name()))
    }

    /// Fails if the two paths are on different Windows drives.
    pub fn relative_to(&self, folder: &AbsolutePath) -> Result<PathBuf, NotDiffableError> {
        pathdiff::diff_paths(
            without_windows_verbatim_prefix(self.as_path()),
            without_windows_verbatim_prefix(folder.as_path()),
        )
        // For another drive, `diff_paths` returns the absolute path.
        .filter(|relative| relative.is_relative())
        .ok_or(NotDiffableError)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("the two paths are on different drives")]
pub struct NotDiffableError;

/// The absolute path of the folder that holds the config file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrentWorkingDirectory(StringKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the config directory is not UTF-8")]
pub struct ConfigDirectoryNotUtf8;

impl TryFrom<&AbsolutePath> for CurrentWorkingDirectory {
    type Error = ConfigDirectoryNotUtf8;

    fn try_from(path: &AbsolutePath) -> Result<Self, Self::Error> {
        let text = path.as_path().to_str().ok_or(ConfigDirectoryNotUtf8)?;
        CurrentWorkingDirectory(text.intern()).wrap_ok()
    }
}

impl From<CurrentWorkingDirectory> for AbsolutePath {
    fn from(directory: CurrentWorkingDirectory) -> Self {
        AbsolutePath(PathBuf::from(directory.0.lookup()))
    }
}

impl CurrentWorkingDirectory {
    pub fn as_path(self) -> &'static Path {
        Path::new(self.0.lookup())
    }

    pub fn join(self, path: RelativePathToSourceFile) -> AbsolutePath {
        self.join_text(path.0)
    }

    pub fn join_artifact_folder(self, folder: RelativePathToArtifactFolder) -> ArtifactFolder {
        ArtifactFolder {
            path: self.join_text(folder.0),
            config_directory: self,
        }
    }

    fn join_text(self, relative: StringKey) -> AbsolutePath {
        let joined = self.as_path().join(relative.lookup());
        AbsolutePath(normalize_lexically(joined.as_path()))
    }
}

impl Singleton for CurrentWorkingDirectory {
    fn get_singleton_key() -> Key {
        use ::std::hash::{DefaultHasher, Hash, Hasher};
        let mut s = DefaultHasher::new();
        ::core::any::TypeId::of::<CurrentWorkingDirectory>().hash(&mut s);
        s.finish().to()
    }
}

impl Source for CurrentWorkingDirectory {
    fn get_key(&self) -> Key {
        CurrentWorkingDirectory::get_singleton_key()
    }
}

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
        if output_directory
            .components()
            .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
        {
            return InvalidRelativePathError::NotRelative.wrap_err();
        }
        interned(output_directory.join(ISOGRAPH_FOLDER).as_path())
            .map(RelativePathToArtifactFolder)
            .ok_or(InvalidRelativePathError::NotUtf8)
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

/// The absolute path of `<output_directory>/__isograph`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactFolder {
    path: AbsolutePath,
    config_directory: CurrentWorkingDirectory,
}

impl ArtifactFolder {
    pub fn as_absolute_path(&self) -> &AbsolutePath {
        self.path.reference()
    }

    pub fn as_path(&self) -> &Path {
        self.path.as_path()
    }

    pub fn config_directory(&self) -> CurrentWorkingDirectory {
        self.config_directory
    }

    pub fn join(&self, path: ArtifactPath) -> AbsolutePath {
        AbsolutePath(
            path.as_str()
                .split('/')
                .fold(self.as_path().to_owned(), |joined, segment| {
                    joined.join(segment)
                }),
        )
    }
}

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

/// The path of a source file, or of a folder that can hold source files,
/// relative to the config directory. It has no `.`, and `..` only at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePathToSourceFile(StringKey);

impl Lookup for RelativePathToSourceFile {
    fn lookup(self) -> &'static str {
        self.0.lookup()
    }
}

impl fmt::Display for RelativePathToSourceFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.lookup())
    }
}

impl RelativePathToSourceFile {
    /// The empty path, which names the config directory itself.
    pub fn config_directory() -> Self {
        RelativePathToSourceFile("".intern())
    }

    /// This path, then the path without its last segment, and so on until the
    /// empty path. For `../x` these are `../x`, `..` and the empty path, although
    /// the config directory is not above `../x`.
    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        Path::new(self.lookup())
            .ancestors()
            .filter_map(Path::to_str)
            .map(|path| RelativePathToSourceFile(path.intern()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum RelativePathError {
    #[error("the path has no form relative to the working directory")]
    NotDiffable,
    #[error("the relative path is not UTF-8")]
    NotUtf8,
}

pub fn relative_path_from_absolute_and_working_directory(
    current_working_directory: CurrentWorkingDirectory,
    absolute_path: &AbsolutePath,
) -> Result<RelativePathToSourceFile, RelativePathError> {
    let relative = absolute_path
        .relative_to(AbsolutePath::from(current_working_directory).reference())
        .map_err(|NotDiffableError| RelativePathError::NotDiffable)?;
    interned(relative.as_path())
        .map(RelativePathToSourceFile)
        .ok_or(RelativePathError::NotUtf8)
}

fn without_windows_verbatim_prefix(path: &Path) -> Cow<'_, Path> {
    match strip_windows_verbatim_prefix(path) {
        Some(stripped) => Cow::Owned(stripped),
        None => Cow::Borrowed(path),
    }
}

fn strip_windows_verbatim_prefix(path: &Path) -> Option<PathBuf> {
    let text = path.to_str()?;
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        let mut unc = String::from(r"\\");
        unc.push_str(rest);
        return PathBuf::from(unc).wrap_some();
    }
    text.strip_prefix(r"\\?\").map(PathBuf::from)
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
    use std::path::{Path, PathBuf};

    use intern::Lookup;
    use prelude::Postfix;

    use super::{
        AbsolutePath, ArtifactPath, CurrentWorkingDirectory, InvalidRelativePathError,
        RelativePathToArtifactFolder, relative_path_from_absolute_and_working_directory,
    };
    use crate::Diagnostic;

    fn absolute(path: &str) -> AbsolutePath {
        AbsolutePath::try_from(PathBuf::from(path)).expect("the test path is absolute")
    }

    fn cwd(path: &str) -> CurrentWorkingDirectory {
        CurrentWorkingDirectory::try_from(absolute(path).reference())
            .expect("the test path is UTF-8")
    }

    #[cfg(not(windows))]
    #[test]
    fn the_path_of_the_artifact_folder_is_normalized() {
        let text = |path: &str| {
            RelativePathToArtifactFolder::in_output_directory(Path::new(path)).map(Lookup::lookup)
        };
        assert_eq!(text("./src/./a"), "src/a/__isograph".wrap_ok());
        assert_eq!(text("src/../gen"), "gen/__isograph".wrap_ok());
        assert_eq!(text("a/../../gen"), "../gen/__isograph".wrap_ok());
        assert_eq!(text(""), "__isograph".wrap_ok());
    }

    #[cfg(not(windows))]
    #[test]
    fn a_file_under_the_working_directory_is_the_relative_remainder() {
        let relative = relative_path_from_absolute_and_working_directory(
            cwd("/tmp/proj"),
            absolute("/tmp/proj/src/a.ts").reference(),
        )
        .expect("the test path is under the working directory");
        assert_eq!(relative.lookup(), "src/a.ts");
    }

    #[cfg(windows)]
    #[test]
    fn a_verbatim_working_directory_and_a_disk_path_share_the_relative_remainder() {
        let relative = relative_path_from_absolute_and_working_directory(
            cwd(r"\\?\C:\proj"),
            absolute(r"C:\proj\src\Home.ts").reference(),
        )
        .expect("the test path is under the working directory");
        assert_eq!(relative.lookup(), r"src\Home.ts");
    }

    #[cfg(windows)]
    #[test]
    fn a_disk_working_directory_and_a_verbatim_path_share_the_relative_remainder() {
        let relative = relative_path_from_absolute_and_working_directory(
            cwd(r"C:\proj"),
            absolute(r"\\?\C:\proj\src\Home.ts").reference(),
        )
        .expect("the test path is under the working directory");
        assert_eq!(relative.lookup(), r"src\Home.ts");
    }

    #[cfg(windows)]
    #[test]
    fn a_verbatim_unc_working_directory_and_a_unc_path_share_the_relative_remainder() {
        let relative = relative_path_from_absolute_and_working_directory(
            cwd(r"\\?\UNC\server\share"),
            absolute(r"\\server\share\src\Home.ts").reference(),
        )
        .expect("the test path is under the working directory");
        assert_eq!(relative.lookup(), r"src\Home.ts");
    }

    #[cfg(windows)]
    #[test]
    fn a_path_on_another_drive_is_not_diffable() {
        assert_eq!(
            relative_path_from_absolute_and_working_directory(
                cwd(r"C:\proj"),
                absolute(r"D:\a.ts").reference(),
            ),
            super::RelativePathError::NotDiffable.wrap_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_a_non_utf8_component_is_not_utf8() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let path = PathBuf::from(OsStr::from_bytes(b"/tmp/proj/\xFF.ts"));
        assert_eq!(
            relative_path_from_absolute_and_working_directory(
                cwd("/tmp/proj"),
                AbsolutePath::try_from(path)
                    .expect("the test path is absolute")
                    .reference(),
            ),
            super::RelativePathError::NotUtf8.wrap_err()
        );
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
                InvalidRelativePathError::NotRelative.wrap_err(),
                "{directory}"
            );
        }
    }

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
