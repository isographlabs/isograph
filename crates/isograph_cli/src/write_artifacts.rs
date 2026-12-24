use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use crate::state::{ArtifactFiles, ArtifactFolder};

/// Writes only the files that differ from what is on disk.
#[derive(Debug, Default)]
pub(crate) struct ArtifactWriter {
    /// What the last write left on disk. `None` if there was no write yet, or
    /// if the last one failed.
    on_disk: Option<(ArtifactFolder, ArtifactFiles)>,
}

impl ArtifactWriter {
    /// The next write reads the folder.
    pub(crate) fn forget(&mut self) {
        self.on_disk = None;
    }

    /// Makes the folder hold exactly `files`.
    pub(crate) fn write(
        &mut self,
        folder: ArtifactFolder,
        files: ArtifactFiles,
    ) -> Result<(), WriteArtifactsError> {
        let on_disk = match self.on_disk.take() {
            Some((known, on_disk)) if known == folder => on_disk,
            Some(_) | None => {
                read_artifact_folder(folder.reference()).map_err(WriteArtifactsError::Remove)?
            }
        };
        self.on_disk = Retry::write(folder, files, on_disk)?.wrap_some();
        ().wrap_ok()
    }
}

/// Repeats a failed write. Each failure deletes the folder, so the folder is
/// complete or missing.
struct Retry;

impl Retry {
    const ATTEMPTS: usize = 2;

    /// Returns what is on disk, or the error of the last attempt.
    fn write(
        folder: ArtifactFolder,
        files: ArtifactFiles,
        mut on_disk: ArtifactFiles,
    ) -> Result<(ArtifactFolder, ArtifactFiles), WriteArtifactsError> {
        let mut attempt = 1;
        loop {
            let Err(error) =
                write_artifacts(folder.reference(), on_disk.reference(), files.reference())
            else {
                return (folder, files).wrap_ok();
            };
            tracing::warn!(%error, attempt, "deleting the artifact folder after a failed write");
            let deleted = delete_folder(folder.reference())
                .map_err(WriteArtifactsError::Remove)
                .inspect_err(
                    |error| tracing::error!(%error, "could not delete the artifact folder"),
                );
            if attempt == Self::ATTEMPTS || deleted.is_err() {
                return error.wrap_err();
            }
            on_disk = ArtifactFiles::default();
            attempt += 1;
        }
    }
}

/// Deletes the folder if it holds anything that the daemon cannot have written,
/// such as a link, or that the daemon cannot read. A missing folder has no
/// files. A file that is not UTF-8 is listed with its lossy text, which matches
/// no artifact, so a write replaces it.
///
/// Fails if it cannot delete the folder.
fn read_artifact_folder(folder: &ArtifactFolder) -> Result<ArtifactFiles, PathError> {
    let mut files = BTreeMap::new();
    let Err(error) = read_path(folder.0.reference(), folder.0.reference(), &mut files) else {
        return ArtifactFiles(files).wrap_ok();
    };
    tracing::warn!(%error, "deleting the artifact folder");
    delete_folder(folder)?;
    ArtifactFiles::default().wrap_ok()
}

/// Does not follow links.
fn delete_folder(folder: &ArtifactFolder) -> Result<(), PathError> {
    match std::fs::remove_dir_all(folder.0.reference()) {
        Err(source) if source.kind() != io::ErrorKind::NotFound => PathError {
            path: folder.0.clone(),
            source,
        }
        .wrap_err(),
        Ok(()) | Err(_) => ().wrap_ok(),
    }
}

#[derive(Debug, thiserror::Error)]
enum ReadArtifactsError {
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    Read(PathError),
    #[error("{} is not an artifact", .0.display())]
    NotAnArtifact(PathBuf),
}

/// Adds the files at and below `path` to `files`. A missing path has no files.
fn read_path(
    folder: &Path,
    path: &Path,
    files: &mut BTreeMap<ArtifactPath, String>,
) -> Result<(), ReadArtifactsError> {
    let read_error = |source| {
        ReadArtifactsError::Read(PathError {
            path: path.to_owned(),
            source,
        })
    };
    let not_an_artifact = || ReadArtifactsError::NotAnArtifact(path.to_owned());
    let metadata = match path.symlink_metadata() {
        Err(source) if source.kind() == io::ErrorKind::NotFound => return ().wrap_ok(),
        metadata => metadata.map_err(read_error)?,
    };
    if metadata.is_dir() {
        let count = files.len();
        std::fs::read_dir(path)
            .map_err(read_error)?
            .try_for_each(|entry| {
                let entry = entry.map_err(read_error)?;
                read_path(folder, entry.path().reference(), files)
            })?;
        // A write or a delete leaves no empty folder.
        return if files.len() == count && path != folder {
            not_an_artifact().wrap_err()
        } else {
            ().wrap_ok()
        };
    }
    if !metadata.is_file() {
        return not_an_artifact().wrap_err();
    }
    let artifact = artifact_path(folder, path).ok_or_else(not_an_artifact)?;
    let bytes = std::fs::read(path).map_err(read_error)?;
    files.insert(
        artifact,
        String::from_utf8_lossy(bytes.as_slice()).into_owned(),
    );
    ().wrap_ok()
}

fn artifact_path(folder: &Path, file: &Path) -> Option<ArtifactPath> {
    let names = file
        .strip_prefix(folder)
        .ok()?
        .iter()
        .map(|name| name.to_str())
        .collect::<Option<Vec<_>>>()?;
    ArtifactPath::try_from(names.join("/")).ok()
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

/// Every path that this function writes or removes is `folder` joined with the
/// segments of an `ArtifactPath`.
fn write_artifacts(
    folder: &ArtifactFolder,
    on_disk: &ArtifactFiles,
    files: &ArtifactFiles,
) -> Result<(), WriteArtifactsError> {
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    on_disk
        .0
        .keys()
        .filter(|path| !files.0.contains_key(path))
        .try_for_each(|path| {
            let file = file_path(folder, path.dereference());
            if let Err(source) = std::fs::remove_file(file.reference())
                && source.kind() != io::ErrorKind::NotFound
            {
                return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
            }
            remove_empty_ancestors(folder.0.reference(), file.reference());
            ().wrap_ok()
        })?;
    files
        .0
        .iter()
        .filter(|(path, text)| on_disk.0.get(path) != text.dereference().wrap_some())
        .try_for_each(|(path, text)| {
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
    use std::path::Path;
    use std::time::SystemTime;

    use isograph_compiler::ArtifactPath;
    use prelude::Postfix;

    use super::ArtifactWriter;
    use crate::state::{ArtifactFiles, ArtifactFolder};

    fn read_artifact_folder(folder: &ArtifactFolder) -> ArtifactFiles {
        super::read_artifact_folder(folder).expect("a test can delete the folder")
    }

    fn files<const N: usize>(files: [(&str, &str); N]) -> ArtifactFiles {
        ArtifactFiles(
            files
                .into_iter()
                .map(|(path, text)| {
                    let path = ArtifactPath::try_from(path.to_owned())
                        .expect("a test path has no empty, `.` or `..` segment");
                    (path, text.to_owned())
                })
                .collect(),
        )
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

    fn modified(folder: &ArtifactFolder, file: &str) -> SystemTime {
        std::fs::metadata(folder.0.join(file))
            .and_then(|metadata| metadata.modified())
            .expect("the file exists")
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_deleted_is_corrected_by_the_next_write() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let parent = dir.path().join("src");
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        std::fs::create_dir_all(folder.0.join("empty")).expect("the test owns the folder");
        set_permissions(parent.reference(), Permissions::from_mode(0o555))
            .expect("the test owns the folder");
        writer
            .write(folder.clone(), written.clone())
            .expect_err("the parent of the folder is read-only");
        set_permissions(parent.reference(), Permissions::from_mode(0o755))
            .expect("the test owns the folder");
        writer
            .write(folder.clone(), written.clone())
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), written);
    }

    #[test]
    fn a_new_writer_leaves_identical_files_untouched() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(folder.0.reference(), "iso.ts", "iso");
        let before = modified(folder.reference(), "iso.ts");
        ArtifactWriter::default()
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the test folder is writable");
        assert_eq!(modified(folder.reference(), "iso.ts"), before);
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_file_does_not_block_a_write() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(folder.0.reference(), "iso.ts", "old");
        set_permissions(folder.0.join("iso.ts"), Permissions::from_mode(0o444))
            .expect("the test owns the folder");
        let next = files([("iso.ts", "new")]);
        ArtifactWriter::default()
            .write(folder.clone(), next.clone())
            .expect("the folder is written again");
        assert_eq!(read_artifact_folder(folder.reference()), next);
    }

    #[test]
    fn a_write_that_always_fails_deletes_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let too_long = "b".repeat(300);
        ArtifactWriter::default()
            .write(
                folder.clone(),
                files([("a.ts", ""), (too_long.as_str(), "")]),
            )
            .expect_err("the file name is too long");
        assert!(!folder.0.exists());
    }

    #[test]
    fn reading_a_missing_folder_has_no_files() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        assert_eq!(read_artifact_folder(&folder_in(dir.path())), files([]));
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
            files([("Root/loadables/A/loadable.ts", "a"), ("iso.ts", "iso")])
        );
    }

    #[test]
    fn a_write_makes_the_folder_hold_exactly_the_files() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "old iso");
        write(dir.path(), "src/__isograph/Old/B/loadable.ts", "stale");
        write(dir.path(), "src/beside.ts", "beside");
        let next = files([("Pet/C/loadable.ts", "c"), ("iso.ts", "new iso")]);
        ArtifactWriter::default()
            .write(folder.clone(), next.clone())
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), next);
        assert!(!folder.0.join("Old").exists());
        assert!(dir.path().join("src/beside.ts").exists());
    }

    #[test]
    fn an_unchanged_file_is_not_rewritten() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the test folder is writable");
        let before = modified(folder.reference(), "iso.ts");
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the test folder is writable");
        assert_eq!(modified(folder.reference(), "iso.ts"), before);
    }

    #[test]
    fn a_new_folder_gets_every_file() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let one = ArtifactFolder(dir.path().join("one"));
        let two = ArtifactFolder(dir.path().join("two"));
        let mut writer = ArtifactWriter::default();
        for folder in [one, two.clone()] {
            writer
                .write(folder, files([("iso.ts", "iso")]))
                .expect("the test folder is writable");
        }
        assert!(two.0.join("iso.ts").exists());
    }

    #[test]
    fn a_failed_write_is_repaired_by_the_next_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the test folder is writable");
        writer
            .write(folder.clone(), files([("a".repeat(300).as_str(), "")]))
            .expect_err("the file name is too long");
        assert!(!folder.0.join("iso.ts").exists());
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the test folder is writable");
        assert!(folder.0.join("iso.ts").exists());
    }

    #[test]
    fn a_missing_file_does_not_prevent_writing_its_replacement() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("Gone/A/loadable.ts", "a")]))
            .expect("the test folder is writable");
        std::fs::remove_dir_all(folder.0.reference()).expect("the first write created the folder");
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]))
            .expect("the artifact to remove is already gone");
        assert!(folder.0.join("iso.ts").exists());
    }

    #[test]
    fn a_failed_write_leaves_no_empty_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let too_long = format!("Query/{}/x.ts", "a".repeat(300));
        ArtifactWriter::default()
            .write(folder.clone(), files([(too_long.as_str(), "")]))
            .expect_err("the folder name is too long");
        assert!(!folder.0.join("Query").exists());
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
        assert_eq!(read_artifact_folder(&folder), files([]));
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
        assert_eq!(read_artifact_folder(&folder), files([]));
        assert!(!folder.0.is_symlink());
        assert!(dir.path().join("src/important/notes.ts").exists());
    }

    #[test]
    fn an_empty_folder_deletes_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/tsconfig.json", "{}");
        std::fs::create_dir(folder.0.join("iso.ts")).expect("the test owns the folder");
        assert_eq!(read_artifact_folder(&folder), files([]));
        assert!(!folder.0.exists());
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
        assert_eq!(read_artifact_folder(&folder), files([]));
        assert!(!folder.0.exists());
    }
}
