use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use crate::effect::WriteArtifactsEffect;
use crate::state::ArtifactFolder;

#[derive(Debug)]
pub(crate) struct PathError {
    pub path: PathBuf,
    pub source: io::Error,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum WriteArtifactsError {
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    ReadFolder(PathError),
    #[error("could not create {}: {}", .0.path.display(), .0.source)]
    CreateFolder(PathError),
    #[error("could not write {}: {}", .0.path.display(), .0.source)]
    Write(PathError),
    #[error("could not remove {}: {}", .0.path.display(), .0.source)]
    Remove(PathError),
}

/// Makes `effect.files` the only files in the folder. A file that already has
/// its text is not written.
pub(crate) fn write_artifacts(effect: &WriteArtifactsEffect) -> Result<(), WriteArtifactsError> {
    let mut on_disk = Vec::new();
    list_files(effect.folder.0.reference(), &mut on_disk)?;
    replace_files(effect, on_disk)
}

/// `on_disk` is the files that the folder held when it was listed. Some of
/// them can be gone by now.
fn replace_files(
    effect: &WriteArtifactsEffect,
    on_disk: Vec<PathBuf>,
) -> Result<(), WriteArtifactsError> {
    let WriteArtifactsEffect { folder, files } = effect;
    let artifacts = files
        .keys()
        .map(|path| file_path(folder, path.dereference()))
        .collect::<BTreeSet<_>>();
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    on_disk
        .into_iter()
        .filter(|file| !artifacts.contains(file) || file.is_symlink())
        .try_for_each(|file| {
            if let Err(source) = std::fs::remove_file(file.reference())
                && source.kind() != io::ErrorKind::NotFound
            {
                return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
            }
            remove_empty_ancestors(folder.0.reference(), file.reference());
            ().wrap_ok()
        })?;
    files.iter().try_for_each(|(path, text)| {
        let file = file_path(folder, path.dereference());
        if std::fs::read(file.reference()).is_ok_and(|bytes| bytes == text.as_bytes()) {
            return ().wrap_ok();
        }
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

/// Adds every file at any depth under `directory`. A symbolic link is a file
/// here, also when it names a folder. A missing folder has no files.
fn list_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), WriteArtifactsError> {
    let read_error = |source| {
        WriteArtifactsError::ReadFolder(PathError {
            path: directory.to_owned(),
            source,
        })
    };
    let mut entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return ().wrap_ok(),
        Err(error) => return read_error(error).wrap_err(),
    };
    entries.try_for_each(|entry| {
        let entry = entry.map_err(read_error)?;
        if entry.file_type().map_err(read_error)?.is_dir() {
            return list_files(entry.path().as_path(), files);
        }
        files.push(entry.path());
        ().wrap_ok()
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
    use std::collections::BTreeMap;
    use std::path::Path;

    use isograph_compiler::ArtifactPath;
    use prelude::Postfix;

    use super::{WriteArtifactsError, replace_files, write_artifacts};
    use crate::effect::WriteArtifactsEffect;
    use crate::state::ArtifactFolder;

    fn write(root: &Path, relative: &str, text: &str) {
        let file = root.join(relative);
        std::fs::create_dir_all(file.parent().expect("a test file has a parent"))
            .expect("a test can create folders");
        std::fs::write(file, text).expect("a test can write a file");
    }

    fn effect(folder: &Path, files: &[(&str, &str)]) -> WriteArtifactsEffect {
        WriteArtifactsEffect {
            folder: ArtifactFolder(folder.to_owned()),
            files: files
                .iter()
                .map(|(path, text)| {
                    let path = ArtifactPath::try_from((*path).to_owned())
                        .expect("a test path has no empty, `.` or `..` segment");
                    (path, (*text).to_owned())
                })
                .collect::<BTreeMap<_, _>>(),
        }
    }

    #[test]
    fn the_folder_holds_exactly_the_artifacts_after_a_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = dir.path().join("src/__isograph");
        write(folder.reference(), "iso.ts", "old iso");
        write(folder.reference(), "Root/A.ts", "a");
        write(folder.reference(), "Old/fields/B.ts", "stale");
        write(dir.path(), "src/beside.ts", "beside");
        let modified = || {
            std::fs::metadata(folder.join("Root/A.ts"))
                .and_then(|metadata| metadata.modified())
                .expect("the file exists")
        };
        let modified_before = modified();

        write_artifacts(
            effect(
                folder.reference(),
                &[("Pet/C.ts", "c"), ("Root/A.ts", "a"), ("iso.ts", "iso")],
            )
            .reference(),
        )
        .expect("the test folder is writable");

        let read = |relative: &str| {
            std::fs::read_to_string(folder.join(relative)).expect("the file exists")
        };
        assert_eq!(read("iso.ts"), "iso");
        assert_eq!(read("Pet/C.ts"), "c");
        assert_eq!(modified(), modified_before);
        assert!(!folder.join("Old").exists());
        assert!(dir.path().join("src/beside.ts").exists());
    }

    #[test]
    fn a_missing_file_does_not_prevent_writing_its_replacement() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");

        replace_files(
            effect(dir.path(), &[("iso.ts", "new iso")]).reference(),
            dir.path().join("Gone/A.ts").wrap_vec(),
        )
        .expect("the file to remove is already gone");

        assert_eq!(
            std::fs::read_to_string(dir.path().join("iso.ts")).expect("the test wrote iso.ts"),
            "new iso"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_at_the_path_of_an_artifact_is_replaced_by_a_file() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = dir.path().join("__isograph");
        write(dir.path(), "outside.ts", "iso");
        std::fs::create_dir(folder.reference()).expect("a test can create a folder");
        std::os::unix::fs::symlink(dir.path().join("outside.ts"), folder.join("iso.ts"))
            .expect("a test can create a link");

        write_artifacts(effect(folder.reference(), &[("iso.ts", "iso")]).reference())
            .expect("the test folder is writable");

        assert!(!folder.join("iso.ts").is_symlink());
        assert!(folder.join("iso.ts").exists());
        assert!(dir.path().join("outside.ts").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_folder_is_removed_and_its_target_is_kept() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = dir.path().join("__isograph");
        write(dir.path(), "outside/file.ts", "outside");
        std::fs::create_dir(folder.reference()).expect("a test can create a folder");
        std::os::unix::fs::symlink(dir.path().join("outside"), folder.join("Root"))
            .expect("a test can create a link");

        write_artifacts(effect(folder.reference(), &[("Root/A.ts", "a")]).reference())
            .expect("the test folder is writable");

        assert!(folder.join("Root/A.ts").exists());
        assert!(!dir.path().join("outside/A.ts").exists());
        assert!(dir.path().join("outside/file.ts").exists());
    }

    #[cfg(unix)]
    #[test]
    fn nothing_is_written_when_part_of_the_folder_cannot_be_read() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        write(dir.path(), "Old/A.ts", "stale");
        let set_mode = |mode| {
            std::fs::set_permissions(
                dir.path().join("Old"),
                std::fs::Permissions::from_mode(mode),
            )
            .expect("a test can change the mode of its own folder");
        };

        set_mode(0o000);
        let result = write_artifacts(effect(dir.path(), &[("iso.ts", "iso")]).reference());
        set_mode(0o755);

        assert!(matches!(result, Err(WriteArtifactsError::ReadFolder(_))));
        assert!(!dir.path().join("iso.ts").exists());
    }
}
