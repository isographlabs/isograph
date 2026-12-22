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
use crate::discover::{self, PortError};

const DEADLINE: Duration = Duration::from_secs(5);

#[expect(clippy::print_stderr)]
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
    let instance = match discover::instance_for_start(id.config.as_deref()) {
        Ok(instance) => instance,
        Err(e) => clap::Error::raw(ErrorKind::ValueValidation, format!("{e}\n")).exit(),
    };
    let port_path = discover::port_file(instance.lock_file());
    let code = freddie_cli::run_lifecycle_verb::<Isograph<TProfile>>(verb, matches);
    match freddie_single_instance::holder_at(instance.lock_file()) {
        Ok(Held::By(_) | Held::Unnamed) => {}
        Ok(Held::Free) => return ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    }
    match wait_until_listening(port_path.reference(), instance.lock_file()) {
        Ok(()) => code,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, thiserror::Error)]
enum WaitError {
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

/// Returns once the port file names the pid that holds the instance lock. The
/// daemon writes the port file after it binds the lsp listener.
fn wait_until_listening(port_path: &Path, lock: &Path) -> Result<(), WaitError> {
    let deadline = Instant::now() + DEADLINE;
    let directory = port_path
        .parent()
        .ok_or_else(|| WaitError::NoDirectory(port_path.to_owned()))?;
    let (event_tx, event_rx) = crossbeam::channel::unbounded();
    let mut watcher = notify::recommended_watcher({
        let event_tx = event_tx.clone();
        move |event| {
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
    listening(port_path, lock)
        .or_else(|| {
            std::iter::from_fn(|| event_rx.recv_deadline(deadline).ok())
                .find_map(|event| outcome(event, port_path, lock))
        })
        .unwrap_or_else(|| WaitError::TimedOut.wrap_err())
}

/// Returns `None` while the wait goes on.
fn outcome(event: StartWaitEvent, port_path: &Path, lock: &Path) -> Option<Result<(), WaitError>> {
    match event {
        StartWaitEvent::DirectoryChanged(Ok(_)) => listening(port_path, lock),
        StartWaitEvent::DirectoryChanged(Err(error)) => {
            WaitError::Watch(error).wrap_err().wrap_some()
        }
        StartWaitEvent::LockFree(Ok(())) => WaitError::Exited.wrap_err().wrap_some(),
        StartWaitEvent::LockFree(Err(error)) => WaitError::Lock(error).wrap_err().wrap_some(),
    }
}

/// Returns `Ok` when the port file names the pid that holds the lock, and
/// `None` while the port file is missing or names another pid.
fn listening(port_path: &Path, lock: &Path) -> Option<Result<(), WaitError>> {
    let port_file = match discover::read_port(port_path) {
        Ok(port_file) => port_file,
        Err(PortError::NoPort | PortError::BadPort(_)) => return None,
        Err(error) => return WaitError::Port(error).wrap_err().wrap_some(),
    };
    match freddie_single_instance::holder_at(lock) {
        Ok(Held::By(pid)) if pid == Pid(port_file.pid) => ().wrap_ok().wrap_some(),
        Ok(Held::By(_) | Held::Unnamed) => None,
        Ok(Held::Free) => WaitError::Exited.wrap_err().wrap_some(),
        Err(error) => WaitError::Lock(error).wrap_err().wrap_some(),
    }
}
