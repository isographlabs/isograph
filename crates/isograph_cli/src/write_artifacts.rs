use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::{ArtifactPath, InvalidArtifactPathError};
use prelude::Postfix;

use crate::effect::WriteArtifactsEffect;
use crate::state::{ArtifactFiles, ArtifactFolder};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadArtifactError {
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    Read(PathError),
    #[error("the artifact path {} is not UTF-8", .0.display())]
    NotUtf8(PathBuf),
    #[error("{0}")]
    Invalid(#[from] InvalidArtifactPathError),
}

/// An entry that is not a regular file is listed with this text. No artifact
/// has it, so the next write replaces or deletes the entry.
const NOT_A_FILE_TEXT: &str = "\u{FFFD}";

/// A missing folder has no files. A file that is not UTF-8 is listed with its
/// lossy text, which matches no artifact, so the next write replaces it. An
/// entry that cannot be read is logged and not listed.
pub(crate) fn read_artifact_files(folder: &ArtifactFolder) -> ArtifactFiles {
    let mut files = BTreeMap::new();
    visit_entries(
        folder.0.reference(),
        PathBuf::new(),
        &mut |entry| match entry.and_then(|entry| read_artifact(folder, entry.reference())) {
            Ok((path, text)) => {
                files.insert(path, text);
            }
            Err(error) => tracing::warn!(%error, "could not read an artifact"),
        },
    );
    ArtifactFiles(files)
}

fn read_artifact(
    folder: &ArtifactFolder,
    entry: &FolderEntry,
) -> Result<(ArtifactPath, String), ReadArtifactError> {
    let (FolderEntry::File(relative) | FolderEntry::NotAFile(relative)) = entry;
    let file = folder.0.join(relative);
    let segments = relative
        .components()
        .map(|component| component.as_os_str().to_str())
        .collect::<Option<Vec<&str>>>()
        .ok_or_else(|| ReadArtifactError::NotUtf8(file.clone()))?;
    let path = ArtifactPath::try_from(segments.join("/"))?;
    if let FolderEntry::NotAFile(_) = entry {
        return (path, NOT_A_FILE_TEXT.to_owned()).wrap_ok();
    }
    let bytes = std::fs::read(file.reference())
        .map_err(|source| ReadArtifactError::Read(PathError { path: file, source }))?;
    (path, String::from_utf8_lossy(bytes.as_slice()).into_owned()).wrap_ok()
}

/// The path is relative to the artifact folder.
enum FolderEntry {
    File(PathBuf),
    /// A link, a named pipe, an empty folder or another special file.
    NotAFile(PathBuf),
}

/// Visits every entry at any depth under `root.join(relative)`, except the
/// folders that have entries. Does not follow links. `root` can itself be a
/// link.
fn visit_entries(
    root: &Path,
    relative: PathBuf,
    visit: &mut dyn FnMut(Result<FolderEntry, ReadArtifactError>),
) {
    let directory = root.join(relative.reference());
    let read_error = |source| {
        ReadArtifactError::Read(PathError {
            path: directory.clone(),
            source,
        })
    };
    let mut entries = match std::fs::read_dir(directory.reference()) {
        Ok(entries) => entries.peekable(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(error) => return visit(read_error(error).wrap_err()),
    };
    if entries.peek().is_none() && directory != root {
        return visit(FolderEntry::NotAFile(relative).wrap_ok());
    }
    entries.for_each(|entry| {
        let typed = entry
            .and_then(|entry| (relative.join(entry.file_name()), entry.file_type()?).wrap_ok());
        match typed {
            Ok((path, file_type)) if file_type.is_dir() => visit_entries(root, path, visit),
            Ok((path, file_type)) if file_type.is_file() => {
                visit(FolderEntry::File(path).wrap_ok());
            }
            Ok((path, _)) => visit(FolderEntry::NotAFile(path).wrap_ok()),
            Err(error) => visit(read_error(error).wrap_err()),
        }
    });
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

/// Every path that this function writes or removes is `effect.folder` joined
/// with the segments of an `ArtifactPath`.
pub(crate) fn write_artifacts(effect: WriteArtifactsEffect) -> Result<(), WriteArtifactsError> {
    let WriteArtifactsEffect { folder, changes } = effect;
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    changes.deletes.iter().try_for_each(|path| {
        let file = file_path(folder.reference(), path.dereference());
        remove_obstacle(folder.0.reference(), file.reference())?;
        if let Err(source) = std::fs::remove_file(file.reference())
            && source.kind() != io::ErrorKind::NotFound
        {
            return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
        }
        remove_empty_ancestors(folder.0.reference(), file.reference());
        ().wrap_ok()
    })?;
    changes.writes.iter().try_for_each(|(path, text)| {
        let file = file_path(folder.reference(), path.dereference());
        remove_obstacle(folder.0.reference(), file.reference())?;
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|source| {
                WriteArtifactsError::CreateFolder(PathError {
                    path: parent.to_owned(),
                    source,
                })
            })?;
        }
        crate::write_file::stage_file(file.reference(), text)
            .and_then(|temp| temp.persist(file.reference()).map_err(io::Error::from))
            .map_err(|source| WriteArtifactsError::Write(PathError { path: file, source }))
    })
}

fn file_path(folder: &ArtifactFolder, path: ArtifactPath) -> PathBuf {
    path.as_str()
        .split('/')
        .fold(folder.0.clone(), |joined, segment| joined.join(segment))
}

/// Removes the outermost obstacle to a file at `file`, which is an entry at
/// `file` that is not a regular file, or an entry between it and `folder` that
/// is not a folder. A link is such an entry, so a write or a removal at `file`
/// stays inside `folder`.
fn remove_obstacle(folder: &Path, file: &Path) -> Result<(), WriteArtifactsError> {
    file.ancestors()
        .take_while(|ancestor| *ancestor != folder)
        .filter(|ancestor| {
            ancestor.symlink_metadata().is_ok_and(|metadata| {
                if *ancestor == file {
                    !metadata.is_file()
                } else {
                    !metadata.is_dir()
                }
            })
        })
        .last()
        .map_or_else(|| ().wrap_ok(), remove_entry)
}

/// Leaves a link's target in place. Fails for a folder that is not empty.
fn remove_entry(entry: &Path) -> Result<(), WriteArtifactsError> {
    let removed = if entry.symlink_metadata().is_ok_and(|entry| entry.is_dir()) {
        std::fs::remove_dir(entry)
    } else {
        std::fs::remove_file(entry).or_else(|error| {
            // On Windows, `remove_file` fails on a link to a directory.
            if cfg!(windows) {
                std::fs::remove_dir(entry)
            } else {
                error.wrap_err()
            }
        })
    };
    match removed {
        Err(source) if source.kind() != io::ErrorKind::NotFound => {
            WriteArtifactsError::Remove(PathError {
                path: entry.to_owned(),
                source,
            })
            .wrap_err()
        }
        Ok(()) | Err(_) => ().wrap_ok(),
    }
}

/// Removes each folder between `file` and `folder`, innermost first, until one
/// is not empty.
fn remove_empty_ancestors(folder: &Path, file: &Path) {
    let _ = file
        .ancestors()
        .skip(1)
        .take_while(|ancestor| *ancestor != folder && ancestor.starts_with(folder))
        .try_for_each(std::fs::remove_dir);
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use isograph_compiler::ArtifactPath;
    use prelude::Postfix;

    use super::{read_artifact_files, write_artifacts};
    use crate::effect::{ArtifactChanges, WriteArtifactsEffect};
    use crate::state::{ArtifactFiles, ArtifactFolder};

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
            read_artifact_files(&folder_in(dir.path())),
            ArtifactFiles::default()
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
            read_artifact_files(&folder_in(dir.path())),
            ArtifactFiles(BTreeMap::from([
                (path("Root/loadables/A/loadable.ts"), "a".to_owned()),
                (path("iso.ts"), "iso".to_owned()),
            ]))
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

        write_artifacts(WriteArtifactsEffect {
            folder: folder.clone(),
            changes: ArtifactChanges {
                writes: BTreeMap::from([
                    (path("iso.ts"), "new iso".to_owned()),
                    (path("Pet/loadables/C/loadable.ts"), "c".to_owned()),
                ]),
                deletes: BTreeSet::from([path("Old/loadables/B/loadable.ts")]),
            },
        })
        .expect("the test folder is writable");

        assert_eq!(
            read_artifact_files(&folder),
            ArtifactFiles(BTreeMap::from([
                (path("Pet/loadables/C/loadable.ts"), "c".to_owned()),
                (path("Root/loadables/A/loadable.ts"), "a".to_owned()),
                (path("iso.ts"), "new iso".to_owned()),
            ]))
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

        write_artifacts(WriteArtifactsEffect {
            folder: folder.clone(),
            changes: ArtifactChanges {
                writes: BTreeMap::from([(path("iso.ts"), "new iso".to_owned())]),
                deletes: BTreeSet::from([path("Gone/loadables/A/loadable.ts")]),
            },
        })
        .expect("the artifact to remove is already gone");

        assert_eq!(
            std::fs::read_to_string(folder.0.join("iso.ts")).expect("the test wrote iso.ts"),
            "new iso"
        );
    }

    fn replace_artifacts(folder: &ArtifactFolder, files: &[(ArtifactPath, String)]) {
        let changes = read_artifact_files(folder)
            .replace(files.iter().collect::<Vec<_>>().as_slice())
            .expect("the files differ from the folder");
        write_artifacts(WriteArtifactsEffect {
            folder: folder.clone(),
            changes,
        })
        .expect("the test folder is writable");
    }

    #[test]
    fn an_artifact_replaces_an_empty_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        std::fs::create_dir_all(folder.0.join("iso.ts")).expect("the test owns the folder");
        std::fs::create_dir_all(folder.0.join("Old/Empty")).expect("the test owns the folder");
        let files = [(path("iso.ts"), "iso".to_owned())];
        replace_artifacts(folder.reference(), files.as_slice());
        assert_eq!(
            read_artifact_files(&folder),
            ArtifactFiles(BTreeMap::from(files))
        );
        assert!(!folder.0.join("Old").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_named_pipe_is_deleted_and_not_read() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        std::fs::create_dir_all(folder.0.as_path()).expect("the test owns the folder");
        let made = std::process::Command::new("mkfifo")
            .arg(folder.0.join("pipe"))
            .status()
            .expect("unix has mkfifo");
        assert!(made.success());
        let files = [(path("iso.ts"), "iso".to_owned())];
        replace_artifacts(folder.reference(), files.as_slice());
        assert_eq!(
            read_artifact_files(&folder),
            ArtifactFiles(BTreeMap::from(files))
        );
    }

    #[cfg(unix)]
    mod links {
        use std::os::unix::fs::symlink;

        use super::*;

        #[test]
        fn replacing_the_artifacts_removes_links_and_keeps_their_targets() {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            let folder = folder_in(dir.path());
            write(dir.path(), "src/important/notes.ts", "notes");
            write(dir.path(), "src/iso.ts", "iso");
            write(dir.path(), "src/__isograph/Query/a.ts", "a");
            for (target, link) in [
                ("../important", "link"),
                ("Query", "Alias"),
                ("missing", "dangling"),
                ("../iso.ts", "iso.ts"),
            ] {
                symlink(target, folder.0.join(link)).expect("the test owns the folder");
            }
            let files = [
                (path("Query/a.ts"), "a".to_owned()),
                (path("iso.ts"), "iso".to_owned()),
            ];
            replace_artifacts(folder.reference(), files.as_slice());
            assert_eq!(
                read_artifact_files(&folder),
                ArtifactFiles(BTreeMap::from(files))
            );
            let kept = |file: &str| std::fs::read_to_string(dir.path().join(file)).ok();
            assert_eq!(
                kept("src/important/notes.ts").as_deref(),
                "notes".wrap_some()
            );
            assert_eq!(kept("src/iso.ts").as_deref(), "iso".wrap_some());
        }

        #[test]
        fn writing_changes_does_not_go_through_a_link() {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            let folder = folder_in(dir.path());
            write(dir.path(), "src/__isograph/iso.ts", "iso");
            write(dir.path(), "src/important/a.ts", "important a");
            write(dir.path(), "src/important/b.ts", "important b");
            for link in ["Old", "Query"] {
                symlink("../important", folder.0.join(link)).expect("the test owns the folder");
            }
            write_artifacts(WriteArtifactsEffect {
                folder: folder.clone(),
                changes: ArtifactChanges {
                    writes: BTreeMap::from([(path("Query/b.ts"), "b".to_owned())]),
                    deletes: BTreeSet::from([path("Old/a.ts")]),
                },
            })
            .expect("the test folder is writable");
            assert_eq!(
                read_artifact_files(&folder),
                ArtifactFiles(BTreeMap::from([
                    (path("Query/b.ts"), "b".to_owned()),
                    (path("iso.ts"), "iso".to_owned()),
                ]))
            );
            assert_eq!(
                read_artifact_files(&ArtifactFolder(dir.path().join("src/important"))),
                ArtifactFiles(BTreeMap::from([
                    (path("a.ts"), "important a".to_owned()),
                    (path("b.ts"), "important b".to_owned()),
                ]))
            );
        }

        #[test]
        fn the_artifact_folder_can_be_a_link() {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            let folder = folder_in(dir.path());
            write(dir.path(), "generated/stale.ts", "stale");
            std::fs::create_dir(dir.path().join("src")).expect("the test owns the directory");
            symlink("../generated", folder.0.as_path()).expect("the test owns the directory");
            let files = [(path("Query/a.ts"), "a".to_owned())];
            replace_artifacts(folder.reference(), files.as_slice());
            assert!(folder.0.is_symlink());
            assert_eq!(
                read_artifact_files(&ArtifactFolder(dir.path().join("generated"))),
                ArtifactFiles(BTreeMap::from(files))
            );
        }
    }
}
