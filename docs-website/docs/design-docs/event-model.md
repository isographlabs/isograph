# Event model

Two layers, one `handle`.

Inner: `handle(state, event) -> Vec<IsographEffect>`. No filesystem, no LSP, no socket. The test harness calls this function. The running binary calls this same function. There is not a second copy for tests.

Outer: the real process. It listens to the filesystem, speaks LSP, and performs effects. Every path into the process becomes an event, then `handle`, then effects.

The process does not read the filesystem inside `handle`. Facts about files arrive as events: a path is present with these contents, or a path is absent. Writing files is an effect.

This is figaro's shape. Figaro's events are keys and OS reports. Isograph's events are file changes, editor buffers, and completed work.

The building blocks are `Config`, `IsographEvent`, `IsographEffect`, `ClientId`, `DiskFile`, and `EditorBuffer`. The state is a pico database.

A binary is compiled with one `HostLanguage`. It is static for the process. The config file's fields depend on it. A `CompilationProfile` names the `HostLanguage` as its only associated type. `IsographDb<TProfile>` and `IsographState<TProfile>` take the profile.

Landing order for the implementation slices is `refactors/pending/event-model.md`.

## Config

There is one isograph process per config file.

```rust
struct Config {
    path: PathBuf,
}
```

Figaro has one process on the machine (`Instance::global`). Isograph has one process per `Config` (`Instance::named`). `freddie_cli` is the same crate in both.

The process is found by `--config`, or by the nearest `isograph.config.json`, `isograph.config.js`, or `isograph.config.ts` at or above the current directory. At one directory, that order: json, then js, then ts. Two paths to one file are one process.

A `.json` config is data. A `.js` or `.ts` config is a module that exports the config object (`export default` or `module.exports`). Loading it runs the file with an executor and reads JSON from stdout.

Watch mode and the LSP adapter are that process. They share the pico database.

```rust
enum Filesystem {
    Watch,
    Injected,
}
```

`Watch` starts a source that observes the OS and emits `DiskChanged`. `Injected` does not scan and does not watch. The LSP port listens in both modes. The CLI and the adapter submit `Internal` events into the same `handle`. `Watch` posts in-process. `Injected` still uses `isograph send`.

## Inner

```rust
fn handle(state: &mut IsographState, event: IsographEvent) -> Vec<IsographEffect>
```

`IsographState` is the process wrapper (`db: IsographDb`, live sessions, `timers`, `client_ids`, `compiler_client`). A guard of a timer is not a pico source. `IsographDb` is the pico database. The test harness calls `handle`. It does not start a daemon, open a socket, or write a file. A test constructs a `DiskChanged` or an `LspNotification`, runs `handle`, and asserts the effects and the `DiskFile` sources. The binary's event loop calls the same `handle` with the same types.

`IsographEvent` is `Lsp(LspEvent)` | `Internal(InternalEvent)` | `DiskScan(DiskScanEvent)` | `ConfigChanged(ConfigChangedEvent)` | `ProjectRead(ProjectReadEvent)` | `ArtifactsReplaced(ArtifactsReplacedEvent)` | `ArtifactsChanged(ArtifactsChangedEvent)` | `ArtifactsDiffer` | `ArtifactCycle(ArtifactCycleEvent)` | `ClientConnection(ClientConnectionEvent)` | `Timer(TimerFired<TimerPayload>)`. `LspEvent` is `Request` / `Notification` / `Response`. `handle` of `Lsp` matches those and runs isograph request/notification dispatch. A request leftover is `method_not_found`: one immediate `SendLspResponseEffect`. HelloWorld returns `LogHelloWorld`. An accepted `didOpen`, `didChange`, or `didClose`, and a `DiskChanged` whose path is applied, arm two diagnostics timers. Each change replaces both. 100 milliseconds after the last change, `handle` computes the errors of the files that a client has open and of the config, and returns a `PublishDiagnosticsEffect` with those that changed. What was sent for other files stays. 1 second after the last change, `handle` does the same for every source file of the project, as the client reads it, and clears the errors of files that are gone. That is the plumbing the previous sentence named: a handler returns a timer plus an event. A notification leftover is no effects. A notification that matches returns `Vec<IsographEffect>` and not `SendLspResponseEffect`. Bad `isograph/event` params are leftover (empty effects). An LSP request and an LSP response carry the `ClientId` of their connection. `handle` drops a response from a client not in `LiveSessions`; a response from a live client is no effects. `handle` of `Internal` is `HelloWorld` / `Quit` / `DiskChanged`. `handle` of `ConfigChanged` sets the `ConfigFile` and the `DiskFile`s that it carries, and returns `CompareArtifacts` with the path of the output directory, which stands for everything in it. `handle` of `ArtifactsChanged` returns `CompareArtifacts` with its directory and its paths. `handle` of `ArtifactsDiffer` arms the compile debounce. `ClientConnectionEvent::Started` carries the session and a channel; `handle` mints the `ClientId` from `IsographState.client_ids`, stores the session under it, and returns `AssignClientId`. When the client accepts diagnostics, `handle` also arms the two diagnostics timers, so an editor without an open document receives the errors of the project. The session forwards nothing until it receives the id. An applied `DiskChanged` arms the compile debounce. `handle` of that `TimerFired` computes every source file's errors as `compiler_client` reads them. After computing errors, the compile fire generates every artifact when the project has no errors, and returns `WriteArtifacts` with all of them, also when none changed. `handle` does not know which files are on disk. `handle` of `Timer` uses `trigger_if_matching`. `handle` does not sleep. `handle` does not touch the socket. The effect loop writes the `Response`.

Scope of disk files is the watcher's job. The watcher posts a path that is a source file (it matches `source_files` and `TProfile::HostLanguage::should_include_source_file` includes it). `handle` stores every `File` `Present` as a `DiskFile`. The memo `source_file_paths` lists the paths that match the globs of the config; the editor receives the diagnostics of the paths in that list, and of the Markdown documents that it has open. `handle` does not know about gitignore. `isograph send` may inject any path, and the memo lists it by the same rule.

## Outer

The binary is the outer. Each source is outside `handle` and feeds it. One process, one channel, one worker that owns `IsographState`. Sources do not read state. Performers do not mutate it.

- Watcher: OS notifications become `DiskChanged` (path plus contents or absent). It may read the disk to fill `Present.contents`. `handle` does not. The watcher posts in-process on the event channel. It does not run the CLI and it does not write to the LSP port. At startup, after each edit of the config and when the operating system lost events, the daemon reads the config and every source file that its globs match, and posts them as one `ConfigChanged`. If it changes neither the config nor a source file, `handle` does not compile. It always returns `CompareArtifacts` for the whole output directory, because changes in it can be among the lost events. The first one is posted before the LSP port accepts its first connection, so every session's events follow it.
- LSP port: LSP JSON-RPC on `{slug}.port`. `isograph send` is a client: initialize, `initialized`, notification `isograph/event` whose params are `InternalEvent` (`HelloWorld` / `Quit` / `DiskChanged`). After initialize the session posts every message as `Lsp`. It clones the writer only for requests. It does not interpret methods. `handle` of `Lsp` is isograph's server-loop match. A request leftover is `MethodNotFound`. A notification leftover is no effects. `isograph/event` is the first notification arm and runs `handle` of `Internal`. Bad `isograph/event` params do not kill the daemon. Later, `textDocument/didOpen` / `didChange` / `didClose` are notification arms; hover and `semanticTokens/full` are request arms. Effects from `handle` (`PublishDiagnosticsEffect`) become LSP notifications (`publishDiagnostics`). They carry the errors of the source files and the error of the config. The `isograph/errors` request returns all compiler errors for the requesting client’s source files. `handle` returns `ReadProject`, as for `isograph/compile`, so the response describes the files on disk when the request arrives, also if the watcher has not reported a change yet. A source file that cannot be read is a compiler error, as after a file event. If the read changed something, `handle` also starts the timers of the diagnostics and of the compile. A client with no open buffers shares the results that the compiler stored.
- The `isograph/watchErrors` request subscribes a session to disk diagnostics and returns the initial report in the same event. An invalid request or a failed report returns an error. The compiler shares one disk result across subscribers. Each session receives `isograph/errorsChanged` when its list changes, including when the last error disappears. Closing the session ends its subscription.
- `isograph errors` starts the daemon if needed and prints the result of `isograph/errors`. It exits with code 0 for a clean project, 1 for compiler errors and 2 if the command fails. An invalid config is a compiler error. It comes first and has a path and a message. It has a position if the config is a `.json` file whose text is not a valid config. A command that needs a daemon uses the running one and does not read the config first. A command that has to start a daemon loads the config and refuses an invalid one. `isograph restart` does so before it stops the running daemon.
- `isograph compile` starts the daemon if needed and sends `isograph/compile`. `handle` returns `ReadProject`, and the effect loop passes it to the task that reads the disk, in order with file events. That task loads the config, scans every source file and posts `ProjectRead`. A source file that cannot be read is a compiler error with a path and no position. If a folder that can hold source files cannot be listed, it is unknown which files exist, so the request fails and `handle` applies nothing. Otherwise `handle` applies the changes, cancels the pending compile and computes the errors on disk. A project with errors, which includes an invalid config, writes only the file of the built-in entities and responds with the errors. An invalid config has no output directory, so nothing is written. A clean project returns `WriteArtifacts`, which carries the request. The effect loop compares the whole output directory with the last write, writes the files and posts `ArtifactsReplaced`, and `handle` then responds. Each request has its own scan. With `Injected`, the task loads the config and scans no source files. The command has the exit codes of `isograph errors`, and the daemon keeps running.
- `isograph graph` starts the daemon if needed, sends `isograph/graph` and prints a diagram of everything that the top-level `fn` literals reach. `--format` is `mermaid`, the default, or `graphviz`. The daemon reads the disk first, as it does for `isograph/errors`. Each `field` with a selection set is a box, and its selections are a tree of nodes in the box. A top-level `fn` with a selection set is a box too, and one that selects a field without a selection set after it is a node. A thick arrow goes from a node to the box of the field that the node selects. Selections are ordered by kind and name, not as in the source. A `fn` in a selection set and a selection set without a field, as in `details: { name }`, are nodes with their selections below them. What does not parse or resolve is left out. A `_` arm of a `match` names no variant, so it has no node, and its selections are in the node or the box around the `match`. The command exits with code 0, also for a project with errors, and 2 if it fails.
- Idle shutdown: the daemon quits after 60 minutes with no connected client, no source change and no change of the config. The timer `IdleShutdown` starts at boot and when the last session ends. A new session cancels it, so an open editor, `isograph errors --watch` and a request in progress each keep the daemon running. While the timer runs, a change to a source file or to the config restarts it. Other file events do not. When the timer fires, `handle` returns `Kill`. The next command that needs the daemon starts it.
- Garbage collection: the timer `GarbageCollection` runs while a collection is scheduled. `handle` schedules one whenever it reads the errors of files: when the timer of the diagnostics or of the compile fires, and when it answers `isograph/errors` or `isograph/watchErrors`. It also schedules one when it answers `isograph/graph`. `isograph/compile` starts the timer of the diagnostics. The timer fires after 30 seconds without such a read, and at the latest 5 minutes after the first one. `handle` then calls `run_garbage_collection` of Pico (pico.md, Garbage collection).
- Timers: `IsographState` has one map, `Timers`, from `TimerPayload` to the guard of the timer that runs. `TimerPayload::delay` states how long the timer waits after the last call of `arm`, and an optional limit that counts from the first call. The compile waits for 100 milliseconds without a change of a source file and without a change of the output directory by somebody else. A new timer is one variant of `TimerPayload`, with its delay and its arm in `handle_timer_fired`.
- Effect loop: performs `LogHelloWorld`, `Kill`, `SendLspResponseEffect`, `Timer`, `CompareArtifacts`, `WriteArtifacts`, `WriteBuiltIns`, `ReadProject`. `Timer` is `schedule_timer`, which posts `IsographEvent::Timer(timer.event)`.
- Artifact writer: the effect loop owns an `ArtifactWriter`, which holds the output directory and the files that its last write left there. A write compares the new files with them, writes the files that differ and deletes the rest, so a compile that changes one file writes one file. For `CompareArtifacts`, the writer compares the paths with what it wrote last. If they differ, it posts `ArtifactsDiffer`, and the next write deletes the directory and writes every file. If the writer has not written yet, or if the config names another directory, there is nothing to compare with. The writer then reads the directory, writes the files that differ and deletes the rest. If its last write failed, the writer has deleted the directory, so the next write compares with an empty directory. If the directory holds anything that the daemon cannot have written, such as a link, or cannot read, the writer deletes the directory and writes every file. If the directory holds the config, for example through a new link, or if a file has the name of one of its parent directories, the writer returns an error and changes nothing. It then does not know what the directory holds, so the next report of a change there causes a write, which deletes the directory and writes every file. If the daemon cannot delete the directory, it logs an error and writes nothing, and the next write tries again to delete it. If a write of the files that differ fails, for example because a file is read-only, the writer deletes the directory and writes every file. If that fails too, it deletes the directory again and returns the error, so the directory never holds only a part of the files. If the daemon can delete only the content of the directory, for example because its parent is read-only, it leaves the empty directory and writes into it.
- The file of the built-in entities in a project with errors: `handle` returns `WriteBuiltIns` in place of `WriteArtifacts`. The writer reads this one file from disk, writes it if it differs, and leaves every other file. If somebody else changed the directory, the next `WriteArtifacts` still deletes it and writes every file. If the directory is a link, nothing is written, and the next `WriteArtifacts` replaces the link.
- Changes in the output directory: the watcher posts the paths in it that were created, changed, moved or deleted as `ArtifactsChanged`, after the `DiskScan` of the same batch. `handle` passes them to the writer as `CompareArtifacts`. The writer reads only the reported files, and everything below a reported directory. The writes of the daemon are reported too. They are equal to what the writer wrote last, so nothing follows. If the paths differ, somebody else changed the directory. The compile debounce then waits until nobody has changed the directory for 100 milliseconds, and the write deletes it and writes every file, also if only one file changed. The wait exists because the watcher reports nothing for a file that is deleted within 100 milliseconds of its creation. If the daemon wrote while an `rm -rf` ran, such files would stay missing. A save during that time is written when the directory is quiet. If the project has errors, only the file of the built-in entities is written, because the output of an earlier state must not replace files that, for example, a `git checkout` brought in. The first write after the fix deletes the directory and writes every file. The reports of a failed write cause no other write, because the writer has deleted the directory and compares with an empty one. If it could not delete the directory, they can cause another attempt. The watcher does not report changes in the directory of a previous config, and a `ConfigChanged` also follows lost events. This is why the writer compares the whole directory after it. With `Injected`, only `isograph compile` and an edit of the config find changes by others. The watcher covers the directory of the config. If `output_directory` is outside of it, or is a link that leads out of it, the watcher also covers `output_directory`. While `output_directory` does not exist, the watcher covers the closest directory above it, without its subdirectories. After each batch of file events and each read of the config, it checks whether `output_directory` is still the same directory. If not, for example because a link has another target, the watcher covers the new one, and the writer compares the whole directory.
- Another program that changes the generated files after each write: the writer counts the writes in a row that had the same reaction and the same `ProjectVersion`. `IsographState::version` increases with each change of a source file on disk or of the config, and with each `isograph compile`, and each `WriteArtifacts` carries it. The first write of a new version is therefore never refused. A reaction is a change that the writer finds within 5 seconds of the end of its write, and after which a generated file exists with a text that the daemon did not write. In a project with errors, the 5 seconds apply only to the first change by somebody else. Each later change until the next `WriteArtifacts` counts at any time, because the writer does not restore the whole directory in between. It is the same reaction if the same file has the same text again. A deleted file is not a reaction, so somebody who deletes the directory several times gets it back each time. After 3 such writes, the writer leaves the directory as it is and posts `ArtifactCycle` with the path of the file and the version of the refused write. If the project has a newer version, `handle` ignores the event, because the compile of that version writes again. Otherwise it stores the event in `IsographState::artifact_cycle` and sends `window/showMessage` to each connected session. While the project has the version of the refused write, the change is one of the errors of the project, so nothing is written, `isograph errors` prints it, and editors still get answers. A change of the generated files does not increase the version, and neither does a report about a source file whose text is the same.

`isograph lsp` is a stdio proxy onto the port. Walk-up / `--config` is the same as every other verb. It starts the daemon if needed, dials the port, and copies stdin/stdout. When it cannot reach a daemon at its start, it answers `initialize` without capabilities and sends the reason as `window/showMessage`. Dropping the editor drops the proxy and that connection. The proxy follows a daemon that is stopped or restarted. After a crash it starts a new daemon, connects and sends the open documents again, at most 4 times in 3 minutes, because an open document can crash every new daemon. The event `DaemonClosed` has the time of the crash, and `ProxyState::recent_crashes` has the earlier ones. A failed start, and a new daemon that dies before the proxy is connected to it, count too. The proxy tells a failed start from an error that another start cannot correct by the exit code of `isograph start`: 1 is every failure that `freddie_cli` reports, for example a daemon that dies while it starts, a daemon that is not ready in time or an unreadable lock, and 2 is an invalid config or a running daemon of another build. Each failed start is printed to stderr. If the last failure is a failed start, the message has its error. After the next crash, or at once for an error that another start cannot correct, such as an invalid config or a running daemon of another build, it sends the reason as `window/showMessage` and ends with a failure. After the `shutdown` request of the editor, the proxy starts no daemon. The editor then decides whether to start the proxy again. The protocol allows this message while the editor waits for the answer to `initialize`, but not before the editor sends that request. If the proxy loses the daemon before that, it waits for the request, sends the message and ends. The daemon stays up until the idle shutdown. Several editors share one process. The vscode-extension already spawns `isograph lsp` on stdio.

`isograph send` is a hidden LSP client of that port. It does not start the daemon. It is not in `--help`.

The sources are theoretically separate daemons. They are one process because they share `Database` and because a socket hop on every save is the wrong latency.

## Ports

Figaro is one process per machine, so a default port is enough. Isograph is one process per config. Two configs cannot share a port.

The LSP port binds `127.0.0.1:0`. The kernel assigns a port from its local/dynamic range. There is no `--port`. After the lock, `run_daemon` unlinks the leftover `{slug}.port`, then `serve` binds, starts the watcher and writes the port file, a sibling of its lock (`{slug}.lock` → `{slug}.port`). After that it reads the config, so an edit during startup is an event of the watcher. A config that is invalid at that moment is a compiler error, as after an edit. The port file is JSON that names the port, the daemon's pid and the build of its executable (`{"port":53124,"pid":4711,"build":"76fff5bb42953b698775c90b82d5cc6b"}`). The build is the identifier that the linker wrote: `LC_UUID` on macOS, the GNU build id on Linux, and the PDB GUID and age on Windows. Every command except `status`, `stop`, `restart` and the hidden `daemon` compares it with its own before doing anything. If the builds differ and the port accepts a connection, the command prints both builds and exits with 2. `serve` writes `{slug}.port.tmp` and renames it to `{slug}.port`, so a reader never sees a partial file. `isograph start` and `isograph restart` return once the port file names the pid that holds the lock. They wait on the OS file watcher of the lock's directory and on `await_free_at` of the lock. This wait does not connect to the port and does not poll. A lock that comes free first fails the verb, and a timeout of 5 seconds on that wait fails it too. On quit, after `Kill` ends the loops, `serve` unlinks the file, then `process::exit(0)`. Flock is released when the holder dies. `isograph send` reads the lock, then that file. `Held::Free` is not running and the file is not consulted. Lock held and the file absent means the daemon has taken the lock and has not bound yet, or is on the way out; send fails. Send does not wait.

There is one listener. There is no `{slug}.lsp` and no `freddie_event_socket`. `Watch` posts `DiskChanged` in-process. `Injected` uses `isograph send`, which carries `Present.contents` on the wire.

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
    Notification(lsp_server::Notification),
    Response(lsp_server::Response),
}

struct ConfigChangedEvent {
    config: ConfigFile,
    scan: DiskScanEvent,
}

/// A request that is answered from the files on disk.
enum ProjectRequest {
    Compile(AfterCompute),
    Errors(AfterCompute),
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
    request: lsp_server::Request,
    reply: crossbeam::channel::Sender<lsp_server::Message>,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind", content = "value")]
enum InternalEvent {
    DiskChanged(DiskChanged),
    AsyncWorkFinished,
    Quit,
}

#[derive(serde::Deserialize, serde::Serialize)]
enum DiskChanged {
    File(DiskFileChanged),
    FolderRemoved(FolderRemoved),
}

#[derive(serde::Deserialize, serde::Serialize)]
struct DiskFileChanged {
    path: AbsolutePath,
    presence: Presence,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct FolderRemoved {
    path: AbsolutePath,
}

#[derive(serde::Deserialize, serde::Serialize)]
enum Presence {
    Present(String),
    Absent,
}
```

`DiskFileChanged.path` and `FolderRemoved.path` are absolute and canonical. A frame with a relative path is not a valid `InternalEvent`, because `AbsolutePath` rejects the path when it is deserialized. A relative path is resolved by the source that constructed the event, never by `handle`.

`File` `Present` is create or modify or the destination of a move of a file. `File` `Absent` is delete or the source of a move of a file. `FolderRemoved` is delete or the source of a move of a directory: notify does not deliver one `Remove` per child. There is no `Moved` variant. A rename the watcher sees becomes `FolderRemoved` then file `Present`s, or file `Absent` then file `Present`. pico sources are keyed by path; a rename is remove old plus intern new. A directory is not a `DiskFile`.

`InternalEvent` values come from outside `handle`: `DiskChanged`. The CLI submits `Internal`. The watcher submits `DiskChanged`. `Lsp` is not `Internal`; the session posts it from the socket.

The wire is `serde_json` of `InternalEvent`. A frame that is not a valid `InternalEvent` is logged and dropped. The connection stays up. `Lsp` is not a wire kind.

`DiskChanged` is a filesystem fact. `File` `Present` carries the contents. `handle` does not open the path. The files at startup arrive in one `ConfigChanged`. In injected mode that event has the config and no files. `FolderRemoved` is a directory gone from disk.

`AsyncWorkFinished` is the answer to work `handle` asked the effect loop to do off-thread: a compilation. Tests and the CLI may inject it.

`Quit` is SIGTERM, and a `Quit` frame on the socket (`isograph send` and Windows `stop`). `handle` returns `Kill`.

## Effect

An effect is inert data. Performing it is the effect loop's job. The effect loop never mutates the state.

```rust
enum IsographEffect {
    LogHelloWorld,
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    AssignClientId(AssignClientIdEffect),
    Timer(TimerEffect<TimerPayload>),
    CompareArtifacts(CompareArtifactsEffect),
    WriteArtifacts(WriteArtifactsEffect),
    WriteBuiltIns(WriteBuiltInsEffect),
    ReadProject(ProjectRequest),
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

event-loop.md ships `HelloWorld` / `LogHelloWorld`, `Quit` / `Kill`, tokio `run_event_loop` / `run_effect_loop`, and `handle` returning `Vec<IsographEffect>`. send-events.md ships the event socket, the port file, `Serialize` + `Deserialize` on `IsographEvent`, and `isograph send`. filesystem-events.md makes `IsographDb` a pico database, adds `DiskChanged` with `Presence`, and interns `DiskFile`.

## State

`IsographDb` is the pico database. Disk files and open editor buffers are source nodes. Compilation is derived.

```rust
#[derive(Debug, Db)]
struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    phantom_data: PhantomData<TProfile>,
}

struct DiskFileMap(pub HashMap<PathBuf, SourceId<DiskFile>>);

#[derive(Debug, Clone, PartialEq, Eq, Source)]
struct DiskFile {
    #[key]
    path: PathBuf,
    contents: String,
}

struct EditorBufferMap(pub HashMap<EditorBufferKey, SourceId<EditorBuffer>>);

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
```

A path may have a `DiskFile`, one `EditorBuffer` per client that has it open, both, or neither. The tracked maps are which paths currently have a `DiskFile` and which `(client, path)` pairs have an `EditorBuffer`. The memo `source_file_paths` lists the source files among them for one client; their text is read through `file_contents` like any other path. `handle` is the only writer of `DiskFile` and `EditorBuffer`.

The compiler reads through `file_contents` as its own client, `compiler_client`, which `IsographState::new` mints first. No `LiveSession` and no `EditorBuffer` has it, so it reads disk. Artifact generation is the `WriteArtifacts` effect `handle` returns after compile.

`file_contents(db, client, path)` reads that client's `EditorBuffer` when it exists, otherwise `DiskFile`. It is the only reader of file text. Semantic tokens, formatting, and `willSaveWaitUntil` read through it with the asking client's `ClientId`. The LSP adapter does not generate artifacts.

event-loop.md ships `IsographDb` with no fields. filesystem-events.md makes `IsographDb` the pico database and interns `DiskFile`. lsp-open-files.md adds `EditorBuffer` and `editor_buffer_map`.

## Dispatch

`DiskChanged::File` with `Present` sets `DiskFile` from the payload. `DiskChanged::File` with `Absent` calls `remove_disk_file`. `DiskChanged::FolderRemoved` calls `remove_disk_files_from_path`. `DidOpenTextDocument` and `DidChangeTextDocument` (one change, no range) call `set_editor_buffer` for the notification's client. `DidCloseTextDocument` calls `remove_editor_buffer`. `ClientConnectionEvent::Gone` calls `remove_editor_buffers_of_client`. An LSP notification carries the `ClientId` of its connection. `handle` drops a notification from a client not in `LiveSessions`. `AsyncWorkFinished` records the result. `Quit` returns `Kill`.

## Watch and batch

Watch mode is the process listening for `DiskChanged` and compiling.

Batch mode is watch mode from a fresh start. Startup is one `ConfigChanged`; the same `handle` runs.
