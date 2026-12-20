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
    #[error("expected a regular file or directory at {}, refusing to follow links", .0.display())]
    Unsupported(PathBuf),
}

pub(crate) fn read_artifact_files(folder: &ArtifactFolder) -> ArtifactFiles {
    ArtifactFiles(
        artifact_files(folder)
            .filter_map(|entry| entry.inspect_err(|error| tracing::warn!(%error)).ok())
            .collect(),
    )
}

pub(crate) fn try_read_artifact_files(
    folder: &ArtifactFolder,
) -> Result<ArtifactFiles, ReadArtifactError> {
    artifact_files(folder)
        .collect::<Result<_, _>>()
        .map(ArtifactFiles)
}

fn artifact_files(
    folder: &ArtifactFolder,
) -> impl Iterator<Item = Result<(ArtifactPath, String), ReadArtifactError>> {
    files_under(folder.0.reference(), PathBuf::new()).map(|result| {
        let relative = result?;
        let segments = relative
            .components()
            .map(|component| component.as_os_str().to_str())
            .collect::<Option<Vec<&str>>>()
            .ok_or_else(|| ReadArtifactError::NotUtf8(folder.0.join(relative.reference())))?;
        let path = ArtifactPath::try_from(segments.join("/"))?;
        let file = folder.0.join(relative);
        let bytes = std::fs::read(file.reference())
            .map_err(|source| ReadArtifactError::Read(PathError { path: file, source }))?;
        (path, String::from_utf8_lossy(bytes.as_slice()).into_owned()).wrap_ok()
    })
}

fn read_error(path: &Path, source: io::Error) -> ReadArtifactError {
    ReadArtifactError::Read(PathError {
        path: path.to_owned(),
        source,
    })
}

fn files_under(
    root: &Path,
    relative: PathBuf,
) -> Box<dyn Iterator<Item = Result<PathBuf, ReadArtifactError>> + '_> {
    let directory = root.join(relative.reference());
    if relative.as_os_str().is_empty() {
        match std::fs::symlink_metadata(root) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return std::iter::empty().boxed();
            }
            Err(error) => return std::iter::once(read_error(root, error).wrap_err()).boxed(),
            Ok(metadata) if !metadata.is_dir() => {
                return std::iter::once(ReadArtifactError::Unsupported(directory).wrap_err())
                    .boxed();
            }
            Ok(_) => {}
        }
    }
    let entries = match std::fs::read_dir(directory.reference()) {
        Ok(entries) => entries,
        Err(error) => {
            return std::iter::once(read_error(directory.reference(), error).wrap_err()).boxed();
        }
    };
    entries
        .map(move |entry| {
            let entry = entry.map_err(|error| read_error(directory.reference(), error))?;
            let kind = entry
                .file_type()
                .map_err(|error| read_error(entry.path().reference(), error))?;
            if !kind.is_dir() && !kind.is_file() {
                return ReadArtifactError::Unsupported(entry.path()).wrap_err();
            }
            (relative.join(entry.file_name()), kind).wrap_ok()
        })
        .flat_map(move |result| {
            let (file, children) = match result {
                Ok((path, kind)) if kind.is_dir() => (None, files_under(root, path).wrap_some()),
                file => (file.map(|(path, _)| path).wrap_some(), None),
            };
            file.into_iter().chain(children.into_iter().flatten())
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

/// Every path that this function writes or removes is `effect.folder` joined
/// with the segments of an `ArtifactPath`.
pub(crate) fn write_artifacts(effect: WriteArtifactsEffect) -> Result<(), WriteArtifactsError> {
    let WriteArtifactsEffect { folder, changes } = effect;
    changes.writes.iter().try_for_each(|(path, text)| {
        let file = file_path(folder.reference(), path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|source| {
                WriteArtifactsError::CreateFolder(PathError {
                    path: parent.to_owned(),
                    source,
                })
            })?;
        }
        std::fs::write(file.reference(), text)
            .map_err(|source| WriteArtifactsError::Write(PathError { path: file, source }))
    })?;
    changes.deletes.iter().try_for_each(|path| {
        let file = file_path(folder.reference(), path);
        std::fs::remove_file(file.reference()).map_err(|source| {
            WriteArtifactsError::Remove(PathError {
                path: file.clone(),
                source,
            })
        })?;
        remove_empty_ancestors(folder.0.reference(), file.reference());
        ().wrap_ok()
    })
}

fn file_path(folder: &ArtifactFolder, path: &ArtifactPath) -> PathBuf {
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

    use super::{PathError, WriteArtifactsError, read_artifact_files, write_artifacts};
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
            "src/__isograph/Query/entrypoints/A/entrypoint.ts",
            "a",
        );
        write(dir.path(), "src/beside.ts", "beside");
        assert_eq!(
            read_artifact_files(&folder_in(dir.path())),
            ArtifactFiles(BTreeMap::from([
                (path("Query/entrypoints/A/entrypoint.ts"), "a".to_owned()),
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
            "src/__isograph/Query/entrypoints/A/entrypoint.ts",
            "a",
        );
        write(
            dir.path(),
            "src/__isograph/Old/entrypoints/B/entrypoint.ts",
            "stale",
        );
        write(dir.path(), "src/beside.ts", "beside");
        let unchanged = dir
            .path()
            .join("src/__isograph/Query/entrypoints/A/entrypoint.ts");
        let modified_before = std::fs::metadata(unchanged.as_path())
            .and_then(|metadata| metadata.modified())
            .expect("the test wrote this file");

        write_artifacts(WriteArtifactsEffect {
            folder: folder.clone(),
            changes: ArtifactChanges {
                writes: BTreeMap::from([
                    (path("iso.ts"), "new iso".to_owned()),
                    (path("Pet/entrypoints/C/entrypoint.ts"), "c".to_owned()),
                ]),
                deletes: BTreeSet::from([path("Old/entrypoints/B/entrypoint.ts")]),
            },
        })
        .expect("the test folder is writable");

        assert_eq!(
            read_artifact_files(&folder),
            ArtifactFiles(BTreeMap::from([
                (path("Pet/entrypoints/C/entrypoint.ts"), "c".to_owned()),
                (path("Query/entrypoints/A/entrypoint.ts"), "a".to_owned()),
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
    fn removing_a_file_that_is_already_gone_names_its_path() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());

        let error = write_artifacts(WriteArtifactsEffect {
            folder: folder.clone(),
            changes: ArtifactChanges {
                writes: BTreeMap::new(),
                deletes: BTreeSet::from([path("Gone/entrypoints/A/entrypoint.ts")]),
            },
        })
        .expect_err("the test never wrote the file it removes");

        let WriteArtifactsError::Remove(PathError { path: removed, .. }) = error else {
            panic!("the error is a remove error: {error:?}");
        };
        assert_eq!(removed, folder.0.join("Gone/entrypoints/A/entrypoint.ts"));
    }
}
