use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use crate::state::{ArtifactFiles, ArtifactFolder};

/// Writes only the files that differ from what is on disk.
#[derive(Debug, Default)]
pub(crate) struct ArtifactWriter {
    on_disk: OnDisk,
}

#[derive(Debug, Default)]
enum OnDisk {
    /// What the last write left on disk.
    Known((ArtifactFolder, ArtifactFiles)),
    /// The next write or correction reads the folder.
    #[default]
    Unknown,
    /// The next write reads the folder. A correction does nothing, because a
    /// failed write also changes the folder, so repeating it would never end.
    WriteFailed,
}

impl ArtifactWriter {
    /// The next write reads the folder.
    pub(crate) fn forget(&mut self) {
        self.on_disk = OnDisk::Unknown;
    }

    /// Makes the folder hold exactly `files`.
    pub(crate) fn write(
        &mut self,
        folder: ArtifactFolder,
        files: ArtifactFiles,
    ) -> Result<(), WriteArtifactsError> {
        let on_disk = match std::mem::take(&mut self.on_disk) {
            OnDisk::Known((known, on_disk)) if known == folder => on_disk.wrap_ok(),
            OnDisk::Known(_) | OnDisk::Unknown | OnDisk::WriteFailed => {
                read_artifact_folder(folder.reference())
            }
        }
        .map_err(WriteArtifactsError::Remove)?;
        self.replace(folder, on_disk, files)
    }

    /// Makes the folder hold exactly `files` after somebody changed the paths
    /// in `changed`. They are relative to the folder, and the empty path is the
    /// folder itself. Does nothing if the last write failed.
    pub(crate) fn correct(
        &mut self,
        folder: ArtifactFolder,
        files: ArtifactFiles,
        changed: &BTreeSet<PathBuf>,
    ) -> Result<(), WriteArtifactsError> {
        let on_disk = match std::mem::take(&mut self.on_disk) {
            OnDisk::Known((known, on_disk)) if known == folder => {
                read_changed(folder.reference(), on_disk, changed)
            }
            OnDisk::Known(_) | OnDisk::Unknown => read_artifact_folder(folder.reference()),
            OnDisk::WriteFailed => {
                self.on_disk = OnDisk::WriteFailed;
                return ().wrap_ok();
            }
        }
        .map_err(WriteArtifactsError::Remove)?;
        self.replace(folder, on_disk, files)
    }

    fn replace(
        &mut self,
        folder: ArtifactFolder,
        on_disk: ArtifactFiles,
        files: ArtifactFiles,
    ) -> Result<(), WriteArtifactsError> {
        self.on_disk = OnDisk::WriteFailed;
        write_artifacts(folder.reference(), on_disk.reference(), files.reference()).or_else(
            |error| {
                tracing::warn!(%error, "deleting the artifact folder");
                delete_folder(folder.reference()).map_err(WriteArtifactsError::Remove)?;
                write_artifacts(
                    folder.reference(),
                    ArtifactFiles::default().reference(),
                    files.reference(),
                )
            },
        )?;
        self.on_disk = OnDisk::Known((folder, files));
        ().wrap_ok()
    }
}

/// Fails if it has to delete the folder and cannot.
fn read_artifact_folder(folder: &ArtifactFolder) -> Result<ArtifactFiles, PathError> {
    read_changed(
        folder,
        ArtifactFiles::default(),
        BTreeSet::from([PathBuf::new()]).reference(),
    )
}

/// Reads the paths in `changed` and everything below them again. Deletes the
/// folder if they hold anything that the daemon cannot have written, such as a
/// link, or that the daemon cannot read. A file that is not UTF-8 is listed
/// with its lossy text, which matches no artifact, so a write replaces it.
///
/// Fails if it cannot delete the folder.
fn read_changed(
    folder: &ArtifactFolder,
    on_disk: ArtifactFiles,
    changed: &BTreeSet<PathBuf>,
) -> Result<ArtifactFiles, PathError> {
    let ArtifactFiles(mut files) = on_disk;
    let changed = with_other_cases(files.reference(), changed);
    let is_changed = |path: &Path| path.ancestors().any(|above| changed.contains(above));
    files.retain(|path, _| !is_changed(Path::new(path.as_str())));
    let Err(error) = changed
        .iter()
        .filter(|path| !path.parent().is_some_and(is_changed))
        .try_for_each(|path| {
            // Joining the empty path adds a `/`, which would follow a link.
            let path = folder.0.join(path).components().collect::<PathBuf>();
            read_path(folder.0.reference(), path.reference(), &mut files)
        })
    else {
        return ArtifactFiles(files).wrap_ok();
    };
    tracing::warn!(%error, "deleting the artifact folder");
    delete_folder(folder)?;
    ArtifactFiles::default().wrap_ok()
}

/// For each changed path that is not recorded, adds the recorded paths that
/// differ from it only in case. On a file system that ignores case, both can
/// name one file, and the watcher reports the name on disk.
///
/// Two artifacts that differ only in case share one file there. Reading both
/// after a change of one would write them in turns without an end.
fn with_other_cases(
    recorded: &BTreeMap<ArtifactPath, String>,
    changed: &BTreeSet<PathBuf>,
) -> BTreeSet<PathBuf> {
    let lowercase = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    let recorded = recorded
        .keys()
        .map(|path| Path::new(path.as_str()))
        .collect::<Vec<_>>();
    let known = recorded
        .iter()
        .flat_map(|path| path.ancestors())
        .collect::<BTreeSet<_>>();
    let unknown = changed
        .iter()
        .filter(|path| !known.contains(path.as_path()))
        .map(|path| lowercase(path))
        .collect::<BTreeSet<_>>();
    recorded
        .into_iter()
        .filter(|path| {
            lowercase(path)
                .ancestors()
                .any(|above| unknown.contains(above))
        })
        .map(Path::to_owned)
        .chain(changed.iter().cloned())
        .collect()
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

/// Returns `None` if nothing is at `path`. Somebody can delete it at any time.
fn unless_missing<T>(path: &Path, read: io::Result<T>) -> Result<Option<T>, ReadArtifactsError> {
    match read {
        Ok(value) => value.wrap_some().wrap_ok(),
        Err(source) if source.kind() == io::ErrorKind::NotFound => None.wrap_ok(),
        Err(source) => ReadArtifactsError::Read(PathError {
            path: path.to_owned(),
            source,
        })
        .wrap_err(),
    }
}

/// Adds the files at and below `path` to `files`.
fn read_path(
    folder: &Path,
    path: &Path,
    files: &mut BTreeMap<ArtifactPath, String>,
) -> Result<(), ReadArtifactsError> {
    let not_an_artifact = || ReadArtifactsError::NotAnArtifact(path.to_owned());
    let Some(metadata) = unless_missing(path, path.symlink_metadata())? else {
        return ().wrap_ok();
    };
    if metadata.is_dir() {
        let Some(mut entries) = unless_missing(path, std::fs::read_dir(path))? else {
            return ().wrap_ok();
        };
        let count = files.len();
        entries.try_for_each(|entry| match unless_missing(path, entry)? {
            Some(entry) => read_path(folder, entry.path().reference(), files),
            None => ().wrap_ok(),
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
    if let Some(bytes) = unless_missing(path, std::fs::read(path))? {
        files.insert(
            artifact,
            String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        );
    }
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
    #[error("{} is a link", .0.display())]
    Link(PathBuf),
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
    remove_unwanted(folder, on_disk, files)?;
    files
        .0
        .iter()
        .filter(|(path, text)| on_disk.0.get(path) != text.dereference().wrap_some())
        .try_for_each(|(path, text)| {
            let file = file_path(folder, path.dereference());
            refuse_links(folder, file.reference())?;
            write_artifact(file.reference(), text)
                .inspect_err(|_| remove_empty_ancestors(folder.0.reference(), file.reference()))
        })
}

fn remove_unwanted(
    folder: &ArtifactFolder,
    on_disk: &ArtifactFiles,
    files: &ArtifactFiles,
) -> Result<(), WriteArtifactsError> {
    let unwanted = on_disk
        .0
        .keys()
        .filter(|path| !files.0.contains_key(path))
        .collect::<Vec<_>>();
    if unwanted.is_empty() {
        return ().wrap_ok();
    }
    let kept = files
        .0
        .keys()
        .filter(|path| on_disk.0.contains_key(path))
        .map(|path| (path.as_str().to_lowercase(), path))
        .collect::<BTreeMap<_, _>>();
    unwanted.into_iter().try_for_each(|path| {
        let file = file_path(folder, path.dereference());
        // If the file system ignores case, `on_disk` can list one file under
        // two names, and only one of them is unwanted.
        if kept
            .get(path.as_str().to_lowercase().as_str())
            .is_some_and(|kept| {
                is_same_file(
                    file.reference(),
                    file_path(folder, kept.dereference().dereference()).reference(),
                )
            })
        {
            return ().wrap_ok();
        }
        refuse_links(folder, file.reference())?;
        if let Err(source) = std::fs::remove_file(file.reference())
            && source.kind() != io::ErrorKind::NotFound
        {
            return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
        }
        remove_empty_ancestors(folder.0.reference(), file.reference());
        ().wrap_ok()
    })
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    a.canonicalize()
        .is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}

/// A change below a link would change files outside of the folder.
fn refuse_links(folder: &ArtifactFolder, file: &Path) -> Result<(), WriteArtifactsError> {
    match file
        .ancestors()
        .skip(1)
        .take_while(|above| above.starts_with(folder.0.reference()))
        .find(|above| above.is_symlink())
    {
        Some(link) => WriteArtifactsError::Link(link.to_owned()).wrap_err(),
        None => ().wrap_ok(),
    }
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
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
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

    /// Writes `written`, and corrects it after `change` changed the folder and
    /// returned the paths that the watcher reports. Returns the files that are
    /// then in the folder.
    fn corrected<const N: usize>(
        written: &ArtifactFiles,
        change: impl FnOnce(&Path) -> [&'static str; N],
    ) -> ArtifactFiles {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone())
            .expect("the test folder is writable");
        let changed = change(folder.0.reference())
            .into_iter()
            .map(PathBuf::from)
            .collect::<BTreeSet<_>>();
        writer
            .correct(folder.clone(), written.clone(), changed.reference())
            .expect("the test folder is writable");
        read_artifact_folder(folder.reference())
    }

    #[test]
    fn a_changed_a_deleted_and_an_added_file_are_corrected() {
        let written = files([("a.ts", "a"), ("Root/b.ts", "b")]);
        let on_disk = corrected(written.reference(), |folder| {
            write(folder, "a.ts", "changed");
            std::fs::remove_file(folder.join("Root/b.ts")).expect("the write created it");
            write(folder, "New/c.ts", "c");
            ["a.ts", "Root/b.ts", "New/c.ts"]
        });
        assert_eq!(on_disk, written);
    }

    #[test]
    fn a_correction_reads_only_the_changed_paths() {
        let written = files([("a.ts", "a"), ("b.ts", "b")]);
        let on_disk = corrected(written.reference(), |folder| {
            write(folder, "a.ts", "changed");
            write(folder, "b.ts", "changed");
            ["a.ts"]
        });
        assert_eq!(on_disk, files([("a.ts", "a"), ("b.ts", "changed")]));
    }

    #[test]
    fn a_correction_reads_everything_below_a_changed_path() {
        let written = files([("Root/a.ts", "a")]);
        let on_disk = corrected(written.reference(), |folder| {
            std::fs::remove_file(folder.join("Root/a.ts")).expect("the write created it");
            write(folder, "Root/new.ts", "new");
            ["Root"]
        });
        assert_eq!(on_disk, written);
    }

    /// The watcher reports what the writer wrote.
    #[test]
    fn the_changes_of_the_writer_cause_no_other_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone())
            .expect("the test folder is writable");
        let before = modified(folder.reference(), "iso.ts");
        writer
            .correct(
                folder.clone(),
                written,
                BTreeSet::from(["".to(), "iso.ts".to()]).reference(),
            )
            .expect("the test folder is writable");
        assert_eq!(modified(folder.reference(), "iso.ts"), before);
    }

    #[test]
    fn a_correction_does_not_repeat_a_failed_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let written = files([("a".repeat(300).as_str(), "")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone())
            .expect_err("the file name is too long");
        writer
            .correct(folder, written, BTreeSet::from(["".to()]).reference())
            .expect("the correction writes nothing");
    }

    /// On a file system that ignores case, both paths name the file.
    #[test]
    fn a_file_that_is_reported_under_two_names_is_kept() {
        let written = files([("Pet/iso.ts", "iso")]);
        let on_disk = corrected(written.reference(), |_| ["Pet/iso.ts", "pet/iso.ts"]);
        assert_eq!(on_disk, written);
    }

    /// On a file system that ignores case, somebody renamed `iso.ts` to
    /// `ISO.ts` earlier.
    #[test]
    fn a_deleted_file_that_is_reported_in_another_case_comes_back() {
        let written = files([("iso.ts", "iso")]);
        let on_disk = corrected(written.reference(), |folder| {
            std::fs::remove_file(folder.join("iso.ts")).expect("the write created it");
            ["ISO.ts"]
        });
        assert_eq!(on_disk, written);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_deleted_is_corrected_after_the_next_change() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let parent = dir.path().join("src");
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone())
            .expect("the test folder is writable");
        std::fs::create_dir(folder.0.join("empty")).expect("the test owns the folder");
        set_permissions(parent.reference(), Permissions::from_mode(0o555))
            .expect("the test owns the folder");
        writer
            .correct(
                folder.clone(),
                written.clone(),
                BTreeSet::from(["empty".to()]).reference(),
            )
            .expect_err("the parent of the folder is read-only");
        set_permissions(parent.reference(), Permissions::from_mode(0o755))
            .expect("the test owns the folder");
        writer
            .correct(
                folder.clone(),
                written.clone(),
                BTreeSet::from(["empty".to()]).reference(),
            )
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), written);
    }

    #[test]
    fn a_write_after_forgetting_reads_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone())
            .expect("the test folder is writable");
        write(folder.0.reference(), "iso.ts", "changed");
        writer.forget();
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
    fn a_write_does_not_follow_a_link_that_replaced_a_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "important/a.ts", "important");
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("Root/a.ts", "a")]))
            .expect("the test folder is writable");
        std::fs::remove_dir_all(folder.0.join("Root")).expect("the write created it");
        std::os::unix::fs::symlink(dir.path().join("important"), folder.0.join("Root"))
            .expect("the test owns the folder");
        let next = files([("Root/b.ts", "b")]);
        writer
            .write(folder.clone(), next.clone())
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), next);
        assert_eq!(
            read_artifact_folder(ArtifactFolder(dir.path().join("important")).reference()),
            files([("a.ts", "important")])
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_reported_link_in_place_of_a_folder_is_replaced() {
        let written = files([("Root/a.ts", "a")]);
        let outside = tempfile::tempdir().expect("a test can create a temp directory");
        let on_disk = corrected(written.reference(), |folder| {
            std::fs::remove_dir_all(folder.join("Root")).expect("the write created it");
            std::os::unix::fs::symlink(outside.path(), folder.join("Root"))
                .expect("the test owns the folder");
            ["Root"]
        });
        assert_eq!(on_disk, written);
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
