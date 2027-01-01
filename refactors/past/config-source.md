# The config is a Pico source

An edit of the config takes effect without `isograph restart`. The database holds the text of the config, and memos derive the settings, the globs and the list of source files from it.

## What the user sees

- After an edit of `source_files` or `output_directory`, the daemon compiles with the new settings.
- An invalid config is a compile error. `isograph errors` prints it, `isograph errors --watch` prints it when it appears and when it is gone, and no generated file is written:

  ```text
  isograph.config.json: The config is not valid: missing field `source_files` at line 3 column 1

  1 error
  ```

- While the config is invalid, editors answer as before the edit. The source files are the files that the daemon read with the last valid config.
- A command that needs a daemon uses the running one and does not read the config first. A command that has to start a daemon refuses an invalid config, and `isograph restart` does so before it stops the running daemon. An invalid glob is now part of that check. Today `start` reports only that the daemon exited.
- A config script that never ends delays every later change of a file, and a fix of the script itself, until the daemon is stopped. `isograph stop` works meanwhile, but the Node process of the script keeps running after it.
- After `output_directory` changes, the old `__isograph` folder stays on disk.
- After someone deletes the `__isograph` folder, the daemon writes its files again without a save. A save of the config that changes nothing does not compile.
- The daemon always compiles at startup. Today a project without any source file does not compile until a file changes. With `--filesystem injected` the daemon reads no source files, so it also removes the generated files of a project that has sources.
- An edit of a file that a config script imports is not noticed. Saving the config itself runs the script again.

Upstream also keeps the settings in a singleton source (`isograph_schema/src/isograph_database.rs:72`), but it holds the parsed `CompilerConfig`, and `create_config` panics on an invalid one. On an edit upstream replaces the whole state (`isograph_compiler/src/watch.rs:47`). Here the open connections and editor buffers are part of the state, so the state stays and only the source changes.

## Types

```rust
// from crates/isograph_compiler/src/project_config.rs
/// The config file as the daemon last read it.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub enum ConfigFile {
    /// The text of a `.json` config, or the text that a `.js` or `.ts` config
    /// printed.
    Json(String),
    /// The message of the error that reading or running the config gave.
    Unreadable(String),
}

/// The settings of a valid config.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilerConfig {
    /// The patterns are relative to the config file's directory.
    pub source_files: Vec<String>,
    /// The folder is relative to the config file's directory. It is `None` when
    /// the config has no `output_directory`.
    pub artifact_folder: Option<RelativePathToArtifactFolder>,
}
```

`CompilerConfig` moves from `database.rs` with its fields unchanged. It is no longer a `Singleton`.

```rust
// from crates/isograph_compiler/src/project_globs.rs
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectGlobs {
    pub source_files: Globs,
    /// This is `<output_directory>/__isograph`, or `__isograph` when the config
    /// has no `output_directory`.
    artifact_folder: PathBuf,
}

/// A list of include globs and `!` exclude globs, in which the last pattern
/// that matches a path decides.
#[derive(Clone, Debug, PartialEq)]
pub struct Globs {
    patterns: Vec<GlobPattern>,
}

#[derive(Clone, Debug)]
struct GlobPattern {
    exclude: ExcludeGlob,
    glob: Glob,
    matcher: GlobMatcher,
}

/// The matcher is compiled from the glob.
impl PartialEq for GlobPattern {
    fn eq(&self, other: &Self) -> bool {
        self.exclude == other.exclude && self.glob == other.glob
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExcludeGlob {
    Include,
    Exclude,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid source_files glob {glob}: {source}")]
pub struct InvalidGlob {
    pub glob: String,
    pub source: globset::Error,
}
```

These types move from `crates/isograph_cli/src/watch.rs` with their methods. The delta is the `glob` field and the comparison, because the result of a memo must be comparable and `GlobMatcher` is not. The `globset` dependency moves with them.

```rust
// from crates/isograph_cli/src/event.rs
/// A new version of the config, and of the source files that its globs match.
#[derive(Clone, Debug)]
pub struct ConfigChangedEvent {
    pub config: isograph_compiler::ConfigFile,
    /// Empty if the config is invalid.
    pub scan: DiskScanEvent,
}
```

`IsographEvent` gains the variant `ConfigChanged(ConfigChangedEvent)`.

```rust
// from crates/isograph_cli/src/effect.rs
#[derive(Debug)]
pub enum IsographEffect {
    LogHelloWorld,
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    AssignClientId(AssignClientIdEffect),
    Timer(TimerEffect<TimerPayload>),
    WriteArtifacts(Box<WriteArtifactsEffect>),
    /// Reads the generated files in the folder.
    ReadArtifactFiles(crate::state::ArtifactFolder),
}
```

`ReadArtifactFiles` is new. Its result is the event `InternalEvent::ArtifactFilesRead`, which exists. `ArtifactFiles` and `IsographState.artifact_files` keep their types.

```rust
// from crates/isograph_cli/src/compile.rs
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompilerErrorReport {
    /// The path of a source file is the config directory joined with it.
    pub path: PathBuf,
    pub message: String,
    /// `None` for an error of the config, which has no position.
    pub location: Option<ErrorLocation>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ErrorLocation {
    /// Lines are 0-based, and columns count UTF-16 code units, as in LSP.
    pub range: lsp_types::Range,
    pub excerpt: Excerpt,
}
```

`range` and `excerpt` are fields of `CompilerErrorReport` today. They exist together, so they are one optional record.

## Step 1: the globs move to isograph_compiler

This step moves `ProjectGlobs`, `Globs`, `GlobPattern`, `ExcludeGlob` and `InvalidGlob` and changes no behavior. The watcher and `isograph format` import them from `isograph_compiler`. The methods `artifact_folder`, `is_in_artifact_folder`, `should_include_source_file`, `membership` and `Globs::contains` and the field `source_files` become `pub`, because `watch.rs` uses them.

## Step 2: the config is a source, and memos parse it

```rust
// from crates/isograph_compiler/src/project_config.rs
impl CompilerConfig {
    /// Fails if the file could not be read or is not a valid config.
    pub fn parse(file: &ConfigFile) -> DiagnosticResult<Self> {
        let text = match file {
            ConfigFile::Json(text) => text,
            ConfigFile::Unreadable(message) => {
                return Diagnostic::new(message.clone(), None).wrap_err();
            }
        };
        let config = serde_json::from_str::<IsographProjectConfig>(text).map_err(|error| {
            Diagnostic::new(format!("The config is not valid: {error}"), None)
        })?;
        CompilerConfig {
            source_files: config.source_files,
            artifact_folder: config.output_directory.map(|directory| {
                directory
                    .join(ISOGRAPH_FOLDER)
                    .to_string_lossy()
                    .intern()
                    .to()
            }),
        }
        .wrap_ok()
    }
}

#[memo]
pub fn compiler_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<CompilerConfig> {
    let file = db
        .get_singleton::<ConfigFile>()
        .ok_or_else(|| Diagnostic::new("The database has no config.".to_owned(), None))?;
    CompilerConfig::parse(file)
}

#[memo]
pub fn project_globs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<ProjectGlobs> {
    ProjectGlobs::new(compiler_config(db).clone_err()?)?.wrap_ok()
}

#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    compiler_config(db)
        .clone_err()?
        .artifact_folder
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.".to_owned(), None))
}
```

The text of a JSON file is UTF-8, so `to_string_lossy` changes nothing. `ProjectConfigError::ArtifactFolderNotUtf8` goes away. An edit that changes only whitespace gives an equal `CompilerConfig`, and nothing below that memo runs again.

```rust
// from crates/isograph_compiler/src/project_globs.rs
impl ProjectGlobs {
    // Before: parse(source_files: &[String], output_directory: Option<&Path>)
    pub fn new(config: &CompilerConfig) -> Result<Self, InvalidGlob>;
}

impl From<InvalidGlob> for Diagnostic {
    fn from(error: InvalidGlob) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
```

Code outside the database needs the globs too: the watcher task, `isograph start`, and `isograph format`. They call the same functions without memos.

```rust
// from crates/isograph_cli/src/discover.rs
/// A valid config and its globs.
pub(crate) struct Project {
    pub config: ConfigFile,
    pub globs: ProjectGlobs,
}

pub(crate) fn load_project(path: &Path) -> Result<Project, LoadError>;

pub(crate) fn config_globs(config: &ConfigFile) -> DiagnosticResult<ProjectGlobs> {
    CompilerConfig::parse(config)
        .and_then(|config| ProjectGlobs::new(config.reference())?.wrap_ok())
}

#[derive(Debug)]
pub struct InvalidConfig {
    pub path: PathBuf,
    pub message: String,
}
```

`load_project` replaces `load_config` in `instance_for_start`, `run_daemon` and `format_project`. `LoadError::Invalid(InvalidConfig)`, displayed as `{path}: {message}`, replaces `LoadError::Unparseable`. `config_json` and `run_js` stay as they are. A script still runs outside the database, because a memo that starts Node would block the thread that answers editors.

`IsographState::new(directory: &Path, config: ConfigFile)` sets the source. Its error is only `ConfigDirectoryNotUtf8`. `state.artifact_folder()` reads the memo `compiler_config`. `state.globs` stays until step 3.

`ConfigFile::Unreadable` has a reader in this step. Step 5 adds the code that creates it.

Tests: `an_invalid_config_is_an_error_of_every_reader` in `project_config.rs`, and `start_with_an_invalid_glob_exits_2` in `cli.rs`. `isograph start` exits with 2 for every config that it cannot load. Today it exits with 1 for an invalid glob, because only the daemon finds that error.

## Step 3: the list of source files comes from the config

```rust
// from crates/isograph_compiler/src/isograph_database.rs
/// Returns the source file paths on disk and the paths of `client`'s editor
/// buffers.
#[memo]
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    let disk_files = db.get_disk_file_map();
    let on_disk = disk_files.tracked().0.keys().copied();
    match project_globs(db) {
        Ok(globs) => on_disk
            .chain(db.all_editor_buffer_paths_of_client(client))
            .filter(|path| {
                matches!(
                    globs.should_include_source_file::<TProfile>(path.as_ref()),
                    IncludeFile::Include
                )
            })
            .collect(),
        // The files on disk were read with the last valid config.
        Err(_) => on_disk.collect(),
    }
}

// In impl IsographDb.
    pub fn editor_buffer_paths_of_client(
        &self,
        client: ClientId,
    ) -> BTreeSet<RelativePathToSourceFile> {
        source_file_paths(self, client)
            .intersection(self.all_editor_buffer_paths_of_client(client).reference())
            .copied()
            .collect()
    }
```

The list reads the globs once and matches each path itself. With one memo per path, Pico would check each of these memos after every edit. With 4000 files, the list then takes 615 µs after a save of a file. Without them it takes about 1 µs. A new or removed file, and an opened or closed buffer, match every path again. That takes 0.3 ms with 4000 files and one glob, and 0.7 ms with five globs. If the config is invalid, the list does not depend on the text of any file.

The rule for an invalid config is needed because an empty list would stop most answers. With no source files, the fixtures of the language server lose 34 of 63 hovers, 56 of 78 definitions, 22 of 22 renames, 21 of 32 references and 16 of 23 completions. The colors of 4 of 21 files change. Formatting, folding and highlights do not read the list.

`IsographDb::insert_disk_file`, `set_editor_buffer` and `open_editor_buffer` lose the parameter `membership: FileMembership`. `did_open`, `did_change` and `apply_disk_changed` lose `globs`. These go away: `SourcePathMap`, `FileMembership`, `ProjectGlobs::membership` and `IsographState.globs`.

Today each write of a file's text marks the map of files as changed. After this step only a new path does, as `set_editor_buffer` already does it:

```rust
// from crates/isograph_compiler/src/isograph_database.rs
    pub fn insert_disk_file(&mut self, path: RelativePathToSourceFile, contents: String) {
        let source_id = self.set(DiskFile { path, contents });
        if self.get_disk_file_map().untracked().0.contains_key(path.reference()) {
            return;
        }
        self.get_disk_file_map_mut().tracked().0.insert(path, source_id);
    }
```

Tests in `database.rs`: `an_edit_of_a_file_does_not_list_the_source_files_again` counts the runs of a memo that reads the tracked map of files, as `source_file_paths` does, `a_removal_of_an_unknown_path_does_not_list_the_source_files_again`, `new_globs_change_the_source_files_without_a_new_scan`, `an_invalid_config_keeps_the_files_on_disk_as_source_files`, and `an_invalid_config_drops_an_editor_buffer_without_a_file_on_disk`. The tests that pass `IncludeFile::Skip` today set a `ConfigFile` whose globs do not match.

## Step 4: the watcher task filters the events

This step moves the filter from the callback to the task, which can then use other globs after a reload.

```rust
// from crates/isograph_cli/src/watch.rs
// Before: start_if_watching(filesystem, watch_tx, config_path, globs)
//   -> Result<Option<StartedWatcher>, WatchError>
pub fn start_if_watching(
    filesystem: Filesystem,
    watch_tx: UnboundedSender<Vec<DebouncedEvent>>,
    config_directory: &Path,
) -> Result<Option<Watcher>, WatchError>;

/// Reads what changed at the paths of `changes`.
pub(crate) fn scan<TProfile: CompilationProfile>(
    config_path: &Path,
    globs: &ProjectGlobs,
    changes: BTreeMap<PathBuf, SourceFileEvent>,
) -> DiskScanEvent;

/// Reads every source file of the project.
pub(crate) fn scan_project<TProfile: CompilationProfile>(
    config_path: &Path,
    globs: &ProjectGlobs,
) -> DiskScanEvent;
```

`scan` is `apply` without the send, and `scan_project` calls it with a `Rescan` of the config's directory. `StartedWatcher` and its map of files go away. `rescan` lists a folder with `visit_source_paths` in place of `visit_files`, as the scan at startup does, so that it tests the globs before it resolves each path.

```rust
// from crates/isograph_cli/src/daemon.rs
async fn run_filesystem_watcher<TProfile: CompilationProfile>(
    mut watch_rx: UnboundedReceiver<Vec<DebouncedEvent>>,
    event_tx: UnboundedSender<IsographEvent>,
    config_path: PathBuf,
    globs: ProjectGlobs,
) {
    while let Some(events) = watch_rx.recv().await {
        let Some(changes) = crate::watch::categorize_and_filter_events(
            events.as_slice(),
            globs.reference(),
            config_path.reference(),
        ) else {
            continue;
        };
        let scan = crate::watch::scan::<TProfile>(config_path.reference(), globs.reference(), changes);
        if !scan.complete_subtrees.is_empty() || !scan.files.is_empty() {
            let _ = event_tx.send(scan.to());
        }
    }
}
```

## Step 5: an edit of the config reloads it

The daemon watches every file that it reads, and when it gets a new version, it puts that version into a source. The config is one of these files. A new config can match other source files, so the daemon reads the config and the files together and sends both in one event. It sends the same event at startup.

```rust
// from crates/isograph_cli/src/watch.rs
/// Loading the config can cause access events, which are not edits.
pub(crate) fn config_edit(events: &[DebouncedEvent], config_path: &Path) -> bool {
    events.iter().any(|event| {
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event.paths.iter().any(|path| path == config_path))
    })
}

/// Reads the config and every source file that its globs match.
pub(crate) fn read_project<TProfile: CompilationProfile>(
    config_path: &Path,
) -> (ConfigChangedEvent, DiagnosticResult<ProjectGlobs>) {
    let config = crate::discover::read_config(config_path);
    let globs = crate::discover::config_globs(config.reference());
    let scan = globs.as_ref().map_or_else(
        |_| DiskScanEvent::default(),
        |globs| scan_project::<TProfile>(config_path, globs),
    );
    (ConfigChangedEvent { config, scan }, globs)
}

// from crates/isograph_cli/src/discover.rs
/// Reads the config file, or runs it if it is a script.
pub(crate) fn read_config(path: &Path) -> ConfigFile {
    config_json(path).map_or_else(
        |error| ConfigFile::Unreadable(error.to_string()),
        ConfigFile::Json,
    )
}

// from crates/isograph_cli/src/daemon.rs
// In the loop of run_filesystem_watcher, before categorize_and_filter_events.
        if crate::watch::config_edit(events.as_slice(), config_path.reference()) {
            let path = config_path.clone();
            // Editors get answers while a config script runs.
            let read = tokio::task::spawn_blocking(move || {
                crate::watch::read_project::<TProfile>(path.reference())
            });
            match read.await {
                Ok((change, new_globs)) => {
                    let _ = event_tx.send(change.to());
                    if let Ok(new_globs) = new_globs {
                        globs = new_globs;
                        continue;
                    }
                }
                Err(error) => tracing::error!(%error, "could not read the project"),
            }
        }

// In serve, in place of the scan and the read of the generated files.
    let scan = if watcher.is_some() {
        crate::watch::scan_project::<TProfile>(config_path.reference(), project.globs.reference())
    } else {
        DiskScanEvent::default()
    };
    let config = project.config;
    let _ = event_tx.send(ConfigChangedEvent { config, scan }.to());
```

The globs in the task are those of the last valid config. After an invalid config the loop goes on to the other changes of the same batch. After a valid one `read_project` has read them.

`handle` sets the sources and starts a compile:

```rust
// from crates/isograph_cli/src/state.rs
fn handle_config_changed<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    change: ConfigChangedEvent,
) -> Vec<IsographEffect> {
    state.db.set(change.config);
    if let Err(error) = apply_disk_scan(&mut state.db, change.scan) {
        tracing::warn!(%error, "disk scan");
    }
    // The compile timer must start after the read, because a compile writes the
    // files that differ from `artifact_files`.
    state
        .artifact_folder()
        .map(IsographEffect::ReadArtifactFiles)
        .into_iter()
        .chain(schedule_diagnostics_and_compile(state))
        .collect()
}

// apply_disk_scan only writes, and its caller schedules the timers.
enum DiskScanResult {
    Changed,
    Unchanged,
}

fn apply_disk_scan<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    scan: DiskScanEvent,
) -> Result<DiskScanResult, DiskChangedPathError>;

// from crates/isograph_cli/src/daemon.rs
// In perform. A failed write calls the same function.
        IsographEffect::ReadArtifactFiles(folder) => {
            send_artifact_files(folder.reference(), event_tx);
            ControlFlow::Continue(())
        }

fn send_artifact_files(
    folder: &crate::state::ArtifactFolder,
    event_tx: &UnboundedSender<IsographEvent>,
) {
    let files = crate::write_artifacts::read_artifact_files(folder);
    let _ = event_tx.send(crate::event::InternalEvent::ArtifactFilesRead(files).to());
}
```

The list of the generated files on disk is the one part that is not a source: the daemon writes these files and does not watch them. A compile writes only the files that differ from this list, so the folder has to be read after each edit of the config, before the next compile. `handle` does not read the disk, so it returns an effect. Effects run one at a time and in order, so the read follows every earlier write and comes before the timer of the next compile.

`IsographState::new` takes the path of the config in place of its directory and its text, because the first event sets the text. `project_errors` puts the error of `project_globs` first in its list. A list that is not empty already prevents the write. The report needs the path of the config, so `IsographState` and `CompileInput` have the field `config_path`, and the handler of `isograph/errors` becomes a closure that captures it, as the handler of folding ranges captures the capabilities.

A running daemon now knows about an invalid config, so `isograph start` loads the config only if no daemon runs. `isograph errors` and `isograph lsp` run `isograph start` first, so they reach the running daemon too.

```rust
// from crates/isograph_cli/src/start.rs
// In instance_for_start, in place of the load of the config.
    let loaded =
        discover::instance_for_config_path(id.config.as_deref()).and_then(|(path, instance)| {
            let holder = freddie_single_instance::holder_at(instance.lock_file());
            // A running daemon reports an invalid config itself.
            if matches!(verb, Verb::Start(_)) && matches!(holder, Ok(Held::By(_) | Held::Unnamed)) {
                return ().wrap_ok();
            }
            // A config that fails to load must leave the current daemon running.
            discover::load_project(path.reference())
                .map(drop)
                .map_err(discover::DiscoverError::Load)
        });
```

`daemon::run` ends with `runtime.shutdown_background()`. Dropping the runtime would wait for a script that never ends, and `isograph stop` would hang.

Tests:

- `state.rs`: `an_invalid_config_is_an_error_and_writes_nothing`, `hover_answers_while_the_config_is_invalid`, `a_fixed_config_compiles_with_its_new_globs`, `a_new_output_directory_reads_its_folder_before_the_timers_are_scheduled`, `a_fixed_config_reads_its_folder_again`.
- `cli.rs`: `an_edit_of_the_config_changes_the_source_files`, `an_edit_of_the_output_directory_writes_every_file_to_the_new_folder`, `errors_prints_the_invalid_config_of_a_running_daemon`, `restart_with_an_invalid_config_leaves_the_daemon_running`, and `stop_works_while_a_config_script_runs`, which skips without Node.
- `errors.rs`: `an_error_without_a_location_prints_its_path_and_message`.

## Step 6: the watcher starts before the config is loaded

An edit between the first load and the registration of the watcher would be lost. After step 4 the watcher needs no globs, so `serve` registers it first and then calls `read_project`, as an edit does. An edit after the registration is an event in the channel, and step 5 handles it.

```rust
// from crates/isograph_cli/src/daemon.rs
// The order in serve.
//   Before: load the config, bind, write the port file, start the watcher,
//           scan, run the loops.
//   After:  bind, write the port file, start the watcher, load the config,
//           scan, run the loops.
pub fn run<TProfile: CompilationProfile>(
    config_path: PathBuf,
    port_path: PathBuf,
    filesystem: Filesystem,
);

// In serve, after the watcher starts. This replaces the scan of step 5.
    // The watcher runs before this read, so a later edit is an event.
    let (change, globs) =
        crate::watch::read_project::<TProfile>(filesystem, config_path.reference());
    let _ = event_tx.send(change.to());

// run_filesystem_watcher takes `globs.ok()`, so its parameter becomes an Option.
// In its loop, after the edit of the config and before categorize_and_filter_events:
        let Some(globs) = globs.as_ref() else {
            continue;
        };
```

The globs are `None` until the first valid config. The task skips the events of source files until then, and the first valid config reads every source file.

`read_project` gains the parameter `filesystem: Filesystem`. With `Filesystem::Injected` it reads only the config, and an edit passes `Filesystem::Watch`. `load_project` returns only the `ProjectGlobs`, and the struct `Project` goes away.

The port file comes before the watcher, as today, because registering a large folder takes seconds and `isograph start` waits 5 seconds for that file. It now also comes before the load. `isograph start` still loads the config itself before it starts a daemon, so it reports an invalid config as today. If the config becomes invalid between these two loads, the daemon keeps running and reports it as an error of the project, as after an edit. The next valid config is applied.

A connection that arrives before the loops run waits, as it does today during the scan.

Tests in `cli.rs`: `an_edit_during_startup_is_applied` and `a_config_that_is_invalid_at_startup_can_be_fixed`. The config is a script that does something else on its second run, which is the daemon's own load. In the first test that run edits the config file, so the edit falls after the registration.

## Documents

Steps 2, 3, 5 and 6 update `docs-website/docs/design-docs/pico.md` (the database, the singletons) and `docs-website/docs/design-docs/event-model.md` (the events, the order at startup).
