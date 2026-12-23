use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use crate::effect::ArtifactChanges;
use crate::state::{ArtifactFiles, ArtifactFolder, ArtifactFolderRead};

/// Deletes the folder if it holds anything that the daemon cannot have written,
/// such as a link, or that the daemon cannot read. A missing folder has no
/// files. A file that is not UTF-8 is listed with its lossy text, which matches
/// no artifact, so the next write replaces it.
///
/// # Panics
///
/// Panics if it cannot delete the folder.
pub(crate) fn read_artifact_folder(folder: &ArtifactFolder) -> ArtifactFolderRead {
    let mut files = BTreeMap::new();
    let Err(error) = read_files_under(folder.0.reference(), "", &mut files) else {
        return ArtifactFolderRead::Files(ArtifactFiles(files));
    };
    tracing::warn!(%error, "deleting the artifact folder");
    // This does not follow links.
    if let Err(source) = std::fs::remove_dir_all(folder.0.reference())
        && source.kind() != io::ErrorKind::NotFound
    {
        panic!("could not delete {}: {source}", folder.0.display());
    }
    ArtifactFolderRead::Deleted
}

#[derive(Debug, thiserror::Error)]
enum ReadArtifactsError {
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    Read(PathError),
    #[error("{} is not an artifact", .0.display())]
    NotAnArtifact(PathBuf),
}

/// `prefix` is the path of `directory` relative to the artifact folder. It is
/// empty or ends in `/`.
fn read_files_under(
    directory: &Path,
    prefix: &str,
    files: &mut BTreeMap<ArtifactPath, String>,
) -> Result<(), ReadArtifactsError> {
    let read_error = |path: &Path, source| {
        ReadArtifactsError::Read(PathError {
            path: path.to_owned(),
            source,
        })
    };
    if directory.is_symlink() {
        return ReadArtifactsError::NotAnArtifact(directory.to_owned()).wrap_err();
    }
    let mut entries = match std::fs::read_dir(directory) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return ().wrap_ok(),
        entries => entries.map_err(|error| read_error(directory, error))?,
    };
    entries.try_for_each(|entry| {
        let entry = entry.map_err(|error| read_error(directory, error))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| read_error(path.reference(), error))?;
        let not_an_artifact = || ReadArtifactsError::NotAnArtifact(path.clone());
        let name = entry.file_name();
        let relative = format!("{prefix}{}", name.to_str().ok_or_else(not_an_artifact)?);
        if file_type.is_dir() {
            let count = files.len();
            read_files_under(path.reference(), format!("{relative}/").as_str(), files)?;
            // A write or a delete leaves no empty folder.
            return if files.len() == count {
                not_an_artifact().wrap_err()
            } else {
                ().wrap_ok()
            };
        }
        if !file_type.is_file() {
            return not_an_artifact().wrap_err();
        }
        let artifact = ArtifactPath::try_from(relative).map_err(|_| not_an_artifact())?;
        let bytes =
            std::fs::read(path.reference()).map_err(|error| read_error(path.reference(), error))?;
        files.insert(
            artifact,
            String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        );
        ().wrap_ok()
    })
}

#[derive(Debug)]
pub(crate) struct PathError {
    pub path: PathBuf,
    pub source: io::Error,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum WriteArtifactsError {
    #[error("could not create {}: {}", .0.path.display(), .0.source)]
    CreateFolder(PathError),
    #[error("could not write {}: {}", .0.path.display(), .0.source)]
    Write(PathError),
    #[error("could not remove {}: {}", .0.path.display(), .0.source)]
    Remove(PathError),
}

/// Makes the folder hold exactly `files`.
pub(crate) fn replace_artifacts(
    folder: &ArtifactFolder,
    files: &[(ArtifactPath, String)],
) -> Result<(), WriteArtifactsError> {
    let mut on_disk = match read_artifact_folder(folder) {
        ArtifactFolderRead::Files(files) => files,
        ArtifactFolderRead::Deleted => ArtifactFiles::default(),
    };
    match on_disk.replace(files.iter().collect::<Vec<_>>().as_slice()) {
        Some(changes) => write_artifacts(folder, changes),
        None => ().wrap_ok(),
    }
}

/// Every path that this function writes or removes is `folder` joined with the
/// segments of an `ArtifactPath`.
pub(crate) fn write_artifacts(
    folder: &ArtifactFolder,
    changes: ArtifactChanges,
) -> Result<(), WriteArtifactsError> {
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    changes.deletes.iter().try_for_each(|path| {
        let file = file_path(folder, path.dereference());
        if let Err(source) = std::fs::remove_file(file.reference())
            && source.kind() != io::ErrorKind::NotFound
        {
            return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
        }
        remove_empty_ancestors(folder.0.reference(), file.reference());
        ().wrap_ok()
    })?;
    changes.writes.iter().try_for_each(|(path, text)| {
        let file = file_path(folder, path.dereference());
        write_artifact(file.reference(), text)
            .inspect_err(|_| remove_empty_ancestors(folder.0.reference(), file.reference()))
    })
}

fn write_artifact(file: &Path, text: &str) -> Result<(), WriteArtifactsError> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|source| {
            WriteArtifactsError::CreateFolder(PathError {
                path: parent.to_owned(),
                source,
            })
        })?;
    }
    crate::write_file::stage_file(file, text)
        .and_then(|temp| temp.persist(file).map_err(io::Error::from))
        .map_err(|source| {
            WriteArtifactsError::Write(PathError {
                path: file.to_owned(),
                source,
            })
        })
}

fn file_path(folder: &ArtifactFolder, path: ArtifactPath) -> PathBuf {
    path.as_str()
        .split('/')
        .fold(folder.0.clone(), |joined, segment| joined.join(segment))
}

/// Removes each empty folder between `file` and `folder`, innermost first.
fn remove_empty_ancestors(folder: &Path, file: &Path) {
    file.ancestors()
        .skip(1)
        .take_while(|ancestor| *ancestor != folder && ancestor.starts_with(folder))
        .for_each(|ancestor| {
            let _ = std::fs::remove_dir(ancestor);
        });
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use isograph_compiler::ArtifactPath;
    use prelude::Postfix;

    use super::{read_artifact_folder, replace_artifacts, write_artifacts};
    use crate::effect::ArtifactChanges;
    use crate::state::{ArtifactFiles, ArtifactFolder, ArtifactFolderRead};

    fn path(text: &str) -> ArtifactPath {
        ArtifactPath::try_from(text.to_owned())
            .expect("a test path has no empty, `.` or `..` segment")
    }

    fn write(root: &Path, relative: &str, text: &str) {
        let file = root.join(relative);
        std::fs::create_dir_all(file.parent().expect("a test file has a parent"))
            .expect("a test can create folders");
        std::fs::write(file, text).expect("a test can write a file");
    }

    fn folder_in(root: &Path) -> ArtifactFolder {
        ArtifactFolder(root.join("src/__isograph"))
    }

    #[test]
    fn reading_a_missing_folder_has_no_files() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        assert_eq!(
            read_artifact_folder(&folder_in(dir.path())),
            ArtifactFolderRead::Files(ArtifactFiles::default())
        );
    }

    #[test]
    fn reading_a_nested_folder_lists_every_file_with_its_text() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        write(
            dir.path(),
            "src/__isograph/Root/loadables/A/loadable.ts",
            "a",
        );
        write(dir.path(), "src/beside.ts", "beside");
        assert_eq!(
            read_artifact_folder(&folder_in(dir.path())),
            ArtifactFolderRead::Files(ArtifactFiles(BTreeMap::from([
                (path("Root/loadables/A/loadable.ts"), "a".to_owned()),
                (path("iso.ts"), "iso".to_owned()),
            ])))
        );
    }

    #[test]
    fn writing_changes_touches_only_the_listed_files_inside_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "old iso");
        write(
            dir.path(),
            "src/__isograph/Root/loadables/A/loadable.ts",
            "a",
        );
        write(
            dir.path(),
            "src/__isograph/Old/loadables/B/loadable.ts",
            "stale",
        );
        write(dir.path(), "src/beside.ts", "beside");
        let unchanged = dir
            .path()
            .join("src/__isograph/Root/loadables/A/loadable.ts");
        let modified_before = std::fs::metadata(unchanged.as_path())
            .and_then(|metadata| metadata.modified())
            .expect("the test wrote this file");

        write_artifacts(
            folder.reference(),
            ArtifactChanges {
                writes: BTreeMap::from([
                    (path("iso.ts"), "new iso".to_owned()),
                    (path("Pet/loadables/C/loadable.ts"), "c".to_owned()),
                ]),
                deletes: BTreeSet::from([path("Old/loadables/B/loadable.ts")]),
            },
        )
        .expect("the test folder is writable");

        assert_eq!(
            read_artifact_folder(&folder),
            ArtifactFolderRead::Files(ArtifactFiles(BTreeMap::from([
                (path("Pet/loadables/C/loadable.ts"), "c".to_owned()),
                (path("Root/loadables/A/loadable.ts"), "a".to_owned()),
                (path("iso.ts"), "new iso".to_owned()),
            ])))
        );
        assert_eq!(
            std::fs::metadata(unchanged.as_path())
                .and_then(|metadata| metadata.modified())
                .expect("the file is still there"),
            modified_before
        );
        assert!(!dir.path().join("src/__isograph/Old").exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("src/beside.ts"))
                .expect("the file beside the folder is still there"),
            "beside"
        );
    }

    #[test]
    fn a_missing_file_does_not_prevent_writing_its_replacement() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());

        write_artifacts(
            folder.reference(),
            ArtifactChanges {
                writes: BTreeMap::from([(path("iso.ts"), "new iso".to_owned())]),
                deletes: BTreeSet::from([path("Gone/loadables/A/loadable.ts")]),
            },
        )
        .expect("the artifact to remove is already gone");

        assert_eq!(
            std::fs::read_to_string(folder.0.join("iso.ts")).expect("the test wrote iso.ts"),
            "new iso"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_deletes_the_folder_and_not_the_target() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        write(dir.path(), "src/important/notes.ts", "notes");
        std::os::unix::fs::symlink("../important", folder.0.join("link"))
            .expect("the test owns the folder");
        assert_eq!(read_artifact_folder(&folder), ArtifactFolderRead::Deleted);
        assert!(!folder.0.exists());
        assert!(dir.path().join("src/important/notes.ts").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_a_link_is_deleted_and_not_the_target() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/important/notes.ts", "notes");
        std::os::unix::fs::symlink("important", folder.0.as_path())
            .expect("the test owns the folder");
        assert_eq!(read_artifact_folder(&folder), ArtifactFolderRead::Deleted);
        assert!(!folder.0.is_symlink());
        assert!(dir.path().join("src/important/notes.ts").exists());
    }

    #[test]
    fn replacing_the_artifacts_deletes_every_other_file() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/Old/stale.ts", "stale");
        let files = (path("iso.ts"), "iso".to_owned()).wrap_vec();
        replace_artifacts(folder.reference(), files.as_slice())
            .expect("the test folder is writable");
        assert_eq!(
            read_artifact_folder(&folder),
            ArtifactFolderRead::Files(ArtifactFiles(files.into_iter().collect()))
        );
    }

    #[test]
    fn an_empty_folder_deletes_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/tsconfig.json", "{}");
        std::fs::create_dir(folder.0.join("iso.ts")).expect("the test owns the folder");
        assert_eq!(read_artifact_folder(&folder), ArtifactFolderRead::Deleted);
        assert!(!folder.0.exists());
    }

    #[test]
    fn a_failed_write_leaves_no_empty_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        let too_long = "a".repeat(300);
        write_artifacts(
            folder.reference(),
            ArtifactChanges {
                writes: BTreeMap::from([(
                    path(format!("Query/{too_long}/x.ts").as_str()),
                    String::new(),
                )]),
                deletes: BTreeSet::new(),
            },
        )
        .expect_err("the folder name is too long");
        assert!(!folder.0.join("Query").exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_file_deletes_the_folder() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        set_permissions(folder.0.join("iso.ts"), Permissions::from_mode(0o000))
            .expect("the test owns the folder");
        assert_eq!(read_artifact_folder(&folder), ArtifactFolderRead::Deleted);
        assert!(!folder.0.exists());
    }
}
