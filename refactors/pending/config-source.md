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
- `isograph start` and `isograph restart` still refuse an invalid config, and a running daemon keeps running. An invalid glob is now part of that check. Today `start` reports only that the daemon exited.
- A config script that never ends delays every later change of a file until `isograph restart`. `isograph stop` works meanwhile.
- After `output_directory` changes, the old `__isograph` folder stays on disk.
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
#[derive(Clone, Debug)]
pub struct ConfigChangedEvent {
    pub config: isograph_compiler::ConfigFile,
    /// The files that match the globs of `config`. Empty if it is invalid.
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

## Step 3: whether a path is a source file is a memo

```rust
// from crates/isograph_compiler/src/database.rs
#[memo]
pub fn include_source_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> IncludeFile {
    match project_globs(db) {
        Ok(globs) => globs.should_include_source_file::<TProfile>(path.as_ref()),
        // The files on disk were read with the last valid config.
        Err(_) => match db.try_get(DiskFile::id_for_key(path.reference())) {
            Some(_) => IncludeFile::Include,
            None => IncludeFile::Skip,
        },
    }
}

/// Returns the source file paths on disk and the paths of `client`'s editor
/// buffers.
#[memo]
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    db.get_disk_file_map()
        .tracked()
        .0
        .keys()
        .copied()
        .chain(
            db.get_editor_buffer_map()
                .tracked()
                .0
                .keys()
                .filter(|key| key.client == client)
                .map(|key| key.path),
        )
        .filter(|path| matches!(include_source_file(db, *path), IncludeFile::Include))
        .collect()
}
```

The rule for an invalid config is needed because an empty list would stop most answers. With no source files, the fixtures of the language server lose 34 of 63 hovers, 56 of 78 definitions, 22 of 22 renames, 21 of 32 references and 16 of 23 completions. The colors of 4 of 21 files change. Formatting, folding and highlights do not read the list.

`IsographDb::insert_disk_file`, `set_editor_buffer` and `open_editor_buffer` lose the parameter `membership: FileMembership`. `did_open`, `did_change` and `apply_disk_changed` lose `globs`. `editor_buffer_paths_of_client` filters `all_editor_buffer_paths_of_client` with the memo. These go away: `SourcePathMap`, `FileMembership`, `ProjectGlobs::membership` and `IsographState.globs`.

Today each write of a file's text marks the map of files as changed. After this step only a new path does, as `set_editor_buffer` already does it:

```rust
// from crates/isograph_compiler/src/database.rs
    pub fn insert_disk_file(&mut self, path: RelativePathToSourceFile, contents: String) {
        let source_id = self.set(DiskFile { path, contents });
        if self.get_disk_file_map().untracked().0.contains_key(path.reference()) {
            return;
        }
        self.get_disk_file_map_mut().tracked().0.insert(path, source_id);
    }
```

Tests in `database.rs`: `an_edit_of_a_file_does_not_list_the_source_files_again` counts the runs of a memo that reads the tracked map of files, as `source_file_paths` does, `new_globs_change_the_source_files_without_a_new_scan`, and `an_invalid_config_keeps_the_files_on_disk_as_source_files`. The tests that pass `IncludeFile::Skip` today set a `ConfigFile` whose globs do not match.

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

```rust
// from crates/isograph_cli/src/watch.rs
/// Loading the config can cause access events, which are not edits.
pub(crate) fn config_edit<'a>(
    events: &'a [DebouncedEvent],
    config_path: &Path,
) -> Option<&'a DebouncedEvent> {
    events.iter().find(|event| {
        event.need_rescan()
            || (!matches!(event.kind, EventKind::Access(_))
                && event.paths.iter().any(|path| path == config_path))
    })
}

// from crates/isograph_cli/src/discover.rs
/// Reads the config file, or runs it if it is a script.
pub(crate) fn read_config(path: &Path) -> ConfigFile {
    config_json(path).map_or_else(
        |error| ConfigFile::Unreadable(error.to_string()),
        ConfigFile::Json,
    )
}
```

The task awaits the load on a blocking thread, so editors get answers while a script runs. Later file events wait in the channel. The globs in the task are those of the last valid config.

```rust
// from crates/isograph_cli/src/daemon.rs
// In the loop of run_filesystem_watcher, before categorize_and_filter_events.
        if crate::watch::config_edit(events.as_slice(), config_path.reference()).is_some() {
            let path = config_path.clone();
            let config = tokio::task::spawn_blocking(move || {
                crate::discover::read_config(path.reference())
            })
            .await
            .unwrap_or_else(|error| ConfigFile::Unreadable(error.to_string()));
            let new_globs = CompilerConfig::parse(config.reference())
                .and_then(|config| ProjectGlobs::new(config.reference())?.wrap_ok());
            match new_globs {
                Ok(new_globs) => {
                    globs = new_globs;
                    let scan = crate::watch::scan_project::<TProfile>(
                        config_path.reference(),
                        globs.reference(),
                    );
                    let _ = event_tx.send(ConfigChangedEvent { config, scan }.to());
                    continue;
                }
                Err(_) => {
                    let scan = DiskScanEvent::default();
                    let _ = event_tx.send(ConfigChangedEvent { config, scan }.to());
                }
            }
        }
```

After an invalid config the loop goes on to the other changes of the same batch. After a valid one the scan has read them.

`handle` sets the source, applies the scan and arms the diagnostics and the compile. If the artifact folder changed, it first asks for the files in the new folder:

```rust
// from crates/isograph_cli/src/state.rs
fn handle_config_changed<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    change: ConfigChangedEvent,
) -> Vec<IsographEffect> {
    let old_folder = state.artifact_folder();
    state.db.set(change.config);
    if let Err(error) = apply_disk_scan(state, change.scan) {
        tracing::warn!(%error, "disk scan");
    }
    state
        .artifact_folder()
        .filter(|folder| old_folder.as_ref() != folder.wrap_some())
        .map(IsographEffect::ReadArtifactFiles)
        .into_iter()
        .chain(schedule_diagnostics_and_compile(state))
        .collect()
}

// from crates/isograph_cli/src/daemon.rs
// In perform.
        IsographEffect::ReadArtifactFiles(folder) => {
            let files = crate::write_artifacts::read_artifact_files(folder.reference());
            let _ = event_tx.send(crate::event::InternalEvent::ArtifactFilesRead(files).to());
            ControlFlow::Continue(())
        }
```

A compile writes only the files that differ from `state.artifact_files`, so these must be the files of the current folder. The order of the effects guarantees it:

- The effect loop performs one effect at a time. The read runs after every write that was queued before it, so it reads what those writes left, also when the folder changes and changes back.
- Only the compile timer starts a compile. `handle` replaces the guard of the timer, so a timer from before the edit does not match and starts nothing. The new timer is scheduled by an effect behind the read, so `ArtifactFilesRead` is handled before that timer fires.
- A failed write sends `ArtifactFilesRead` for its own folder. A write to the old folder was queued before the read of the new one, so the event of the new folder is handled last.

If the folder did not change, nothing is read, and a write in progress stays remembered. A config that cannot be parsed has no artifact folder, and neither has one without `output_directory`. The next config with an `output_directory` therefore reads its folder, also if it is the folder from before.

The read blocks the daemon, as a write does. It happens once per change of the folder.

`project_errors` puts the error of `project_globs` first in its list. A list that is not empty already prevents the write. The report needs the path of the config, so `IsographState` and `CompileInput` gain `config_path`, and `IsographState::new` takes the path in place of its directory. The handler of `isograph/errors` becomes a closure that captures it, as the handler of folding ranges captures the capabilities.

`daemon::run` ends with `runtime.shutdown_background()`. Dropping the runtime would wait for a script that never ends, and `isograph stop` would hang.

Tests:

- `state.rs`: `an_invalid_config_is_an_error_and_writes_nothing`, `hover_answers_while_the_config_is_invalid`, `a_fixed_config_compiles_with_its_new_globs`, `a_new_output_directory_reads_its_folder_before_the_timers_are_scheduled`, `the_same_output_directory_does_not_read_the_folder`, `a_fixed_config_reads_its_folder_again`.
- `cli.rs`: `an_edit_of_the_config_changes_the_source_files`, `an_edit_of_the_output_directory_writes_every_file_to_the_new_folder`, and `stop_works_while_a_config_script_runs`, which skips without Node.
- `errors.rs`: `an_error_without_a_location_prints_its_path_and_message`.

## Step 6: the watcher starts before the config is loaded

An edit between the first load and the registration of the watcher would be lost. After step 4 the watcher needs no globs, so `serve` registers it first. An edit after the registration is an event in the channel, and step 5 handles it.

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
```

The port file comes before the watcher, as today, because registering a large folder takes seconds and `isograph start` waits 5 seconds for that file. It now also comes before the load. `isograph start` loads the config itself before it starts the daemon, so an invalid config is still its error. If the config becomes invalid between these two loads, the daemon logs the error, removes the port file and exits.

A connection that arrives before the loops run waits, as it does today during the scan.

Test: `an_edit_during_startup_is_applied` in `cli.rs`. Its config is a script that prints its settings and, on its second run, edits the config file. The second run is the daemon's own load, so the edit falls after the registration.

## Documents

Steps 2, 3 and 5 update `docs-website/docs/design-docs/pico.md` (the database, the singletons) and `docs-website/docs/design-docs/event-model.md` (the events, the order at startup).
