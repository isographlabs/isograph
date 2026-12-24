use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

use clap::ArgMatches;
use clap::error::ErrorKind;
use freddie_cli::Verb;
use freddie_single_instance::{Held, LockError, Pid};
use isograph_compiler::CompilationProfile;
use notify::Watcher;
use prelude::Postfix;

use crate::Isograph;
use crate::discover::{self, PortError, PortFilePath};

const DEADLINE: Duration = Duration::from_secs(5);

pub fn run<TProfile: CompilationProfile>(
    verb: Verb<Isograph<TProfile>>,
    matches: &ArgMatches,
) -> ExitCode {
    let id = match &verb {
        Verb::Start(args) => &args.id,
        Verb::Restart(args) => &args.id,
        _ => {
            return freddie_cli::run_lifecycle_verb::<Isograph<TProfile>>(verb, matches);
        }
    };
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
    if let Err(e) = loaded {
        clap::Error::raw(ErrorKind::ValueValidation, format!("{e}\n")).exit();
    }
    freddie_cli::run_lifecycle_verb::<Isograph<TProfile>>(verb, matches)
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum WaitError {
    #[error("the daemon exited before it opened the lsp port")]
    Exited,
    #[error("the daemon did not open the lsp port within {DEADLINE:?}")]
    TimedOut,
    #[error("the port file {} has no parent directory", .0.display())]
    NoDirectory(PathBuf),
    #[error("could not watch the port file's directory: {0}")]
    Watch(#[from] notify::Error),
    #[error("{0}")]
    Port(PortError),
    #[error("{0}")]
    Lock(LockError),
}

enum StartWaitEvent {
    DirectoryChanged(notify::Result<notify::Event>),
    LockFree(Result<(), LockError>),
}

pub(crate) fn wait_until_listening(
    port_path: &PortFilePath,
    lock: &Path,
    pid: Pid,
) -> Result<(), WaitError> {
    let deadline = Instant::now() + DEADLINE;
    let directory = port_path
        .as_path()
        .parent()
        .ok_or_else(|| WaitError::NoDirectory(port_path.as_path().to_owned()))?;
    let (event_tx, event_rx) = crossbeam::channel::unbounded();
    let mut watcher = notify::recommended_watcher({
        let event_tx = event_tx.clone();
        move |event: notify::Result<notify::Event>| {
            // `listening` opens the lock files in this directory. On Linux each
            // open is an access event, which would trigger `listening` again.
            if event.as_ref().is_ok_and(|event| event.kind.is_access()) {
                return;
            }
            let _ = event_tx.send(StartWaitEvent::DirectoryChanged(event));
        }
    })?;
    watcher.watch(directory, notify::RecursiveMode::NonRecursive)?;
    let lock_file = lock.to_owned();
    thread::spawn(move || {
        let _ = event_tx.send(StartWaitEvent::LockFree(
            freddie_single_instance::await_free_at(lock_file.reference()),
        ));
    });
    listening(port_path, lock, pid)
        .or_else(|| {
            std::iter::from_fn(|| event_rx.recv_deadline(deadline).ok())
                .take_while(|_| Instant::now() < deadline)
                .find_map(|event| outcome(event, port_path, lock, pid))
        })
        .unwrap_or_else(|| WaitError::TimedOut.wrap_err())
}

/// Returns `None` while the wait goes on.
fn outcome(
    event: StartWaitEvent,
    port_path: &PortFilePath,
    lock: &Path,
    pid: Pid,
) -> Option<Result<(), WaitError>> {
    match event {
        StartWaitEvent::DirectoryChanged(Ok(_)) => listening(port_path, lock, pid),
        StartWaitEvent::DirectoryChanged(Err(error)) => {
            WaitError::Watch(error).wrap_err().wrap_some()
        }
        StartWaitEvent::LockFree(Ok(())) => WaitError::Exited.wrap_err().wrap_some(),
        StartWaitEvent::LockFree(Err(error)) => WaitError::Lock(error).wrap_err().wrap_some(),
    }
}

fn listening(port_path: &PortFilePath, lock: &Path, pid: Pid) -> Option<Result<(), WaitError>> {
    match freddie_single_instance::holder_at(lock) {
        Ok(Held::By(owner)) if owner == pid => {}
        Ok(Held::By(_) | Held::Unnamed | Held::Free) => {
            return WaitError::Exited.wrap_err().wrap_some();
        }
        Err(error) => return WaitError::Lock(error).wrap_err().wrap_some(),
    }
    match discover::read_port(port_path) {
        Ok(port) if Pid(port.pid) == pid => ().wrap_ok().wrap_some(),
        Ok(_) | Err(PortError::NoPort | PortError::BadPort(_)) => None,
        Err(error) => WaitError::Port(error).wrap_err().wrap_some(),
    }
}
