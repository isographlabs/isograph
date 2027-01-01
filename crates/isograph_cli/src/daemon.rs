use std::io;
use std::net::{Ipv4Addr, TcpStream};
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use common_lang_types::AbsolutePath;
use freddie_timer::TimerEffect;
use isograph_compiler::{CompilationProfile, ConfigFile, ConfigText, Plugins};
use pico::Database;
use prelude::Postfix;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot::error::TryRecvError;

use crate::discover::{CONFIG_FILE_NAMES, ConfigPath, PortFilePath, ProjectFiles};
use crate::effect::{
    IsographEffect, PublishDiagnosticsEffect, WriteArtifactsEffect, WriteBuiltInsEffect,
};
use crate::event::{
    ArtifactCycleEvent, ArtifactsReplacedEvent, IsographEvent, ProjectReadEvent, ProjectRequest,
};
use crate::lsp_socket::{ClientIdSource, accept_loop};
use crate::state::{IsographState, ProjectVersion, handle};
use crate::timer::TimerPayload;
use crate::watch::{DiskRequest, ReadProjectError, Watcher, read_plugin_files};
use crate::write_artifacts::{ArtifactWriter, ComparedArtifacts, WriteArtifactsError};

pub fn run<TProfile: CompilationProfile>(
    config_path: ConfigPath,
    port_path: PortFilePath,
    plugins: Plugins<TProfile>,
) {
    unwind_panics_on_this_thread();
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            tracing::error!(error = %e, "could not start the tokio runtime");
            return;
        }
    };
    runtime.block_on(serve::<TProfile>(config_path, port_path, plugins));
    // Dropping the runtime would wait for a config script that never ends.
    runtime.shutdown_background();
}

/// `freddie_cli` sets a panic hook that aborts the process, and a hook runs
/// before `catch_unwind` can catch. A panic on another thread still aborts, and
/// so does a panic in a spawned task, because tokio would catch it and the
/// daemon would run on without the task.
fn unwind_panics_on_this_thread() {
    let this_thread = std::thread::current().id();
    let abort = std::panic::take_hook();
    let hook = move |info: &std::panic::PanicHookInfo<'_>| {
        if std::thread::current().id() == this_thread && tokio::task::try_id().is_none() {
            let backtrace = std::backtrace::Backtrace::capture();
            tracing::error!(%backtrace, "{info}");
        } else {
            abort(info);
        }
    };
    std::panic::set_hook(hook.boxed());
}

async fn serve<TProfile: CompilationProfile>(
    config_path: ConfigPath,
    port_path: PortFilePath,
    plugins: Plugins<TProfile>,
) {
    let (event_tx, event_rx) = unbounded_channel::<IsographEvent>();
    let (effect_tx, effect_rx) = unbounded_channel::<IsographEffect>();
    let (disk_tx, disk_rx) = unbounded_channel::<DiskRequest>();
    let listener = match tokio::net::TcpListener::bind(std::net::SocketAddr::from((
        std::net::Ipv4Addr::LOCALHOST,
        0,
    )))
    .await
    {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(error = %e, "could not bind the lsp socket");
            return;
        }
    };
    let port = match listener.local_addr() {
        Ok(addr) => addr.port(),
        Err(e) => {
            tracing::error!(error = %e, "could not read the lsp socket address");
            return;
        }
    };
    let Some(nonzero_port) = std::num::NonZeroU16::new(port) else {
        tracing::error!("the bound lsp socket has port 0");
        return;
    };
    let (compiler_client, client_ids) = ClientIdSource::new();
    let mut state = IsographState::<TProfile>::new(config_path.clone(), compiler_client, plugins);

    let mut watcher = match crate::watch::start(disk_tx.clone(), config_path.directory()) {
        Ok(watcher) => watcher,
        Err(e) => {
            tracing::error!(error = %e, "could not start the watcher");
            return;
        }
    };

    let port_file = crate::discover::PortFile {
        port: nonzero_port,
        pid: std::process::id(),
        build: crate::same_build::BuildId::of_this_process(),
    };
    if let Err(e) = crate::discover::write_port_file(port_path.reference(), port_file) {
        tracing::error!(error = %e, "could not write the port file");
        return;
    }
    tracing::info!(config = %config_path.path().as_path().display(), port, "isograph daemon up");

    // The watcher runs before this read, so a later edit is an event.
    let (mut change, files) = crate::watch::read_project::<TProfile>(
        config_path.reference(),
        plugins,
        crate::watch::warn_unreadable,
    );
    // Nothing is written before the event loop runs, so there is nothing to
    // compare yet.
    let _ = watcher.watch_outside(files.reference(), &[]);
    let config_directory = config_path.directory();
    read_plugin_files(&mut change.scan, files.reference(), config_directory);
    // `accept_loop` is first polled inside `select!`, so the events of every
    // session queue behind this event.
    let _ = event_tx.send(change.to());
    for effect in state.timers.arm(TimerPayload::IdleShutdown) {
        let _ = effect_tx.send(effect);
    }

    // This is a spawned task and not another `select!` arm, because an arm that
    // completes drops the other futures and skips the graceful shutdown that
    // this task runs.
    #[cfg(unix)]
    match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        Ok(mut term) => {
            let event_tx = event_tx.clone();
            tokio::spawn(async move {
                if term.recv().await.is_some() {
                    tracing::info!("SIGTERM: quitting");
                    let _ = event_tx.send(crate::event::InternalEvent::Quit.to());
                }
            });
        }
        Err(e) => {
            tracing::warn!(
                error = %e,
                "no SIGTERM handler; a terminated isograph will not run Kill"
            );
        }
    }

    // This uses `select!` and not `join!` because the effect loop ends on
    // `Kill` and the event loop never ends, since `_hold_events` holds a sender
    // for as long as `serve` runs.
    let _hold_events = event_tx.clone();
    tokio::select! {
        () = run_event_loop(state, event_rx, effect_tx) => {}
        () = run_effect_loop(effect_rx, event_tx.clone(), disk_tx) => {}
        () = accept_loop(listener, event_tx.clone(), client_ids) => {}
        () = run_disk_reader::<TProfile>(
            watcher,
            disk_rx,
            event_tx,
            config_path,
            plugins,
            files,
        ) => {}
    }
    // The session threads keep their connections open until the process
    // exits, and the process exits after the instance lock is released, so a
    // client whose connection closed does not find this daemon holding the
    // lock.
    let _ = std::fs::remove_file(port_path.as_path());
}

/// Returns a connection to a server that runs in this process and has no
/// project.
pub(crate) fn connect_without_config<TProfile: CompilationProfile>(
    directory: PathBuf,
) -> io::Result<TcpStream> {
    let config_path = AbsolutePath::try_from(directory.join(CONFIG_FILE_NAMES[0]))
        .map_err(io::Error::other)
        .and_then(|path| ConfigPath::try_from(path).map_err(io::Error::other))?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let listener = runtime.block_on(tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))?;
    let stream = TcpStream::connect(listener.local_addr()?)?;
    std::thread::spawn(move || {
        let (event_tx, event_rx) = unbounded_channel::<IsographEvent>();
        let (effect_tx, effect_rx) = unbounded_channel::<IsographEffect>();
        let (disk_tx, _) = unbounded_channel::<DiskRequest>();
        let (compiler_client, client_ids) = ClientIdSource::new();
        let mut state = IsographState::<TProfile>::new(config_path, compiler_client, &[]);
        // This is not a `ConfigChanged` event, because that event schedules a
        // compile, which writes `built_ins.iso`.
        state.db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":[]}"#.to_owned(),
        )));
        let server = async {
            tokio::select! {
                () = run_event_loop(state, event_rx, effect_tx) => {}
                () = run_effect_loop(effect_rx, event_tx.clone(), disk_tx) => {}
                () = accept_loop(listener, event_tx, client_ids) => {}
            }
        };
        let _ = catch_unwind(AssertUnwindSafe(|| runtime.block_on(server)));
        // The editor starts the server again only if the process ends.
        std::process::exit(1);
    });
    stream.wrap_ok()
}

async fn run_disk_reader<TProfile: CompilationProfile>(
    mut watcher: Watcher,
    mut disk_rx: UnboundedReceiver<DiskRequest>,
    event_tx: UnboundedSender<IsographEvent>,
    config_path: ConfigPath,
    plugins: Plugins<TProfile>,
    mut files: ProjectFiles,
) {
    let config_directory = config_path.directory();
    while let Some(request) = disk_rx.recv().await {
        let events = match request {
            DiskRequest::PathsChanged(events) => events,
            DiskRequest::ReadProject(request) => {
                let path = config_path.clone();
                let read = match request.reference() {
                    ProjectRequest::Compile(_) => tokio::task::spawn_blocking(move || {
                        crate::watch::try_read_project::<TProfile>(path.reference(), plugins)
                    }),
                    ProjectRequest::Errors(_) | ProjectRequest::Graph(_) => {
                        tokio::task::spawn_blocking(move || {
                            crate::watch::read_project::<TProfile>(
                                path.reference(),
                                plugins,
                                crate::watch::warn_unreadable,
                            )
                            .wrap_ok()
                        })
                    }
                };
                let read = match read.await {
                    Ok(Ok((mut change, new_files))) => {
                        files = new_files.or_globs(files.globs);
                        if let Some(changed) = watcher.watch_outside(files.reference(), &[]) {
                            let _ = event_tx.send(changed.to());
                        }
                        read_plugin_files(&mut change.scan, files.reference(), config_directory);
                        change.wrap_ok()
                    }
                    Ok(Err(error)) => error.wrap_err(),
                    Err(error) => ReadProjectError::Join(error).wrap_err(),
                };
                let _ = event_tx.send(ProjectReadEvent { request, read }.to());
                continue;
            }
        };
        if crate::watch::config_edit(events.as_slice(), config_path.reference()) {
            let path = config_path.clone();
            // Editors get answers while a config script runs.
            let read = tokio::task::spawn_blocking(move || {
                crate::watch::read_project::<TProfile>(
                    path.reference(),
                    plugins,
                    crate::watch::warn_unreadable,
                )
            });
            match read.await {
                Ok((mut change, new_files)) => {
                    let every_file_was_read = new_files.globs.is_some();
                    files = new_files.or_globs(files.globs);
                    // `ConfigChanged` compares the whole folder.
                    let _ = watcher.watch_outside(files.reference(), events.as_slice());
                    read_plugin_files(&mut change.scan, files.reference(), config_directory);
                    let _ = event_tx.send(change.to());
                    if every_file_was_read {
                        continue;
                    }
                }
                Err(error) => tracing::error!(%error, "could not read the project"),
            }
        }
        let new_watch = watcher.watch_outside(files.reference(), events.as_slice());
        let scan = crate::watch::scan_changes::<TProfile>(
            events.as_slice(),
            files.reference(),
            config_path.reference(),
        );
        if !scan.complete_subtrees.is_empty() || !scan.files.is_empty() {
            let _ = event_tx.send(scan.to());
        }
        let changed = new_watch.or_else(|| {
            let globs = files.globs.as_ref()?;
            crate::watch::changed_artifacts(events.as_slice(), globs, config_path.reference())
        });
        if let Some(changed) = changed {
            let _ = event_tx.send(changed.to());
        }
    }
}

pub(crate) async fn run_event_loop<TProfile: CompilationProfile>(
    mut state: crate::state::IsographState<TProfile>,
    mut event_rx: UnboundedReceiver<IsographEvent>,
    effect_tx: UnboundedSender<IsographEffect>,
) {
    while let Some(event) = event_rx.recv().await {
        let effects = handle(&mut state, event);
        for effect in effects {
            let _ = effect_tx.send(effect);
        }
    }
}

pub(crate) async fn run_effect_loop(
    mut effect_rx: UnboundedReceiver<IsographEffect>,
    event_tx: UnboundedSender<IsographEvent>,
    disk_tx: UnboundedSender<DiskRequest>,
) {
    let mut writer = ArtifactWriter::default();
    while let Some(effect) = effect_rx.recv().await {
        if perform(
            effect,
            &mut writer,
            event_tx.reference(),
            disk_tx.reference(),
        )
        .is_break()
        {
            break;
        }
    }
}

pub(crate) fn perform(
    effect: IsographEffect,
    writer: &mut ArtifactWriter,
    event_tx: &UnboundedSender<IsographEvent>,
    disk_tx: &UnboundedSender<DiskRequest>,
) -> ControlFlow<()> {
    match effect {
        IsographEffect::Kill => {
            tracing::info!("kill: exiting");
            ControlFlow::Break(())
        }
        IsographEffect::SendLspResponse(respond) => {
            let _ = respond
                .sender
                .send(lsp_server::Message::Response(respond.response));
            ControlFlow::Continue(())
        }
        IsographEffect::PublishDiagnostics(publish) => {
            tracing::debug!(
                notifications = publish.notifications.len(),
                "publishing diagnostics"
            );
            send_notifications(*publish);
            ControlFlow::Continue(())
        }
        IsographEffect::RefreshSemanticTokens(refresh) => {
            let _ = refresh.sender.send(refresh.request.to());
            ControlFlow::Continue(())
        }
        IsographEffect::CompareArtifacts(compare) => {
            match writer.compare(compare.folder.reference(), compare.paths.reference()) {
                ComparedArtifacts::AsWritten => {}
                ComparedArtifacts::Differ => {
                    let _ = event_tx.send(IsographEvent::ArtifactsDiffer);
                }
            }
            ControlFlow::Continue(())
        }
        IsographEffect::WriteArtifacts(write) => {
            let WriteArtifactsEffect {
                folder,
                files,
                version,
                request,
            } = write;
            tracing::debug!(
                folder = %folder.as_path().display(),
                files = files.0.len(),
                "writing artifacts"
            );
            if request.is_some() {
                // This write corrects a difference, so no other compile has to.
                let _ = writer.compare_whole_folder(folder.reference());
            }
            let result = writer
                .write(folder, files, version)
                .inspect_err(|error| report_artifact_cycle(error, version, event_tx));
            match request {
                Some(request) => {
                    let _ = event_tx.send(ArtifactsReplacedEvent { request, result }.to());
                }
                None => log_write_error(result),
            }
            ControlFlow::Continue(())
        }
        IsographEffect::WriteBuiltIns(write) => {
            let WriteBuiltInsEffect {
                folder,
                file,
                version,
            } = write;
            let result = writer
                .write_beside_others(folder, file, version)
                .inspect_err(|error| report_artifact_cycle(error, version, event_tx));
            log_write_error(result);
            ControlFlow::Continue(())
        }
        IsographEffect::ReadProject(request) => {
            let _ = disk_tx.send(DiskRequest::ReadProject(request));
            ControlFlow::Continue(())
        }
        IsographEffect::Timer(timer) => {
            schedule_timer(timer, event_tx);
            ControlFlow::Continue(())
        }
    }
}

fn report_artifact_cycle(
    error: &WriteArtifactsError,
    version: ProjectVersion,
    event_tx: &UnboundedSender<IsographEvent>,
) {
    if let WriteArtifactsError::ChangedAfterEachWrite(path) = error {
        let path = path.clone();
        let _ = event_tx.send(ArtifactCycleEvent { path, version }.to());
    }
}

fn log_write_error(result: Result<(), WriteArtifactsError>) {
    result.unwrap_or_else(|error| {
        tracing::error!(%error, "could not write the artifacts");
    });
}

fn send_notifications(publish: PublishDiagnosticsEffect) {
    let PublishDiagnosticsEffect {
        sender,
        notifications,
    } = publish;
    notifications
        .into_iter()
        .map(lsp_server::Message::Notification)
        .try_for_each(|message| sender.send(message).map_err(drop))
        .unwrap_or_else(|()| tracing::debug!("publishDiagnostics to a closed session"));
}

fn schedule_timer(timer: TimerEffect<TimerPayload>, event_tx: &UnboundedSender<IsographEvent>) {
    let TimerEffect {
        delay,
        event,
        mut cancel,
    } = timer;
    if matches!(cancel.try_recv(), Err(TryRecvError::Closed)) {
        return;
    }
    let event_tx = event_tx.clone();
    tokio::spawn(async move {
        tokio::select! {
            () = tokio::time::sleep(delay) => { let _ = event_tx.send(event.to()); }
            _ = cancel => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::time::Duration;

    use super::{perform, run_effect_loop, run_event_loop};
    use crate::cli_test_profile::{PLUGINS, TestProfile, source_path};
    use crate::discover::{
        ProjectFiles, absolute_path_for_test, artifact_folder_for_test, config_path_for_test,
        port_file,
    };
    use crate::effect::IsographEffect;
    use crate::event::{
        AfterCompute, InternalEvent, IsographEvent, LiveSession, LiveSessions, ProjectRequest,
    };
    use crate::state::IsographState;
    use crate::timer::TimerPayload;
    use crate::watch::DiskRequest;
    use isograph_compiler::ClientId;
    use prelude::Postfix;
    use tokio::sync::mpsc::unbounded_channel;

    fn empty_state() -> IsographState<TestProfile> {
        IsographState::for_test(std::path::Path::new("/tmp/proj"), &["src/**"], ".")
    }

    #[tokio::test]
    async fn a_daemon_whose_watcher_fails_does_not_publish_its_port() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let port_path = port_file(project.path().join("isograph.lock").as_path());
        std::fs::write(port_path.as_path(), "leftover").expect("the test owns the project");
        super::serve::<TestProfile>(
            config_path_for_test(project.path().join("missing").reference()),
            port_path.clone(),
            &[],
        )
        .await;
        assert_eq!(
            std::fs::read_to_string(port_path.as_path()).expect("the test wrote the file"),
            "leftover"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_daemon_that_no_client_contacts_stops_after_the_idle_period() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let config_path = config_path_for_test(project.path());
        std::fs::write(
            config_path.path().as_path(),
            r#"{"source_files":["src/**"]}"#,
        )
        .expect("the test owns the project");
        let started = tokio::time::Instant::now();
        tokio::time::timeout(
            TimerPayload::IdleShutdown.delay().inactivity * 2,
            super::serve::<TestProfile>(
                config_path,
                port_file(project.path().join("isograph.lock").as_path()),
                &[],
            ),
        )
        .await
        .expect("the daemon stops");
        assert!(started.elapsed() >= TimerPayload::IdleShutdown.delay().inactivity);
    }

    fn compile_request() -> AfterCompute {
        let mut sessions = LiveSessions::default();
        sessions.0.insert(
            ClientId(1),
            LiveSession {
                sender: crossbeam::channel::unbounded().0,
                capabilities: lsp_types::ClientCapabilities::default(),
                errors_subscription: None,
                published_diagnostics: Default::default(),
                next_daemon_request: 0,
            },
        );
        sessions
            .reply(ClientId(1), 1.to())
            .expect("the session is live")
    }

    async fn read_disk(
        directory: &std::path::Path,
        source_files: &[&str],
        requests: Vec<DiskRequest>,
    ) -> tokio::sync::mpsc::UnboundedReceiver<IsographEvent> {
        let config_path = config_path_for_test(directory);
        let watcher = crate::watch::start(unbounded_channel().0, config_path.directory())
            .expect("the watcher starts");
        let (disk_tx, disk_rx) = unbounded_channel();
        for request in requests {
            disk_tx.send(request).expect("the receiver is alive");
        }
        drop(disk_tx);
        let (event_tx, event_rx) = unbounded_channel();
        super::run_disk_reader::<TestProfile>(
            watcher,
            disk_rx,
            event_tx,
            config_path,
            &[],
            ProjectFiles {
                globs: crate::discover::globs_for_test(source_files, ".").wrap_some(),
                plugin_files: BTreeSet::new(),
            },
        )
        .await;
        event_rx
    }

    fn paths_changed(directory: &std::path::Path, paths: &[&str]) -> DiskRequest {
        let event = paths.iter().map(|path| directory.join(path)).fold(
            notify::Event::new(notify::EventKind::Any),
            notify::Event::add_path,
        );
        DiskRequest::PathsChanged(
            notify_debouncer_full::DebouncedEvent::new(event, std::time::Instant::now()).wrap_vec(),
        )
    }

    #[tokio::test]
    async fn a_compile_request_updates_the_globs_of_later_file_events() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let directory = dunce::canonicalize(project.path()).expect("the test made the directory");
        let write = |file: &str, text: &str| {
            std::fs::write(directory.join(file), text).expect("the test owns the project");
        };
        write("isograph.config.json", r#"{"source_files":["new.iso"]}"#);
        write("new.iso", "");
        let requests = vec![
            DiskRequest::ReadProject(ProjectRequest::Compile(compile_request())),
            paths_changed(directory.as_path(), &["new.iso"]),
        ];
        let mut event_rx = read_disk(directory.as_path(), &["old.iso"], requests).await;
        assert!(matches!(
            event_rx.recv().await,
            Some(IsographEvent::ProjectRead(_))
        ));
        let Some(IsographEvent::DiskScan(scan)) = event_rx.recv().await else {
            panic!("the save posts a scan");
        };
        assert_eq!(
            scan.files,
            [(source_path("new.iso"), String::new().wrap_ok())]
        );
    }

    #[tokio::test]
    async fn a_change_of_an_artifact_posts_only_its_path() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let directory = dunce::canonicalize(project.path()).expect("the test made the directory");
        let requests = paths_changed(directory.as_path(), &["__isograph/iso.ts"]).wrap_vec();
        let mut event_rx = read_disk(directory.as_path(), &["**"], requests).await;
        let Some(IsographEvent::ArtifactsChanged(changed)) = event_rx.recv().await else {
            panic!("the change is posted");
        };
        assert_eq!(
            changed.paths,
            std::iter::once(absolute_path_for_test(directory.join("__isograph/iso.ts"))).collect()
        );
        assert!(event_rx.recv().await.is_none());
    }

    /// `git checkout` changes source files and artifacts at the same time.
    #[tokio::test]
    async fn changed_sources_are_posted_before_changed_artifacts() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let directory = dunce::canonicalize(project.path()).expect("the test made the directory");
        let requests =
            paths_changed(directory.as_path(), &["__isograph/iso.ts", "a.ts"]).wrap_vec();
        let mut event_rx = read_disk(directory.as_path(), &["**"], requests).await;
        assert!(matches!(
            event_rx.recv().await,
            Some(IsographEvent::DiskScan(_))
        ));
        assert!(matches!(
            event_rx.recv().await,
            Some(IsographEvent::ArtifactsChanged(_))
        ));
    }

    struct WatchedProject {
        root: std::path::PathBuf,
        event_rx: tokio::sync::mpsc::UnboundedReceiver<IsographEvent>,
        _dir: tempfile::TempDir,
    }

    impl WatchedProject {
        fn new(folders: &[&str], output_directory: &str) -> Self {
            let dir = tempfile::tempdir().expect("a test can create a temporary directory");
            let root = dunce::canonicalize(dir.path()).expect("the test made the directory");
            for folder in folders.iter().chain(["config"].reference()) {
                create_folder(root.join(folder).as_path());
            }
            Self::start(dir, root, output_directory)
        }

        fn start(dir: tempfile::TempDir, root: std::path::PathBuf, output_directory: &str) -> Self {
            let config_path = config_path_for_test(root.join("config").as_path());
            let globs = crate::discover::globs_for_test(&["*.iso"], output_directory);
            let (disk_tx, disk_rx) = unbounded_channel();
            let (event_tx, event_rx) = unbounded_channel();
            let mut watcher =
                crate::watch::start(disk_tx, config_path.directory()).expect("the watcher starts");
            let files = ProjectFiles {
                globs: globs.wrap_some(),
                plugin_files: BTreeSet::new(),
            };
            let _ = watcher.watch_outside(files.reference(), &[]);
            tokio::spawn(super::run_disk_reader::<TestProfile>(
                watcher,
                disk_rx,
                event_tx,
                config_path,
                PLUGINS,
                files,
            ));
            Self {
                root,
                event_rx,
                _dir: dir,
            }
        }

        async fn wait_for(&mut self, expected: impl Fn(&IsographEvent) -> bool) {
            tokio::time::timeout(Duration::from_secs(10), async {
                while !expected(
                    self.event_rx
                        .recv()
                        .await
                        .expect("the disk reader runs")
                        .reference(),
                ) {}
            })
            .await
            .expect("the change is posted");
        }

        fn save(&self, source: &str) {
            std::fs::write(self.root.join("config").join(source), "")
                .expect("the test owns the project");
        }

        async fn wait_for_source(&mut self, source: &str) {
            let source = source_path(source);
            self.wait_for(|event| match event {
                IsographEvent::DiskScan(scan) => scan
                    .files
                    .iter()
                    .any(|(path, _)| path.dereference() == source),
                _ => false,
            })
            .await;
        }

        async fn wait_for_artifact(&mut self, path: &str) {
            let path = self.root.join(path);
            self.wait_for(|event| match event {
                IsographEvent::ArtifactsChanged(changed) => changed
                    .paths
                    .iter()
                    .any(|changed| changed.as_path() == path),
                _ => false,
            })
            .await;
        }

        /// The event of a folder that was created shortly before can start a
        /// new watch, which posts the whole folder instead of the file. macOS
        /// also reports a creation from before the start. Events arrive in
        /// order, so the event of a source ends the wait for it.
        async fn assert_watches(&mut self, artifacts: &str) {
            self.save("before.iso");
            self.wait_for_source("before.iso").await;
            let file = format!("{artifacts}/iso.ts");
            std::fs::write(self.root.join(file.as_str()), "edited")
                .expect("the test owns the folder");
            self.wait_for_artifact(file.as_str()).await;
        }
    }

    impl WatchedProject {
        async fn set_plugin_file(&mut self, file: &str) {
            let config =
                format!(r#"{{"source_files":[],"plugins":{{"test":{{"file":"{file}"}}}}}}"#);
            std::fs::write(self.root.join("config/isograph.config.json"), config)
                .expect("the test owns the project");
            self.wait_for(|event| matches!(event, IsographEvent::ConfigChanged(_)))
                .await;
        }

        async fn assert_reads_edits(&mut self, file: &str, path_on_disk: &str) {
            for text in ["one", "two"] {
                std::fs::write(self.root.join(path_on_disk), text)
                    .expect("the test owns the folder");
                let read = (source_path(file), text.to_owned().wrap_ok());
                self.wait_for(|event| match event {
                    IsographEvent::DiskScan(scan) => scan.files.contains(read.reference()),
                    _ => false,
                })
                .await;
            }
        }
    }

    #[tokio::test]
    async fn the_file_of_a_plugin_is_watched() {
        let mut project = WatchedProject::new(&[], ".");
        project.set_plugin_file("a.txt").await;
        project.assert_reads_edits("a.txt", "config/a.txt").await;
    }

    #[tokio::test]
    async fn the_file_of_a_plugin_outside_the_config_directory_is_watched() {
        let mut project = WatchedProject::new(&["backend"], ".");
        project.set_plugin_file("../backend/a.txt").await;
        project
            .assert_reads_edits("../backend/a.txt", "backend/a.txt")
            .await;
    }

    #[tokio::test]
    async fn the_file_of_a_plugin_in_a_folder_that_is_created_later_is_watched() {
        let mut project = WatchedProject::new(&[], ".");
        project.set_plugin_file("../a/backend/a.txt").await;
        create_folder(project.root.join("a/backend").as_path());
        project
            .assert_reads_edits("../a/backend/a.txt", "a/backend/a.txt")
            .await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn the_target_of_a_link_that_a_plugin_needs_is_watched() {
        let mut project = WatchedProject::new(&["backend"], ".");
        std::os::unix::fs::symlink("../backend/a.txt", project.root.join("config/a.txt"))
            .expect("the test owns the folder");
        project.set_plugin_file("a.txt").await;
        project.assert_reads_edits("a.txt", "backend/a.txt").await;
    }

    fn create_folder(folder: &std::path::Path) {
        std::fs::create_dir_all(folder).expect("the test owns the folder");
    }

    #[tokio::test]
    async fn an_output_directory_outside_the_config_directory_is_watched() {
        let mut project = WatchedProject::new(&["generated/__isograph"], "../generated");
        project.assert_watches("generated/__isograph").await;
    }

    #[tokio::test]
    async fn an_output_directory_that_is_created_later_is_watched() {
        let mut project = WatchedProject::new(&[], "../a/generated");
        create_folder(project.root.join("a/generated/__isograph").as_path());
        project.wait_for_artifact("a/generated/__isograph").await;
        project.assert_watches("a/generated/__isograph").await;
    }

    async fn assert_watches_after_deletion(deleted: &str) {
        let mut project = WatchedProject::new(&["a/generated/__isograph"], "../a/generated");
        std::fs::remove_dir_all(project.root.join(deleted)).expect("the test owns the folder");
        project.wait_for_artifact("a/generated/__isograph").await;
        create_folder(project.root.join("a/generated/__isograph").as_path());
        project.wait_for_artifact("a/generated/__isograph").await;
        project.assert_watches("a/generated/__isograph").await;
    }

    #[tokio::test]
    async fn an_output_directory_that_is_deleted_and_created_again_is_watched() {
        assert_watches_after_deletion("a/generated").await;
    }

    #[tokio::test]
    async fn an_output_directory_whose_parent_is_deleted_and_created_again_is_watched() {
        assert_watches_after_deletion("a").await;
    }

    /// Linux does not report the move.
    #[tokio::test]
    async fn a_save_after_a_folder_above_the_output_directory_moved_posts_the_whole_folder() {
        let mut project = WatchedProject::new(&["a/generated/__isograph"], "../a/generated");
        std::fs::rename(project.root.join("a"), project.root.join("b"))
            .expect("the test owns the folder");
        project.save("a.iso");
        project.wait_for_artifact("a/generated/__isograph").await;
        create_folder(project.root.join("a/generated/__isograph").as_path());
        project.wait_for_artifact("a/generated/__isograph").await;
        project.assert_watches("a/generated/__isograph").await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_save_after_a_link_has_a_new_target_posts_the_whole_folder() {
        let dir = tempfile::tempdir().expect("a test can create a temporary directory");
        let root = dunce::canonicalize(dir.path()).expect("the test made the directory");
        for folder in ["config", "one/__isograph", "two/__isograph"] {
            create_folder(root.join(folder).as_path());
        }
        let link = root.join("link");
        std::os::unix::fs::symlink("one", link.reference()).expect("the test owns the folder");
        let mut project = WatchedProject::start(dir, root, "../link");
        std::fs::remove_file(link.reference()).expect("the test owns the link");
        std::os::unix::fs::symlink("two", link).expect("the test owns the folder");
        project.save("a.iso");
        project.wait_for_artifact("link/__isograph").await;
        project.assert_watches("link/__isograph").await;
    }

    /// A new watch would miss a change that is made before it starts.
    #[tokio::test]
    async fn reading_the_same_config_again_starts_no_new_watch() {
        let dir = tempfile::tempdir().expect("a test can create a temporary directory");
        let root = dunce::canonicalize(dir.path()).expect("the test made the directory");
        create_folder(root.join("config").as_path());
        let files = ProjectFiles {
            globs: crate::discover::globs_for_test(&[], "../generated").wrap_some(),
            plugin_files: BTreeSet::from([source_path("../schema.txt")]),
        };
        let mut watcher = crate::watch::start(
            unbounded_channel().0,
            config_path_for_test(root.join("config").as_path()).directory(),
        )
        .expect("the watcher starts");
        let mut watch = || watcher.watch_outside(files.reference(), &[]);
        assert!(watch().is_some());
        assert!(watch().is_none());
    }

    #[tokio::test]
    async fn sources_are_watched_after_the_config_no_longer_names_a_folder_above() {
        let mut project = WatchedProject::new(&[], "..");
        std::fs::write(
            project.root.join("config/isograph.config.json"),
            r#"{"source_files":["*.iso"],"output_directory":"."}"#,
        )
        .expect("the test owns the project");
        project
            .wait_for(|event| matches!(event, IsographEvent::ConfigChanged(_)))
            .await;
        project.save("a.iso");
        project.wait_for_source("a.iso").await;
    }

    #[tokio::test]
    async fn the_output_directory_of_a_changed_config_is_watched() {
        let mut project = WatchedProject::new(&["one/__isograph", "two/__isograph"], "../one");
        std::fs::write(
            project.root.join("config/isograph.config.json"),
            r#"{"source_files":["*.iso"],"output_directory":"../two"}"#,
        )
        .expect("the test owns the project");
        project
            .wait_for(|event| matches!(event, IsographEvent::ConfigChanged(_)))
            .await;
        project.assert_watches("two/__isograph").await;
    }

    #[tokio::test]
    async fn an_output_directory_that_contains_the_config_directory_is_watched() {
        let mut project = WatchedProject::new(&["__isograph"], "..");
        project.assert_watches("__isograph").await;
        project.save("a.iso");
        project.wait_for_source("a.iso").await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_output_directory_that_is_a_link_is_watched() {
        for (link, output_directory) in [("link", "../link"), ("config/link", "link")] {
            let dir = tempfile::tempdir().expect("a test can create a temporary directory");
            let root = dunce::canonicalize(dir.path()).expect("the test made the directory");
            create_folder(root.join("config").as_path());
            create_folder(root.join("elsewhere/__isograph").as_path());
            std::os::unix::fs::symlink(root.join("elsewhere"), root.join(link))
                .expect("the test owns the folder");
            let mut project = WatchedProject::start(dir, root, output_directory);
            project
                .assert_watches(format!("{link}/__isograph").as_str())
                .await;
        }
    }

    #[test]
    fn only_a_change_by_somebody_else_posts_that_the_artifacts_differ() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let folder = artifact_folder_for_test(project.path(), ".");
        let path = isograph_compiler::ArtifactPath::try_from("iso.ts".to_owned())
            .expect("the path has one segment");
        let mut writer = crate::write_artifacts::ArtifactWriter::default();
        let (event_tx, mut event_rx) = unbounded_channel();
        let mut perform = |effect| {
            let _ = perform(
                effect,
                &mut writer,
                event_tx.reference(),
                unbounded_channel().0.reference(),
            );
        };
        perform(IsographEffect::WriteArtifacts(
            crate::effect::WriteArtifactsEffect {
                folder: folder.clone(),
                files: crate::state::ArtifactFiles(
                    std::iter::once((path, "iso".to_owned())).collect(),
                ),
                version: crate::state::ProjectVersion::default(),
                request: None,
            },
        ));
        let compare = || crate::compile::compare_whole_artifact_folder(folder.clone());
        perform(compare());
        assert!(event_rx.try_recv().is_err());
        std::fs::write(folder.as_path().join("iso.ts"), "edited").expect("the write created it");
        perform(compare());
        assert!(matches!(
            event_rx.try_recv(),
            Ok(IsographEvent::ArtifactsDiffer)
        ));
    }

    #[tokio::test]
    async fn the_write_of_a_request_corrects_a_change_without_another_compile() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let folder = artifact_folder_for_test(project.path(), ".");
        let path = isograph_compiler::ArtifactPath::try_from("iso.ts".to_owned())
            .expect("the path has one segment");
        let mut writer = crate::write_artifacts::ArtifactWriter::default();
        let (event_tx, mut event_rx) = unbounded_channel();
        let mut write = |request| {
            let _ = perform(
                IsographEffect::WriteArtifacts(crate::effect::WriteArtifactsEffect {
                    folder: folder.clone(),
                    files: crate::state::ArtifactFiles(
                        std::iter::once((path, "iso".to_owned())).collect(),
                    ),
                    version: crate::state::ProjectVersion::default(),
                    request,
                }),
                &mut writer,
                event_tx.reference(),
                unbounded_channel().0.reference(),
            );
        };
        let file = folder.as_path().join("iso.ts");
        write(None);
        std::fs::write(file.as_path(), "edited").expect("the write created it");
        write(compile_request().wrap_some());
        assert_eq!(
            std::fs::read_to_string(file).expect("the write created it"),
            "iso"
        );
        assert!(matches!(
            event_rx.try_recv(),
            Ok(IsographEvent::ArtifactsReplaced(_))
        ));
        assert!(event_rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn a_failed_write_is_posted_with_its_request() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let too_long = isograph_compiler::ArtifactPath::try_from("a".repeat(300))
            .expect("the path has one segment");
        let (event_tx, mut event_rx) = unbounded_channel();
        let _ = perform(
            IsographEffect::WriteArtifacts(crate::effect::WriteArtifactsEffect {
                folder: artifact_folder_for_test(project.path(), "."),
                files: crate::state::ArtifactFiles(
                    std::iter::once((too_long, String::new())).collect(),
                ),
                version: crate::state::ProjectVersion::default(),
                request: compile_request().wrap_some(),
            }),
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            unbounded_channel().0.reference(),
        );
        let Some(IsographEvent::ArtifactsReplaced(replaced)) = event_rx.recv().await else {
            panic!("the write posts its result");
        };
        assert!(replaced.result.is_err());
    }

    #[tokio::test]
    async fn a_timer_effect_fires_its_event_after_a_zero_delay() {
        let (event_tx, mut event_rx) = unbounded_channel();
        let (guard, timer) = freddie_timer::timer_effect_and_guard(
            Duration::ZERO,
            TimerPayload::DiagnosticsDebounce,
        );
        assert!(
            perform(
                IsographEffect::Timer(timer),
                &mut crate::write_artifacts::ArtifactWriter::default(),
                event_tx.reference(),
                unbounded_channel().0.reference(),
            )
            .is_continue()
        );
        let event = event_rx.recv().await.expect("the timer fired");
        let IsographEvent::Timer(fired) = event else {
            panic!("the timer posts TimerFired");
        };
        assert!(matches!(
            fired.trigger_if_matching(guard.reference().wrap_some()),
            Some(&TimerPayload::DiagnosticsDebounce)
        ));
    }

    #[tokio::test]
    async fn dropping_the_guard_before_perform_does_not_fire() {
        let (event_tx, mut event_rx) = unbounded_channel();
        let (guard, timer) = freddie_timer::timer_effect_and_guard(
            Duration::ZERO,
            TimerPayload::DiagnosticsDebounce,
        );
        drop(guard);
        let _ = perform(
            IsographEffect::Timer(timer),
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            unbounded_channel().0.reference(),
        );
        event_tx
            .send(InternalEvent::Quit.to())
            .expect("the test sends Quit");
        let event = event_rx.recv().await.expect("Quit arrives");
        assert!(matches!(
            event,
            IsographEvent::Internal(InternalEvent::Quit)
        ));
    }

    #[tokio::test]
    async fn dropping_the_guard_after_perform_does_not_fire() {
        tokio::time::pause();
        let (event_tx, mut event_rx) = unbounded_channel();
        let (guard, timer) = freddie_timer::timer_effect_and_guard(
            Duration::from_secs(60),
            TimerPayload::DiagnosticsDebounce,
        );
        let _ = perform(
            IsographEffect::Timer(timer),
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            unbounded_channel().0.reference(),
        );
        drop(guard);
        tokio::task::yield_now().await;
        tokio::time::advance(Duration::from_secs(60)).await;
        event_tx
            .send(InternalEvent::Quit.to())
            .expect("the test sends Quit");
        let event = event_rx.recv().await.expect("Quit arrives");
        assert!(matches!(
            event,
            IsographEvent::Internal(InternalEvent::Quit)
        ));
    }

    #[test]
    fn performing_diagnostics_sends_each_notification_in_order() {
        let (sender, messages) = crossbeam::channel::unbounded();
        let publish = crate::effect::PublishDiagnosticsEffect {
            sender,
            notifications: ["first", "second"]
                .map(|method| lsp_server::Notification::new(method.to_owned(), ()))
                .to_vec(),
        };
        let _ = perform(
            IsographEffect::PublishDiagnostics(publish.boxed()),
            &mut crate::write_artifacts::ArtifactWriter::default(),
            unbounded_channel().0.reference(),
            unbounded_channel().0.reference(),
        );
        let methods = messages
            .try_iter()
            .map(|message| match message {
                lsp_server::Message::Notification(notification) => notification.method,
                message => panic!("expected a notification, got {message:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(methods, ["first", "second"]);
    }

    #[tokio::test]
    async fn sending_quit_emits_kill() {
        let (event_tx, event_rx) = unbounded_channel();
        let (effect_tx, mut effect_rx) = unbounded_channel();
        event_tx
            .send(InternalEvent::Quit.to())
            .expect("the test sends Quit");
        drop(event_tx);
        run_event_loop(empty_state(), event_rx, effect_tx).await;
        let effect = effect_rx.recv().await.expect("handle sent one effect");
        assert!(matches!(effect, IsographEffect::Kill));
    }

    #[tokio::test]
    async fn kill_ends_the_effect_loop() {
        let (effect_tx, effect_rx) = unbounded_channel();
        effect_tx
            .send(IsographEffect::Kill)
            .expect("the test sends Kill");
        let (event_tx, _event_rx) = unbounded_channel();
        run_effect_loop(effect_rx, event_tx, unbounded_channel().0).await;
        let _hold = effect_tx;
    }
}
