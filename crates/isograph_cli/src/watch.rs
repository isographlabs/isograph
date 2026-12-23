use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::Duration;

use globset::Glob;
use isograph_compiler::{
    CompilationProfile, FileMembership, HostLanguage, IncludeFile, IsoSourceKind,
};
use isograph_config::ISOGRAPH_FOLDER;
use notify::event::ModifyKind;
use notify::{EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{
    DebounceEventResult, DebouncedEvent, Debouncer, RecommendedCache, new_debouncer,
};
use prelude::Postfix;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tracing::{debug, info, warn};

use crate::Filesystem;
use crate::discover::LoadError;
use crate::event::{DiskScanEvent, IsographEvent};
use crate::state::{ProjectConfig, ProjectConfigError};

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

#[derive(Debug)]
pub enum SourceFileEvent {
    ReadFile,
    Rescan,
}

pub struct Watcher {
    _debouncer: Debouncer<RecommendedWatcher, RecommendedCache>,
}

pub fn start_if_watching(
    filesystem: Filesystem,
    watch_tx: UnboundedSender<Vec<DebouncedEvent>>,
    config_directory: &Path,
) -> Result<Option<Watcher>, WatchError> {
    match filesystem {
        Filesystem::Injected => None.wrap_ok(),
        Filesystem::Watch => start(watch_tx, config_directory).map(Some),
    }
}

fn start(
    watch_tx: UnboundedSender<Vec<DebouncedEvent>>,
    config_directory: &Path,
) -> Result<Watcher, WatchError> {
    let mut debouncer =
        new_debouncer(
            DEBOUNCE,
            None,
            move |result: DebounceEventResult| match result {
                Ok(events) => {
                    let _ = watch_tx.send(events);
                }
                Err(errors) => errors.iter().for_each(|error| warn!(%error, "notify")),
            },
        )
        .map_err(WatchError::Notify)?;
    debouncer
        .watch(config_directory, RecursiveMode::Recursive)
        .map_err(|source| {
            WatchError::Watch(WatchRoot {
                path: config_directory.to_owned(),
                source,
            })
        })?;
    Watcher {
        _debouncer: debouncer,
    }
    .wrap_ok()
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum LoadProjectError {
    #[error("{0}")]
    Load(#[from] LoadError),
    #[error("{0}")]
    Config(#[from] ProjectConfigError),
    #[error("could not finish loading the config: {0}")]
    Join(#[from] tokio::task::JoinError),
}

/// A JavaScript config runs in a child process. The daemon answers editors
/// while it waits for that process.
pub(crate) async fn load_project(config_path: &Path) -> Result<ProjectConfig, LoadProjectError> {
    let config_path = config_path.to_owned();
    let config =
        tokio::task::spawn_blocking(move || crate::discover::load_config(config_path.reference()))
            .await??;
    ProjectConfig::new(config)?.wrap_ok()
}

/// The batches of file events, in the order they arrive.
pub(crate) struct DiskQueue {
    watch_rx: UnboundedReceiver<Vec<DebouncedEvent>>,
    /// The batches that arrived while the config was loading.
    waiting: VecDeque<Vec<DebouncedEvent>>,
}

impl DiskQueue {
    pub(crate) fn new(watch_rx: UnboundedReceiver<Vec<DebouncedEvent>>) -> Self {
        DiskQueue {
            watch_rx,
            waiting: VecDeque::new(),
        }
    }

    pub(crate) async fn next(&mut self) -> Option<Vec<DebouncedEvent>> {
        match self.waiting.pop_front() {
            Some(events) => events.wrap_some(),
            None => self.watch_rx.recv().await,
        }
    }

    /// Loads the config again when it is edited during the load. A JavaScript
    /// config can run forever, so this does not wait for the earlier load.
    async fn load_latest_project(
        &mut self,
        config_path: &Path,
    ) -> Result<ProjectConfig, LoadProjectError> {
        loop {
            tokio::select! {
                project = load_project(config_path) => return project,
                () = self.config_edited(config_path) => {
                    info!("the config changed while it was loading; loading it again");
                }
            }
        }
    }

    /// Returns `None` when the config's settings are still those of `current`,
    /// and when the config is not valid.
    pub(crate) async fn load_changed_project(
        &mut self,
        config_path: &Path,
        current: &ProjectConfig,
    ) -> Option<ProjectConfig> {
        let project = self
            .load_latest_project(config_path)
            .await
            .map_err(|error| warn!(%error, "keeping the last valid config"))
            .ok()?;
        if project.compiler == current.compiler {
            None
        } else {
            project.wrap_some()
        }
    }

    async fn config_edited(&mut self, config_path: &Path) {
        while let Some(events) = self.watch_rx.recv().await {
            let edit = config_edit(events.as_slice(), config_path).map(drop);
            self.waiting.push_back(events);
            if edit.is_some() {
                return;
            }
        }
        std::future::pending::<()>().await;
    }
}

fn config_edit<'a>(events: &'a [DebouncedEvent], config_path: &Path) -> Option<&'a DebouncedEvent> {
    events.iter().find(|event| {
        // Loading the config can itself cause an access event.
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event.paths.iter().any(|path| path == config_path))
    })
}

/// Returns `None` when `events` do not touch the config, when the config's
/// settings are still those of `current`, and when the config is not valid.
pub(crate) async fn changed_project(
    events: &[DebouncedEvent],
    queue: &mut DiskQueue,
    config_path: &Path,
    current: &ProjectConfig,
) -> Option<ProjectConfig> {
    config_edit(events, config_path)?;
    queue.load_changed_project(config_path, current).await
}

/// Reads every source file in the project.
pub(crate) fn scan_project<TProfile: CompilationProfile>(
    config_directory: &Path,
    config_path: &Path,
    globs: &ProjectGlobs,
    mut on_unreadable: impl FnMut(UnreadableFileError),
) -> DiskScanEvent {
    let mut scan = DiskScanEvent {
        complete_subtrees: BTreeSet::from([config_directory.to_owned()]),
        files: Vec::new(),
    };
    visit_source_paths(
        config_path,
        config_directory,
        globs,
        Symlinks::Follow,
        |entry| {
            let file = entry.and_then(|path| {
                read_source_file::<TProfile>(config_directory, globs, path.reference())
            });
            match file {
                Ok(Some((path, text))) => {
                    debug!(path = %path.display(), bytes = text.len(), "disk present");
                    scan.files.push((path, text.wrap_some()));
                }
                Ok(None) | Err(ReadFileError::NotFound(_)) => {}
                Err(ReadFileError::Unreadable(error)) => {
                    scan_unreadable(&mut scan, config_directory, error.reference());
                    on_unreadable(error);
                }
            }
        },
    );
    info!(n = scan.files.len(), "scan finished");
    scan
}

/// An unreadable file counts as present. An unreadable directory leaves the
/// files under `root` unknown.
fn scan_unreadable(scan: &mut DiskScanEvent, root: &Path, error: &UnreadableFileError) {
    if error.path.is_file() {
        scan.files.push((error.path.clone(), None));
    } else {
        scan.complete_subtrees.remove(root);
    }
}

pub fn apply<TProfile: CompilationProfile>(
    event_tx: &UnboundedSender<IsographEvent>,
    config_directory: &Path,
    config_path: &Path,
    events: BTreeMap<PathBuf, SourceFileEvent>,
    globs: &ProjectGlobs,
) {
    let mut scan = DiskScanEvent::default();
    for (path, action) in events {
        // Path ordering puts each directory before its children.
        if path
            .ancestors()
            .skip(1)
            .any(|parent| scan.complete_subtrees.contains(parent))
        {
            continue;
        }
        rescan::<TProfile>(
            &mut scan,
            config_directory,
            config_path,
            globs,
            path.reference(),
            action,
        );
    }
    if !scan.complete_subtrees.is_empty() || !scan.files.is_empty() {
        let _ = event_tx.send(scan.to());
    }
}

#[derive(Clone, Debug)]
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
#[derive(Clone, Debug)]
pub(crate) struct Globs {
    patterns: Vec<GlobPattern>,
}

#[derive(Clone, Debug)]
struct GlobPattern {
    exclude: ExcludeGlob,
    matcher: globset::GlobMatcher,
}

#[derive(Clone, Copy, Debug)]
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

pub(crate) fn categorize_and_filter_events(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<BTreeMap<PathBuf, SourceFileEvent>> {
    let directory = config_path.parent()?;
    if events.iter().any(|event| event.need_rescan()) {
        return BTreeMap::from([(directory.to_owned(), SourceFileEvent::Rescan)]).wrap_some();
    }
    let mut changes = BTreeMap::new();
    for event in events {
        for path in &event.paths {
            let Ok(relative) = path.strip_prefix(directory) else {
                continue;
            };
            if path == config_path
                || path.to_str().is_none()
                || globs.is_in_artifact_folder(path, directory)
            {
                continue;
            }
            match event.kind {
                EventKind::Access(_)
                | EventKind::Other
                | EventKind::Modify(ModifyKind::Metadata(_) | ModifyKind::Other) => continue,
                // A replacement can change a directory into a file even
                // when the new file does not match a source glob.
                EventKind::Any
                | EventKind::Create(_)
                | EventKind::Remove(_)
                | EventKind::Modify(ModifyKind::Name(_) | ModifyKind::Any) => {
                    changes.insert(path.clone(), SourceFileEvent::Rescan);
                }
                EventKind::Modify(ModifyKind::Data(_)) => {
                    if !globs.source_files.contains(relative) {
                        continue;
                    }
                    changes
                        .entry(path.clone())
                        .or_insert(SourceFileEvent::ReadFile);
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
        if path != config_path
            && !globs.is_in_artifact_folder(path.reference(), directory)
            && path
                .strip_prefix(directory)
                .is_ok_and(|relative| globs.source_files.contains(relative))
        {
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
    scan: &mut DiskScanEvent,
    config_directory: &Path,
    config_path: &Path,
    globs: &ProjectGlobs,
    path: &Path,
    action: SourceFileEvent,
) {
    if matches!(action, SourceFileEvent::Rescan) {
        scan.complete_subtrees.insert(path.to_owned());
    }
    let mut read = |entry: Result<&Path, ReadFileError>| {
        let file = match entry {
            Ok(file) => file,
            Err(error) => {
                warn!(%error, "walk");
                scan.complete_subtrees.remove(path);
                return;
            }
        };
        if file == config_path {
            return;
        }
        match read_source_file::<TProfile>(config_directory, globs, file) {
            Ok(Some((path, text))) => {
                debug!(path = %path.display(), bytes = text.len(), "disk present");
                scan.files.push((path, text.wrap_some()));
            }
            Ok(None) => {}
            Err(ReadFileError::NotFound(_)) => {
                if matches!(action, SourceFileEvent::ReadFile) {
                    scan.complete_subtrees.insert(path.to_owned());
                }
            }
            Err(ReadFileError::Unreadable(error)) => {
                scan_unreadable(scan, path, error.reference());
                warn_unreadable(error);
            }
        }
    };
    if matches!(action, SourceFileEvent::Rescan) && path.is_dir() {
        visit_files(
            path,
            config_directory,
            globs,
            Symlinks::Follow,
            &mut |entry| match entry {
                Ok(entry) => read(entry.path().as_path().wrap_ok()),
                Err(error) => read(error.wrap_err()),
            },
        );
    } else {
        read(path.wrap_ok());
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

pub(crate) fn warn_unreadable(error: UnreadableFileError) {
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use intern::string_key::Intern;
    use isograph_compiler::{CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction};
    use isograph_config::ISOGRAPH_FOLDER;
    use notify::{
        Event, EventKind,
        event::{CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode},
    };
    use notify_debouncer_full::DebouncedEvent;
    use prelude::Postfix;
    use thiserror::Error;
    use tokio::sync::mpsc::unbounded_channel;

    use super::{
        DiskQueue, Globs, ProjectGlobs, SourceFileEvent, apply, categorize_and_filter_events,
        changed_project, scan_project, start,
    };
    use crate::event::IsographEvent;
    use crate::state::{IsographState, ProjectConfig, handle};
    use pico::Database;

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

        fn config_event(&self) -> Vec<DebouncedEvent> {
            let event = Event::new(EventKind::Any).add_path(self.config_path.clone());
            DebouncedEvent::new(event, Instant::now()).wrap_vec()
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

        fn ingest(&mut self, events: BTreeMap<PathBuf, SourceFileEvent>) {
            if let Some(event) = self.posted(events) {
                handle(&mut self.state, event);
            }
        }

        fn project(&self) -> ProjectConfig {
            ProjectConfig {
                globs: self.globs.clone(),
                compiler: self
                    .state
                    .db
                    .get_singleton::<isograph_compiler::CompilerConfig>()
                    .expect("the state has a config")
                    .clone(),
            }
        }

        fn boot(&mut self) {
            let scan = scan_project::<InHostProfile>(
                self.config_directory.reference(),
                self.config_path.reference(),
                self.globs.reference(),
                super::warn_unreadable,
            );
            handle(&mut self.state, scan.to());
        }

        fn posted(&mut self, events: BTreeMap<PathBuf, SourceFileEvent>) -> Option<IsographEvent> {
            apply::<InHostProfile>(
                self.event_tx.reference(),
                self.config_directory.reference(),
                self.config_path.reference(),
                events,
                self.globs.reference(),
            );
            let event = self.event_rx.try_recv().ok();
            assert!(self.event_rx.is_empty(), "a batch posts at most one event");
            event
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
        let event = Event::new(EventKind::Any).add_path(src.clone());
        let changes = categorize_and_filter_events(
            &[DebouncedEvent::new(event, Instant::now())],
            globs.reference(),
            config_path.reference(),
        )
        .expect("src is inside the project");
        assert!(matches!(
            changes.get(src.reference()),
            Some(SourceFileEvent::Rescan)
        ));
    }

    #[test]
    fn create_of_a_matching_file_interns_it_and_a_non_matching_file_does_not() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        let a = h.abs("src/a.in");
        let b = h.abs("src/b.rs");
        h.ingest(BTreeMap::from([(a, SourceFileEvent::ReadFile)]));
        h.ingest(BTreeMap::from([(b, SourceFileEvent::ReadFile)]));
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
        assert!(contents(h.state.reference(), "src/b.rs").is_none());
    }

    #[test]
    fn create_of_the_config_path_is_not_a_disk_changed() {
        let mut h = Harness::new(&["**/*.in"]);
        h.ingest_event(Event::new(EventKind::Any).add_path(h.config_path.clone()));
        assert!(h.state.db.get_disk_file_map().untracked().0.is_empty());
    }

    #[test]
    fn create_of_folder_src_interns_matching_files_inside() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        let src = h.abs("src");
        h.ingest(BTreeMap::from([(src, SourceFileEvent::Rescan)]));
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
        h.ingest(BTreeMap::from([(a.clone(), SourceFileEvent::ReadFile)]));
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
        let a = h.abs("src/a.in");
        let src = h.abs("src");
        h.ingest(BTreeMap::from([(a, SourceFileEvent::ReadFile)]));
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
        h.ingest(BTreeMap::from([(from.clone(), SourceFileEvent::ReadFile)]));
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
        h.ingest(BTreeMap::from([(from.clone(), SourceFileEvent::ReadFile)]));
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
            h.abs("src/a.in"),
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
    fn empty_source_files_boot_reads_nothing() {
        let mut h = Harness::new(&[]);
        h.write("src/a.in", "a");
        h.boot();
        assert!(h.state.db.get_disk_file_map().untracked().0.is_empty());
    }

    #[test]
    fn root_isograph_is_out_of_scope_and_nested_isograph_is_not() {
        let mut h = Harness::new(&["**/*.in"]);
        h.write(&format!("{ISOGRAPH_FOLDER}/a.in"), "skip");
        h.write("src/__isograph/b.in", "keep");
        h.ingest(BTreeMap::from([(
            h.abs(&format!("{ISOGRAPH_FOLDER}/a.in")),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            h.abs("src/__isograph/b.in"),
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
        let mut h = Harness::with_output(&["**/*.in"], Path::new("src").wrap_some());
        h.write("src/__isograph/a.in", "skip");
        h.write(&format!("{ISOGRAPH_FOLDER}/b.in"), "keep");
        h.ingest(BTreeMap::from([(
            h.abs("src/__isograph/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            h.abs(&format!("{ISOGRAPH_FOLDER}/b.in")),
            SourceFileEvent::ReadFile,
        )]));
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
        h.boot();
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
    fn a_content_edit_needs_no_subtree_reconciliation() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "new");
        let edit = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Content)))
            .add_path(h.abs("src/a.in"));
        let changes = categorize_and_filter_events(
            &[DebouncedEvent::new(edit, Instant::now())],
            h.globs.reference(),
            h.config_path.reference(),
        )
        .expect("the edited file is a source");
        assert!(
            matches!(h.posted(changes), Some(IsographEvent::DiskScan(scan)) if scan.complete_subtrees.is_empty())
        );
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
        let event = h.posted(changes).expect("the directories were scanned");
        assert!(matches!(event, IsographEvent::DiskScan(ref scan) if scan.files.len() == 1));
        handle(&mut h.state, event);
        assert!(contents(h.state.reference(), "src/a/old.in").is_none());
        assert!(contents(h.state.reference(), "src/b/old.in").is_none());
        assert!(contents(h.state.reference(), "src/ab/old.in").is_some());
        assert_eq!(
            contents(h.state.reference(), "src/a/new.in").as_deref(),
            "new".wrap_some()
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_posts_nothing_and_keeps_the_last_text() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        h.ingest(BTreeMap::from([(a.clone(), SourceFileEvent::ReadFile)]));
        std::fs::write(a.reference(), [0xff, 0xfe]).expect("a test can write a file");
        h.ingest(BTreeMap::from([(a, SourceFileEvent::ReadFile)]));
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
        h.boot();
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    #[test]
    fn notify_interns_a_file_written_after_start() {
        let mut h = Harness::new(&["src/**/*.in"]);
        std::fs::create_dir_all(h.abs("src")).expect("a test can create src");
        let (watch_tx, mut watch_rx) = unbounded_channel();
        let _watcher = start(watch_tx, h.config_directory.reference()).expect("the watcher starts");
        h.write("src/a.in", "a");
        while contents(h.state.reference(), "src/a.in").is_none() {
            let events = watch_rx
                .blocking_recv()
                .expect("the watcher holds the sender while it runs");
            let changes = categorize_and_filter_events(
                events.as_slice(),
                h.globs.reference(),
                h.config_path.reference(),
            );
            h.ingest(changes.unwrap_or_default());
        }
    }

    #[tokio::test]
    async fn the_watcher_reports_a_config_edit_made_before_the_config_is_read() {
        let h = Harness::new(&[]);
        let (watch_tx, watch_rx) = unbounded_channel();
        let _watcher = start(watch_tx, h.config_directory.reference()).expect("the watcher starts");
        h.write("isograph.config.json", r#"{"source_files":["src/**"]}"#);
        let stale = h.project();
        let mut queue = DiskQueue::new(watch_rx);
        let changed = loop {
            let events = queue
                .next()
                .await
                .expect("the watcher holds the sender while it runs");
            let changed = changed_project(
                events.as_slice(),
                &mut queue,
                h.config_path.reference(),
                stale.reference(),
            )
            .await;
            if let Some(changed) = changed {
                break changed;
            }
        };
        assert_eq!(changed.compiler.source_files, ["src/**"]);
    }

    async fn after_config_edit(h: &Harness, text: &str) -> Option<ProjectConfig> {
        h.write("isograph.config.json", text);
        changed_project(
            h.config_event().as_slice(),
            &mut DiskQueue::new(unbounded_channel().1),
            h.config_path.reference(),
            h.project().reference(),
        )
        .await
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_config_edit_replaces_a_load_that_does_not_finish() {
        let h = Harness::new(&[]);
        std::fs::remove_file(h.config_path.reference()).expect("the harness wrote a config");
        let status = std::process::Command::new("mkfifo")
            .arg(h.config_path.reference())
            .status()
            .expect("unix has mkfifo");
        assert!(status.success());
        let (watch_tx, watch_rx) = unbounded_channel();
        let mut queue = DiskQueue::new(watch_rx);
        let events = h.config_event();
        let current = h.project();
        let changed = changed_project(
            events.as_slice(),
            &mut queue,
            h.config_path.reference(),
            current.reference(),
        );
        let edit = async {
            let pipe = h.config_path.clone();
            // The open returns once the first load is reading the pipe.
            let writer = tokio::task::spawn_blocking(move || {
                std::fs::OpenOptions::new().write(true).open(pipe)
            })
            .await
            .expect("the open does not panic")
            .expect("the test owns the pipe");
            std::fs::remove_file(h.config_path.reference()).expect("the test made the pipe");
            h.write("isograph.config.json", r#"{"source_files":["src/**"]}"#);
            watch_tx
                .send(h.config_event())
                .expect("the queue is receiving");
            writer
        };
        let (changed, _writer) = tokio::join!(changed, edit);
        let changed = changed.expect("the edit changes a setting");
        assert_eq!(changed.compiler.source_files, ["src/**"]);
        assert!(queue.next().await.is_some(), "the edit's batch still waits");
    }

    #[tokio::test]
    async fn an_invalid_config_edit_keeps_the_last_valid_config() {
        let h = Harness::new(&["src/**"]);
        assert!(after_config_edit(h.reference(), "{").await.is_none());
        assert!(
            after_config_edit(h.reference(), r#"{"source_files":["["]}"#)
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn an_edit_that_changes_no_setting_is_not_a_config_change() {
        let h = Harness::new(&["src/**"]);
        let config = r#"{ "$schema": "schema.json", "source_files": ["src/**"] }"#;
        assert!(after_config_edit(h.reference(), config).await.is_none());
    }
}
