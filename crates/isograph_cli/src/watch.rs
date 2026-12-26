use std::collections::{BTreeMap, BTreeSet};
use std::fs::{DirEntry, ReadDir};
use std::path::{Path, PathBuf};
use std::time::Duration;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, Diagnostic, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::{
    ArtifactFolder, CompilationProfile, ConfigText, DirectoryWalk, IncludeFile, PluginOf,
    ProjectGlobs,
};
use notify::event::{EventAttributes, MetadataKind, ModifyKind};
use notify::{Event, EventHandler, EventKind, RecommendedWatcher, RecursiveMode, WatcherKind};
use notify_debouncer_full::{
    Config, DebounceEventResult, DebouncedEvent, Debouncer, NoCache, new_debouncer_opt,
};
use prelude::Postfix;
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, error, info, warn};

use crate::deletable_folder::{FolderId, folder_id};
use crate::discover::{ConfigPath, ProjectFiles};
use crate::event::{ArtifactsChangedEvent, ConfigChangedEvent, DiskScanEvent, ProjectRequest};

const DEBOUNCE: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct WatchRoot {
    pub path: PathBuf,
    pub source: notify::Error,
}

#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("could not watch {}: {}", .0.path.display(), .0.source)]
    Watch(WatchRoot),
    #[error("could not start the notify watcher: {0}")]
    Notify(notify::Error),
}

#[derive(Debug)]
pub enum SourceFileEvent {
    ReadFile,
    Rescan,
}

/// Work for the task that reads the disk.
#[derive(Debug)]
pub(crate) enum DiskRequest {
    PathsChanged(Vec<DebouncedEvent>),
    ReadProject(ProjectRequest),
}

/// Reports the old and the new path of a move without the tracker that connects
/// them. The debouncer uses the tracker to merge the creation of a path with a
/// move that follows within `DEBOUNCE`, and then never reports the old path. A
/// scan of the folder can already have read the old path.
struct UntrackedMoves(RecommendedWatcher);

impl notify::Watcher for UntrackedMoves {
    fn new<F: EventHandler>(mut event_handler: F, config: notify::Config) -> notify::Result<Self> {
        let without_tracker = move |event: notify::Result<Event>| {
            event_handler.handle_event(event.map(|event| match event.kind {
                EventKind::Modify(ModifyKind::Name(_)) => Event {
                    attrs: EventAttributes::default(),
                    ..event
                },
                _ => event,
            }));
        };
        RecommendedWatcher::new(without_tracker, config).map(Self)
    }

    fn watch(&mut self, path: &Path, recursive_mode: RecursiveMode) -> notify::Result<()> {
        self.0.watch(path, recursive_mode)
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.0.unwatch(path)
    }

    fn kind() -> WatcherKind {
        RecommendedWatcher::kind()
    }
}

pub struct Watcher {
    debouncer: Debouncer<UntrackedMoves, NoCache>,
    config_directory: CurrentWorkingDirectory,
    outside: Option<OutsideFolder>,
}

/// The folder that is watched in addition to the config directory.
#[derive(PartialEq)]
struct OutsideFolder {
    path: PathBuf,
    mode: RecursiveMode,
    /// `None` if the folder cannot be read.
    id: Option<FolderId>,
}

impl OutsideFolder {
    /// The output directory, or the closest folder above it if it does not
    /// exist. `None` if the watch of the config directory covers that folder.
    fn find(config_directory: CurrentWorkingDirectory, output_directory: &Path) -> Option<Self> {
        let closest = closest_folder(output_directory)?;
        if AbsolutePath::canonicalize(closest)
            .is_ok_and(|path| path.as_path().starts_with(config_directory.as_path()))
        {
            return None;
        }
        OutsideFolder {
            path: closest.to_owned(),
            mode: if closest == output_directory {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            },
            id: folder_id(closest).ok(),
        }
        .wrap_some()
    }
}

impl Watcher {
    /// Watches the output directory if it is outside the config directory.
    /// Returns the whole artifact folder if a new watch starts, because a
    /// change before that has no event.
    ///
    /// The system does not report that a link has another target, and Linux
    /// does not report that a folder above a watched one is moved.
    pub(crate) fn watch_output_directory(
        &mut self,
        globs: &ProjectGlobs,
        events: &[DebouncedEvent],
    ) -> Option<ArtifactsChangedEvent> {
        let folder = globs.absolute_artifact_folder(self.config_directory);
        let output_directory = folder
            .as_path()
            .parent()
            .expect("the artifact folder is `__isograph` in the output directory");
        let find = || OutsideFolder::find(self.config_directory, output_directory);
        let mut outside = find();
        if outside == self.outside && !is_replaced(events, output_directory) {
            return None;
        }
        if let Some(previous) = self.outside.take() {
            // On Linux and Windows, the watch of a deleted folder has ended.
            let _ = self.debouncer.unwatch(previous.path);
        }
        while let Some(wanted) = outside {
            let watched = self.debouncer.watch(wanted.path.as_path(), wanted.mode);
            // A folder that was created before the watch started has no event.
            outside = find();
            if outside.as_ref() == wanted.reference().wrap_some() {
                match watched {
                    Ok(()) => self.outside = outside,
                    Err(error) => error!(
                        %error,
                        path = %wanted.path.display(),
                        "could not watch the output directory"
                    ),
                }
                break;
            }
            let _ = self.debouncer.unwatch(wanted.path);
        }
        whole_artifact_folder(folder).wrap_some()
    }
}

fn whole_artifact_folder(folder: ArtifactFolder) -> ArtifactsChangedEvent {
    ArtifactsChangedEvent {
        paths: BTreeSet::from([folder.as_absolute_path().clone()]),
        folder,
    }
}

fn closest_folder(path: &Path) -> Option<&Path> {
    path.ancestors().find(|folder| folder.is_dir())
}

pub(crate) fn start(
    disk_tx: UnboundedSender<DiskRequest>,
    config_directory: CurrentWorkingDirectory,
) -> Result<Watcher, WatchError> {
    // On macOS, a cache of file IDs loses the old path of a folder that is
    // moved shortly after its creation.
    let mut debouncer = new_debouncer_opt::<_, UntrackedMoves, _>(
        Config::default().with_timeout(DEBOUNCE),
        move |result: DebounceEventResult| match result {
            Ok(events) => {
                let _ = disk_tx.send(DiskRequest::PathsChanged(events));
            }
            Err(errors) => errors.iter().for_each(|error| warn!(%error, "notify")),
        },
        NoCache,
    )
    .map_err(WatchError::Notify)?;
    debouncer
        .watch(config_directory.as_path(), RecursiveMode::Recursive)
        .map_err(|source| {
            WatchError::Watch(WatchRoot {
                path: config_directory.as_path().to_owned(),
                source,
            })
        })?;
    Watcher {
        debouncer,
        config_directory,
        outside: None,
    }
    .wrap_ok()
}

/// Loading the config can cause access events, which are not edits.
pub(crate) fn config_edit(events: &[DebouncedEvent], config_path: &ConfigPath) -> bool {
    events.iter().any(|event| {
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event
                    .paths
                    .iter()
                    .any(|path| path == config_path.path().as_path()))
    })
}

/// Whether `folder` or a folder above it was created, deleted or moved. A new
/// folder can have the same `FolderId` as a deleted one.
fn is_replaced(events: &[DebouncedEvent], folder: &Path) -> bool {
    events.iter().any(|event| {
        event.need_rescan()
            || (matches!(
                event.kind,
                EventKind::Any
                    | EventKind::Create(_)
                    | EventKind::Remove(_)
                    | EventKind::Modify(ModifyKind::Name(_))
            ) && event.paths.iter().any(|path| folder.starts_with(path)))
    })
}

/// Reads the config and every file of the project. `last_valid` is the last
/// config without an error, whose files are read if the new one has an error.
pub(crate) fn read_project<TProfile: CompilationProfile>(
    config_path: &ConfigPath,
    last_valid: Option<ConfigText>,
    plugins: &[PluginOf<TProfile>],
    on_unreadable: impl FnMut(UnreadableFileError),
) -> (ConfigChangedEvent, ProjectFiles) {
    let config = crate::discover::read_config(config_path);
    let directory = config_path.directory();
    let files = ProjectFiles::new(config.reference(), last_valid, directory, plugins);
    let mut scan = files
        .globs
        .as_ref()
        .map_or_default(|globs| scan_project::<TProfile>(config_path, globs, on_unreadable));
    files
        .plugin_files
        .iter()
        .flatten()
        .copied()
        .for_each(|file| read_plugin_file(&mut scan, directory, file));
    let change = ConfigChangedEvent {
        config,
        last_valid: files.last_valid.clone(),
        scan,
    };
    (change, files)
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadProjectError {
    #[error("{0}")]
    Read(#[from] UnreadableFileError),
    #[error("could not finish reading the project: {0}")]
    Join(#[from] tokio::task::JoinError),
}

/// Fails when a folder that can hold source files cannot be listed, or when the
/// path of a source file is not UTF-8. An invalid config is not a failure.
pub(crate) fn try_read_project<TProfile: CompilationProfile>(
    config_path: &ConfigPath,
    last_valid: Option<ConfigText>,
    plugins: &[PluginOf<TProfile>],
) -> Result<(ConfigChangedEvent, ProjectFiles), ReadProjectError> {
    let mut first_error = None;
    let project = read_project::<TProfile>(config_path, last_valid, plugins, |error| {
        first_error.get_or_insert(error);
    });
    match first_error {
        Some(error) => ReadProjectError::Read(error).wrap_err(),
        None => project.wrap_ok(),
    }
}

/// Reads every source file of the project.
fn scan_project<TProfile: CompilationProfile>(
    config_path: &ConfigPath,
    globs: &ProjectGlobs,
    on_unreadable: impl FnMut(UnreadableFileError),
) -> DiskScanEvent {
    let scan = scan::<TProfile>(config_path, globs, whole_project(), on_unreadable);
    info!(n = scan.files.len(), "scan finished");
    scan
}

fn whole_project() -> BTreeMap<RelativePathToSourceFile, SourceFileEvent> {
    BTreeMap::from([(
        RelativePathToSourceFile::config_directory(),
        SourceFileEvent::Rescan,
    )])
}

/// Reads the source files and the files of plugins that `events` can have
/// changed.
pub(crate) fn scan_changes<TProfile: CompilationProfile>(
    events: &[DebouncedEvent],
    files: &ProjectFiles,
    config_path: &ConfigPath,
) -> DiskScanEvent {
    let directory = config_path.directory();
    let mut result = files
        .globs
        .as_ref()
        .ok()
        .and_then(|globs| {
            let changes = categorize_and_filter_events(events, globs, config_path)?;
            scan::<TProfile>(config_path, globs, changes, warn_unreadable).wrap_some()
        })
        .unwrap_or_default();
    files
        .plugin_files
        .iter()
        .flatten()
        .copied()
        .filter(|file| {
            let path = directory.join(*file);
            is_changed(events, path.as_path())
                // An edit of the file that a link leads to has the path of that
                // file. A path that leads to no file is read each time.
                || AbsolutePath::canonicalize(path.as_path())
                    .map_or(true, |target| is_changed(events, target.as_path()))
        })
        .for_each(|file| read_plugin_file(&mut result, directory, file));
    result
}

/// Whether an event is about `file` or a folder above it. Reading a file causes
/// access events.
fn is_changed(events: &[DebouncedEvent], file: &Path) -> bool {
    events.iter().any(|event| {
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event.paths.iter().any(|path| file.starts_with(path)))
    })
}

/// A link is read under its own path, because the config names that path.
fn read_plugin_file(
    scan: &mut DiskScanEvent,
    config_directory: CurrentWorkingDirectory,
    file: RelativePathToSourceFile,
) {
    let path = config_directory.join(file);
    match std::fs::read_to_string(path.as_path()) {
        Ok(text) => scan.files.push((file, text.wrap_ok())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            scan.complete_subtrees.insert(file);
        }
        Err(error) => {
            let error = UnreadableFileError { path, error };
            scan.files.push((file, error.diagnostic().wrap_err()));
        }
    }
}

/// Reads what changed at the paths of `changes`.
fn scan<TProfile: CompilationProfile>(
    config_path: &ConfigPath,
    globs: &ProjectGlobs,
    changes: BTreeMap<RelativePathToSourceFile, SourceFileEvent>,
    mut on_unreadable: impl FnMut(UnreadableFileError),
) -> DiskScanEvent {
    let mut scan = DiskScanEvent::default();
    for (path, action) in changes {
        // Path ordering puts each directory before its children.
        if path
            .ancestors()
            .skip(1)
            .any(|parent| scan.complete_subtrees.contains(parent.reference()))
        {
            continue;
        }
        rescan::<TProfile>(
            &mut scan,
            config_path,
            globs,
            path,
            action,
            &mut on_unreadable,
        );
    }
    scan
}

fn categorize_and_filter_events(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &ConfigPath,
) -> Option<BTreeMap<RelativePathToSourceFile, SourceFileEvent>> {
    let directory = config_path.directory();
    if events.iter().any(|event| event.need_rescan()) {
        return whole_project().wrap_some();
    }
    let mut changes = BTreeMap::new();
    for event in events {
        for path in &event.paths {
            let Ok(path) = AbsolutePath::try_from(path.clone()) else {
                continue;
            };
            if path == *config_path.path()
                || !path.as_path().starts_with(directory.as_path())
                || globs.is_in_artifact_folder(path.reference(), directory)
            {
                continue;
            }
            let Ok(relative) =
                relative_path_from_absolute_and_working_directory(directory, path.reference())
            else {
                continue;
            };
            match event.kind {
                EventKind::Access(_)
                | EventKind::Other
                | EventKind::Modify(
                    ModifyKind::Metadata(
                        MetadataKind::AccessTime
                        | MetadataKind::WriteTime
                        | MetadataKind::Extended
                        | MetadataKind::Other,
                    )
                    | ModifyKind::Other,
                ) => continue,
                // A replacement can change a directory into a file even
                // when the new file does not match a source glob.
                EventKind::Any
                | EventKind::Create(_)
                | EventKind::Remove(_)
                | EventKind::Modify(ModifyKind::Name(_) | ModifyKind::Any) => {
                    changes.insert(relative, SourceFileEvent::Rescan);
                }
                // `Any` is what macOS and Linux report for new permissions,
                // which can make a file readable.
                EventKind::Modify(
                    ModifyKind::Data(_)
                    | ModifyKind::Metadata(
                        MetadataKind::Any | MetadataKind::Permissions | MetadataKind::Ownership,
                    ),
                ) => {
                    if !globs.matches_source_files(path.reference(), directory) {
                        continue;
                    }
                    changes.entry(relative).or_insert(SourceFileEvent::ReadFile);
                }
            }
        }
    }
    if changes.is_empty() {
        None
    } else {
        changes.wrap_some()
    }
}

/// Returns `None` if nothing changed in the artifact folder.
pub(crate) fn changed_artifacts(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &ConfigPath,
) -> Option<ArtifactsChangedEvent> {
    let folder = globs.absolute_artifact_folder(config_path.directory());
    let in_folder = |path: &Path| {
        // A folder that is moved is the only path in its event.
        if folder.as_path().starts_with(path) {
            folder.as_absolute_path().clone().wrap_some()
        } else if path.starts_with(folder.as_path()) {
            AbsolutePath::try_from(path.to_owned())
                .expect("a path in the artifact folder is absolute")
                .wrap_some()
        } else {
            None
        }
    };
    let paths = events
        .iter()
        .flat_map(|event| event.paths.iter().map(move |path| (event.kind, path)))
        .filter_map(|(kind, path)| {
            let changed = in_folder(path)?;
            match kind {
                EventKind::Access(_) | EventKind::Other => None,
                EventKind::Modify(ModifyKind::Name(_)) => changed.wrap_some(),
                // Windows also reports the folder of each changed file.
                EventKind::Modify(_) if path.is_dir() => None,
                EventKind::Any
                | EventKind::Create(_)
                | EventKind::Remove(_)
                | EventKind::Modify(_) => changed.wrap_some(),
            }
        })
        .collect::<BTreeSet<_>>();
    if paths.is_empty() {
        None
    } else {
        ArtifactsChangedEvent { folder, paths }.wrap_some()
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Symlinks {
    Follow,
    Skip,
}

/// Visits the source paths in `folder`, which is the config directory or a
/// folder in it.
pub(crate) fn visit_source_paths(
    config_path: &ConfigPath,
    folder: &AbsolutePath,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    mut visit: impl FnMut(Result<AbsolutePath, ReadFileError>),
) {
    let config_directory = config_path.directory();
    visit_files(folder, config_directory, globs, symlinks, &mut |result| {
        let path = match result {
            Ok(path) => path,
            Err(error) => return visit(error.wrap_err()),
        };
        if path != *config_path.path()
            && !globs.is_in_artifact_folder(path.reference(), config_directory)
            && globs.matches_source_files(path.reference(), config_directory)
        {
            visit(path.wrap_ok());
        }
    });
}

/// A directory on the current walk, and the directories the walk entered to
/// reach it.
struct WalkedDirectory<'a> {
    canonical: PathBuf,
    parent: Option<&'a WalkedDirectory<'a>>,
}

fn visit_files(
    dir: &AbsolutePath,
    config_directory: CurrentWorkingDirectory,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    visit: &mut dyn FnMut(Result<AbsolutePath, ReadFileError>),
) {
    if matches!(
        globs.directory_walk(dir, config_directory),
        DirectoryWalk::Skip
    ) {
        return;
    }
    let walked = match dir.as_path().canonicalize() {
        Ok(canonical) => WalkedDirectory {
            canonical,
            parent: None,
        },
        Err(error) => return visit(folder_read_error(dir, error).wrap_err()),
    };
    visit_directory(
        dir,
        walked.reference(),
        config_directory,
        globs,
        symlinks,
        visit,
    );
}

/// The order in which a file system lists a folder differs between computers.
fn entries_by_name(entries: ReadDir) -> impl Iterator<Item = std::io::Result<DirEntry>> {
    let mut entries = entries.collect::<Vec<_>>();
    entries.sort_by_cached_key(|entry| entry.as_ref().ok().map(DirEntry::file_name));
    entries.into_iter()
}

fn visit_directory(
    dir: &AbsolutePath,
    walked: &WalkedDirectory<'_>,
    config_directory: CurrentWorkingDirectory,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    visit: &mut dyn FnMut(Result<AbsolutePath, ReadFileError>),
) {
    let entries = match std::fs::read_dir(dir.as_path()) {
        Ok(entries) => entries_by_name(entries),
        Err(error) => return visit(folder_read_error(dir, error).wrap_err()),
    };
    entries.for_each(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return visit(folder_read_error(dir, error).wrap_err()),
        };
        let path = dir.entry(entry.reference());
        if matches!(symlinks, Symlinks::Skip) && path.as_path().is_symlink() {
            return;
        }
        // `is_dir` fails in a folder that can be listed but not searched.
        let is_folder =
            entry.file_type().is_ok_and(|kind| kind.is_dir()) || path.as_path().is_dir();
        if !is_folder {
            return visit(path.wrap_ok());
        }
        if matches!(
            globs.directory_walk(path.reference(), config_directory),
            DirectoryWalk::Skip
        ) {
            return;
        }
        let canonical = if path.as_path().is_symlink() {
            match path.as_path().canonicalize() {
                Ok(target) => target,
                Err(error) => {
                    return visit(folder_read_error(path.reference(), error).wrap_err());
                }
            }
        } else {
            walked.canonical.join(entry.file_name())
        };
        // Entering a directory that is already on the walk would never end.
        if std::iter::successors(walked.wrap_some(), |directory| directory.parent)
            .any(|directory| directory.canonical == canonical)
        {
            return;
        }
        let child = WalkedDirectory {
            canonical,
            parent: walked.wrap_some(),
        };
        visit_directory(
            path.reference(),
            child.reference(),
            config_directory,
            globs,
            symlinks,
            visit,
        );
    });
}

fn rescan<TProfile: CompilationProfile>(
    scan: &mut DiskScanEvent,
    config_path: &ConfigPath,
    globs: &ProjectGlobs,
    relative: RelativePathToSourceFile,
    action: SourceFileEvent,
    on_unreadable: &mut impl FnMut(UnreadableFileError),
) {
    let config_directory = config_path.directory();
    let path = config_directory.join(relative);
    if matches!(action, SourceFileEvent::Rescan) {
        scan.complete_subtrees.insert(relative);
    }
    let mut read = |entry: Result<AbsolutePath, ReadFileError>| {
        let file = entry.and_then(|file| {
            if file == *config_path.path() {
                return None.wrap_ok();
            }
            read_source_file::<TProfile>(config_directory, globs, file.reference())
        });
        match file {
            Ok(Some(file)) => {
                debug!(path = %file.path.as_path().display(), bytes = file.text.len(), "disk present");
                scan.files.push((file.relative, file.text.wrap_ok()));
            }
            Ok(None) => {}
            Err(ReadFileError::NotFound(_)) => {
                if matches!(action, SourceFileEvent::ReadFile) {
                    scan.complete_subtrees.insert(relative);
                }
            }
            Err(ReadFileError::Folder(error)) => {
                scan.complete_subtrees.remove(relative.reference());
                on_unreadable(error);
            }
            Err(ReadFileError::File(error)) => {
                match relative_path_from_absolute_and_working_directory(
                    config_directory,
                    error.path.reference(),
                ) {
                    Ok(file) => {
                        match globs.should_include_source_file::<TProfile>(file, config_directory) {
                            IncludeFile::Skip => {}
                            IncludeFile::Include => {
                                scan.files.push((file, error.diagnostic().wrap_err()));
                            }
                        }
                    }
                    Err(_) => on_unreadable(error),
                }
            }
        }
    };
    if matches!(action, SourceFileEvent::Rescan) && path.as_path().is_dir() {
        visit_source_paths(config_path, path.reference(), globs, Symlinks::Follow, read);
    } else {
        read(path.wrap_ok());
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadFileError {
    #[error("{} does not exist", .0.as_path().display())]
    NotFound(AbsolutePath),
    /// The folder could not be listed, so the set of its files is unknown.
    #[error("{0}")]
    Folder(UnreadableFileError),
    /// The path is not a folder, and its text could not be read.
    #[error("{0}")]
    File(UnreadableFileError),
}

/// An I/O error other than `NotFound`, after which it is unknown whether a file
/// exists at the path.
#[derive(Debug, thiserror::Error)]
#[error("could not read {}: {error}", .path.as_path().display())]
pub(crate) struct UnreadableFileError {
    path: AbsolutePath,
    error: std::io::Error,
}

impl UnreadableFileError {
    fn diagnostic(&self) -> Diagnostic {
        Diagnostic::new(format!("The file could not be read: {}", self.error), None)
    }
}

fn folder_read_error(path: &AbsolutePath, error: std::io::Error) -> ReadFileError {
    read_error(path, error, ReadFileError::Folder)
}

fn read_file_error(path: &AbsolutePath, error: std::io::Error) -> ReadFileError {
    read_error(path, error, ReadFileError::File)
}

fn read_error(
    path: &AbsolutePath,
    error: std::io::Error,
    unreadable: fn(UnreadableFileError) -> ReadFileError,
) -> ReadFileError {
    match error.kind() {
        std::io::ErrorKind::NotFound => ReadFileError::NotFound(path.clone()),
        _ => unreadable(UnreadableFileError {
            path: path.clone(),
            error,
        }),
    }
}

pub(crate) fn warn_unreadable(error: UnreadableFileError) {
    warn!(
        error = %error.error,
        path = %error.path.as_path().display(),
        "could not read; keeping what was read before"
    );
}

pub(crate) struct SourceFile {
    /// Every link is resolved.
    pub path: AbsolutePath,
    pub relative: RelativePathToSourceFile,
    pub text: String,
}

/// Returns `None` when `path` is not a source file.
pub(crate) fn read_source_file<TProfile: CompilationProfile>(
    config_directory: CurrentWorkingDirectory,
    globs: &ProjectGlobs,
    path: &AbsolutePath,
) -> Result<Option<SourceFile>, ReadFileError> {
    let path =
        AbsolutePath::canonicalize(path.as_path()).map_err(|error| read_file_error(path, error))?;
    let metadata = std::fs::metadata(path.as_path())
        .map_err(|error| read_file_error(path.reference(), error))?;
    if !metadata.is_file() {
        return None.wrap_ok();
    }
    if path.as_path().to_str().is_none() {
        // A key in the database is UTF-8.
        return match globs.should_include_file::<TProfile>(path.reference(), config_directory) {
            IncludeFile::Skip => None.wrap_ok(),
            IncludeFile::Include => {
                let error =
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "the path is not UTF-8");
                read_file_error(path.reference(), error).wrap_err()
            }
        };
    }
    let Ok(relative) =
        relative_path_from_absolute_and_working_directory(config_directory, path.reference())
    else {
        return None.wrap_ok();
    };
    match globs.should_include_source_file::<TProfile>(relative, config_directory) {
        IncludeFile::Skip => return None.wrap_ok(),
        IncludeFile::Include => {}
    }
    let text = std::fs::read_to_string(path.as_path())
        .map_err(|error| read_file_error(path.reference(), error))?;
    SourceFile {
        path,
        relative,
        text,
    }
    .wrap_some()
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use common_lang_types::{
        AbsolutePath, LibraryFunction, Plugin, PluginConfigError, PluginName, PluginPath,
        ProvidedDeclarations, RelativePathToSourceFile,
    };
    use intern::string_key::Intern;
    use isograph_compiler::{
        CompilationProfile, ExtractedIsoLiterals, HostLanguage, IncludeFile, ProjectGlobs,
        source_file_paths,
    };
    use isograph_config::ISOGRAPH_FOLDER;
    use isograph_extract_typescript::NpmPackage;
    use notify::{
        Event, EventKind,
        event::{CreateKind, DataChange, MetadataKind, ModifyKind, RemoveKind, RenameMode},
    };
    use notify_debouncer_full::DebouncedEvent;
    use prelude::Postfix;
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    use super::{
        DiskRequest, SourceFileEvent, categorize_and_filter_events, changed_artifacts,
        read_project, scan, scan_changes, scan_project, start, warn_unreadable,
    };
    use crate::compile::{compile, project_errors};
    use crate::daemon::perform;
    use crate::discover::{ConfigPath, ProjectFiles, absolute_path_for_test, config_path_for_test};
    use crate::event::DiskScanEvent;
    use crate::state::{IsographState, handle};
    use crate::test_profile::{TestProfile, source_path};
    use crate::write_artifacts::ArtifactWriter;

    struct InHost;

    impl HostLanguage for InHost {
        type LiteralContext = ();
        type PluginLibrary = ();

        const MARKDOWN_LANGUAGE: &'static str = "in";

        fn extract_iso_literals_from_text(
            _path: &Path,
            _contents: &str,
        ) -> ExtractedIsoLiterals<Self> {
            (Vec::new(), Vec::new())
        }

        fn extract_iso_literals_for_formatting(
            _path: &Path,
            _contents: &str,
        ) -> Result<
            Vec<isograph_compiler::FileSpan>,
            common_lang_types::Diagnostic<isograph_compiler::FileSpan>,
        > {
            Vec::new().wrap_ok()
        }

        fn literal_errors(
            _literal: &isograph_compiler::IsoLiteral<Self::LiteralContext>,
            _parsed: &isograph_parser::ParsedIsoLiteral,
        ) -> Vec<common_lang_types::Diagnostic<isograph_compiler::LiteralSpan>> {
            Vec::new()
        }

        fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
            _db: &isograph_compiler::IsographDb<TProfile>,
            _client: isograph_compiler::ClientId,
        ) -> common_lang_types::DiagnosticResult<Vec<&(isograph_compiler::ArtifactPath, String)>>
        {
            Vec::new().wrap_ok()
        }

        fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
            _db: &isograph_compiler::IsographDb<TProfile>,
            _client: isograph_compiler::ClientId,
            _loadable: &isograph_compiler::ReaderLoadable<common_lang_types::VariableName>,
        ) -> common_lang_types::DiagnosticResult<String> {
            String::new().wrap_ok()
        }

        fn loadable_path(
            _text: common_lang_types::LoadableText,
        ) -> common_lang_types::DiagnosticResult<isograph_compiler::ArtifactPath> {
            isograph_compiler::ArtifactPath::try_from("loadable".to_owned())?.wrap_ok()
        }

        fn new_field(
            _field: isograph_compiler::EntityNameAndSelectableName,
            _declaration: &str,
        ) -> String {
            String::new()
        }

        fn should_include_source_file(relative_path: &Path) -> IncludeFile {
            match relative_path.extension().and_then(|e| e.to_str()) {
                Some("in") => IncludeFile::Include,
                _ => IncludeFile::Skip,
            }
        }
    }

    struct InHostProfile;

    impl CompilationProfile for InHostProfile {
        type HostLanguage = InHost;
    }

    fn interned(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn contents(state: &IsographState<InHostProfile>, path: &str) -> Option<String> {
        isograph_compiler::file_contents(
            state.db.reference(),
            isograph_compiler::ClientId(1),
            interned(path),
        )
        .clone()
    }

    struct Harness {
        _dir: tempfile::TempDir,
        config_path: ConfigPath,
        state: IsographState<InHostProfile>,
        globs: ProjectGlobs,
    }

    impl Harness {
        fn new(source_files: &[&str]) -> Self {
            Self::with_output(source_files, ".")
        }

        fn with_output(source_files: &[&str], output_directory: &str) -> Self {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            let config_path = dir.path().join("isograph.config.json");
            std::fs::write(config_path.reference(), "{}\n").expect("a test can write a config");
            let config_path = crate::discover::config_path(config_path.as_path().wrap_some())
                .expect("the config exists");
            let state = IsographState::<InHostProfile>::for_test(
                config_path.directory().as_path(),
                source_files,
                output_directory,
            );
            let globs = crate::discover::globs_for_test(source_files, output_directory);
            Self {
                _dir: dir,
                config_path,
                state,
                globs,
            }
        }

        fn abs(&self, relative: &str) -> PathBuf {
            self.config_path.directory().as_path().join(relative)
        }

        fn write(&self, relative: &str, contents: &str) {
            let path = self.abs(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("a test can create directories");
            }
            std::fs::write(path.reference(), contents).expect("a test can write a file");
        }

        fn rename(&mut self, from: PathBuf, to: PathBuf) {
            std::fs::rename(from.reference(), to.reference())
                .expect("the source exists and both paths are in the temporary directory");
            let event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::Both)))
                .add_path(from)
                .add_path(to);
            self.ingest_event(event);
        }

        fn ingest_event(&mut self, event: Event) {
            let debounced = DebouncedEvent::new(event, Instant::now());
            let changes = categorize_and_filter_events(
                &[debounced],
                self.globs.reference(),
                self.config_path.reference(),
            );
            self.ingest(changes.unwrap_or_default());
        }

        fn ingest(&mut self, changes: BTreeMap<RelativePathToSourceFile, SourceFileEvent>) {
            let scan = self.scan(changes);
            handle(&mut self.state, scan.to());
        }

        fn scan(
            &self,
            changes: BTreeMap<RelativePathToSourceFile, SourceFileEvent>,
        ) -> DiskScanEvent {
            scan::<InHostProfile>(
                self.config_path.reference(),
                self.globs.reference(),
                changes,
                warn_unreadable,
            )
        }

        fn scan_project(&self) -> DiskScanEvent {
            scan_project::<InHostProfile>(
                self.config_path.reference(),
                self.globs.reference(),
                warn_unreadable,
            )
        }
    }

    #[test]
    fn folder_src_under_the_config_directory_is_a_source_folder() {
        let globs = crate::discover::globs_for_test(&["src/**/*.in"], ".");
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config_path = config_path_for_test(dir.path());
        std::fs::write(config_path.path().as_path(), "{}\n").expect("a test can write a config");
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.reference()).expect("a test can create src");
        let event = Event::new(EventKind::Any).add_path(src);
        let changes = categorize_and_filter_events(
            &[DebouncedEvent::new(event, Instant::now())],
            globs.reference(),
            config_path.reference(),
        )
        .expect("src is inside the project");
        assert!(matches!(
            changes.get(interned("src").reference()),
            Some(SourceFileEvent::Rescan)
        ));
    }

    #[test]
    fn create_of_a_matching_file_interns_it_and_a_non_matching_file_does_not() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            interned("src/b.rs"),
            SourceFileEvent::ReadFile,
        )]));
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
        assert!(contents(h.state.reference(), "src/b.rs").is_none());
    }

    /// Ingests an event of a project whose plugin needs `api/schema.txt`.
    fn ingest_with_plugin(h: &mut Harness, kind: EventKind, path: &str) {
        let event = Event::new(kind).add_path(h.abs(path));
        let files = ProjectFiles {
            last_valid: None,
            globs: h.globs.clone().wrap_ok(),
            plugin_files: BTreeSet::from([interned("api/schema.txt")]).wrap_ok(),
        };
        let scan = scan_changes::<InHostProfile>(
            &[DebouncedEvent::new(event, Instant::now())],
            files.reference(),
            h.config_path.reference(),
        );
        handle(&mut h.state, scan.to());
    }

    const SAVED: EventKind = EventKind::Modify(ModifyKind::Data(DataChange::Any));

    #[test]
    fn a_file_of_a_plugin_is_read_when_it_or_its_folder_changes() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("api/schema.txt", "1");
        h.write("api/other.txt", "");
        ingest_with_plugin(&mut h, EventKind::Any, "api");
        assert_eq!(
            contents(h.state.reference(), "api/schema.txt").as_deref(),
            "1".wrap_some()
        );
        assert!(contents(h.state.reference(), "api/other.txt").is_none());

        h.write("api/schema.txt", "2");
        ingest_with_plugin(&mut h, SAVED, "api/schema.txt");
        assert_eq!(
            contents(h.state.reference(), "api/schema.txt").as_deref(),
            "2".wrap_some()
        );

        std::fs::remove_file(h.abs("api/schema.txt")).expect("the test wrote the file");
        ingest_with_plugin(&mut h, SAVED, "api/schema.txt");
        assert!(contents(h.state.reference(), "api/schema.txt").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_of_a_plugin_is_read_when_the_target_of_its_link_changes() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("shared.txt", "1");
        std::fs::create_dir(h.abs("api")).expect("the test owns the project");
        std::os::unix::fs::symlink("../shared.txt", h.abs("api/schema.txt"))
            .expect("the test owns the project");
        ingest_with_plugin(&mut h, SAVED, "shared.txt");
        assert_eq!(
            contents(h.state.reference(), "api/schema.txt").as_deref(),
            "1".wrap_some()
        );
    }

    const SCHEMA: Plugin<()> = Plugin {
        name: PluginName("schema"),
        library: (),
        files: |_| PluginPath("schema.txt".to_owned()).wrap_vec().wrap_ok(),
        declarations: |_, _, _| Default::default(),
    };

    #[test]
    fn a_wrong_glob_does_not_affect_the_files_of_plugins() {
        let h = Harness::new(&[]);
        h.write(
            "isograph.config.json",
            r#"{ "source_files": ["a**"], "plugins": { "schema": {} } }"#,
        );
        h.write("schema.txt", "");
        let mut state = IsographState::<InHostProfile>::new(
            h.config_path.clone(),
            isograph_compiler::ClientId(0),
            &[SCHEMA],
        );
        let (change, _) = read_project::<InHostProfile>(
            h.config_path.reference(),
            None,
            &[SCHEMA],
            warn_unreadable,
        );
        handle(&mut state, change.to());
        let db = state.db.reference();
        let client = isograph_compiler::ClientId(1);
        assert!(isograph_compiler::project_globs(db).is_err());
        assert_eq!(
            isograph_compiler::unreadable_plugin_files(db, client).as_slice(),
            []
        );
        assert!(
            !isograph_compiler::source_file_paths(db, client)
                .contains(interned("schema.txt").reference())
        );
    }

    /// Reads the file that its section names.
    const SHAPES: Plugin<NpmPackage> = Plugin {
        name: PluginName("shapes"),
        library: NpmPackage("shapes"),
        files: |section| match section.as_str() {
            Some(path) => PluginPath(path.to_owned()).wrap_vec().wrap_ok(),
            None => PluginConfigError("not a path".to_owned()).wrap_err(),
        },
        declarations: |_, files, _| ProvidedDeclarations {
            iso_text: files.iter().map(|file| file.contents).collect(),
            functions: BTreeMap::from([(
                ("Shape".intern().to(), "area".intern().to()),
                LibraryFunction("area"),
            )]),
            ..Default::default()
        },
    };

    #[test]
    fn a_config_with_an_error_changes_nothing_but_its_error() {
        const SHAPES_FILE: &str = "gen/__isograph/sources/shapes.iso";
        let h = Harness::new(&[]);
        h.write(SHAPES_FILE, "struct Shape {}\nfield Shape.area @provided");
        h.write(
            "src/a.ts",
            "export const Card = iso(`field Shape.Card { area }`)(() => null)",
        );
        let mut state = IsographState::<TestProfile>::new(
            h.config_path.clone(),
            isograph_compiler::ClientId(0),
            &[SHAPES],
        );
        let mut read = |last_valid, config: &str| {
            h.write("isograph.config.json", config);
            let (change, files) = read_project::<TestProfile>(
                h.config_path.reference(),
                last_valid,
                &[SHAPES],
                warn_unreadable,
            );
            handle(&mut state, change.to());
            let input = state.compile_input();
            let paths = source_file_paths(input.db, input.client).clone();
            let errors = project_errors(input.reference())
                .expect("each source file has a text")
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>();
            (files.last_valid, paths, errors)
        };
        let config = |output_directory: &str, plugins: &str| {
            format!(
                r#"{{ "source_files": ["src/**"], "output_directory": "{output_directory}", "plugins": {plugins} }}"#
            )
        };
        let valid = format!(r#"{{ "shapes": "{SHAPES_FILE}" }}"#);
        let (last_valid, valid_paths, errors) = read(None, config("src", valid.as_str()).as_str());
        assert_eq!(errors, Vec::<String>::new());
        for (invalid, error) in [
            (
                "{".to_owned(),
                "The config is not valid: EOF while parsing an object at line 1 column 1",
            ),
            (
                config("src", r#"{ "shapes": 1 }"#),
                "The config of the plugin `shapes` is not valid: not a path",
            ),
            (
                config("src", r#"{ "shape": 1 }"#),
                "This compiler has no plugin `shape`. It has `shapes`.",
            ),
            (
                config("gen", valid.as_str()),
                "The plugin `shapes` cannot read `gen/__isograph/sources/shapes.iso`, because it \
                 is in the folder of the generated files.",
            ),
        ] {
            let (_, paths, errors) = read(last_valid.clone(), invalid.as_str());
            assert_eq!(errors, [error]);
            assert_eq!(paths, valid_paths, "{invalid}");
        }
    }

    #[test]
    fn a_deleted_project_folder_is_not_created_again() {
        let mut h = Harness::new(&[]);
        h.write("isograph.config.json", r#"{ "source_files": [] }"#);
        let folder = h.config_path.directory().as_path().to_owned();
        let mut writer = ArtifactWriter::default();
        let (event_tx, _event_rx) = unbounded_channel();
        let (disk_tx, _disk_rx) = unbounded_channel();
        let mut last_valid = None;
        let mut read_and_compile = || {
            let (change, files) = read_project::<InHostProfile>(
                h.config_path.reference(),
                last_valid.take(),
                &[],
                warn_unreadable,
            );
            last_valid = files.last_valid;
            handle(&mut h.state, change.to());
            for effect in compile(&mut h.state) {
                let _ = perform(
                    effect,
                    &mut writer,
                    event_tx.reference(),
                    disk_tx.reference(),
                );
            }
        };
        read_and_compile();
        assert!(folder.join("__isograph/sources/built_ins.iso").exists());
        std::fs::remove_dir_all(folder.reference()).expect("the test owns the folder");
        read_and_compile();
        assert!(!folder.exists());
    }

    #[test]
    fn create_of_the_config_path_is_not_a_change_of_a_source_file() {
        let mut h = Harness::new(&["**/*.in"]);
        let config = h.config_path.path().as_path().to_owned();
        h.ingest_event(Event::new(EventKind::Any).add_path(config));
        assert!(h.state.db.get_disk_file_map().untracked().0.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn an_event_of_a_non_utf8_path_changes_nothing() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let h = Harness::new(&["**/*.in"]);
        let path = h.abs("src").join(OsStr::from_bytes(b"\xFF.in"));
        let event = Event::new(EventKind::Any).add_path(path);
        let changes = categorize_and_filter_events(
            &[DebouncedEvent::new(event, Instant::now())],
            h.globs.reference(),
            h.config_path.reference(),
        );
        assert!(changes.is_none());
    }

    #[test]
    fn create_of_folder_src_interns_matching_files_inside() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        h.ingest(BTreeMap::from([(interned("src"), SourceFileEvent::Rescan)]));
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
        assert!(contents(h.state.reference(), "src/b.rs").is_none());
    }

    #[test]
    fn remove_of_a_file_is_file_absent() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        let removed = Event::new(EventKind::Remove(RemoveKind::File)).add_path(a.clone());
        std::fs::remove_file(a).expect("the test wrote src/a.in");
        h.ingest_event(removed);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn a_delayed_removal_reads_the_replacement_file() {
        let mut h = Harness::new(&["src/**/*.in"]);
        let path = h.abs("src/a.in");
        let removed = Event::new(EventKind::Remove(RemoveKind::File)).add_path(path.clone());
        h.write("src/a.in", "original");
        h.ingest_event(Event::new(EventKind::Any).add_path(path.clone()));
        std::fs::remove_file(path).expect("the test wrote src/a.in");
        h.write("src/a.in", "replacement");
        h.ingest_event(removed);
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "replacement".wrap_some()
        );
    }

    #[test]
    fn remove_of_folder_src_is_folder_removed() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let src = h.abs("src");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        let removed = Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(src.clone());
        std::fs::remove_dir_all(src).expect("the test wrote src/a.in");
        h.ingest_event(removed);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn a_delayed_removal_reads_the_replacement_folder() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "old");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src/a.in")));
        assert!(contents(h.state.reference(), "src/a.in").is_some());
        std::fs::remove_dir_all(h.abs("src")).expect("the test wrote src/a.in");
        h.write("src/b.in", "replacement");
        h.ingest_event(Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(h.abs("src")));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/b.in").as_deref(),
            "replacement".wrap_some()
        );
    }

    #[test]
    fn a_directory_replacing_a_file_removes_the_old_file() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "old");
        let path = h.abs("src/a.in");
        h.ingest_event(Event::new(EventKind::Any).add_path(path.clone()));
        assert!(contents(h.state.reference(), "src/a.in").is_some());
        std::fs::remove_file(path.reference()).expect("the test wrote src/a.in");
        h.write("src/a.in/b.in", "new");
        h.ingest_event(Event::new(EventKind::Remove(RemoveKind::File)).add_path(path));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/a.in/b.in").as_deref(),
            "new".wrap_some()
        );
    }

    #[test]
    fn a_file_replacing_a_directory_removes_its_children() {
        for kind in [
            EventKind::Remove(RemoveKind::Folder),
            EventKind::Modify(ModifyKind::Any),
            EventKind::Any,
            EventKind::Create(CreateKind::Any),
        ] {
            let mut h = Harness::new(&["src/**/*.in"]);
            h.write("src/a.in/b.in", "old");
            let path = h.abs("src/a.in");
            h.ingest_event(Event::new(EventKind::Any).add_path(path.clone()));
            assert!(contents(h.state.reference(), "src/a.in/b.in").is_some());
            std::fs::remove_dir_all(path.reference()).expect("the test created src/a.in");
            h.write("src/a.in", "new");
            h.ingest_event(Event::new(kind).add_path(path));
            assert!(contents(h.state.reference(), "src/a.in/b.in").is_none());
            assert_eq!(
                contents(h.state.reference(), "src/a.in").as_deref(),
                "new".wrap_some()
            );
        }
    }

    #[test]
    fn an_excluded_replacement_still_removes_the_old_directory() {
        for kind in [
            EventKind::Remove(RemoveKind::Any),
            EventKind::Modify(ModifyKind::Any),
            EventKind::Any,
            EventKind::Create(CreateKind::Any),
        ] {
            let mut h = Harness::new(&["src/**/*.in"]);
            h.write("src/a/b.in", "old");
            let path = h.abs("src/a");
            h.ingest_event(Event::new(EventKind::Any).add_path(path.clone()));
            assert!(contents(h.state.reference(), "src/a/b.in").is_some());
            std::fs::remove_dir_all(path.reference()).expect("the test created src/a");
            h.write("src/a", "excluded");
            h.ingest_event(Event::new(kind).add_path(path));
            assert!(contents(h.state.reference(), "src/a/b.in").is_none());
            assert!(contents(h.state.reference(), "src/a").is_none());
        }
    }

    #[test]
    fn a_removal_without_a_known_kind_clears_the_deleted_file() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let path = h.abs("src/a.in");
        h.ingest_event(Event::new(EventKind::Any).add_path(path.clone()));
        assert!(contents(h.state.reference(), "src/a.in").is_some());
        std::fs::remove_file(path.reference()).expect("the test wrote src/a.in");
        h.ingest_event(Event::new(EventKind::Remove(RemoveKind::Other)).add_path(path));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn rename_file_is_absent_of_from_then_present_of_to() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let from = h.abs("src/a.in");
        let to = h.abs("src/b.in");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.rename(from, to);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/b.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn renaming_a_file_out_of_the_source_glob_removes_only_the_old_path() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let from = h.abs("src/a.in");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        assert!(contents(h.state.reference(), "src/a.in").is_some());
        h.rename(from, h.abs("src/a.bak"));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert!(contents(h.state.reference(), "src/a.bak").is_none());
    }

    #[test]
    fn rename_folder_is_folder_removed_then_present_of_files_under_to() {
        let mut h = Harness::new(&["**/*.in"]);
        h.write("src/a.in", "a");
        let from = h.abs("src");
        let to = h.abs("dst");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.rename(from, to);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "dst/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn the_scan_of_a_project_without_source_files_reads_nothing() {
        let h = Harness::new(&[]);
        h.write("src/a.in", "a");
        assert!(h.scan_project().files.is_empty());
    }

    #[test]
    fn root_isograph_is_out_of_scope_and_nested_isograph_is_not() {
        let mut h = Harness::new(&["**/*.in"]);
        h.write(&format!("{ISOGRAPH_FOLDER}/a.in"), "skip");
        h.write("src/__isograph/b.in", "keep");
        h.ingest(BTreeMap::from([(
            interned(format!("{ISOGRAPH_FOLDER}/a.in").as_str()),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            interned("src/__isograph/b.in"),
            SourceFileEvent::ReadFile,
        )]));
        assert!(contents(h.state.reference(), &format!("{ISOGRAPH_FOLDER}/a.in")).is_none());
        assert_eq!(
            contents(h.state.reference(), "src/__isograph/b.in").as_deref(),
            "keep".wrap_some()
        );
    }

    #[test]
    fn the_output_directorys_isograph_folder_is_out_of_scope_and_the_root_one_is_not() {
        let mut h = Harness::with_output(&["**/*.in"], "src");
        h.write("src/__isograph/a.in", "skip");
        h.write(&format!("{ISOGRAPH_FOLDER}/b.in"), "keep");
        h.ingest(BTreeMap::from([(
            interned("src/__isograph/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            interned(format!("{ISOGRAPH_FOLDER}/b.in").as_str()),
            SourceFileEvent::ReadFile,
        )]));
        assert!(contents(h.state.reference(), "src/__isograph/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), &format!("{ISOGRAPH_FOLDER}/b.in")).as_deref(),
            "keep".wrap_some()
        );
    }

    #[test]
    fn the_scan_of_the_project_skips_the_output_directorys_isograph_folder() {
        let h = Harness::with_output(&["**/*.in"], "src");
        h.write("src/__isograph/a.in", "skip");
        h.write("src/b.in", "keep");
        assert_eq!(
            h.scan_project().files,
            (interned("src/b.in"), "keep".to_owned().wrap_ok()).wrap_vec()
        );
    }

    #[test]
    fn failed_read_after_a_successful_present_posts_file_absent() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        let event = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Content)))
            .add_path(a.clone());
        h.ingest_event(event.clone());
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
        std::fs::remove_file(a).expect("the test wrote src/a.in");
        h.ingest_event(event);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn a_change_of_permissions_reads_the_file() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let event = Event::new(EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any)))
            .add_path(h.abs("src/a.in"));
        h.ingest_event(event);
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn a_content_edit_needs_no_subtree_reconciliation() {
        let h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "new");
        let edit = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Content)))
            .add_path(h.abs("src/a.in"));
        let changes = categorize_and_filter_events(
            &[DebouncedEvent::new(edit, Instant::now())],
            h.globs.reference(),
            h.config_path.reference(),
        )
        .expect("the edited file is a source");
        assert!(h.scan(changes).complete_subtrees.is_empty());
    }

    #[test]
    fn a_batch_reads_each_file_once_and_reconciles_both_directories() {
        let mut h = Harness::new(&["src/**/*.in"]);
        for file in ["src/a/old.in", "src/b/old.in", "src/ab/old.in"] {
            h.write(file, "old");
        }
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        for file in ["src/a/old.in", "src/b/old.in"] {
            assert!(contents(h.state.reference(), file).is_some());
            std::fs::remove_file(h.abs(file)).expect("the test wrote this file");
        }
        h.write("src/a/new.in", "new");
        let events = ["src/a/new.in", "src/a", "src/b", "src/a"].map(|path| {
            DebouncedEvent::new(
                Event::new(EventKind::Any).add_path(h.abs(path)),
                Instant::now(),
            )
        });
        let changes = categorize_and_filter_events(
            events.as_slice(),
            h.globs.reference(),
            h.config_path.reference(),
        )
        .expect("the directories are inside the project");
        let scan = h.scan(changes);
        assert_eq!(scan.files.len(), 1);
        handle(&mut h.state, scan.to());
        assert!(contents(h.state.reference(), "src/a/old.in").is_none());
        assert!(contents(h.state.reference(), "src/b/old.in").is_none());
        assert!(contents(h.state.reference(), "src/ab/old.in").is_some());
        assert_eq!(
            contents(h.state.reference(), "src/a/new.in").as_deref(),
            "new".wrap_some()
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_has_a_read_error_instead_of_its_last_text() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        std::fs::write(a.reference(), [0xff, 0xfe]).expect("a test can write a file");
        h.ingest(BTreeMap::from([(
            interned("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert!(matches!(
            isograph_compiler::compiler_errors_in_file(
                h.state.db.reference(),
                isograph_compiler::ClientId(1),
                interned("src/a.in"),
            ),
            Some(Err(_))
        ));
    }

    #[test]
    fn need_rescan_rewalks_the_config_directory() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/stale.in", "old");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src/stale.in")));
        assert!(contents(h.state.reference(), "src/stale.in").is_some());
        std::fs::remove_file(h.abs("src/stale.in")).expect("the test wrote src/stale.in");
        let event =
            notify::Event::new(notify::EventKind::Other).set_flag(notify::event::Flag::Rescan);
        let debounced = notify_debouncer_full::DebouncedEvent::new(event, Instant::now());
        let events = categorize_and_filter_events(
            &[debounced],
            h.globs.reference(),
            h.config_path.reference(),
        )
        .expect("rescan produces a walk");
        h.ingest(events);
        assert!(contents(h.state.reference(), "src/stale.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    fn changed_artifacts_of(h: &Harness, event: Event) -> BTreeSet<AbsolutePath> {
        changed_artifacts(
            &[DebouncedEvent::new(event, Instant::now())],
            h.globs.reference(),
            h.config_path.reference(),
        )
        .map_or_else(BTreeSet::new, |changed| changed.paths)
    }

    #[test]
    fn a_change_in_the_artifact_folder_names_its_path() {
        let h = Harness::with_output(&["src/**"], "src");
        let event = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Content)))
            .add_path(h.abs("src/a.in"))
            .add_path(h.abs("src/__isograph/Root/a.ts"));
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([absolute_path_for_test(
                h.abs("src/__isograph/Root/a.ts").as_path()
            )])
        );
    }

    #[test]
    fn a_moved_parent_of_the_artifact_folder_names_the_whole_folder() {
        let h = Harness::with_output(&["src/**"], "src");
        let event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From)))
            .add_path(h.abs("src"));
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([absolute_path_for_test(h.abs("src/__isograph").as_path())])
        );
    }

    #[test]
    fn a_folder_that_only_contains_a_change_is_not_named() {
        let h = Harness::with_output(&[], ".");
        h.write("__isograph/a.ts", "a");
        let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(h.abs(ISOGRAPH_FOLDER));
        assert_eq!(changed_artifacts_of(h.reference(), event), BTreeSet::new());
    }

    #[test]
    fn an_unreadable_file_does_not_hide_a_deleted_sibling() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "old");
        h.write("src/deleted.in", "gone");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        assert!(contents(h.state.reference(), "src/deleted.in").is_some());
        std::fs::remove_file(h.abs("src/deleted.in")).expect("the test wrote src/deleted.in");
        std::fs::write(h.abs("src/a.in"), [0xff]).expect("the test created src/a.in");
        h.write("src/b.in", "new");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        assert!(contents(h.state.reference(), "src/deleted.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/b.in").as_deref(),
            "new".wrap_some()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_searched_keeps_the_files_below_it() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/locked/folder/a.in", "a");
        let rescan = Event::new(EventKind::Any).add_path(h.abs("src"));
        h.ingest_event(rescan.clone());
        let locked = h.abs("src/locked");
        set_permissions(locked.reference(), Permissions::from_mode(0o444))
            .expect("a test can change its folder");
        h.ingest_event(rescan);
        set_permissions(locked, Permissions::from_mode(0o755))
            .expect("a test can change its folder");
        assert!(contents(h.state.reference(), "src/locked/folder/a.in").is_some());
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_loop_outside_the_globs_does_not_hide_a_deleted_file() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        assert!(contents(h.state.reference(), "src/a.in").is_some());
        let link = h.abs("src/loop");
        std::os::unix::fs::symlink(link.reference(), link.reference())
            .expect("a test can create a symlink");
        std::fs::remove_file(h.abs("src/a.in")).expect("the test wrote src/a.in");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_itself_that_matches_the_globs_has_a_read_error() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let link = h.abs("src/loop.in");
        std::os::unix::fs::symlink(link.reference(), link.reference())
            .expect("a test can create a symlink");
        h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
        assert!(matches!(
            isograph_compiler::compiler_errors_in_file(
                h.state.db.reference(),
                isograph_compiler::ClientId(1),
                interned("src/loop.in"),
            ),
            Some(Err(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_folder_without_source_files_does_not_hide_a_deleted_file() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        for source_files in [
            ["src/**/*.in"].as_slice(),
            ["**/*.in", "!pgdata/**"].as_slice(),
        ] {
            let mut h = Harness::new(source_files);
            h.write("src/a.in", "a");
            h.write("pgdata/base", "");
            h.ingest_event(Event::new(EventKind::Any).add_path(h.abs("src")));
            assert!(contents(h.state.reference(), "src/a.in").is_some());
            std::fs::remove_file(h.abs("src/a.in")).expect("the test wrote src/a.in");
            let pgdata = h.abs("pgdata");
            set_permissions(pgdata.reference(), Permissions::from_mode(0o000))
                .expect("a test can change its folder");
            let scan = h.scan_project();
            set_permissions(pgdata, Permissions::from_mode(0o755))
                .expect("a test can change its folder");
            handle(&mut h.state, scan.to());
            assert!(contents(h.state.reference(), "src/a.in").is_none());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_back_to_a_folder_on_the_walk_is_skipped() {
        let h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        std::os::unix::fs::symlink(".", h.abs("src/loop")).expect("the test owns the project");
        assert_eq!(
            h.scan_project().files,
            [(interned("src/a.in"), "a".to_owned().wrap_ok())]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_pattern_that_starts_with_two_dots_matches_a_linked_folder() {
        let shared = tempfile::tempdir().expect("a test can create a temp directory");
        std::fs::write(shared.path().join("a.in"), "a").expect("a test can write a file");
        let name = shared.path().file_name().and_then(|name| name.to_str());
        let relative = format!("../{}", name.expect("the name is ASCII"));
        let h = Harness::new(&["src/*", format!("{relative}/*.in").as_str()]);
        std::os::unix::fs::symlink(shared.path(), h.abs("src")).expect("the test owns the project");
        assert_eq!(
            h.scan_project().files,
            [(
                interned(format!("{relative}/a.in").as_str()),
                "a".to_owned().wrap_ok()
            )]
        );
    }

    /// Writes the file, and ingests what the watcher reports until it reports
    /// that file.
    fn write_and_ingest(h: &mut Harness, disk_rx: &mut UnboundedReceiver<DiskRequest>, file: &str) {
        h.write(file, "a");
        while contents(h.state.reference(), file).is_none() {
            let DiskRequest::PathsChanged(events) = disk_rx
                .blocking_recv()
                .expect("the watcher holds the sender while it runs")
            else {
                panic!("the watcher sends only changed paths");
            };
            let changes = categorize_and_filter_events(
                events.as_slice(),
                h.globs.reference(),
                h.config_path.reference(),
            );
            h.ingest(changes.unwrap_or_default());
        }
    }

    #[test]
    fn notify_interns_a_file_written_after_start() {
        let mut h = Harness::new(&["src/**/*.in"]);
        std::fs::create_dir_all(h.abs("src")).expect("a test can create src");
        let (disk_tx, mut disk_rx) = unbounded_channel();
        let _watcher = start(disk_tx, h.config_path.directory()).expect("the watcher starts");
        write_and_ingest(&mut h, &mut disk_rx, "src/a.in");
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn a_new_file_that_is_read_and_then_moved_is_gone_from_its_old_path() {
        let mut h = Harness::new(&["src/**/*.in"]);
        std::fs::create_dir_all(h.abs("src")).expect("a test can create src");
        let (disk_tx, mut disk_rx) = unbounded_channel();
        let _watcher = start(disk_tx, h.config_path.directory()).expect("the watcher starts");
        h.write("src/old.in", "a");
        let scan = h.scan_project();
        handle(&mut h.state, scan.to());
        std::fs::rename(h.abs("src/old.in"), h.abs("src/new.in")).expect("the file exists");
        write_and_ingest(&mut h, &mut disk_rx, "src/later.in");
        assert_eq!(contents(h.state.reference(), "src/old.in"), None);
    }

    /// macOS reports the creation of the folder again together with the move.
    #[test]
    fn a_new_folder_that_is_moved_is_gone_from_its_old_path() {
        let mut h = Harness::new(&["src/**/*.in"]);
        let (disk_tx, mut disk_rx) = unbounded_channel();
        let _watcher = start(disk_tx, h.config_path.directory()).expect("the watcher starts");
        write_and_ingest(&mut h, &mut disk_rx, "src/old/a.in");
        std::fs::rename(h.abs("src/old"), h.abs("src/new")).expect("the folder exists");
        write_and_ingest(&mut h, &mut disk_rx, "src/later.in");
        assert_eq!(contents(h.state.reference(), "src/old/a.in"), None);
    }
}
