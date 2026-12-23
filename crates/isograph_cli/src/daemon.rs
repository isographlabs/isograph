use std::ops::ControlFlow;
use std::path::PathBuf;

use freddie_timer::TimerEffect;
use isograph_compiler::CompilationProfile;
use notify_debouncer_full::DebouncedEvent;
use prelude::Postfix;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot::error::TryRecvError;

use crate::Filesystem;
use crate::effect::{IsographEffect, PublishDiagnosticsEffect};
use crate::event::{ConfigChangedEvent, InternalEvent, IsographEvent};
use crate::state::{IsographState, ProjectConfig, handle};
use crate::timer::TimerPayload;

pub fn run<TProfile: CompilationProfile>(
    config_path: PathBuf,
    port_path: PathBuf,
    filesystem: Filesystem,
) {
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
    runtime.block_on(serve::<TProfile>(config_path, port_path, filesystem));
    // Quitting does not wait for a config that is still loading.
    runtime.shutdown_background();
}

async fn serve<TProfile: CompilationProfile>(
    config_path: PathBuf,
    port_path: PathBuf,
    filesystem: Filesystem,
) {
    let (event_tx, event_rx) = unbounded_channel::<IsographEvent>();
    let (effect_tx, effect_rx) = unbounded_channel::<IsographEffect>();
    let (watch_tx, watch_rx) = unbounded_channel::<Vec<DebouncedEvent>>();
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
    let config_directory = config_path
        .parent()
        .expect("a config file path has a parent directory")
        .to_owned();
    let project = match crate::watch::load_project(config_path.reference()).await {
        Ok(project) => project,
        Err(e) => {
            tracing::error!(error = %e, "could not load the config");
            return;
        }
    };
    let state = match IsographState::<TProfile>::new(config_directory.reference(), project.clone())
    {
        Ok(state) => state,
        Err(error) => {
            tracing::error!(%error, "invalid config");
            return;
        }
    };

    let port_file = crate::discover::PortFile {
        port: nonzero_port,
        pid: std::process::id(),
    };
    if let Err(e) = crate::discover::write_port_file(port_path.reference(), port_file) {
        tracing::error!(error = %e, "could not write the port file");
        return;
    }
    tracing::info!(config = %config_path.display(), port, "isograph daemon up");

    // Registering the watcher takes seconds in a directory with many files. A
    // client that connects meanwhile waits for the first call to `accept`.
    let _hold_watch = watch_tx.clone();
    let watcher =
        match crate::watch::start_if_watching(filesystem, watch_tx, config_directory.reference()) {
            Ok(watcher) => watcher,
            Err(e) => {
                tracing::error!(error = %e, "could not start the watcher");
                let _ = std::fs::remove_file(port_path.reference());
                return;
            }
        };

    // `accept_loop` is first polled inside `select!`, so the events of every
    // session queue behind this event.
    if watcher.is_some() {
        let scan = crate::watch::scan_project::<TProfile>(
            config_directory.reference(),
            config_path.reference(),
            project.globs.reference(),
            crate::watch::warn_unreadable,
        );
        let _ = event_tx.send(scan.to());
    }

    // Without `--force`, `isograph stop` sends SIGTERM on unix, and on Windows
    // it calls `App::ask_to_quit`, which sends `InternalEvent::Quit` on the
    // socket. This task sends SIGTERM into the event channel as `Quit`, so
    // `handle` turns it into `Kill`, the effect loop breaks, and `serve`
    // returns.
    //
    // This is a spawned task and not another `select!` arm, because an arm
    // that completes drops the other futures and skips the graceful shutdown
    // that this task runs.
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
        () = run_effect_loop(effect_rx, event_tx.clone()) => {}
        () = crate::lsp_socket::accept_loop(listener, event_tx.clone()) => {}
        () = run_filesystem_watcher::<TProfile>(
            filesystem,
            watch_rx,
            event_tx,
            config_directory,
            config_path,
            project,
        ) => {}
    }
    // The session threads keep their connections open until the process
    // exits, and the process exits after the instance lock is released, so a
    // client whose connection closed does not find this daemon holding the
    // lock.
    let _ = std::fs::remove_file(port_path.reference());
}

async fn run_filesystem_watcher<TProfile: CompilationProfile>(
    filesystem: Filesystem,
    watch_rx: UnboundedReceiver<Vec<DebouncedEvent>>,
    event_tx: UnboundedSender<IsographEvent>,
    config_directory: PathBuf,
    config_path: PathBuf,
    mut project: ProjectConfig,
) {
    let mut queue = crate::watch::DiskQueue::new(watch_rx);
    let post_config_change = |changed: &ProjectConfig| {
        let scan = crate::watch::scan_project::<TProfile>(
            config_directory.reference(),
            config_path.reference(),
            changed.globs.reference(),
            crate::watch::warn_unreadable,
        );
        let change = ConfigChangedEvent {
            project: changed.clone(),
            scan,
        };
        let _ = event_tx.send(change.boxed().to());
    };
    // The watcher does not report an edit made before it was registered.
    if let Filesystem::Watch = filesystem
        && let Some(changed) = queue
            .load_changed_project(config_path.reference(), project.reference())
            .await
    {
        post_config_change(changed.reference());
        project = changed;
    }
    while let Some(events) = queue.next().await {
        if let Some(changed) = crate::watch::changed_project(
            events.as_slice(),
            &mut queue,
            config_path.reference(),
            project.reference(),
        )
        .await
        {
            post_config_change(changed.reference());
            project = changed;
        }
        if let Some(changes) = crate::watch::categorize_and_filter_events(
            events.as_slice(),
            project.globs.reference(),
            config_path.reference(),
        ) {
            crate::watch::apply::<TProfile>(
                event_tx.reference(),
                config_directory.reference(),
                config_path.reference(),
                changes,
                project.globs.reference(),
            );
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
) {
    let token = crate::effect::SideEffectToken::mint();
    while let Some(effect) = effect_rx.recv().await {
        if perform(token.reference(), effect, event_tx.reference()).is_break() {
            break;
        }
    }
}

pub fn perform(
    token: &crate::effect::SideEffectToken,
    effect: IsographEffect,
    event_tx: &UnboundedSender<IsographEvent>,
) -> ControlFlow<()> {
    match effect {
        IsographEffect::LogHelloWorld => {
            tracing::info!("hello world");
            ControlFlow::Continue(())
        }
        IsographEffect::Kill => {
            tracing::info!("kill: exiting");
            ControlFlow::Break(())
        }
        IsographEffect::SendLspResponse(respond) => {
            (respond.send)(token);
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
        IsographEffect::AssignClientId(assign) => {
            let _ = assign.assign.send(assign.client);
            ControlFlow::Continue(())
        }
        IsographEffect::WriteArtifacts(write) => {
            tracing::debug!(
                folder = %write.folder.0.display(),
                writes = write.changes.writes.len(),
                deletes = write.changes.deletes.len(),
                "writing artifacts"
            );
            finish_write(crate::write_artifacts::write_artifacts(*write), event_tx);
            ControlFlow::Continue(())
        }
        IsographEffect::ReplaceArtifacts(replace) => {
            tracing::debug!(
                folder = %replace.folder.0.display(),
                files = replace.files.len(),
                "replacing artifacts"
            );
            finish_write(crate::write_artifacts::replace_artifacts(replace), event_tx);
            ControlFlow::Continue(())
        }
        IsographEffect::Timer(timer) => {
            schedule_timer(timer, event_tx);
            ControlFlow::Continue(())
        }
    }
}

fn finish_write(
    result: Result<(), crate::write_artifacts::WriteArtifactsError>,
    event_tx: &UnboundedSender<IsographEvent>,
) {
    result.unwrap_or_else(|error| {
        tracing::error!(%error, "could not write the artifacts");
        let _ = event_tx.send(InternalEvent::ArtifactsNotWritten.to());
    });
}

/// Sends each notification in order. When the session has disconnected, the
/// remaining notifications are dropped.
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

/// Spawns the timer on the runtime without awaiting it, so a pending sleep does
/// not block the effect loop.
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
    #[cfg(unix)]
    use std::io::Write;
    use std::time::Duration;

    use super::{perform, run_effect_loop, run_event_loop};
    use crate::effect::IsographEffect;
    use crate::event::{InternalEvent, IsographEvent};
    use crate::state::IsographState;
    use crate::test_profile::TestProfile;
    use crate::timer::TimerPayload;
    use prelude::Postfix;
    use tokio::sync::mpsc::unbounded_channel;

    fn empty_state() -> IsographState<TestProfile> {
        IsographState::for_test(std::path::Path::new("/tmp/proj"), &["src/**"], None)
    }

    #[tokio::test]
    async fn sending_hello_world_emits_log_hello_world() {
        let (event_tx, event_rx) = unbounded_channel();
        let (effect_tx, mut effect_rx) = unbounded_channel();
        event_tx
            .send(InternalEvent::HelloWorld.to())
            .expect("the test sends HelloWorld");
        drop(event_tx);
        run_event_loop(empty_state(), event_rx, effect_tx).await;
        let effect = effect_rx.recv().await.expect("handle sent one effect");
        assert!(matches!(effect, IsographEffect::LogHelloWorld));
    }

    #[tokio::test]
    async fn an_invalid_source_glob_does_not_publish_the_daemon_port() {
        let project = tempfile::tempdir().expect("a test can create a temporary directory");
        let port_path = project.path().join("isograph.port");
        let config_path = project.path().join("isograph.config.json");
        std::fs::write(config_path.reference(), r#"{"source_files":["["]}"#)
            .expect("a test can write a config");
        super::serve::<TestProfile>(config_path, port_path.clone(), crate::Filesystem::Injected)
            .await;
        assert!(!port_path.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_watch_registration_removes_the_published_port() {
        let directory = tempfile::tempdir().expect("a test can create a temporary directory");
        let project = directory.path().join("project");
        std::fs::create_dir(project.reference()).expect("the test owns the directory");
        let config_path = project.join("isograph.config.json");
        let status = std::process::Command::new("mkfifo")
            .arg(config_path.reference())
            .status()
            .expect("unix has mkfifo");
        assert!(status.success());
        // `serve` removes only a port file that it published.
        let port_path = directory.path().join("isograph.port");
        std::fs::write(port_path.reference(), "").expect("the test owns the directory");
        let pipe = config_path.clone();
        let delete_the_watched_directory = tokio::task::spawn_blocking(move || {
            // The open returns once `serve` is reading the config.
            let mut writer = std::fs::OpenOptions::new().write(true).open(pipe)?;
            std::fs::remove_dir_all(project)?;
            writer.write_all(br#"{"source_files":[]}"#)
        });
        super::serve::<TestProfile>(config_path, port_path.clone(), crate::Filesystem::Watch).await;
        delete_the_watched_directory
            .await
            .expect("the task does not panic")
            .expect("the test owns the project");
        assert!(!port_path.exists());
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
                &crate::effect::SideEffectToken::mint(),
                IsographEffect::Timer(timer),
                event_tx.reference(),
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
            &crate::effect::SideEffectToken::mint(),
            IsographEffect::Timer(timer),
            event_tx.reference(),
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
            &crate::effect::SideEffectToken::mint(),
            IsographEffect::Timer(timer),
            event_tx.reference(),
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

    #[tokio::test]
    async fn hello_world_through_event_and_effect_loops_returns_log_hello_world() {
        let (event_tx, event_rx) = unbounded_channel();
        let (effect_tx, mut effect_rx) = unbounded_channel();
        event_tx
            .send(InternalEvent::HelloWorld.to())
            .expect("the test sends HelloWorld");
        let token = crate::effect::SideEffectToken::mint();
        let event_loop = run_event_loop(empty_state(), event_rx, effect_tx);
        let effect_loop = async {
            loop {
                let effect = effect_rx.recv().await.expect("effects until LogHelloWorld");
                if matches!(effect, IsographEffect::LogHelloWorld) {
                    break;
                }
                assert!(perform(token.reference(), effect, event_tx.reference(),).is_continue());
            }
        };
        tokio::select! {
            () = event_loop => panic!("event loop ended before LogHelloWorld"),
            () = effect_loop => {}
        }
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
        run_effect_loop(effect_rx, event_tx).await;
        let _hold = effect_tx;
    }
}
