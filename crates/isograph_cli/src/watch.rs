use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use common_lang_types::{
    DiagnosticResult, RelativePathToSourceFile, relative_path_from_absolute_and_working_directory,
};
use intern::string_key::Intern;
use isograph_compiler::{CompilationProfile, DirectoryWalk, IncludeFile, ProjectGlobs};
use notify::event::ModifyKind;
use notify::{EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{
    DebounceEventResult, DebouncedEvent, Debouncer, NoCache, new_debouncer_opt,
};
use prelude::Postfix;
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, info, warn};

use crate::Filesystem;
use crate::event::{AfterCompute, ConfigChangedEvent, DiskScanEvent};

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
    Compile(AfterCompute),
}

pub struct Watcher {
    _debouncer: Debouncer<RecommendedWatcher, NoCache>,
}

pub(crate) fn start_if_watching(
    filesystem: Filesystem,
    disk_tx: UnboundedSender<DiskRequest>,
    config_directory: &Path,
) -> Result<Option<Watcher>, WatchError> {
    match filesystem {
        Filesystem::Injected => None.wrap_ok(),
        Filesystem::Watch => start(disk_tx, config_directory).map(Some),
    }
}

fn start(
    disk_tx: UnboundedSender<DiskRequest>,
    config_directory: &Path,
) -> Result<Watcher, WatchError> {
    // On macOS, a cache of file IDs loses the old path of a folder that is
    // moved shortly after its creation.
    let mut debouncer = new_debouncer_opt::<_, RecommendedWatcher, _>(
        DEBOUNCE,
        None,
        move |result: DebounceEventResult| match result {
            Ok(events) => {
                let _ = disk_tx.send(DiskRequest::PathsChanged(events));
            }
            Err(errors) => errors.iter().for_each(|error| warn!(%error, "notify")),
        },
        NoCache,
        notify::Config::default(),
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

/// Loading the config can cause access events, which are not edits.
pub(crate) fn config_edit(events: &[DebouncedEvent], config_path: &Path) -> bool {
    events.iter().any(|event| {
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event.paths.iter().any(|path| path == config_path))
    })
}

/// Reads the config and every source file that its globs match. With
/// `Filesystem::Injected`, it reads only the config.
pub(crate) fn read_project<TProfile: CompilationProfile>(
    filesystem: Filesystem,
    config_path: &Path,
    on_unreadable: impl FnMut(UnreadableFileError),
) -> (ConfigChangedEvent, DiagnosticResult<ProjectGlobs>) {
    let config = crate::discover::read_config(config_path);
    let globs = crate::discover::config_globs(config.reference());
    let scan = match (filesystem, globs.as_ref()) {
        (Filesystem::Watch, Ok(globs)) => {
            scan_project::<TProfile>(config_path, globs, on_unreadable)
        }
        (Filesystem::Injected, _) | (Filesystem::Watch, Err(_)) => DiskScanEvent::default(),
    };
    (ConfigChangedEvent { config, scan }, globs)
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadProjectError {
    #[error("{0}")]
    Read(#[from] UnreadableFileError),
    #[error("could not finish reading the project: {0}")]
    Join(#[from] tokio::task::JoinError),
}

/// Fails when any source file cannot be read. An invalid config is not a
/// failure.
pub(crate) fn try_read_project<TProfile: CompilationProfile>(
    filesystem: Filesystem,
    config_path: &Path,
) -> Result<(ConfigChangedEvent, DiagnosticResult<ProjectGlobs>), ReadProjectError> {
    let mut first_error = None;
    let project = read_project::<TProfile>(filesystem, config_path, |error| {
        first_error.get_or_insert(error);
    });
    match first_error {
        Some(error) => ReadProjectError::Read(error).wrap_err(),
        None => project.wrap_ok(),
    }
}

/// Reads every source file of the project.
fn scan_project<TProfile: CompilationProfile>(
    config_path: &Path,
    globs: &ProjectGlobs,
    on_unreadable: impl FnMut(UnreadableFileError),
) -> DiskScanEvent {
    let scan = scan::<TProfile>(
        config_path,
        globs,
        BTreeMap::from([(PathBuf::new(), SourceFileEvent::Rescan)]),
        on_unreadable,
    );
    info!(n = scan.files.len(), "scan finished");
    scan
}

fn config_directory(config_path: &Path) -> &Path {
    config_path
        .parent()
        .expect("a config file path has a parent directory")
}

/// Reads what changed at the paths of `changes`, which are relative to the
/// config directory.
pub(crate) fn scan<TProfile: CompilationProfile>(
    config_path: &Path,
    globs: &ProjectGlobs,
    changes: BTreeMap<PathBuf, SourceFileEvent>,
    mut on_unreadable: impl FnMut(UnreadableFileError),
) -> DiskScanEvent {
    let config_directory = config_directory(config_path);
    let mut scan = DiskScanEvent::default();
    for (path, action) in changes {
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
            &mut on_unreadable,
        );
    }
    scan
}

pub(crate) fn categorize_and_filter_events(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &Path,
) -> Option<BTreeMap<PathBuf, SourceFileEvent>> {
    let directory = config_path.parent()?;
    if events.iter().any(|event| event.need_rescan()) {
        return BTreeMap::from([(PathBuf::new(), SourceFileEvent::Rescan)]).wrap_some();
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
                    changes.insert(relative.to_owned(), SourceFileEvent::Rescan);
                }
                EventKind::Modify(ModifyKind::Data(_)) => {
                    if !globs.source_files.contains(relative) {
                        continue;
                    }
                    changes
                        .entry(relative.to_owned())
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

/// Returns the paths where something changed in the artifact folder. They are
/// relative to that folder, and the empty path is the folder itself.
pub(crate) fn changed_artifacts(
    events: &[DebouncedEvent],
    globs: &ProjectGlobs,
    config_path: &Path,
) -> BTreeSet<PathBuf> {
    if events.iter().any(|event| event.need_rescan()) {
        return BTreeSet::from([PathBuf::new()]);
    }
    let folder = globs.absolute_artifact_folder(config_directory(config_path));
    // macOS reports the real path if a link leads to the folder.
    let real_folder = folder
        .parent()
        .and_then(|parent| dunce::canonicalize(parent).ok())
        .zip(folder.file_name())
        .map(|(parent, name)| parent.join(name));
    let relative = |path: &Path| {
        std::iter::once(folder.reference())
            .chain(real_folder.as_ref())
            .find_map(|folder| {
                // A folder that is moved is the only path in its event.
                if folder.starts_with(path) {
                    PathBuf::new().wrap_some()
                } else {
                    path.strip_prefix(folder).ok().map(Path::to_owned)
                }
            })
    };
    events
        .iter()
        .flat_map(|event| event.paths.iter().map(move |path| (event.kind, path)))
        .filter_map(|(kind, path)| {
            let relative = relative(path)?;
            match kind {
                EventKind::Access(_) | EventKind::Other => None,
                EventKind::Modify(ModifyKind::Name(_)) => relative.wrap_some(),
                // Windows also reports the folder of each changed file.
                EventKind::Modify(_) if path.is_dir() => None,
                EventKind::Any
                | EventKind::Create(_)
                | EventKind::Remove(_)
                | EventKind::Modify(_) => relative.wrap_some(),
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(crate) enum Symlinks {
    Follow,
    Skip,
}

/// Visits the source paths in `folder`, which is `config_directory` or a folder
/// in it.
pub(crate) fn visit_source_paths(
    config_path: &Path,
    config_directory: &Path,
    folder: &Path,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    mut visit: impl FnMut(Result<PathBuf, ReadFileError>),
) {
    visit_files(folder, config_directory, globs, symlinks, &mut |result| {
        let path = match result {
            Ok(entry) => entry.path(),
            Err(error) => return visit(error.wrap_err()),
        };
        if path != config_path
            && !globs.is_in_artifact_folder(path.reference(), config_directory)
            && path
                .strip_prefix(config_directory)
                .is_ok_and(|relative| globs.source_files.contains(relative))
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
    dir: &Path,
    config_directory: &Path,
    globs: &ProjectGlobs,
    symlinks: Symlinks,
    visit: &mut dyn FnMut(Result<std::fs::DirEntry, ReadFileError>),
) {
    if matches!(
        globs.directory_walk(dir, config_directory),
        DirectoryWalk::Skip
    ) {
        return;
    }
    let walked = match dir.canonicalize() {
        Ok(canonical) => WalkedDirectory {
            canonical,
            parent: None,
        },
        Err(error) => return visit(read_file_error(dir, error).wrap_err()),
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

fn visit_directory(
    dir: &Path,
    walked: &WalkedDirectory<'_>,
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
        // `is_dir` fails in a folder that can be listed but not searched.
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir()) || path.is_dir();
        if !is_folder {
            return visit(entry.wrap_ok());
        }
        if matches!(
            globs.directory_walk(path.reference(), config_directory),
            DirectoryWalk::Skip
        ) {
            return;
        }
        let canonical = if path.is_symlink() {
            match path.canonicalize() {
                Ok(target) => target,
                Err(error) => return visit(read_file_error(path.reference(), error).wrap_err()),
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
    config_directory: &Path,
    config_path: &Path,
    globs: &ProjectGlobs,
    relative: &Path,
    action: SourceFileEvent,
    on_unreadable: &mut impl FnMut(UnreadableFileError),
) {
    let path = config_directory.join(relative);
    if matches!(action, SourceFileEvent::Rescan) {
        scan.complete_subtrees.insert(relative.to_owned());
    }
    let mut read = |entry: Result<PathBuf, ReadFileError>| {
        let file = entry.and_then(|file| {
            if file == config_path {
                return None.wrap_ok();
            }
            read_source_file::<TProfile>(config_directory, globs, file.reference())
        });
        match file {
            Ok(Some(file)) => {
                debug!(path = %file.path.display(), bytes = file.text.len(), "disk present");
                scan.files.push((file.relative, file.text.wrap_some()));
            }
            Ok(None) => {}
            Err(ReadFileError::NotFound(_)) => {
                if matches!(action, SourceFileEvent::ReadFile) {
                    scan.complete_subtrees.insert(relative.to_owned());
                }
            }
            Err(ReadFileError::Unreadable(error)) => {
                if !error.path.is_file() {
                    scan.complete_subtrees.remove(relative);
                } else if let Some(file) = relative_path(config_directory, error.path.reference()) {
                    scan.files.push((file, None));
                }
                on_unreadable(error);
            }
        }
    };
    if matches!(action, SourceFileEvent::Rescan) && path.is_dir() {
        visit_source_paths(
            config_path,
            config_directory,
            path.reference(),
            globs,
            Symlinks::Follow,
            read,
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

/// Returns `path` relative to `folder`. On Windows a canonical path has a
/// `\\?\` prefix if it is long, so one of the two can have it without the other.
pub(crate) fn relative_path(folder: &Path, path: &Path) -> Option<RelativePathToSourceFile> {
    relative_path_from_absolute_and_working_directory(folder.to_str()?.intern().to(), path).ok()
}

pub(crate) struct SourceFile {
    /// Absolute, with every link resolved.
    pub path: PathBuf,
    pub relative: RelativePathToSourceFile,
    pub text: String,
}

/// Returns `None` when `path` is not a source file.
pub(crate) fn read_source_file<TProfile: CompilationProfile>(
    config_directory: &Path,
    globs: &ProjectGlobs,
    path: &Path,
) -> Result<Option<SourceFile>, ReadFileError> {
    let path = dunce::canonicalize(path).map_err(|error| read_file_error(path, error))?;
    let metadata = std::fs::metadata(path.reference())
        .map_err(|error| read_file_error(path.reference(), error))?;
    if !metadata.is_file() {
        return None.wrap_ok();
    }
    if path.to_str().is_none() {
        // `relative_path` returns only UTF-8 paths.
        let included = path.strip_prefix(config_directory).is_ok_and(|relative| {
            matches!(
                globs.should_include_source_file::<TProfile>(relative),
                IncludeFile::Include
            )
        });
        if !included {
            return None.wrap_ok();
        }
        let error = std::io::Error::new(std::io::ErrorKind::InvalidData, "the path is not UTF-8");
        return read_file_error(path.reference(), error).wrap_err();
    }
    let Some(relative) = relative_path(config_directory, path.reference()) else {
        return None.wrap_ok();
    };
    if globs.is_in_artifact_folder(
        config_directory.join(relative).reference(),
        config_directory,
    ) {
        return None.wrap_ok();
    }
    match globs.should_include_source_file::<TProfile>(relative.as_ref()) {
        IncludeFile::Skip => return None.wrap_ok(),
        IncludeFile::Include => {}
    }
    let text = std::fs::read_to_string(path.reference())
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

    use intern::string_key::Intern;
    use isograph_compiler::{
        CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction, ProjectGlobs,
    };
    use isograph_config::ISOGRAPH_FOLDER;
    use notify::{
        Event, EventKind,
        event::{CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode},
    };
    use notify_debouncer_full::DebouncedEvent;
    use prelude::Postfix;
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    use super::{
        DiskRequest, SourceFileEvent, categorize_and_filter_events, changed_artifacts, scan,
        scan_project, start, warn_unreadable,
    };
    use crate::event::DiskScanEvent;
    use crate::state::{IsographState, handle};

    struct InHost;

    impl HostLanguage for InHost {
        type LiteralContext = ();

        const MARKDOWN_LANGUAGE: &'static str = "in";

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
            let config_path = dunce::canonicalize(config_path).expect("the config exists");
            let config_directory = config_path
                .parent()
                .expect("a config file path has a parent directory")
                .to_owned();
            let state = IsographState::<InHostProfile>::for_test(
                config_directory.reference(),
                source_files,
                output_directory,
            );
            let globs = crate::discover::globs_for_test(source_files, output_directory);
            Self {
                _dir: dir,
                config_path,
                config_directory,
                state,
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

        fn ingest(&mut self, changes: BTreeMap<PathBuf, SourceFileEvent>) {
            let scan = self.scan(changes);
            handle(&mut self.state, scan.to());
        }

        fn scan(&self, changes: BTreeMap<PathBuf, SourceFileEvent>) -> DiskScanEvent {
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
        let globs = crate::discover::globs_for_test(&["src/**/*.in"], None);
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config_path = dir.path().join("isograph.config.json");
        std::fs::write(config_path.reference(), "{}\n").expect("a test can write a config");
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
            changes.get(Path::new("src")),
            Some(SourceFileEvent::Rescan)
        ));
    }

    #[test]
    fn create_of_a_matching_file_interns_it_and_a_non_matching_file_does_not() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        h.write("src/b.rs", "b");
        h.ingest(BTreeMap::from([(
            PathBuf::from("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            PathBuf::from("src/b.rs"),
            SourceFileEvent::ReadFile,
        )]));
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
        h.ingest(BTreeMap::from([(
            PathBuf::from("src"),
            SourceFileEvent::Rescan,
        )]));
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
            PathBuf::from("src/a.in"),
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
            PathBuf::from("src/a.in"),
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
            PathBuf::from("src/a.in"),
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
            PathBuf::from("src/a.in"),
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
            PathBuf::from("src/a.in"),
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
            PathBuf::from(format!("{ISOGRAPH_FOLDER}/a.in")),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            PathBuf::from("src/__isograph/b.in"),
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
            PathBuf::from("src/__isograph/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        h.ingest(BTreeMap::from([(
            PathBuf::from(format!("{ISOGRAPH_FOLDER}/b.in")),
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
        let h = Harness::with_output(&["**/*.in"], Path::new("src").wrap_some());
        h.write("src/__isograph/a.in", "skip");
        h.write("src/b.in", "keep");
        assert_eq!(
            h.scan_project().files,
            (interned("src/b.in"), "keep".to_owned().wrap_some()).wrap_vec()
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
    fn a_file_that_is_not_utf8_posts_nothing_and_keeps_the_last_text() {
        let mut h = Harness::new(&["src/**/*.in"]);
        h.write("src/a.in", "a");
        let a = h.abs("src/a.in");
        h.ingest(BTreeMap::from([(
            PathBuf::from("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
        std::fs::write(a.reference(), [0xff, 0xfe]).expect("a test can write a file");
        h.ingest(BTreeMap::from([(
            PathBuf::from("src/a.in"),
            SourceFileEvent::ReadFile,
        )]));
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

    fn changed_artifacts_of(h: &Harness, event: Event) -> BTreeSet<PathBuf> {
        changed_artifacts(
            &[DebouncedEvent::new(event, Instant::now())],
            h.globs.reference(),
            h.config_path.reference(),
        )
    }

    #[test]
    fn a_change_in_the_artifact_folder_names_the_path_in_that_folder() {
        let h = Harness::with_output(&["src/**"], Path::new("src").wrap_some());
        let event = Event::new(EventKind::Modify(ModifyKind::Data(DataChange::Content)))
            .add_path(h.abs("src/a.in"))
            .add_path(h.abs("src/__isograph/Root/a.ts"));
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([PathBuf::from("Root/a.ts")])
        );
    }

    /// macOS reports the real path.
    #[cfg(unix)]
    #[test]
    fn a_change_behind_a_link_names_the_path_in_the_artifact_folder() {
        let h = Harness::with_output(&[], Path::new("link").wrap_some());
        std::fs::create_dir(h.abs("real")).expect("the test owns the project");
        std::os::unix::fs::symlink("real", h.abs("link")).expect("the test owns the project");
        let real = dunce::canonicalize(h.abs("real")).expect("the test made the folder");
        let event = Event::new(EventKind::Any).add_path(real.join("__isograph/a.ts"));
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([PathBuf::from("a.ts")])
        );
    }

    #[test]
    fn a_moved_parent_of_the_artifact_folder_names_the_whole_folder() {
        let h = Harness::with_output(&["src/**"], Path::new("src").wrap_some());
        let event = Event::new(EventKind::Modify(ModifyKind::Name(RenameMode::From)))
            .add_path(h.abs("src"));
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([PathBuf::new()])
        );
    }

    #[test]
    fn a_folder_that_only_contains_a_change_is_not_named() {
        let h = Harness::new(&[]);
        h.write("__isograph/a.ts", "a");
        let event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(h.abs(ISOGRAPH_FOLDER));
        assert_eq!(changed_artifacts_of(h.reference(), event), BTreeSet::new());
    }

    #[test]
    fn lost_events_name_the_whole_artifact_folder() {
        let h = Harness::new(&[]);
        let event = Event::new(EventKind::Other).set_flag(notify::event::Flag::Rescan);
        assert_eq!(
            changed_artifacts_of(h.reference(), event),
            BTreeSet::from([PathBuf::new()])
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
            [(interned("src/a.in"), "a".to_owned().wrap_some())]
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
        let _watcher = start(disk_tx, h.config_directory.reference()).expect("the watcher starts");
        write_and_ingest(&mut h, &mut disk_rx, "src/a.in");
        assert_eq!(
            contents(h.state.reference(), "src/a.in").as_deref(),
            "a".wrap_some()
        );
    }

    /// macOS reports the creation of the folder again together with the move.
    #[test]
    fn a_new_folder_that_is_moved_is_gone_from_its_old_path() {
        let mut h = Harness::new(&["src/**/*.in"]);
        let (disk_tx, mut disk_rx) = unbounded_channel();
        let _watcher = start(disk_tx, h.config_directory.reference()).expect("the watcher starts");
        write_and_ingest(&mut h, &mut disk_rx, "src/old/a.in");
        std::fs::rename(h.abs("src/old"), h.abs("src/new")).expect("the folder exists");
        write_and_ingest(&mut h, &mut disk_rx, "src/later.in");
        assert_eq!(contents(h.state.reference(), "src/old/a.in"), None);
    }
}
