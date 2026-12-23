use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use crate::effect::{ReplaceArtifactsEffect, WriteArtifactsEffect};
use crate::state::{ArtifactFiles, ArtifactFolder};

/// A missing folder has no files. A file that is not UTF-8 is listed with its
/// lossy text, which matches no artifact, so the next write replaces it.
pub(crate) fn read_artifact_files(folder: &ArtifactFolder) -> ArtifactFiles {
    ArtifactFiles(
        files_under(folder.0.reference(), PathBuf::new())
            .filter_map(|relative| {
                let segments = relative
                    .components()
                    .map(|component| component.as_os_str().to_str())
                    .collect::<Option<Vec<&str>>>()?;
                let path = ArtifactPath::try_from(segments.join("/"))
                    .map_err(|error| tracing::warn!(%error, "could not list an artifact"))
                    .ok()?;
                let file = folder.0.join(relative.reference());
                let bytes = std::fs::read(file.reference())
                    .map_err(|error| {
                        tracing::warn!(%error, path = %file.display(), "could not read an artifact");
                    })
                    .ok()?;
                (path, String::from_utf8_lossy(bytes.as_slice()).into_owned()).wrap_some()
            })
            .collect(),
    )
}

/// Returns the path relative to `root` of every file at any depth under
/// `root.join(relative)`. A missing folder has no files. Any other error
/// reading a folder or one of its entries is logged, and that folder or entry
/// adds no files.
fn files_under(root: &Path, relative: PathBuf) -> Box<dyn Iterator<Item = PathBuf> + '_> {
    let directory = root.join(relative.reference());
    let entries = match std::fs::read_dir(directory.reference()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return std::iter::empty().boxed();
        }
        Err(error) => {
            tracing::warn!(%error, path = %directory.display(), "could not read a folder");
            return std::iter::empty().boxed();
        }
    };
    entries
        .filter_map(move |entry| {
            entry
                .map_err(|error| {
                    tracing::warn!(%error, path = %directory.display(), "could not read a folder entry");
                })
                .ok()
        })
        .flat_map(move |entry| {
            let file = relative.join(entry.file_name());
            if entry.path().is_dir() {
                files_under(root, file)
            } else {
                std::iter::once(file).boxed()
            }
        })
        .boxed()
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

pub(crate) fn replace_artifacts(effect: ReplaceArtifactsEffect) -> Result<(), WriteArtifactsError> {
    let ReplaceArtifactsEffect { folder, files } = effect;
    let changes = read_artifact_files(folder.reference())
        .replace(files.iter().collect::<Vec<_>>().as_slice());
    match changes {
        Some(changes) => write_artifacts(WriteArtifactsEffect { folder, changes }),
        None => ().wrap_ok(),
    }
}

/// Every path that this function writes or removes is `effect.folder` joined
/// with the segments of an `ArtifactPath`.
pub(crate) fn write_artifacts(effect: WriteArtifactsEffect) -> Result<(), WriteArtifactsError> {
    let WriteArtifactsEffect { folder, changes } = effect;
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    changes.deletes.iter().try_for_each(|path| {
        let file = file_path(folder.reference(), path.dereference());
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

    use super::{read_artifact_files, replace_artifacts, write_artifacts};
    use crate::effect::{ArtifactChanges, ReplaceArtifactsEffect, WriteArtifactsEffect};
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
            "src/__isograph/Query/loadables/A/loadable.ts",
            "a",
        );
        write(dir.path(), "src/beside.ts", "beside");
        assert_eq!(
            read_artifact_files(&folder_in(dir.path())),
            ArtifactFiles(BTreeMap::from([
                (path("Query/loadables/A/loadable.ts"), "a".to_owned()),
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
            "src/__isograph/Query/loadables/A/loadable.ts",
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
            .join("src/__isograph/Query/loadables/A/loadable.ts");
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
                (path("Query/loadables/A/loadable.ts"), "a".to_owned()),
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
    fn replacing_the_artifacts_deletes_every_other_file() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/Old/stale.ts", "stale");
        let files = (path("iso.ts"), "iso".to_owned()).wrap_vec();
        replace_artifacts(ReplaceArtifactsEffect {
            folder: folder.clone(),
            files: files.clone(),
        })
        .expect("the test folder is writable");
        assert_eq!(
            read_artifact_files(&folder),
            ArtifactFiles(files.into_iter().collect())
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
}
