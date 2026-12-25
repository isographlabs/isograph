use std::io;
use std::path::Path;

use common_lang_types::AbsolutePath;
use isograph_compiler::ArtifactFolder;
use prelude::Postfix;

use crate::write_artifacts::PathError;

/// An artifact folder that did not hold the config when this value was made.
#[derive(Debug)]
pub(crate) struct DeletableFolder(ArtifactFolder);

#[derive(Debug, thiserror::Error)]
pub(crate) enum DeletableFolderError {
    #[error("{} is the folder of the generated files, and it holds the config. Isograph deletes every other file in that folder", .0.as_path().display())]
    HoldsConfig(ArtifactFolder),
    #[error("could not resolve {}: {}", .0.path.display(), .0.source)]
    Resolve(PathError),
}

impl DeletableFolder {
    pub(crate) fn new(folder: ArtifactFolder) -> Result<Self, DeletableFolderError> {
        let artifacts = match folder_id(folder.as_path()) {
            // A missing folder holds nothing.
            Err(error) if error.source.kind() == io::ErrorKind::NotFound => {
                return DeletableFolder(folder).wrap_ok();
            }
            artifacts => artifacts.map_err(DeletableFolderError::Resolve)?,
        };
        let above_config = resolve(folder.config_directory().as_path())
            .and_then(|directory| {
                directory
                    .as_path()
                    .ancestors()
                    .map(folder_id)
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(DeletableFolderError::Resolve)?;
        if above_config.contains(artifacts.reference()) {
            DeletableFolderError::HoldsConfig(folder).wrap_err()
        } else {
            DeletableFolder(folder).wrap_ok()
        }
    }

    pub(crate) fn folder(&self) -> &ArtifactFolder {
        self.0.reference()
    }
}

fn resolve(path: &Path) -> Result<AbsolutePath, PathError> {
    AbsolutePath::canonicalize(path).map_err(|source| PathError {
        path: path.to_owned(),
        source,
    })
}

#[cfg(unix)]
pub(crate) type FolderId = (u64, u64);
#[cfg(not(unix))]
pub(crate) type FolderId = AbsolutePath;

/// Two paths of the same folder have the same value, also if they differ in a
/// link, in the case of a letter or in a mount, for example `/Users` and
/// `/System/Volumes/Data/Users` on macOS.
#[cfg(unix)]
pub(crate) fn folder_id(path: &Path) -> Result<FolderId, PathError> {
    use std::os::unix::fs::MetadataExt;

    path.metadata()
        .map(|metadata| (metadata.dev(), metadata.ino()))
        .map_err(|source| PathError {
            path: path.to_owned(),
            source,
        })
}

/// Two paths of the same folder have the same value, also if they differ in a
/// link or in the case of a letter.
#[cfg(not(unix))]
pub(crate) fn folder_id(path: &Path) -> Result<FolderId, PathError> {
    resolve(path)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prelude::Postfix;

    use super::{DeletableFolder, DeletableFolderError};
    use crate::discover::artifact_folder_for_test;

    /// Checks the artifact folder of a config in the folder `config` of `root`.
    fn check(
        root: &Path,
        config: &str,
        output_directory: &str,
    ) -> Result<DeletableFolder, DeletableFolderError> {
        let directory = root.join(config);
        std::fs::create_dir_all(directory.reference()).expect("a test can create folders");
        DeletableFolder::new(artifact_folder_for_test(
            directory.reference(),
            output_directory,
        ))
    }

    #[test]
    fn a_folder_that_holds_the_config_is_an_error() {
        for (config, output_directory) in [("__isograph", ".."), ("__isograph/a/b", "../../..")] {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            assert!(matches!(
                check(dir.path(), config, output_directory),
                Err(DeletableFolderError::HoldsConfig(_))
            ));
        }
    }

    #[test]
    fn a_folder_that_holds_the_config_on_a_case_insensitive_disk_is_an_error() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let checked = check(dir.path(), "__Isograph", "..");
        assert_eq!(checked.is_err(), dir.path().join("__isograph").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_holds_the_config_through_a_link_is_an_error() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        std::os::unix::fs::symlink(".", dir.path().join("gen")).expect("the test owns the folder");
        assert!(matches!(
            check(dir.path(), "__isograph", "../gen"),
            Err(DeletableFolderError::HoldsConfig(_))
        ));
    }

    /// `canonicalize` does not change either of the two paths into the other.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_folder_that_holds_the_config_through_the_data_volume_is_an_error() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let root = dir.path().canonicalize().expect("the folder exists");
        let in_volume = Path::new("/System/Volumes/Data")
            .join(root.strip_prefix("/").expect("the path is absolute"));
        std::os::unix::fs::symlink(in_volume, root.join("gen")).expect("the test owns the folder");
        assert!(matches!(
            check(root.as_path(), "__isograph", "../gen"),
            Err(DeletableFolderError::HoldsConfig(_))
        ));
    }

    #[test]
    fn a_folder_next_to_the_config_can_be_deleted() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        std::fs::create_dir(dir.path().join("__isograph")).expect("the test owns the folder");
        assert!(check(dir.path(), "__isograph_config", "..").is_ok());
    }
}
