# Event model

Two layers, one `handle`.

Inner: `handle(state, event) -> Vec<IsographEffect>`. No filesystem, no LSP, no socket. The test harness calls this function. The running binary calls this same function. There is not a second copy for tests.

Outer: the real process. It listens to the filesystem, speaks LSP, and performs effects. Every path into the process becomes an event, then `handle`, then effects.

The process does not read the filesystem inside `handle`. Facts about files arrive as events: a path is present with these contents, or a path is absent. Writing files is an effect.

This is figaro's shape. Figaro's events are keys and OS reports. Isograph's events are file changes, editor buffers, and completed work.

The building blocks are `Config`, `IsographEvent`, `IsographEffect`, `ClientId`, `DiskFile`, and `EditorBuffer`. The state is a pico database.

A binary is compiled with one `HostLanguage`. It is static for the process. The config file's fields depend on it. A `CompilationProfile` names the `HostLanguage` as its only associated type. `IsographDb<TProfile>` and `IsographState<TProfile>` take the profile.

## Config

There is one Isograph daemon per config file.

```rust
struct Config {
    path: PathBuf,
}
```

Figaro has one process on the machine (`Instance::global`). Isograph has one process per `Config` (`Instance::named`). `freddie_cli` is the same crate in both.

An explicit `--config` selects the config. Otherwise, commands that need a config search upward from the working directory, except that the editor proxy searches upward from each document’s folder. In each directory the search tries `isograph.config.json`, `isograph.config.js` and `isograph.config.ts` in that order. Two paths to one config file select the same daemon.

A `.json` config is data. A `.js` or `.ts` config is a module that exports the config object (`export default` or `module.exports`). Loading it runs the file with an executor and reads JSON from stdout.

Watch mode and the LSP adapter are that process. They share the pico database.

Its watcher observes the OS and posts `DiskScan` and `ConfigChanged` in-process.

## Inner

```rust
fn handle<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    event: IsographEvent,
) -> Vec<IsographEffect>
```

`IsographState` is the process wrapper (`db: IsographDb`, live sessions, `timers`, `compiler_client`, `config_path`, `version`, `artifact_cycle`). A guard of a timer is not a pico source. `IsographDb` is the pico database. The test harness calls `handle`. It does not start a daemon, open a socket, or write a file. A test constructs a `DiskScanEvent` or an `LspNotification`, runs `handle`, and asserts the effects and the `DiskFile` sources. The binary's event loop calls the same `handle` with the same types.

`IsographEvent` is `Lsp(LspEvent)` | `Internal(InternalEvent)` | `DiskScan(DiskScanEvent)` | `ConfigChanged(ConfigChangedEvent)` | `ProjectRead(ProjectReadEvent)` | `ArtifactsReplaced(ArtifactsReplacedEvent)` | `ArtifactsChanged(ArtifactsChangedEvent)` | `ArtifactsDiffer` | `ArtifactCycle(ArtifactCycleEvent)` | `ClientConnection(ClientConnectionEvent)` | `Timer(TimerFired<TimerPayload>)`. `LspEvent` is `Request` / `Notification` / `Response`. `handle` of `Lsp` matches those and runs isograph request/notification dispatch. A request leftover is `method_not_found`: one immediate `SendLspResponseEffect`. An accepted `didOpen`, `didChange`, or `didClose`, and a `DiskScan` that changes a file, arm two diagnostics timers. Each change replaces both. 100 milliseconds after the last change, `handle` computes the errors of the files that a client has open, and returns a `PublishDiagnosticsEffect` with those that changed. What was sent for the config and for other files stays. 1 second after the last change, `handle` does the same for the config and for every source file of the project, as the client reads it, and clears the errors of files that are gone. The errors of the config are not in the first step, because `config_errors` asks the plugins about every entity. A notification leftover is no effects. A notification that matches returns `Vec<IsographEffect>` and not `SendLspResponseEffect`. Bad `isograph/event` params are leftover (empty effects). An LSP request and an LSP response carry the `ClientId` of their connection. `handle` drops a response from a client not in `LiveSessions`; a response from a live client is no effects. `handle` of `Internal` is `Quit`. `handle` of `ConfigChanged` sets the `ConfigFile` and the `DiskFile`s that it carries, and returns `CompareArtifacts` with the path of the output directory, which stands for everything in it. `handle` of `ArtifactsChanged` returns `CompareArtifacts` with its directory and its paths. `handle` of `ArtifactsDiffer` arms the compile debounce. The task that accepts connections owns the `ClientIdSource` and gives each connection its `ClientId`. After the answer to `initialize`, the session posts `ClientConnectionEvent::Started` with its `ClientId`, and then the messages of the client in their order. `handle` stores the session under that `ClientId`. When the client accepts diagnostics, `handle` also arms the two diagnostics timers, so an editor without an open document receives the errors of the project. A `DiskScan` that changes a file arms the compile debounce. `handle` of that `TimerFired` computes every source file's errors as `compiler_client` reads them. After computing errors, the compile fire generates every artifact when the project has no errors, and returns `WriteArtifacts` with all of them, also when none changed. `handle` does not know which files are on disk. `handle` of `Timer` uses `trigger_if_matching`. `handle` does not sleep. `handle` does not touch the socket. The effect loop writes the `Response`.

Scope of disk files is the watcher's job. The watcher posts a path that is a source file (it matches `source_files` and `TProfile::HostLanguage::should_include_source_file` includes it). It also posts the files of the plugins, which are not source files. `handle` stores every file of a `DiskScan` as a `DiskFile`. The memo `source_file_paths` lists the paths that match the globs of the config, and the path of `built_ins.iso`, whose text is part of the compiler; the editor receives the diagnostics of the paths in that list, of the files in which a plugin found errors, and of the Markdown documents that it has open. `handle` does not know about gitignore.

## Outer

The binary is the outer. Each source is outside `handle` and feeds it. One process, one channel, one worker that owns `IsographState`. Sources do not read state. Performers do not mutate it.

- Watcher: each batch of OS notifications becomes one `DiskScan`. The watcher reads the text of the files. `handle` does not. The watcher posts in-process on the event channel. It does not run the CLI and it does not write to the LSP port. At startup, after each edit of the config and when the operating system lost events, the daemon reads the config, every source file that its globs match and the files of the plugins, and posts them as one `ConfigChanged`. If it changes neither the config nor one of these files, `handle` does not compile. It always returns `CompareArtifacts` for the whole output directory, because changes in it can be among the lost events. The first one is posted before the LSP port accepts its first connection, so every session's events follow it.
- Files of plugins: `ProjectFiles` in `discover.rs` has the globs of the config and the paths of the files that the plugins need. After every batch with an event that changes something, `scan_changes` reads all files of the plugins again and adds them to the `DiskScan`. It does not compare the paths of the events with the paths of the files, because a file of a plugin can be a link to another file. A text that is equal to the old one is not a change, so the writes of the daemon itself cause one more read and no compile. `watch_outside` watches the folders outside the folder of the config: the output directory with everything in it, and the folder of each file of a plugin without the folders in it. If such a file is a link, the folder of its target is watched too. If a folder does not exist, the closest folder above it is watched until the folder is created. The set of folders is computed again after each batch of events and each time the config is read. The files of the plugins are read after a new watch starts, because an earlier change has no event.
- LSP port: LSP JSON-RPC on `{slug}.port`. `isograph stop` is a client on Windows: initialize, `initialized`, notification `isograph/event` whose params are `InternalEvent` (`Quit`). After initialize the session posts every message as `Lsp` with its `ClientId`. It does not interpret methods. `handle` answers a request with a `SendLspResponseEffect`, which has the response and the `sender` of that client's `LiveSession`. `handle` of `Lsp` is isograph's server-loop match. A request leftover is `MethodNotFound`. A notification leftover is no effects. `isograph/event` is the first notification arm and runs `handle` of `Internal`. Bad `isograph/event` params do not kill the daemon. `textDocument/didOpen` / `didChange` / `didClose` are notification arms; hover and `semanticTokens/full` are request arms. Effects from `handle` (`PublishDiagnosticsEffect`) become LSP notifications (`publishDiagnostics`). They carry the errors of the source files and the errors of the config. The `isograph/errors` request returns all compiler errors for the requesting client’s source files. `handle` returns `ReadProject`, as for `isograph/compile`, so the response describes the files on disk when the request arrives, also if the watcher has not reported a change yet. A source file that cannot be read is a compiler error, as after a file event. If the read changed something, `handle` also starts the timers of the diagnostics and of the compile. A client with no open buffers shares the results that the compiler stored.
- The `isograph/watchErrors` request subscribes a session to disk diagnostics and returns the initial report in the same event. An invalid request or a failed report returns an error. The compiler shares one disk result across subscribers. Each session receives `isograph/errorsChanged` when its list changes, including when the last error disappears. Closing the session ends its subscription.
- `isograph errors` starts the daemon if needed and prints the result of `isograph/errors`. It exits with code 0 for a clean project, 1 for compiler errors and 2 if the command fails. An invalid config is a compiler error. It comes first and has a path and a message. It has a position if the config is a `.json` file whose text is not a valid config, or that has an invalid pattern in `source_files` or an error in the section `plugins`. A command that needs a daemon uses the running one and does not read the config first. A command that has to start a daemon loads the config and refuses an invalid one with all errors of the config. A conflict between types or between fields of plugins is not one of these errors, because it depends on the entities of the project. A file of a plugin that cannot be read is not one either, because this check does not read the files. The daemon reports both after the start. `isograph restart` does so before it stops the running daemon.
- `isograph compile` starts the daemon if needed and sends `isograph/compile`. `handle` returns `ReadProject`, and the effect loop passes it to the task that reads the disk, in order with file events. That task loads the config, scans every source file and posts `ProjectRead`. A source file that cannot be read is a compiler error with a path and no position. If a folder that can hold source files cannot be listed, it is unknown which files exist, so the request fails and `handle` applies nothing. Otherwise `handle` applies the changes, cancels the pending compile and computes the errors on disk. A project with errors, which includes an invalid config, writes only the file of the built-in entities and responds with the errors. An invalid config has no output directory, so nothing is written. A clean project returns `WriteArtifacts`, which carries the request. The effect loop compares the whole output directory with the last write, writes the files and posts `ArtifactsReplaced`, and `handle` then responds. Each request has its own scan. The command has the exit codes of `isograph errors`, and the daemon keeps running.
- `isograph graph` starts the daemon if needed, sends `isograph/graph` and prints a diagram of everything that the top-level `fn` literals reach. `--format` is `mermaid`, the default, or `graphviz`. The daemon reads the disk first, as it does for `isograph/errors`. Each `field` with a selection set is a box, and its selections are a tree of nodes in the box. A top-level `fn` with a selection set is a box too, and one that selects a field without a selection set after it is a node. A thick arrow goes from a node to the box of the field that the node selects. Selections are ordered by kind and name, not as in the source. A `fn` in a selection set and a selection set without a field, as in `details: { name }`, are nodes with their selections below them. What does not parse or resolve is left out. A `_` arm of a `match` names no variant, so it has no node, and its selections are in the node or the box around the `match`. The command exits with code 0, also for a project with errors, and 2 if it fails.
- Idle shutdown: the daemon quits after 60 minutes with no connected client and no change of a source file, of a file of a plugin or of the config. The timer `IdleShutdown` starts at boot and when the last session ends. A new session cancels it, so an open editor, `isograph errors --watch` and a request in progress each keep the daemon running. While the timer runs, a change to one of these files restarts it. Other file events do not. When the timer fires, `handle` returns `Kill`. The next command that needs the daemon starts it.
- Garbage collection: the timer `GarbageCollection` runs while a collection is scheduled. `handle` schedules one whenever it reads the errors of files: when the timer of the diagnostics or of the compile fires, and when it answers `isograph/errors` or `isograph/watchErrors`. It also schedules one when it answers `isograph/graph`. `isograph/compile` starts the timer of the diagnostics. The timer fires after 30 seconds without such a read, and at the latest 5 minutes after the first one. `handle` then calls `run_garbage_collection` of Pico (pico.md, Garbage collection).
- Timers: `IsographState` has one map, `Timers`, from `TimerPayload` to the guard of the timer that runs. `TimerPayload::delay` states how long the timer waits after the last call of `arm`, and an optional limit that counts from the first call. The compile waits for 100 milliseconds without a change of a source file and without a change of the output directory by somebody else. A new timer is one variant of `TimerPayload`, with its delay and its arm in `handle_timer_fired`.
- Effect loop: performs `Kill`, `SendLspResponseEffect`, `Timer`, `CompareArtifacts`, `WriteArtifacts`, `WriteBuiltIns`, `ReadProject`. `Timer` is `schedule_timer`, which posts `IsographEvent::Timer(timer.event)`.
- Artifact writer: the effect loop owns an `ArtifactWriter`, which holds the output directory and the files that its last write left there. A write compares the new files with them, writes the files that differ and deletes the rest, so a compile that changes one file writes one file. For `CompareArtifacts`, the writer compares the paths with what it wrote last. If they differ, it posts `ArtifactsDiffer`, and the next write deletes the directory and writes every file. If the writer has not written yet, or if the config names another directory, there is nothing to compare with. The writer then reads the directory, writes the files that differ and deletes the rest. If its last write failed, the writer has deleted the directory, so the next write compares with an empty directory. If the directory holds anything that the daemon cannot have written, such as a link, or cannot read, the writer deletes the directory and writes every file. If the directory holds the config, for example through a new link, or if a file has the name of one of its parent directories, the writer returns an error and changes nothing. It then does not know what the directory holds, so the next report of a change there causes a write, which deletes the directory and writes every file. If the daemon cannot delete the directory, it logs an error and writes nothing, and the next write tries again to delete it. If a write of the files that differ fails, for example because a file is read-only, the writer deletes the directory and writes every file. If that fails too, it deletes the directory again and returns the error, so the directory never holds only a part of the files. If the daemon can delete only the content of the directory, for example because its parent is read-only, it leaves the empty directory and writes into it.
- The file of the built-in entities in a project with errors: `handle` returns `WriteBuiltIns` in place of `WriteArtifacts`. The writer reads this one file from disk, writes it if it differs, and leaves every other file. If somebody else changed the directory, the next `WriteArtifacts` still deletes it and writes every file. If the directory is a link, nothing is written, and the next `WriteArtifacts` replaces the link.
- Changes in the output directory: the watcher posts the paths in it that were created, changed, moved or deleted as `ArtifactsChanged`, after the `DiskScan` of the same batch. `handle` passes them to the writer as `CompareArtifacts`. The writer reads only the reported files, and everything below a reported directory. The writes of the daemon are reported too. They are equal to what the writer wrote last, so nothing follows. If the paths differ, somebody else changed the directory. The compile debounce then waits until nobody has changed the directory for 100 milliseconds, and the write deletes it and writes every file, also if only one file changed. The wait exists because the watcher reports nothing for a file that is deleted within 100 milliseconds of its creation. If the daemon wrote while an `rm -rf` ran, such files would stay missing. A save during that time is written when the directory is quiet. If the project has errors, only the file of the built-in entities is written, because the output of an earlier state must not replace files that, for example, a `git checkout` brought in. The first write after the fix deletes the directory and writes every file. The reports of a failed write cause no other write, because the writer has deleted the directory and compares with an empty one. If it could not delete the directory, they can cause another attempt. The watcher does not report changes in the directory of a previous config, and a `ConfigChanged` also follows lost events. This is why the writer compares the whole directory after it. The watcher covers the directory of the config. If `output_directory` is outside of it, or is a link that leads out of it, the watcher also covers `output_directory`. While `output_directory` does not exist, the watcher covers the closest directory above it, without its subdirectories. After each batch of file events and each read of the config, it checks whether `output_directory` is still the same directory. If not, for example because a link has another target, the watcher covers the new one, and the writer compares the whole directory.
- Another program that changes the generated files after each write: the writer counts the writes in a row that had the same reaction and the same `ProjectVersion`. `IsographState::version` increases with each change of a source file or a file of a plugin on disk or of the config, and with each `isograph compile`, and each `WriteArtifacts` carries it. The first write of a new version is therefore never refused. A reaction is a change that the writer finds within 5 seconds of the end of its write, and after which a generated file exists with a text that the daemon did not write. In a project with errors, the 5 seconds apply only to the first change by somebody else. Each later change until the next `WriteArtifacts` counts at any time, because the writer does not restore the whole directory in between. It is the same reaction if the same file has the same text again. A deleted file is not a reaction, so somebody who deletes the directory several times gets it back each time. After 3 such writes, the writer leaves the directory as it is and posts `ArtifactCycle` with the path of the file and the version of the refused write. If the project has a newer version, `handle` ignores the event, because the compile of that version writes again. Otherwise it stores the event in `IsographState::artifact_cycle` and sends `window/showMessage` to each connected session. While the project has the version of the refused write, the change is one of the errors of the project, so nothing is written, `isograph errors` prints it, and editors still get answers. A change of the generated files does not increase the version, and neither does a report about a source file whose text is the same.

The sources are theoretically separate daemons. They are one process because they share `Database` and because a socket hop on every save is the wrong latency.

### Editor connections

`isograph lsp` connects the editor to one server in the proxy process and to a daemon for each project that the editor opens. The in-process server answers `initialize` and `shutdown`. It has no source files or watcher and writes nothing to disk. Starting the proxy with no open documents starts no daemon.

On `textDocument/didOpen`, the editor reader looks up the config before reading the next message. It posts an `Open` event with the document and the result of the lookup. `--config` selects one project for the window. Automatic lookup skips non-file URIs and paths inside `node_modules`. The proxy routes subsequent requests and edits by document URI. For example, a definition request in a nested project goes to that project’s daemon even if an outer project also compiles the file.

The first open for a canonical config path starts a worker that connects to the daemon or starts it. Each connection attempt has its own serial number. While the daemon initializes, its messages wait in order and other projects continue to answer requests. If the daemon advertises different capabilities from the ones the editor received, the proxy shows the restart command for that config and continues with the queued messages.

When a daemon disconnects, the proxy answers that session’s pending editor requests with `ContentModified` and removes the session’s diagnostics. For an open document, only a publication from the current server can replace or clear the diagnostics shown in the editor. If the project still has open documents, the proxy reconnects and reopens them with their latest text and versions. A retry during initialization retains the queue. The proxy ignores late events from the old connection and limits retries after crashes or retryable connection failures to four in three minutes per project.

For a closed file inside a connected project folder, the nearest connected project supplies its diagnostics. For a closed file outside every connected project folder, the editor receives the combined diagnostics from all projects reporting errors for that file. When one project clears its errors or disconnects, the editor still shows the other projects’ errors.

The in-process server handles documents without a config, documents whose config lookup failed, and documents whose daemon failed to start or initialize. A discovery error goes to the editor. A failed daemon produces one message for its project. For documents served in-process, the proxy answers formatting, formatting on save, definition, references, prepare rename and rename with `null`. The CLI sends `isograph/compile`, `isograph/errors`, `isograph/graph` and `isograph/watchErrors` directly to a daemon. The editor receives `MethodNotFound` for those requests on stdio.

After `shutdown`, the proxy starts no new daemon. An editor `exit` or EOF closes its connections. The daemons remain available to other editors until idle shutdown.

## Ports

Figaro is one process per machine, so a default port is enough. Isograph is one process per config. Two configs cannot share a port.

The LSP port binds `127.0.0.1:0`. The kernel assigns a port from its local/dynamic range. There is no `--port`. After the lock, `run_daemon` unlinks the leftover `{slug}.port`, then `serve` binds, starts the watcher and writes the port file, a sibling of its lock (`{slug}.lock` → `{slug}.port`). After that it reads the config, so an edit during startup is an event of the watcher. A config that is invalid at that moment is a compiler error, as after an edit. The port file is JSON that names the port, the daemon's pid and the build of its executable (`{"port":53124,"pid":4711,"build":"76fff5bb42953b698775c90b82d5cc6b"}`). The build is the identifier that the linker wrote: `LC_UUID` on macOS, the GNU build id on Linux, and the PDB GUID and age on Windows. Every command except `status`, `stop`, `restart` and the hidden `daemon` compares it with its own before doing anything. If the builds differ and the port accepts a connection, the command prints both builds and exits with 2. `serve` writes `{slug}.port.tmp` and renames it to `{slug}.port`, so a reader never sees a partial file. `isograph start` and `isograph restart` return once the port file names the pid that holds the lock. They wait on the OS file watcher of the lock's directory and on `await_free_at` of the lock. This wait does not connect to the port and does not poll. A lock that comes free first fails the verb. After 5 seconds, the verb reads the port file once more, and fails if the daemon is still not listening. On quit, after `Kill` ends the loops, `serve` unlinks the file, then `process::exit(0)`. Flock is released when the holder dies.

There is one listener. The watcher posts in-process.

## Event

An event is something that happened, already carrying what the source knows.

```rust
enum IsographEvent {
    Lsp(LspEvent),
    Internal(InternalEvent),
    DiskScan(DiskScanEvent),
    ConfigChanged(ConfigChangedEvent),
    ProjectRead(ProjectReadEvent),
    ArtifactsReplaced(ArtifactsReplacedEvent),
    ArtifactsChanged(ArtifactsChangedEvent),
    /// The artifact folder is not as the last write left it.
    ArtifactsDiffer,
    ArtifactCycle(ArtifactCycleEvent),
    ClientConnection(ClientConnectionEvent),
    Timer(freddie_timer::TimerFired<TimerPayload>),
}

enum LspEvent {
    Request(LspRequest),
    Notification(LspNotification),
    Response(LspResponse),
}

struct ConfigChangedEvent {
    config: ConfigFile,
    scan: DiskScanEvent,
}

/// A request that is answered from the files on disk.
enum ProjectRequest {
    Compile(AfterCompute),
    Errors(AfterCompute),
    Graph(AfterCompute),
}

/// The project on disk at one moment after `request` arrived.
struct ProjectReadEvent {
    request: ProjectRequest,
    read: Result<ConfigChangedEvent, ReadProjectError>,
}

struct ArtifactsReplacedEvent {
    request: AfterCompute,
    result: Result<(), WriteArtifactsError>,
}

/// From the watcher, which reports the writes of the daemon too.
struct ArtifactsChangedEvent {
    folder: ArtifactFolder,
    /// The path of the folder stands for everything in it.
    paths: BTreeSet<AbsolutePath>,
}

/// Another program changed this generated file in the same way after each of
/// the last writes, so the writer stopped.
struct ArtifactCycleEvent {
    path: AbsolutePath,
    /// The version of the refused write.
    version: ProjectVersion,
}

struct LspRequest {
    client: ClientId,
    request: lsp_server::Request,
}

struct LspNotification {
    client: ClientId,
    notification: lsp_server::Notification,
}

struct LspResponse {
    client: ClientId,
    response: lsp_server::Response,
}

struct DiskScanEvent {
    /// Relative to the config directory. Only a complete walk proves that
    /// unlisted files disappeared.
    complete_subtrees: BTreeSet<RelativePathToSourceFile>,
    /// The text of each file, or the error of reading it.
    files: Vec<(RelativePathToSourceFile, DiagnosticResult<String>)>,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind")]
enum InternalEvent {
    Quit,
}
```

`DiskScan` is a filesystem fact. `files` has the text of each source file and of each file of a plugin that the watcher read. `handle` does not open the path. `handle` removes every `DiskFile` at or below a path in `complete_subtrees` that `files` does not contain. A deleted file or folder is therefore a complete subtree without files. notify does not deliver one `Remove` per child of a folder. There is no event for a move. A rename has both paths in `complete_subtrees`, and `files` has what is at the new one. pico sources are keyed by path; a rename is remove old plus intern new. A directory is not a `DiskFile`. If a `DiskScan` changes nothing, `handle` returns no effects.

The watcher resolves the path that the OS reports and makes it relative to the config directory. A `DiskScan` never has a path that is not UTF-8.

The files at startup arrive in one `ConfigChanged`.

`InternalEvent` values come from outside the daemon. `Lsp` is not `Internal`; the session posts it from the socket.

The wire is `serde_json` of `InternalEvent`. A frame that is not a valid `InternalEvent` is logged and dropped. The connection stays up. `Lsp` is not a wire kind.

`Quit` is SIGTERM, and a `Quit` frame on the socket (`isograph stop` on Windows). `handle` returns `Kill`.

## Effect

An effect is inert data. The effect of a message to a client has the message and the sender of that client's `LiveSession`, so a test compares the message. Performing an effect is the effect loop's job. The effect loop never mutates the state.

```rust
enum IsographEffect {
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    Timer(TimerEffect<TimerPayload>),
    CompareArtifacts(CompareArtifactsEffect),
    WriteArtifacts(WriteArtifactsEffect),
    WriteBuiltIns(WriteBuiltInsEffect),
    ReadProject(ProjectRequest),
}

struct SendLspResponseEffect {
    sender: Sender<lsp_server::Message>,
    response: lsp_server::Response,
}

struct PublishDiagnosticsEffect {
    sender: Sender<lsp_server::Message>,
    notifications: Vec<lsp_server::Notification>,
}

/// Posts `ArtifactsDiffer` if something at or below `paths` is not as the last
/// write left it.
struct CompareArtifactsEffect {
    folder: ArtifactFolder,
    /// The path of the folder stands for everything in it.
    paths: BTreeSet<AbsolutePath>,
}

/// Makes the folder hold exactly `files`.
struct WriteArtifactsEffect {
    folder: ArtifactFolder,
    files: ArtifactFiles,
    version: ProjectVersion,
    /// Waits for the files. Its write first compares the whole folder.
    request: Option<AfterCompute>,
}

/// Writes the file of the built-in entities, and leaves the other files of the
/// folder as they are.
struct WriteBuiltInsEffect {
    folder: ArtifactFolder,
    file: (ArtifactPath, String),
    version: ProjectVersion,
}
```

`Kill` ends the effect loop. `run` returns. The process exits.

## State

`IsographDb` is the pico database. Disk files and open editor buffers are source nodes. Compilation is derived.

```rust
#[derive(Db)]
struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    /// A memo can read this field, although Pico does not track it, because
    /// its value never changes after the database is created.
    plugins: Plugins<TProfile>,
}

struct DiskFileMap(pub BTreeMap<RelativePathToSourceFile, SourceId<DiskFile>>);

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct DiskFile {
    #[key]
    path: RelativePathToSourceFile,
    /// The text, or the error of the last attempt to read it.
    contents: DiagnosticResult<String>,
}

struct EditorBufferMap(pub BTreeMap<EditorBufferKey, SourceId<EditorBuffer>>);

struct EditorBufferKey {
    client: ClientId,
    path: RelativePathToSourceFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct EditorBuffer {
    #[key]
    key: EditorBufferKey,
    contents: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct EditorBufferLanguage {
    #[key]
    key: EditorBufferKey,
    language: DocumentLanguage,
}
```

A path may have a `DiskFile`, one `EditorBuffer` per client that has it open, both, or neither. The tracked maps are which paths currently have a `DiskFile` and which `(client, path)` pairs have an `EditorBuffer`. The memo `source_file_paths` lists the source files among them for one client, and always the path of `built_ins.iso`, which needs neither a `DiskFile` nor an `EditorBuffer`. The text of each path in the list is read through `file_contents`. `handle` is the only writer of `DiskFile` and `EditorBuffer`.

The compiler reads through `file_contents` as its own client, `compiler_client`, which `ClientIdSource::new` returns together with the source of the other IDs. No `LiveSession` and no `EditorBuffer` has it, so it reads disk. Artifact generation is the `WriteArtifacts` effect `handle` returns after compile.

`file_contents(db, client, path)` reads that client's `EditorBuffer` when it exists, otherwise `DiskFile`. For the path of `built_ins.iso` it returns the text that is part of the compiler. It is the only reader of file text. Semantic tokens, formatting, and `willSaveWaitUntil` read through it with the asking client's `ClientId`. The LSP adapter does not generate artifacts.

## Dispatch

`DiskScan` calls `set_disk_file` for each file whose text changed, and `remove_disk_file` for each file that disappeared. `DidOpenTextDocument` calls `open_editor_buffer` with the language of the document, and `DidChangeTextDocument` calls `set_editor_buffer` with the text of its last change, both for the notification's client. `DidCloseTextDocument` calls `remove_editor_buffer`. `ClientConnectionEvent::Gone` calls `remove_editor_buffers_of_client`. An LSP notification carries the `ClientId` of its connection. `handle` drops a notification from a client not in `LiveSessions`. `Quit` returns `Kill`.

## Watch and batch

Watch mode is the process listening for `DiskScan` and `ConfigChanged` and compiling.

Batch mode is watch mode from a fresh start. Startup is one `ConfigChanged`; the same `handle` runs.
