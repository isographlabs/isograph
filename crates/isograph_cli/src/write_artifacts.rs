use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common_lang_types::AbsolutePath;
use isograph_compiler::{ArtifactFolder, ArtifactPath};
use prelude::Postfix;

use crate::deletable_folder::{DeletableFolder, DeletableFolderError};
use crate::state::{ArtifactFiles, ProjectVersion};

pub(crate) enum ComparedArtifacts {
    /// Also if the writer has no record of the folder. The next write reads it.
    AsWritten,
    Differ,
}

/// Writes only the files that differ from what is on disk.
#[derive(Debug, Default)]
pub(crate) struct ArtifactWriter {
    /// `None` if the next write has to read the folder. The files are `None` if
    /// the folder can hold anything, so that the next write deletes it.
    on_disk: Option<(ArtifactFolder, Option<ArtifactFiles>)>,
    /// `None` if the last write failed, or if the folder changed later than
    /// `REACTION_TIME` after it.
    last_write: Option<LastWrite>,
    /// What followed the writes before the last one. `None` if the latest of
    /// them had no reaction.
    reaction: Option<Reaction>,
}

#[derive(Debug)]
struct LastWrite {
    ended: Instant,
    version: ProjectVersion,
}

/// A slower change is not a reaction to the write.
const REACTION_TIME: Duration = Duration::from_secs(5);

/// After this many writes with the same reaction, the writer stops.
const WRITES_WITH_REACTION: usize = 3;

/// What another program changes after each write of one version.
#[derive(Debug)]
struct Reaction {
    /// The files that had the same text after each of the last `writes` writes.
    /// The daemon did not write that text.
    changed: BTreeMap<ArtifactPath, String>,
    writes: usize,
}

impl Reaction {
    /// `on_disk` is the folder after one more write of `files`. Returns `None`
    /// if every file in it has the text of `files`.
    fn next(previous: Option<Self>, on_disk: ArtifactFiles, files: &ArtifactFiles) -> Option<Self> {
        let mut changed = on_disk.0;
        changed.retain(|path, text| files.0.get(path).is_none_or(|written| written != text));
        if changed.is_empty() {
            return None;
        }
        let repeated = previous.and_then(|mut previous| {
            previous
                .changed
                .retain(|path, text| changed.get(path).is_some_and(|again| again == text));
            if previous.changed.is_empty() {
                return None;
            }
            previous.writes += 1;
            previous.wrap_some()
        });
        repeated.unwrap_or(Self { changed, writes: 1 }).wrap_some()
    }

    /// The first changed file, if the writer has to stop.
    fn repeated_change(&self) -> Option<ArtifactPath> {
        if self.writes < WRITES_WITH_REACTION {
            return None;
        }
        self.changed.keys().next().copied()
    }
}

impl ArtifactWriter {
    /// Makes the folder hold exactly `files`. If it cannot, it deletes the
    /// folder, so the folder never holds only a part of the files. If another
    /// program made the same change after each of the last writes of `version`,
    /// it leaves the folder as it is, and the next write starts to count again.
    pub(crate) fn write(
        &mut self,
        folder: ArtifactFolder,
        files: ArtifactFiles,
        version: ProjectVersion,
    ) -> Result<(), WriteArtifactsError> {
        let last_write = self.last_write.take();
        let previous = self.reaction.take();
        // A link that is newer than the last read of the config can lead to the
        // config.
        let deletable = DeletableFolder::new(folder.clone())
            .inspect_err(|_| self.on_disk = (folder.clone(), None).wrap_some())
            .map_err(WriteArtifactsError::NotDeletable)?;
        let on_disk = match self.on_disk.take() {
            Some((known, None)) if known == folder => {
                let reaction = last_write
                    .filter(|last_write| last_write.version == version)
                    .and_then(|_| read_artifact_folder(folder.reference()))
                    .and_then(|on_disk| Reaction::next(previous, on_disk, files.reference()));
                if let Some(path) = reaction.as_ref().and_then(Reaction::repeated_change) {
                    return WriteArtifactsError::ChangedAfterEachWrite(folder.join(path))
                        .wrap_err();
                }
                self.reaction = reaction;
                None
            }
            Some((known, on_disk)) if known == folder => on_disk,
            Some(_) | None => read_artifact_folder(folder.reference()),
        };
        let result = match on_disk {
            Some(on_disk) => write_artifacts(
                deletable.reference(),
                on_disk.reference(),
                files.reference(),
            )
            .or_else(|error| {
                tracing::warn!(%error, "could not write the files that differ");
                write_every_file(deletable.reference(), files.reference())
            }),
            None => write_every_file(deletable.reference(), files.reference()),
        };
        let left = if result.is_ok() {
            files.wrap_some()
        } else {
            delete_folder(deletable.reference())
                .map_err(WriteArtifactsError::Remove)
                .inspect_err(
                    |error| tracing::error!(%error, "could not delete the artifact folder"),
                )
                .ok()
                .map(|()| ArtifactFiles::default())
        };
        self.on_disk = (folder, left).wrap_some();
        self.last_write = result.as_ref().ok().map(|()| LastWrite {
            ended: Instant::now(),
            version,
        });
        result
    }

    /// Writes the files that differ on disk, and leaves the rest of the folder
    /// as it is. Stops like `write` if another program made the same change to
    /// one of the files after each of the last writes. Does nothing if the
    /// folder is a link, because the next `write` replaces the link.
    pub(crate) fn write_beside_others(
        &mut self,
        folder: ArtifactFolder,
        files: ArtifactFiles,
        version: ProjectVersion,
    ) -> Result<(), WriteArtifactsError> {
        let deletable =
            DeletableFolder::new(folder.clone()).map_err(WriteArtifactsError::NotDeletable)?;
        if folder.as_path().is_symlink() {
            return ().wrap_ok();
        }
        let on_disk = files.0.keys().flat_map(|path| {
            let on_disk = read_artifact(folder.reference(), path.dereference());
            on_disk.0
        });
        let on_disk = ArtifactFiles(on_disk.collect());
        if on_disk != files {
            let previous = self.reaction.take();
            let reaction = self
                .last_write
                .take()
                .filter(|last_write| last_write.version == version)
                .and_then(|_| Reaction::next(previous, on_disk.clone(), files.reference()));
            if let Some(path) = reaction.as_ref().and_then(Reaction::repeated_change) {
                return WriteArtifactsError::ChangedAfterEachWrite(folder.join(path)).wrap_err();
            }
            self.reaction = reaction;
            write_artifacts(
                deletable.reference(),
                on_disk.reference(),
                files.reference(),
            )?;
            self.last_write = LastWrite {
                ended: Instant::now(),
                version,
            }
            .wrap_some();
        }
        match self.on_disk.as_mut() {
            Some((known, on_disk)) if *known == folder => {
                if let Some(on_disk) = on_disk {
                    on_disk.0.extend(files.0);
                }
            }
            Some(_) | None => {
                let on_disk = read_artifact_folder(folder.reference());
                self.on_disk = (folder, on_disk).wrap_some();
            }
        }
        ().wrap_ok()
    }

    pub(crate) fn compare_whole_folder(&mut self, folder: &ArtifactFolder) -> ComparedArtifacts {
        let whole_folder = BTreeSet::from([folder.as_absolute_path().clone()]);
        self.compare(folder, whole_folder.reference())
    }

    /// Compares what is at and below `paths` with what the last write left
    /// there. If they differ, the next write replaces the folder.
    pub(crate) fn compare(
        &mut self,
        folder: &ArtifactFolder,
        paths: &BTreeSet<AbsolutePath>,
    ) -> ComparedArtifacts {
        let Some((_, on_disk)) = self.on_disk.as_mut().filter(|(known, _)| known == folder) else {
            return ComparedArtifacts::AsWritten;
        };
        let changed = on_disk.take_if(|on_disk| !holds(folder, on_disk, paths));
        if changed.is_some() {
            self.last_write
                .take_if(|last_write| last_write.ended.elapsed() > REACTION_TIME);
        }
        match on_disk {
            Some(_) => ComparedArtifacts::AsWritten,
            None => ComparedArtifacts::Differ,
        }
    }
}

fn write_every_file(
    folder: &DeletableFolder,
    files: &ArtifactFiles,
) -> Result<(), WriteArtifactsError> {
    tracing::info!("deleting the artifact folder and writing every file");
    delete_folder(folder).map_err(WriteArtifactsError::Remove)?;
    write_artifacts(folder, ArtifactFiles::default().reference(), files)
}

/// Whether everything that can have changed is on disk as `on_disk` lists it.
fn holds(
    folder: &ArtifactFolder,
    on_disk: &ArtifactFiles,
    changed: &BTreeSet<AbsolutePath>,
) -> bool {
    let changed_paths = changed
        .iter()
        .map(AbsolutePath::as_path)
        .collect::<BTreeSet<_>>();
    let is_changed = |path: &Path| path.ancestors().any(|above| changed_paths.contains(above));
    let mut files = BTreeMap::new();
    changed
        .iter()
        .filter(|path| !path.as_path().parent().is_some_and(is_changed))
        .try_for_each(|path| read_path(folder, path, &mut files))
        .is_ok()
        && files.iter().eq(on_disk
            .0
            .iter()
            .filter(|&(path, _)| is_changed(folder.join(path.dereference()).as_path())))
}

/// `None` if the folder holds anything that the daemon cannot have written,
/// such as a link, or that the daemon cannot read. A missing folder has no
/// files. A file that is not UTF-8 is listed with its lossy text, which matches
/// no artifact, so a write replaces it.
fn read_artifact_folder(folder: &ArtifactFolder) -> Option<ArtifactFiles> {
    let mut files = BTreeMap::new();
    read_path(folder, folder.as_absolute_path(), &mut files)
        .inspect_err(|error| tracing::warn!(%error, "the artifact folder has unknown content"))
        .ok()?;
    ArtifactFiles(files).wrap_some()
}

/// Has no file if it is missing or if the daemon cannot have written it.
fn read_artifact(folder: &ArtifactFolder, path: ArtifactPath) -> ArtifactFiles {
    let mut files = BTreeMap::new();
    read_path(folder, folder.join(path).reference(), &mut files)
        .map_or_default(|()| ArtifactFiles(files))
}

/// Leaves an empty folder if only its content can be deleted, for example
/// because its parent is read-only. Does not follow links.
fn delete_folder(folder: &DeletableFolder) -> Result<(), PathError> {
    let path = folder.folder().as_path();
    match std::fs::remove_dir_all(path) {
        Err(source) if source.kind() != io::ErrorKind::NotFound && !is_empty_folder(path) => {
            PathError {
                path: path.to_owned(),
                source,
            }
            .wrap_err()
        }
        Ok(()) | Err(_) => ().wrap_ok(),
    }
}

/// Does not follow links.
fn is_empty_folder(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|metadata| metadata.is_dir())
        && std::fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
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
    folder: &ArtifactFolder,
    path: &AbsolutePath,
    files: &mut BTreeMap<ArtifactPath, String>,
) -> Result<(), ReadArtifactsError> {
    let read_error = |source| {
        ReadArtifactsError::Read(PathError {
            path: path.as_path().to_owned(),
            source,
        })
    };
    let not_an_artifact = || ReadArtifactsError::NotAnArtifact(path.as_path().to_owned());
    let metadata = match path.as_path().symlink_metadata() {
        Err(source) if source.kind() == io::ErrorKind::NotFound => return ().wrap_ok(),
        metadata => metadata.map_err(read_error)?,
    };
    if metadata.is_dir() {
        let count = files.len();
        std::fs::read_dir(path.as_path())
            .map_err(read_error)?
            .try_for_each(|entry| {
                let entry = entry.map_err(read_error)?;
                read_path(folder, path.entry(entry.reference()).reference(), files)
            })?;
        // A write or a delete leaves no empty folder.
        return if files.len() == count && path != folder.as_absolute_path() {
            not_an_artifact().wrap_err()
        } else {
            ().wrap_ok()
        };
    }
    if !metadata.is_file() {
        return not_an_artifact().wrap_err();
    }
    let artifact = artifact_path(folder, path.as_path()).ok_or_else(not_an_artifact)?;
    let bytes = std::fs::read(path.as_path()).map_err(read_error)?;
    files.insert(
        artifact,
        String::from_utf8_lossy(bytes.as_slice()).into_owned(),
    );
    ().wrap_ok()
}

fn artifact_path(folder: &ArtifactFolder, file: &Path) -> Option<ArtifactPath> {
    let names = file
        .strip_prefix(folder.as_path())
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
    #[error("{0}")]
    NotDeletable(DeletableFolderError),
    #[error("could not create {}: {}", .0.path.display(), .0.source)]
    CreateFolder(PathError),
    #[error("could not write {}: {}", .0.path.display(), .0.source)]
    Write(PathError),
    #[error("could not remove {}: {}", .0.path.display(), .0.source)]
    Remove(PathError),
    #[error("{}: {}", .0.as_path().display(), changed_after_each_write())]
    ChangedAfterEachWrite(AbsolutePath),
}

/// What happened to a generated file, without its path.
pub(crate) fn changed_after_each_write() -> String {
    format!(
        "another program changed this file after each of the last \
         {WRITES_WITH_REACTION} writes, so Isograph stopped writing the \
         generated files. Exclude this folder from that program. Isograph writes \
         again after the next change of a source file or of the config, or after \
         `{} compile`.",
        crate::executable_name()
    )
}

/// Every path that this function writes or removes is `folder` joined with the
/// segments of an `ArtifactPath`.
fn write_artifacts(
    folder: &DeletableFolder,
    on_disk: &ArtifactFiles,
    files: &ArtifactFiles,
) -> Result<(), WriteArtifactsError> {
    let folder = folder.folder();
    // A case-only rename can refer to the same file on disk. Deleting the
    // old path after writing the new one would remove the new artifact.
    on_disk
        .0
        .keys()
        .filter(|path| !files.0.contains_key(path))
        .try_for_each(|path| {
            let file = folder.join(path.dereference());
            if let Err(source) = std::fs::remove_file(file.as_path())
                && source.kind() != io::ErrorKind::NotFound
            {
                return WriteArtifactsError::Remove(PathError {
                    path: file.as_path().to_owned(),
                    source,
                })
                .wrap_err();
            }
            remove_empty_ancestors(folder, file.reference());
            ().wrap_ok()
        })?;
    files
        .0
        .iter()
        .filter(|(path, text)| on_disk.0.get(path) != text.dereference().wrap_some())
        .try_for_each(|(path, text)| {
            let file = folder.join(path.dereference());
            write_artifact(file.reference(), text)
                .inspect_err(|_| remove_empty_ancestors(folder, file.reference()))
        })
}

fn write_artifact(file: &AbsolutePath, text: &str) -> Result<(), WriteArtifactsError> {
    let parent = file.as_path().parent().expect("a file is in a folder");
    std::fs::create_dir_all(parent).map_err(|source| {
        WriteArtifactsError::CreateFolder(PathError {
            path: parent.to_owned(),
            source,
        })
    })?;
    crate::write_file::stage_file(file, text)
        .and_then(|temp| crate::write_file::replace_file(temp, file))
        .map_err(|source| {
            WriteArtifactsError::Write(PathError {
                path: file.as_path().to_owned(),
                source,
            })
        })
}

/// Removes each empty folder between `file` and `folder`, innermost first.
fn remove_empty_ancestors(folder: &ArtifactFolder, file: &AbsolutePath) {
    let folder = folder.as_path();
    file.as_path()
        .ancestors()
        .skip(1)
        .take_while(|ancestor| *ancestor != folder && ancestor.starts_with(folder))
        .for_each(|ancestor| {
            let _ = std::fs::remove_dir(ancestor);
        });
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    use common_lang_types::AbsolutePath;
    use isograph_compiler::{ArtifactFolder, ArtifactPath};
    use prelude::Postfix;

    use super::{ArtifactWriter, ComparedArtifacts, REACTION_TIME, WriteArtifactsError};
    use crate::deletable_folder::DeletableFolderError;
    use crate::discover::{absolute_path_for_test, artifact_folder_for_test};
    use crate::state::{ArtifactFiles, ProjectVersion};

    const VERSION: ProjectVersion = ProjectVersion(0);

    fn read_artifact_folder(folder: &ArtifactFolder) -> ArtifactFiles {
        super::read_artifact_folder(folder).expect("the folder holds only files")
    }

    /// The first write of a writer replaces the folder.
    fn assert_replaced(folder: &ArtifactFolder) {
        assert_eq!(super::read_artifact_folder(folder), None);
        let next = files([("iso.ts", "iso")]);
        ArtifactWriter::default()
            .write(folder.clone(), next.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder), next);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_a_new_link_leads_to_the_config_is_not_changed() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let project = dir.path().join("__isograph");
        write(project.reference(), "isograph.config.json", "{}");
        let folder = artifact_folder_for_test(project.reference(), "../gen");
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "old")]), VERSION)
            .expect("the test folder is writable");
        std::fs::remove_dir_all(dir.path().join("gen")).expect("the write created it");
        std::os::unix::fs::symlink(".", dir.path().join("gen")).expect("the test owns the folder");
        let error = writer
            .write(folder, files([("iso.ts", "new")]), VERSION)
            .expect_err("the folder holds the config");
        assert!(matches!(
            error,
            WriteArtifactsError::NotDeletable(DeletableFolderError::HoldsConfig(_))
        ));
        let left = std::fs::read_dir(project)
            .expect("the folder is left")
            .map(|entry| entry.expect("the entry is readable").file_name())
            .collect::<Vec<_>>();
        assert_eq!(left, ["isograph.config.json"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_deleted_file_in_the_place_of_the_output_directory_differs() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let obstacle = dir.path().join("src");
        std::fs::write(obstacle.reference(), "").expect("a test can write a file");
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect_err("a file is in the place of the output directory");
        std::fs::remove_file(obstacle).expect("the test created it");
        assert!(matches!(
            writer.compare(folder.reference(), paths(folder.as_path(), "").reference()),
            ComparedArtifacts::Differ
        ));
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
        artifact_folder_for_test(root, "src")
    }

    fn write_built_ins(
        writer: &mut ArtifactWriter,
        folder: &ArtifactFolder,
    ) -> Result<(), WriteArtifactsError> {
        let built_ins = files([("built_ins.iso", "built-ins")]);
        writer.write_beside_others(folder.clone(), built_ins, VERSION)
    }

    #[test]
    fn a_file_written_beside_others_leaves_them_as_they_are() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(folder.as_path(), "iso.ts", "iso");
        let mut writer = ArtifactWriter::default();
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        let both = files([("built_ins.iso", "built-ins"), ("iso.ts", "iso")]);
        assert_eq!(read_artifact_folder(folder.reference()), both);
        assert!(matches!(
            writer.compare_whole_folder(folder.reference()),
            ComparedArtifacts::AsWritten
        ));
    }

    #[test]
    fn a_new_text_written_beside_others_does_not_differ() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("built_ins.iso", "old")]), VERSION)
            .expect("the test folder is writable");
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        assert!(matches!(
            writer.compare_whole_folder(folder.reference()),
            ComparedArtifacts::AsWritten
        ));
    }

    #[test]
    fn a_changed_folder_gets_the_file_again_and_the_next_whole_write_deletes_the_rest() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        write(folder.as_path(), "built_ins.iso", "edited");
        write(folder.as_path(), "unknown/file.ts", "unknown");
        writer.compare_whole_folder(folder.reference());
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        assert_eq!(
            read_artifact_folder(folder.reference()),
            files([
                ("built_ins.iso", "built-ins"),
                ("unknown/file.ts", "unknown")
            ])
        );
        let next = files([("built_ins.iso", "built-ins"), ("iso.ts", "iso")]);
        writer
            .write(folder.clone(), next.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), next);
    }

    #[test]
    fn a_change_that_nobody_reported_is_corrected() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        let changes: [fn(&Path); 2] = [
            |folder| write(folder, "built_ins.iso", "edited"),
            |folder| std::fs::remove_dir_all(folder).expect("the write created it"),
        ];
        for change in changes {
            change(folder.as_path());
            write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
            assert_eq!(
                read_artifact_folder(folder.reference()),
                files([("built_ins.iso", "built-ins")])
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn no_file_is_written_beside_others_through_a_link() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let target = tempfile::tempdir().expect("a test can create a temp directory");
        std::fs::create_dir(dir.path().join("src")).expect("the test owns the folder");
        std::os::unix::fs::symlink(target.path(), folder.as_path())
            .expect("the test owns the folder");
        write_built_ins(&mut ArtifactWriter::default(), folder.reference())
            .expect("nothing is written");
        assert!(super::is_empty_folder(target.path()));
    }

    #[test]
    fn a_file_that_is_as_written_is_not_written_again() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        let before = modified(folder.reference(), "built_ins.iso");
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        write(folder.as_path(), "unknown.ts", "");
        writer.compare_whole_folder(folder.reference());
        write_built_ins(&mut writer, folder.reference()).expect("the test folder is writable");
        assert_eq!(modified(folder.reference(), "built_ins.iso"), before);
    }

    /// The daemon also compiles after its own write to a changed folder.
    #[test]
    fn the_same_change_after_three_writes_beside_others_stops_the_next_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        let write_both = |writer: &mut ArtifactWriter| {
            let both = files([
                ("built_ins.iso", "built-ins"),
                ("built_ins.ts", "built-ins"),
            ]);
            writer.write_beside_others(folder.clone(), both, VERSION)
        };
        for _ in 0..3 {
            for _ in 0..2 {
                write_both(&mut writer).expect("the test folder is writable");
                writer.compare_whole_folder(folder.reference());
            }
            write(folder.as_path(), "built_ins.iso", "formatted");
            write(folder.as_path(), "built_ins.ts", "formatted");
            writer.compare_whole_folder(folder.reference());
        }
        assert!(matches!(
            write_both(&mut writer),
            Err(WriteArtifactsError::ChangedAfterEachWrite(_))
        ));
        assert_eq!(
            read_artifact_folder(folder.reference()),
            files([
                ("built_ins.iso", "formatted"),
                ("built_ins.ts", "formatted")
            ])
        );
    }

    fn modified(folder: &ArtifactFolder, file: &str) -> SystemTime {
        std::fs::metadata(folder.as_path().join(file))
            .and_then(|metadata| metadata.modified())
            .expect("the file exists")
    }

    /// Gives the file a modification time that no write gives it, and returns
    /// that time. Two writes within a few milliseconds can give a file the
    /// same time.
    fn backdated(folder: &ArtifactFolder, file: &str) -> SystemTime {
        std::fs::File::options()
            .write(true)
            .open(folder.as_path().join(file))
            .and_then(|file| file.set_modified(SystemTime::UNIX_EPOCH))
            .expect("the file exists");
        SystemTime::UNIX_EPOCH
    }

    fn paths(folder: &Path, path: &str) -> BTreeSet<AbsolutePath> {
        BTreeSet::from([absolute_path_for_test(folder.join(path).as_path())])
    }

    /// Writes two files, lets `change` change the folder and return the paths
    /// that the watcher reports, and expects that both files are written again.
    fn assert_rewritten(change: impl FnOnce(&Path) -> BTreeSet<AbsolutePath>) {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let written = files([("Root/a.ts", "a"), ("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone(), VERSION)
            .expect("the test folder is writable");
        let before = backdated(folder.reference(), "iso.ts");
        let changed = change(folder.as_path());
        assert!(matches!(
            writer.compare(folder.reference(), changed.reference()),
            ComparedArtifacts::Differ
        ));
        writer
            .write(folder.clone(), written.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), written);
        assert_ne!(modified(folder.reference(), "iso.ts"), before);
    }

    #[test]
    fn an_edited_file_makes_the_writer_write_every_file() {
        assert_rewritten(|folder| {
            write(folder, "Root/a.ts", "edited");
            paths(folder, "Root/a.ts")
        });
    }

    #[test]
    fn a_deleted_file_makes_the_writer_write_every_file() {
        assert_rewritten(|folder| {
            std::fs::remove_file(folder.join("Root/a.ts")).expect("the write created it");
            paths(folder, "Root/a.ts")
        });
    }

    #[test]
    fn an_unknown_file_makes_the_writer_write_every_file() {
        assert_rewritten(|folder| {
            write(folder, "Root/unknown.ts", "unknown");
            paths(folder, "Root/unknown.ts")
        });
    }

    #[cfg(unix)]
    #[test]
    fn a_link_makes_the_writer_write_every_file() {
        let outside = tempfile::tempdir().expect("a test can create a temp directory");
        assert_rewritten(|folder| {
            std::os::unix::fs::symlink(outside.path(), folder.join("link"))
                .expect("the test owns the folder");
            paths(folder, "link")
        });
    }

    #[test]
    fn a_comparison_of_the_whole_folder_finds_an_edited_file() {
        assert_rewritten(|folder| {
            write(folder, "Root/a.ts", "edited");
            paths(folder, "")
        });
    }

    /// The watcher reports what the writer wrote.
    #[test]
    fn the_changes_of_the_writer_do_not_differ() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("Root/fields/a.ts", "a")]), VERSION)
            .expect("the test folder is writable");
        let changed = ["Root", "Root/fields", "Root/fields/a.ts", ".tmpDeleted"]
            .map(|path| absolute_path_for_test(folder.as_path().join(path).as_path()));
        assert!(matches!(
            writer.compare(folder.reference(), changed.to::<BTreeSet<_>>().reference()),
            ComparedArtifacts::AsWritten
        ));
    }

    /// After an edit of `output_directory`, changes in the old folder can be
    /// reported before the first write to the new one.
    #[test]
    fn a_change_in_another_folder_leaves_a_correct_folder_untouched() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let one = artifact_folder_for_test(dir.path(), "one");
        let two = artifact_folder_for_test(dir.path(), "two");
        let written = files([("iso.ts", "iso")]);
        write(two.as_path(), "iso.ts", "iso");
        let before = modified(two.reference(), "iso.ts");
        let mut writer = ArtifactWriter::default();
        writer
            .write(one.clone(), written.clone(), VERSION)
            .expect("the test folder is writable");
        for folder in [one, two.clone()] {
            let changed = paths(folder.as_path(), "iso.ts");
            writer.compare(folder.reference(), changed.reference());
        }
        writer
            .write(two.clone(), written, VERSION)
            .expect("the test folder is writable");
        assert_eq!(modified(two.reference(), "iso.ts"), before);
    }

    /// Changes in the old folder can also be reported after that write.
    #[test]
    fn a_change_in_another_folder_does_not_hide_a_change_in_this_one() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let one = artifact_folder_for_test(dir.path(), "one");
        let two = artifact_folder_for_test(dir.path(), "two");
        let mut writer = ArtifactWriter::default();
        writer
            .write(two.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the test folder is writable");
        writer.compare(one.reference(), paths(one.as_path(), "").reference());
        write(two.as_path(), "iso.ts", "edited");
        assert!(matches!(
            writer.compare(two.reference(), paths(two.as_path(), "iso.ts").reference()),
            ComparedArtifacts::Differ
        ));
    }

    fn write_iso(
        writer: &mut ArtifactWriter,
        folder: &ArtifactFolder,
    ) -> Result<(), WriteArtifactsError> {
        writer.write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
    }

    /// Calls `change` after each of three writes, with the number of the write.
    /// Returns the result of the fourth write.
    fn write_after_changes(
        writer: &mut ArtifactWriter,
        folder: &ArtifactFolder,
        change: impl Fn(&mut ArtifactWriter, &ArtifactFolder, usize),
    ) -> Result<(), WriteArtifactsError> {
        for number in 1..=3 {
            write_iso(writer, folder).expect("the test folder is writable");
            change(writer, folder, number);
            writer.compare_whole_folder(folder);
        }
        write_iso(writer, folder)
    }

    #[test]
    fn the_same_change_after_three_writes_stops_the_next_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        let result = write_after_changes(&mut writer, folder.reference(), |_, folder, _| {
            write(folder.as_path(), "iso.ts", "formatted");
        });
        assert!(matches!(
            result,
            Err(WriteArtifactsError::ChangedAfterEachWrite(path))
                if path.as_path() == folder.as_path().join("iso.ts")
        ));
        assert_eq!(
            read_artifact_folder(folder.reference()),
            files([("iso.ts", "formatted")])
        );
        write_iso(&mut writer, folder.reference()).expect("the count starts again");
    }

    fn assert_not_stopped(change: impl Fn(&mut ArtifactWriter, &ArtifactFolder, usize)) {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write_after_changes(&mut ArtifactWriter::default(), folder.reference(), change)
            .expect("the writes did not have the same reaction");
    }

    #[test]
    fn deletions_do_not_stop_the_writer() {
        assert_not_stopped(|_, folder, _| {
            std::fs::remove_file(folder.as_path().join("iso.ts")).expect("the write created it");
        });
    }

    #[test]
    fn different_texts_do_not_stop_the_writer() {
        assert_not_stopped(|_, folder, number| {
            write(
                folder.as_path(),
                "iso.ts",
                format!("edit {number}").as_str(),
            );
        });
    }

    #[test]
    fn changes_long_after_the_writes_do_not_stop_the_writer() {
        assert_not_stopped(|writer, folder, _| {
            write(folder.as_path(), "iso.ts", "formatted");
            age_last_write(writer);
        });
    }

    fn age_last_write(writer: &mut ArtifactWriter) {
        let last_write = writer.last_write.as_mut().expect("the test wrote");
        last_write.ended -= REACTION_TIME + Duration::from_secs(1);
    }

    #[test]
    fn a_reaction_that_starts_at_once_and_goes_on_for_long_stops_the_writer() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let result = write_after_changes(
            &mut ArtifactWriter::default(),
            folder.reference(),
            |writer, folder, _| {
                write(folder.as_path(), "iso.ts", "formatted");
                writer.compare_whole_folder(folder);
                age_last_write(writer);
            },
        );
        assert!(matches!(
            result,
            Err(WriteArtifactsError::ChangedAfterEachWrite(_))
        ));
    }

    #[test]
    fn a_write_without_a_reaction_starts_the_count_again() {
        assert_not_stopped(|writer, folder, number| {
            if number == 2 {
                write_iso(writer, folder).expect("the test folder is writable");
            }
            write(folder.as_path(), "iso.ts", "formatted");
        });
    }

    #[test]
    fn a_write_of_another_version_is_not_refused() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        for _ in 1..=3 {
            write_iso(&mut writer, folder.reference()).expect("the test folder is writable");
            write(folder.as_path(), "iso.ts", "formatted");
            writer.compare_whole_folder(folder.reference());
        }
        let next = files([("iso.ts", "next")]);
        writer
            .write(folder.clone(), next.clone(), ProjectVersion(1))
            .expect("the version is new");
        assert_eq!(read_artifact_folder(folder.reference()), next);
    }

    #[test]
    fn the_text_of_an_earlier_version_is_not_a_change_by_another_program() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "old")]), VERSION)
            .expect("the test folder is writable");
        write(folder.as_path(), "unknown.ts", "unknown");
        for _ in 1..=3 {
            writer.compare_whole_folder(folder.reference());
            writer
                .write(
                    folder.clone(),
                    files([("iso.ts", "new")]),
                    ProjectVersion(1),
                )
                .expect("another program changed the files only twice");
            write(folder.as_path(), "iso.ts", "old");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_deleted_is_corrected_by_the_next_write() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let locked = folder.as_path().join("locked");
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        std::fs::create_dir_all(locked.join("empty")).expect("the test owns the folder");
        set_permissions(locked.reference(), Permissions::from_mode(0o555))
            .expect("the test owns the folder");
        writer
            .write(folder.clone(), written.clone(), VERSION)
            .expect_err("a folder in the folder is read-only");
        set_permissions(locked.reference(), Permissions::from_mode(0o755))
            .expect("the test owns the folder");
        writer
            .write(folder.clone(), written.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), written);
    }

    #[cfg(unix)]
    #[test]
    fn a_changed_folder_in_a_read_only_parent_is_written_again() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let parent = dir.path().join("src");
        let written = files([("iso.ts", "iso")]);
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), written.clone(), VERSION)
            .expect("the test folder is writable");
        write(folder.as_path(), "unknown.ts", "unknown");
        set_permissions(parent.reference(), Permissions::from_mode(0o555))
            .expect("the test owns the folder");
        writer.compare(
            folder.reference(),
            paths(folder.as_path(), "unknown.ts").reference(),
        );
        let result = writer.write(folder.clone(), written.clone(), VERSION);
        set_permissions(parent.reference(), Permissions::from_mode(0o755))
            .expect("the test owns the folder");
        result.expect("the folder itself is writable");
        assert_eq!(read_artifact_folder(folder.reference()), written);
    }

    #[test]
    fn a_new_writer_leaves_identical_files_untouched() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(folder.as_path(), "iso.ts", "iso");
        let before = modified(folder.reference(), "iso.ts");
        ArtifactWriter::default()
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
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
        write(folder.as_path(), "iso.ts", "old");
        set_permissions(
            folder.as_path().join("iso.ts"),
            Permissions::from_mode(0o444),
        )
        .expect("the test owns the folder");
        let next = files([("iso.ts", "new")]);
        ArtifactWriter::default()
            .write(folder.clone(), next.clone(), VERSION)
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
                VERSION,
            )
            .expect_err("the file name is too long");
        assert!(!folder.as_path().exists());
    }

    /// Otherwise, the reports of a failed write would cause the next one.
    #[test]
    fn the_changes_of_a_failed_write_do_not_differ() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(
                folder.clone(),
                files([("a.ts", ""), ("b".repeat(300).as_str(), "")]),
                VERSION,
            )
            .expect_err("the file name is too long");
        let changed =
            ["", "a.ts"].map(|path| absolute_path_for_test(folder.as_path().join(path).as_path()));
        assert!(matches!(
            writer.compare(folder.reference(), changed.to::<BTreeSet<_>>().reference()),
            ComparedArtifacts::AsWritten
        ));
    }

    #[test]
    fn the_write_after_a_failed_one_deletes_unknown_files() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(
                folder.clone(),
                files([("a".repeat(300).as_str(), "")]),
                VERSION,
            )
            .expect_err("the file name is too long");
        write(folder.as_path(), "iso.ts", "iso");
        let before = backdated(folder.reference(), "iso.ts");
        write(folder.as_path(), "unknown.ts", "unknown");
        let next = files([("iso.ts", "iso")]);
        writer.compare(
            folder.reference(),
            paths(folder.as_path(), "unknown.ts").reference(),
        );
        writer
            .write(folder.clone(), next.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), next);
        assert_ne!(modified(folder.reference(), "iso.ts"), before);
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
            .write(folder.clone(), next.clone(), VERSION)
            .expect("the test folder is writable");
        assert_eq!(read_artifact_folder(folder.reference()), next);
        assert!(!folder.as_path().join("Old").exists());
        assert!(dir.path().join("src/beside.ts").exists());
    }

    #[test]
    fn an_unchanged_file_is_not_rewritten() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the test folder is writable");
        let before = modified(folder.reference(), "iso.ts");
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the test folder is writable");
        assert_eq!(modified(folder.reference(), "iso.ts"), before);
    }

    #[test]
    fn a_new_folder_gets_every_file() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let one = artifact_folder_for_test(dir.path(), "one");
        let two = artifact_folder_for_test(dir.path(), "two");
        let mut writer = ArtifactWriter::default();
        for folder in [one, two.clone()] {
            writer
                .write(folder, files([("iso.ts", "iso")]), VERSION)
                .expect("the test folder is writable");
        }
        assert!(two.as_path().join("iso.ts").exists());
    }

    #[test]
    fn a_failed_write_is_repaired_by_the_next_write() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the test folder is writable");
        writer
            .write(
                folder.clone(),
                files([("a".repeat(300).as_str(), "")]),
                VERSION,
            )
            .expect_err("the file name is too long");
        assert!(!folder.as_path().join("iso.ts").exists());
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the test folder is writable");
        assert!(folder.as_path().join("iso.ts").exists());
    }

    #[test]
    fn a_missing_file_does_not_prevent_writing_its_replacement() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let mut writer = ArtifactWriter::default();
        writer
            .write(
                folder.clone(),
                files([("Gone/A/loadable.ts", "a")]),
                VERSION,
            )
            .expect("the test folder is writable");
        std::fs::remove_dir_all(folder.as_path()).expect("the first write created the folder");
        writer
            .write(folder.clone(), files([("iso.ts", "iso")]), VERSION)
            .expect("the artifact to remove is already gone");
        assert!(folder.as_path().join("iso.ts").exists());
    }

    #[test]
    fn a_failed_write_leaves_no_empty_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        let too_long = format!("Query/{}/x.ts", "a".repeat(300));
        ArtifactWriter::default()
            .write(folder.clone(), files([(too_long.as_str(), "")]), VERSION)
            .expect_err("the folder name is too long");
        assert!(!folder.as_path().join("Query").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_makes_the_writer_replace_the_folder_and_not_the_target() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        write(dir.path(), "src/important/notes.ts", "notes");
        std::os::unix::fs::symlink("../important", folder.as_path().join("link"))
            .expect("the test owns the folder");
        assert_replaced(&folder);
        assert!(dir.path().join("src/important/notes.ts").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_a_link_is_replaced_and_not_the_target() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/important/notes.ts", "notes");
        std::os::unix::fs::symlink("important", folder.as_path())
            .expect("the test owns the folder");
        assert_replaced(&folder);
        assert!(!folder.as_path().is_symlink());
        assert!(dir.path().join("src/important/notes.ts").exists());
    }

    #[test]
    fn an_empty_folder_makes_the_writer_replace_the_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/tsconfig.json", "{}");
        std::fs::create_dir(folder.as_path().join("iso.ts")).expect("the test owns the folder");
        assert_replaced(&folder);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_file_makes_the_writer_replace_the_folder() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let folder = folder_in(dir.path());
        write(dir.path(), "src/__isograph/iso.ts", "iso");
        set_permissions(
            folder.as_path().join("iso.ts"),
            Permissions::from_mode(0o000),
        )
        .expect("the test owns the folder");
        assert_replaced(&folder);
    }
}
