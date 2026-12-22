use std::path::{Path, PathBuf};
use std::time::Duration;

use globset::Glob;
use isograph_compiler::{
    CompilationProfile, FileMembership, HostLanguage, IncludeFile, IsoSourceKind,
};
use isograph_config::ISOGRAPH_FOLDER;
use notify::event::{ModifyKind, RemoveKind, RenameMode};
use notify::{EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{
    DebounceEventResult, DebouncedEvent, Debouncer, RecommendedCache, new_debouncer,
};
use prelude::Postfix;
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, info, warn};

use crate::Filesystem;
use crate::event::{
    DiskChanged, DiskFileChanged, DiskScanEvent, FolderRemoved, IsographEvent, Presence,
};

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

#[derive(Debug, thiserror::Error)]
#[error("invalid source_files glob {glob}: {source}")]
pub struct InvalidGlob {
    pub glob: String,
    pub source: globset::Error,
}

#[derive(Debug, Clone)]
pub enum SourceEventKind {
    CreateOrModify(PathBuf),
    Remove(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangedFileKind {
    Config,
    File,
    Folder,
}

pub type SourceFileEvent = (SourceEventKind, ChangedFileKind);

pub struct Watcher {
    _debouncer: Debouncer<RecommendedWatcher, RecommendedCache>,
}

/// A running watcher and the files that matched when it started.
pub struct StartedWatcher {
    pub watcher: Watcher,
    pub boot: Vec<SourceFileEvent>,
}

pub fn start_if_watching<TProfile: CompilationProfile>(
    filesystem: Filesystem,
    watch_tx: UnboundedSender<Vec<SourceFileEvent>>,
    config_path: &Path,
    globs: ProjectGlobs,
) -> Result<Option<StartedWatcher>, WatchError> {
    match filesystem {
        Filesystem::Injected => None.wrap_ok(),
        Filesystem::Watch => start::<TProfile>(watch_tx, config_path, globs).map(Some),
    }
}

#[expect(clippy::extra_unused_type_parameters)]
pub fn start<TProfile: CompilationProfile>(
    watch_tx: UnboundedSender<Vec<SourceFileEvent>>,
    config_path: &Path,
    globs: ProjectGlobs,
) -> Result<StartedWatcher, WatchError> {
    let config_directory = config_path
        .parent()
        .expect("a config file path has a parent directory")
        .to_owned();
    let tx = watch_tx.clone();
    let globs_for_events = globs.clone();
    let config_path_for_events = config_path.to_owned();
    let mut debouncer =
        new_debouncer(
            DEBOUNCE,
            None,
            move |result: DebounceEventResult| match result {
                Ok(events) => {
                    if let Some(source_file_events) = categorize_and_filter_events(
                        events.as_slice(),
                        globs_for_events.reference(),
                        config_path_for_events.reference(),
                    ) {
                        let _ = tx.send(source_file_events);
                    }
                }
                Err(errors) => errors.iter().for_each(|error| warn!(%error, "notify")),
            },
        )
        .map_err(WatchError::Notify)?;
    debouncer
        .watch(config_directory.reference(), RecursiveMode::Recursive)
        .map_err(|source| {
            WatchError::Watch(WatchRoot {
                path: config_directory.clone(),
                source,
            })
        })?;
    let mut boot = Vec::new();
    visit_source_paths(
        config_path,
        config_directory.reference(),
        globs.reference(),
        Symlinks::Follow,
        |entry| match entry {
            Ok(path) => boot.push((SourceEventKind::CreateOrModify(path), ChangedFileKind::File)),
            Err(error) => warn!(%error, "walk"),
        },
    );
    info!(n = boot.len(), "scan finished");
    StartedWatcher {
        watcher: Watcher {
            _debouncer: debouncer,
        },
        boot,
    }
    .wrap_ok()
}

pub fn apply<TProfile: CompilationProfile>(
    event_tx: &UnboundedSender<IsographEvent>,
    config_directory: &Path,
    config_path: &Path,
    events: Vec<SourceFileEvent>,
    globs: &ProjectGlobs,
) {
    for (kind, changed) in events {
        match changed {
            ChangedFileKind::Config => {}
            ChangedFileKind::File => match kind {
                SourceEventKind::CreateOrModify(path) => {
                    post_file::<TProfile>(event_tx, config_directory, globs, path.reference());
                }
                SourceEventKind::Remove(path) => {
                    post_file_absent(event_tx, path.reference());
                }
            },
            ChangedFileKind::Folder => match kind {
                SourceEventKind::CreateOrModify(folder) => {
                    rescan::<TProfile>(event_tx, config_directory, config_path, globs, folder);
                }
                SourceEventKind::Remove(path) => {
                    post_folder_removed(event_tx, path.reference());
                }
            },
        }
    }
}

#[derive(Clone)]
pub(crate) struct ProjectGlobs {
    source_files: Globs,
    /// This is `<output_directory>/__isograph`, or `__isograph` when the config
    /// has no `output_directory`.
    artifact_folder: PathBuf,
}

impl ProjectGlobs {
    pub(crate) fn parse(
        source_files: &[String],
        output_directory: Option<&Path>,
    ) -> Result<Self, InvalidGlob> {
        ProjectGlobs {
            source_files: Globs::parse(source_files)?,
            artifact_folder: output_directory
                .unwrap_or(Path::new(""))
                .join(ISOGRAPH_FOLDER),
        }
        .wrap_ok()
    }

    /// The folder is relative to the config's directory.
    pub(crate) fn artifact_folder(&self) -> &Path {
        self.artifact_folder.as_path()
    }

    fn is_in_artifact_folder(&self, path: &Path, config_directory: &Path) -> bool {
        path.starts_with(config_directory.join(self.artifact_folder.reference()))
    }

    pub(crate) fn should_include_source_file<TProfile: CompilationProfile>(
        &self,
        relative: &Path,
    ) -> IncludeFile {
        let artifacts = self.artifact_folder();
        if relative.starts_with(artifacts.strip_prefix(".").unwrap_or(artifacts))
            || !self.source_files.contains(relative)
        {
            return IncludeFile::Skip;
        }
        match IsoSourceKind::of_path(relative) {
            IsoSourceKind::Standalone => IncludeFile::Include,
            IsoSourceKind::Embedded => TProfile::HostLanguage::should_include_source_file(relative),
        }
    }

    pub(crate) fn membership<TProfile: CompilationProfile>(
        &self,
        relative: &Path,
    ) -> FileMembership {
        FileMembership {
            source_file: self.should_include_source_file::<TProfile>(relative),
        }
    }
}

/// A list of include globs and `!` exclude globs, in which the last pattern
/// that matches a path decides.
#[derive(Clone)]
pub(crate) struct Globs {
    patterns: Vec<GlobPattern>,
}

#[derive(Clone)]
struct GlobPattern {
    exclude: ExcludeGlob,
    matcher: globset::GlobMatcher,
}

#[derive(Clone, Copy)]
enum ExcludeGlob {
    Include,
    Exclude,
}

impl Globs {
    pub(crate) fn parse(globs: &[String]) -> Result<Self, InvalidGlob> {
        let patterns = globs
            .iter()
            .map(|raw| {
                let (exclude, glob_str) = match raw.strip_prefix('!') {
                    Some(rest) => (ExcludeGlob::Exclude, rest),
                    None => (ExcludeGlob::Include, raw.as_str()),
                };
                let matcher = Glob::new(glob_str)
                    .map_err(|source| InvalidGlob {
                        glob: raw.clone(),
                        source,
                    })?
                    .compile_matcher();
                GlobPattern { exclude, matcher }.wrap_ok()
            })
            .collect::<Result<Vec<_>, _>>()?;
        Globs { patterns }.wrap_ok()
    }

    pub(crate) fn contains(&self, relative: &Path) -> bool {
        let last_match = self
            .patterns
            .iter()
            .rev()
            .find(|pattern| pattern.matcher.is_match(relative));
        match last_match.map(|pattern| pattern.exclude.reference()) {
            Some(ExcludeGlob::Include) => true,
            Some(ExcludeGlob::Exclude) | None => false,
        }
    }
}

fn categorize_and_filter_events(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<Vec<SourceFileEvent>> {
    if events.iter().any(|event| event.need_rescan()) {
        let config_directory = config_path.parent()?;
        return (
            SourceEventKind::CreateOrModify(config_directory.to_owned()),
            ChangedFileKind::Folder,
        )
            .wrap_vec()
            .wrap_some();
    }
    let source_file_events = events
        .iter()
        .flat_map(|event| {
            let paths = event.paths.as_slice();
            let change = match event.kind {
                EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => {
                    let [from, to] = paths else {
                        return [None, None];
                    };
                    // The original path may no longer exist after a rename.
                    let categorize = if to.is_file() {
                        categorize_file
                    } else {
                        categorize_folder
                    };
                    return [
                        categorize(from, globs, config_path)
                            .map(|kind| (SourceEventKind::Remove(from.clone()), kind)),
                        categorize(to, globs, config_path)
                            .map(|kind| (SourceEventKind::CreateOrModify(to.clone()), kind)),
                    ];
                }
                // Windows reports CreateKind::Any for files and folders.
                EventKind::Create(_) => paths
                    .first()
                    .and_then(|path| process_create_or_modify(globs, config_path, path)),
                EventKind::Modify(kind) => process_modify_event(globs, config_path, kind, paths),
                EventKind::Remove(kind) => process_remove_event(globs, config_path, kind, paths),
                EventKind::Any => process_modify_event(globs, config_path, ModifyKind::Any, paths),
                EventKind::Access(_) | EventKind::Other => None,
            };
            [change, None]
        })
        .flatten()
        .collect::<Vec<_>>();
    if source_file_events.is_empty() {
        None
    } else {
        source_file_events.wrap_some()
    }
}

fn process_modify_event(
    globs: &ProjectGlobs,
    config_path: &Path,
    modify_kind: ModifyKind,
    paths: &[PathBuf],
) -> Option<SourceFileEvent> {
    match modify_kind {
        ModifyKind::Data(_) => {
            let path = paths.first()?;
            categorize_file(path, globs, config_path)
                .map(|kind| (SourceEventKind::CreateOrModify(path.clone()), kind))
        }
        ModifyKind::Any => {
            let path = paths.first()?;
            if path.exists() {
                process_create_or_modify(globs, config_path, path)
            } else {
                process_remove_path(globs, config_path, path)
            }
        }
        ModifyKind::Name(RenameMode::Any) => {
            let path = paths.first()?;
            if path.exists() {
                process_create_or_modify(globs, config_path, path)
            } else {
                process_remove_path(globs, config_path, path)
            }
        }
        ModifyKind::Name(RenameMode::From) => paths
            .first()
            .and_then(|path| process_remove_path(globs, config_path, path)),
        ModifyKind::Name(RenameMode::To) => paths
            .first()
            .and_then(|path| process_create_or_modify(globs, config_path, path)),
        _ => None,
    }
}

fn process_remove_event(
    globs: &ProjectGlobs,
    config_path: &Path,
    remove_kind: RemoveKind,
    paths: &[PathBuf],
) -> Option<SourceFileEvent> {
    let path = paths.first()?;
    let kind = match remove_kind {
        RemoveKind::File => categorize_file(path, globs, config_path)?,
        RemoveKind::Folder => categorize_folder(path, globs, config_path)?,
        RemoveKind::Any => categorize_path(path, globs, config_path)?,
        RemoveKind::Other => return None,
    };
    (SourceEventKind::Remove(path.clone()), kind).wrap_some()
}

fn process_create_or_modify(
    globs: &ProjectGlobs,
    config_path: &Path,
    path: &Path,
) -> Option<SourceFileEvent> {
    categorize_path(path, globs, config_path)
        .map(|kind| (SourceEventKind::CreateOrModify(path.to_owned()), kind))
}

fn process_remove_path(
    globs: &ProjectGlobs,
    config_path: &Path,
    path: &Path,
) -> Option<SourceFileEvent> {
    categorize_path(path, globs, config_path)
        .map(|kind| (SourceEventKind::Remove(path.to_owned()), kind))
}

fn categorize_path(
    path: &Path,
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<ChangedFileKind> {
    if path.is_file() {
        categorize_file(path, globs, config_path)
    } else {
        categorize_folder(path, globs, config_path)
    }
}

fn categorize_file(
    path: &Path,
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<ChangedFileKind> {
    if path == config_path {
        return ChangedFileKind::Config.wrap_some();
    }
    let config_directory = config_path.parent()?;
    if globs.is_in_artifact_folder(path, config_directory) {
        return None;
    }
    let relative = path.strip_prefix(config_directory).ok()?;
    if globs.source_files.contains(relative) {
        ChangedFileKind::File.wrap_some()
    } else {
        None
    }
}

fn categorize_folder(
    path: &Path,
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<ChangedFileKind> {
    if path == config_path {
        return ChangedFileKind::Config.wrap_some();
    }
    let config_directory = config_path.parent()?;
    if globs.is_in_artifact_folder(path, config_directory) {
        return None;
    }
    if path.starts_with(config_directory) {
        ChangedFileKind::Folder.wrap_some()
    } else {
        None
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Symlinks {
    Follow,
    Skip,
}

pub(crate) fn visit_source_paths(
    config_path: &Path,
    directory: &Path,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    mut visit: impl FnMut(Result<PathBuf, ReadFileError>),
) {
    visit_files(directory, directory, globs, symlinks, &mut |result| {
        let path = match result {
            Ok(entry) => entry.path(),
            Err(error) => return visit(error.wrap_err()),
        };
        if let Some(ChangedFileKind::File) = categorize_file(path.reference(), globs, config_path) {
            visit(path.wrap_ok());
        }
    });
}

fn visit_files(
    dir: &Path,
    config_directory: &Path,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    visit: &mut dyn FnMut(Result<std::fs::DirEntry, ReadFileError>),
) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => return visit(read_file_error(dir, error).wrap_err()),
    };
    entries.for_each(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return visit(read_file_error(dir, error).wrap_err()),
        };
        let path = entry.path();
        if matches!(symlinks, Symlinks::Skip) && path.is_symlink() {
            return;
        }
        if !path.is_dir() {
            visit(entry.wrap_ok());
        } else if !globs.is_in_artifact_folder(path.reference(), config_directory) {
            visit_files(path.reference(), config_directory, globs, symlinks, visit);
        }
    });
}

fn rescan<TProfile: CompilationProfile>(
    event_tx: &UnboundedSender<IsographEvent>,
    config_directory: &Path,
    config_path: &Path,
    globs: &ProjectGlobs,
    path: PathBuf,
) {
    let mut scan = DiskScanEvent {
        complete_subtree: path.clone().wrap_some(),
        files: Vec::new(),
    };
    let mut read = |entry: Result<PathBuf, ReadFileError>| {
        let file = match entry {
            Ok(file) => file,
            Err(error) => {
                warn!(%error, "walk");
                scan.complete_subtree = None;
                return;
            }
        };
        if file == config_path {
            return;
        }
        match read_source_file::<TProfile>(config_directory, globs, file.reference()) {
            Ok(Some((path, text))) => scan.files.push((path, text.wrap_some())),
            Ok(None) | Err(ReadFileError::NotFound(_)) => {}
            Err(ReadFileError::Unreadable(error)) => {
                if error.path.is_file() {
                    scan.files.push((error.path.clone(), None));
                } else {
                    scan.complete_subtree = None;
                }
                warn_unreadable(error);
            }
        }
    };
    if path.is_dir() {
        visit_files(
            path.reference(),
            config_directory,
            globs,
            Symlinks::Follow,
            &mut |entry| {
                read(entry.map(|entry| entry.path()));
            },
        );
    } else {
        read(path.wrap_ok());
    }
    let _ = event_tx.send(scan.to());
}

fn post_file<TProfile: CompilationProfile>(
    event_tx: &UnboundedSender<IsographEvent>,
    config_directory: &Path,
    globs: &ProjectGlobs,
    path: &Path,
) {
    match read_source_file::<TProfile>(config_directory, globs, path) {
        Ok(Some((path, contents))) => {
            debug!(path = %path.display(), bytes = contents.len(), "disk present");
            post(
                event_tx,
                DiskChanged::File(DiskFileChanged {
                    path,
                    presence: Presence::Present(contents),
                }),
            );
        }
        Ok(None) => {}
        Err(ReadFileError::NotFound(path)) => post_file_absent(event_tx, path.reference()),
        Err(ReadFileError::Unreadable(error)) => warn_unreadable(error),
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadFileError {
    #[error("{} does not exist", .0.display())]
    NotFound(PathBuf),
    #[error("{0}")]
    Unreadable(UnreadableFileError),
}

/// An I/O error other than `NotFound`, after which it is unknown whether a file
/// exists at the path.
#[derive(Debug, thiserror::Error)]
#[error("could not read {}: {error}", .path.display())]
pub(crate) struct UnreadableFileError {
    path: PathBuf,
    error: std::io::Error,
}

fn read_file_error(path: &Path, error: std::io::Error) -> ReadFileError {
    match error.kind() {
        std::io::ErrorKind::NotFound => ReadFileError::NotFound(path.to_owned()),
        _ => ReadFileError::Unreadable(UnreadableFileError {
            path: path.to_owned(),
            error,
        }),
    }
}

fn warn_unreadable(error: UnreadableFileError) {
    warn!(
        error = %error.error,
        path = %error.path.display(),
        "could not read; keeping the last text read"
    );
}

/// Returns `None` when `path` is not a source file.
pub(crate) fn read_source_file<TProfile: CompilationProfile>(
    config_directory: &Path,
    globs: &ProjectGlobs,
    path: &Path,
) -> Result<Option<(PathBuf, String)>, ReadFileError> {
    let path = path
        .canonicalize()
        .map_err(|error| read_file_error(path, error))?;
    let metadata = std::fs::metadata(path.reference())
        .map_err(|error| read_file_error(path.reference(), error))?;
    if !metadata.is_file() {
        return None.wrap_ok();
    }
    if path.to_str().is_none() {
        warn!(path = %path.display(), "skipping non-UTF8 path");
        return None.wrap_ok();
    }
    if globs.is_in_artifact_folder(path.reference(), config_directory) {
        return None.wrap_ok();
    }
    let Some(relative) = pathdiff::diff_paths(path.reference(), config_directory) else {
        return None.wrap_ok();
    };
    match globs.should_include_source_file::<TProfile>(relative.reference()) {
        IncludeFile::Skip => return None.wrap_ok(),
        IncludeFile::Include => {}
    }
    let contents = std::fs::read_to_string(path.reference())
        .map_err(|error| read_file_error(path.reference(), error))?;
    (path, contents).wrap_some().wrap_ok()
}

/// Returns the canonical path of `path`, or `path` itself when nothing exists
/// there and `path` is absolute. Returns `None` when `path` is relative or not
/// UTF-8.
fn gone_path(path: &Path) -> Result<Option<PathBuf>, UnreadableFileError> {
    let path = match path.canonicalize() {
        Ok(path) => path.wrap_some(),
        Err(error) => match read_file_error(path, error) {
            ReadFileError::NotFound(path) => path.is_absolute().to_option().map(|()| path),
            ReadFileError::Unreadable(error) => return error.wrap_err(),
        },
    };
    path.and_then(|path| {
        if path.to_str().is_none() {
            warn!(path = %path.display(), "skipping non-UTF8 path");
            None
        } else {
            path.wrap_some()
        }
    })
    .wrap_ok()
}

fn post_file_absent(event_tx: &UnboundedSender<IsographEvent>, path: &Path) {
    match gone_path(path) {
        Ok(Some(path)) => post(
            event_tx,
            DiskChanged::File(DiskFileChanged {
                path,
                presence: Presence::Absent,
            }),
        ),
        Ok(None) => {}
        Err(error) => warn_unreadable(error),
    }
}

fn post_folder_removed(event_tx: &UnboundedSender<IsographEvent>, path: &Path) {
    match gone_path(path) {
        Ok(Some(path)) => post(event_tx, DiskChanged::FolderRemoved(FolderRemoved { path })),
        Ok(None) => {}
        Err(error) => warn_unreadable(error),
    }
}

fn post(event_tx: &UnboundedSender<IsographEvent>, change: DiskChanged) {
    let _ = event_tx.send(crate::event::InternalEvent::DiskChanged(change).to());
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use intern::string_key::Intern;
    use isograph_compiler::{CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction};
    use isograph_config::ISOGRAPH_FOLDER;
    use notify::{
        Event, EventKind,
        event::{DataChange, ModifyKind, RenameMode},
    };
    use notify_debouncer_full::DebouncedEvent;
    use prelude::Postfix;
    use thiserror::Error;
    use tokio::sync::mpsc::unbounded_channel;

    use super::{
        ChangedFileKind, Globs, ProjectGlobs, SourceEventKind, apply, categorize_and_filter_events,
        categorize_folder, start,
    };
    use crate::event::{DiskChanged, DiskFileChanged, InternalEvent, IsographEvent, Presence};
    use crate::state::{IsographState, handle};

    #[derive(Clone, Debug, PartialEq, Eq, Error)]
    #[error("in host")]
    struct InHostError;

    struct InHost;

    impl HostLanguage for InHost {
        type Error = InHostError;
        type LiteralContext = ();

        fn extract_iso_literals_from_text(
            _path: &Path,
            _contents: &str,
        ) -> Vec<IsoLiteralExtraction<Self>> {
            Vec::new()
        }

        fn extract_iso_literals_for_formatting(
            _path: &Path,
            _contents: &str,
        ) -> common_lang_types::DiagnosticResult<Vec<isograph_compiler::FileSpan>> {
            Vec::new().wrap_ok()
        }

        fn literal_errors(
            _extraction: &IsoLiteralExtraction<Self>,
            _parsed: &isograph_parser::ParsedIsoLiteral,
        ) -> Vec<isograph_compiler::WithFileSpan<Self::Error>> {
            Vec::new()
        }

        fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
            _db: &isograph_compiler::IsographDb<TProfile>,
            _client: isograph_compiler::ClientId,
        ) -> common_lang_types::DiagnosticResult<Vec<&(isograph_compiler::ArtifactPath, String)>>
        {
            Vec::new().wrap_ok()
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

    fn interned(s: &str) -> common_lang_types::RelativePathToSourceFile {
        s.intern().to()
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
        config_path: PathBuf,
        config_directory: PathBuf,
        state: IsographState<InHostProfile>,
        event_tx: tokio::sync::mpsc::UnboundedSender<IsographEvent>,
        event_rx: tokio::sync::mpsc::UnboundedReceiver<IsographEvent>,
        globs: ProjectGlobs,
    }

    impl Harness {
        fn new(source_files: &[&str]) -> Self {
            Self::with_output(source_files, None)
        }

        fn with_output(source_files: &[&str], output_directory: Option<&Path>) -> Self {
            let dir = tempfile::tempdir().expect("a test can create a temp directory");
            let config_path = dir.path().join("isograph.config.json");
            std::fs::write(config_path.reference(), "{}\n").expect("a test can write a config");
            let config_path = config_path.canonicalize().expect("the config exists");
            let config_directory = config_path
                .parent()
                .expect("a config file path has a parent directory")
                .to_owned();
            let state = IsographState::<InHostProfile>::for_test(
                config_directory.reference(),
                source_files,
                output_directory,
            );
            let globs = state.globs.clone();
            let (event_tx, event_rx) = unbounded_channel();
            Self {
                _dir: dir,
                config_path,
                config_directory,
                state,
                event_tx,
                event_rx,
                globs,
            }
        }

        fn abs(&self, relative: &str) -> PathBuf {
            self.config_directory.join(relative)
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

        fn ingest(&mut self, events: Vec<super::SourceFileEvent>) {
            apply::<InHostProfile>(
                self.event_tx.reference(),
                self.config_directory.reference(),
                self.config_path.reference(),
                events,
                self.globs.reference(),
            );
            std::iter::from_fn(|| self.event_rx.try_recv().ok()).for_each(|event| {
                handle(&mut self.state, event);
            });
        }

        /// Returns the disk changes that `apply` sends for `events`, without
        /// handling them. `apply` sends on an unbounded channel before it
        /// returns, so every change is already queued.
        fn posted(&mut self, events: Vec<super::SourceFileEvent>) -> Vec<DiskChanged> {
            apply::<InHostProfile>(
                self.event_tx.reference(),
                self.config_directory.reference(),
                self.config_path.reference(),
                events,
                self.globs.reference(),
            );
            std::iter::from_fn(|| self.event_rx.try_recv().ok())
                .map(|event| {
                    let IsographEvent::Internal(InternalEvent::DiskChanged(change)) = event else {
                        panic!("apply posts only disk changes, got {event:?}");
                    };
                    change
                })
                .collect()
        }
    }

    #[test]
    fn globs_last_match_wins_and_empty_contains_nothing() {
        let ts = Globs::parse(&["src/**/*.ts".to_owned()]).expect("valid glob");
        assert!(ts.contains(Path::new("src/a.ts")));
        assert!(!ts.contains(Path::new("src/a.tsx")));
        assert!(!ts.contains(Path::new("lib/a.ts")));
        let with_exclude =
            Globs::parse(&["src/**/*.ts".to_owned(), "!src/**/*.test.ts".to_owned()])
                .expect("valid glob");
        assert!(with_exclude.contains(Path::new("src/a.ts")));
        assert!(!with_exclude.contains(Path::new("src/a.test.ts")));
        let empty = Globs::parse(&[]).expect("empty is valid");
        assert!(!empty.contains(Path::new("src/a.ts")));
        let inn = Globs::parse(&["src/**/*.in".to_owned()]).expect("valid glob");
        assert!(inn.contains(Path::new("src/a.in")));
        assert!(!inn.contains(Path::new("src")));
    }

    #[test]
    fn folder_src_under_the_config_directory_is_a_source_folder() {
        let globs = ProjectGlobs::parse(&["src/**/*.in".to_owned()], None).expect("valid glob");
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config_path = dir.path().join("isograph.config.json");
        std::fs::write(config_path.reference(), "{}\n").expect("a test can write a config");
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.reference()).expect("a test can create src");
        assert_eq!(
            categorize_folder(src.reference(), globs.reference(), config_path.reference()),
            ChangedFileKind::Folder.wrap_some()
        );
    }

    #[test]
    fn create_of_a_matching_file_interns_it_and_a_non_matching_file_does_not() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        let a = h.abs("src/a.in");
        let b = h.abs("src/b.rs");
        h.ingest((SourceEventKind::CreateOrModify(a), ChangedFileKind::File).wrap_vec());
        h.ingest((SourceEventKind::CreateOrModify(b), ChangedFileKind::File).wrap_vec());
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
        assert!(contents(h.state.reference(), "src/b.rs").is_none());
    }

    #[test]
    fn create_of_the_config_path_is_not_a_disk_changed() {
        let mut h = Harness::new(&["**/*.in"]);
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.config_path.clone()),
                ChangedFileKind::Config,
            )
                .wrap_vec(),
        );
        assert!(h.state.db.get_disk_file_map().untracked().0.is_empty());
    }

    #[test]
    fn create_of_folder_src_interns_matching_files_inside() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        let src = h.abs("src");
        h.ingest(
            (
                SourceEventKind::CreateOrModify(src),
                ChangedFileKind::Folder,
            )
                .wrap_vec(),
        );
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
        h.ingest(
            (
                SourceEventKind::CreateOrModify(a.clone()),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        h.ingest((SourceEventKind::Remove(a), ChangedFileKind::File).wrap_vec());
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn remove_of_folder_src_is_folder_removed() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        let src = h.abs("src");
        h.ingest((SourceEventKind::CreateOrModify(a), ChangedFileKind::File).wrap_vec());
        h.ingest((SourceEventKind::Remove(src), ChangedFileKind::Folder).wrap_vec());
        assert!(contents(h.state.reference(), "src/a.in").is_none());
    }

    #[test]
    fn rename_file_is_absent_of_from_then_present_of_to() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let from = h.abs("src/a.in");
        let to = h.abs("src/b.in");
        h.ingest(
            (
                SourceEventKind::CreateOrModify(from.clone()),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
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
        h.ingest(
            (
                SourceEventKind::CreateOrModify(from.clone()),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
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
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.abs("src/a.in")),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        h.rename(from, to);
        assert!(contents(h.state.reference(), "src/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "dst/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn empty_source_files_boot_posts_nothing() {
        let h = Harness::new(&[]);
        h.write("src/a.in", "a");
        let (watch_tx, _watch_rx) = unbounded_channel();
        let started = start::<InHostProfile>(watch_tx, h.config_path.reference(), h.globs.clone())
            .expect("the watcher starts");
        assert!(started.boot.is_empty());
    }

    #[test]
    fn root_isograph_is_out_of_scope_and_nested_isograph_is_not() {
        let mut h = Harness::new(&["**/*.in"]);
        h.write(&format!("{ISOGRAPH_FOLDER}/a.in"), "skip");
        h.write("src/__isograph/b.in", "keep");
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.abs(&format!("{ISOGRAPH_FOLDER}/a.in"))),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.abs("src/__isograph/b.in")),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        assert!(contents(h.state.reference(), &format!("{ISOGRAPH_FOLDER}/a.in")).is_none());
        assert_eq!(
            contents(h.state.reference(), "src/__isograph/b.in").as_deref(),
            "keep".wrap_some()
        );
    }

    #[test]
    fn the_output_directorys_isograph_folder_is_out_of_scope_and_the_root_one_is_not() {
        let mut h = Harness::with_output(&["**/*.in"], Path::new("src").wrap_some());
        h.write("src/__isograph/a.in", "skip");
        h.write(&format!("{ISOGRAPH_FOLDER}/b.in"), "keep");
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.abs("src/__isograph/a.in")),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        h.ingest(
            (
                SourceEventKind::CreateOrModify(h.abs(&format!("{ISOGRAPH_FOLDER}/b.in"))),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        assert!(contents(h.state.reference(), "src/__isograph/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), &format!("{ISOGRAPH_FOLDER}/b.in")).as_deref(),
            "keep".wrap_some()
        );
    }

    #[test]
    fn boot_skips_the_output_directorys_isograph_folder() {
        let mut h = Harness::with_output(&["**/*.in"], Path::new("src").wrap_some());
        h.write("src/__isograph/a.in", "skip");
        h.write("src/b.in", "keep");
        let (watch_tx, _watch_rx) = unbounded_channel();
        let started = start::<InHostProfile>(watch_tx, h.config_path.reference(), h.globs.clone())
            .expect("the watcher starts");
        h.ingest(started.boot);
        assert!(contents(h.state.reference(), "src/__isograph/a.in").is_none());
        assert_eq!(
            contents(h.state.reference(), "src/b.in").as_deref(),
            "keep".wrap_some()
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
    fn a_file_that_does_not_exist_posts_file_absent() {
        let mut h = Harness::new(&["src/**/*.in"]);
        let a = h.abs("src/a.in");
        assert_eq!(
            h.posted(
                (
                    SourceEventKind::CreateOrModify(a.clone()),
                    ChangedFileKind::File,
                )
                    .wrap_vec()
            ),
            DiskChanged::File(DiskFileChanged {
                path: a,
                presence: Presence::Absent,
            })
            .wrap_vec()
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_posts_nothing_and_keeps_the_last_text() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        h.ingest(
            (
                SourceEventKind::CreateOrModify(a.clone()),
                ChangedFileKind::File,
            )
                .wrap_vec(),
        );
        std::fs::write(a.reference(), [0xff, 0xfe]).expect("a test can write a file");
        assert_eq!(
            h.posted(
                (
                    SourceEventKind::CreateOrModify(a.clone()),
                    ChangedFileKind::File,
                )
                    .wrap_vec()
            ),
            Vec::new()
        );
        h.ingest((SourceEventKind::CreateOrModify(a), ChangedFileKind::File).wrap_vec());
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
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
            contents(h.state.reference(), "src/a.in").as_deref(),
            "old".wrap_some()
        );
        assert_eq!(
            contents(h.state.reference(), "src/b.in").as_deref(),
            "new".wrap_some()
        );
    }

    #[test]
    fn boot_interns_a_file_written_before_start() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let (watch_tx, _watch_rx) = unbounded_channel();
        let started = start::<InHostProfile>(watch_tx, h.config_path.reference(), h.globs.clone())
            .expect("the watcher starts");
        h.ingest(started.boot);
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn boot_is_not_sent_on_the_watch_channel() {
        let h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let (watch_tx, mut watch_rx) = unbounded_channel();
        let started =
            start::<InHostProfile>(watch_tx.clone(), h.config_path.reference(), h.globs.clone())
                .expect("the watcher starts");
        let [(SourceEventKind::CreateOrModify(path), ChangedFileKind::File)] =
            started.boot.as_slice()
        else {
            panic!(
                "expected one CreateOrModify of src/a.in, got {:?}",
                started.boot
            );
        };
        assert_eq!(path, &h.abs("src/a.in"));
        // The watcher never sends an empty batch.
        watch_tx
            .send(Vec::new())
            .expect("the test holds the receiver");
        let first = watch_rx.blocking_recv().expect("the test holds a sender");
        assert!(
            first.is_empty(),
            "start sent {first:?} on the watch channel"
        );
    }

    #[test]
    fn notify_interns_a_file_written_after_start() {
        let mut h = Harness::new(&["src/**/*.in"]);
        std::fs::create_dir_all(h.abs("src")).expect("a test can create src");
        let (watch_tx, mut watch_rx) = unbounded_channel();
        let _started = start::<InHostProfile>(watch_tx, h.config_path.reference(), h.globs.clone())
            .expect("the watcher starts");
        h.write("src/a.in", "a");
        let events = watch_rx
            .blocking_recv()
            .expect("the watcher holds the sender while it runs");
        h.ingest(events);
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }
}
