use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use freddie_single_instance::{Held, Pid};
use lsp_types::notification::{Initialized, Notification};
use lsp_types::request::{Initialize, Request};
use prelude::Postfix;

use crate::discover::{DiscoverError, PortError, PortFilePath};
use crate::executable_name;

#[derive(Debug, thiserror::Error)]
pub(crate) enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn {name} start: {0}", name = executable_name())]
    Spawn(io::Error),
    #[error("{0}")]
    Start(StartFailed),
    #[error("{0}")]
    Port(PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
}

#[derive(Debug, thiserror::Error)]
#[error("{} start failed ({status}): {}", executable_name(), .stderr.trim_end())]
pub(crate) struct StartFailed {
    status: ExitStatus,
    stderr: String,
}

impl LspError {
    pub(crate) fn exit_code(&self) -> ExitCode {
        match self {
            LspError::Start(failed) => failed
                .status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .map_or(ExitCode::FAILURE, ExitCode::from),
            LspError::Discover(_)
            | LspError::CurrentExe(_)
            | LspError::Spawn(_)
            | LspError::Port(_)
            | LspError::Clone(_) => ExitCode::FAILURE,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ConnectError {
    #[error("{0}")]
    NotRunning(DaemonNotRunning),
    #[error("{0}")]
    NotConnected(#[from] LspError),
}

/// Why there is no connection, although `isograph start` did not reject the
/// config or the build of a running daemon. Another start can succeed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum DaemonNotRunning {
    /// `isograph start` failed. For example, the daemon died before it was
    /// ready, the lock is not readable, or a running daemon was not ready in
    /// time.
    #[error("{0}")]
    Start(StartFailed),
    /// The daemon was ready and ended before the connection opened.
    #[error("{0}")]
    Connect(PortError),
}

/// The exit code of `isograph start` for each failure that `freddie_cli`
/// reports. It exits with 2 for an invalid config and for a running daemon of
/// another build.
const NOT_READY: i32 = 1;

impl From<StartFailed> for ConnectError {
    fn from(failed: StartFailed) -> Self {
        match failed.status.code() {
            Some(NOT_READY) => ConnectError::NotRunning(DaemonNotRunning::Start(failed)),
            Some(_) | None => ConnectError::NotConnected(LspError::Start(failed)),
        }
    }
}

impl From<PortError> for ConnectError {
    fn from(error: PortError) -> Self {
        match error {
            PortError::NoPort | PortError::Connect(_) => {
                ConnectError::NotRunning(DaemonNotRunning::Connect(error))
            }
            PortError::BadPort(_) | PortError::ReadPort(_) => {
                ConnectError::NotConnected(LspError::Port(error))
            }
        }
    }
}

pub(crate) fn current_exe() -> Result<PathBuf, LspError> {
    std::env::current_exe().map_err(LspError::CurrentExe)
}

pub(crate) struct DaemonConnection {
    pub to_daemon: TcpStream,
    pub from_daemon: TcpStream,
    pub process: DaemonProcess,
}

pub(crate) struct DaemonProcess {
    pid: u32,
    port_path: PortFilePath,
    lock: PathBuf,
}

#[derive(Debug)]
pub(crate) enum DaemonExit {
    /// `isograph stop`, `isograph restart` or the idle shutdown ended it.
    Stopped,
    /// The time is when its connection closed.
    Crashed(Instant),
}

impl DaemonProcess {
    /// How the process ended, once its connection is closed. A daemon that
    /// stops removes its port file before its connections close. Returns after
    /// a crash when `isograph start` can start another daemon.
    pub(crate) fn exit(&self) -> DaemonExit {
        let closed = Instant::now();
        match crate::discover::read_port(self.port_path.reference()) {
            Ok(port_file) if port_file.pid == self.pid => {
                self.wait_until_dead();
                DaemonExit::Crashed(closed)
            }
            Ok(_) | Err(_) => DaemonExit::Stopped,
        }
    }

    /// Waits while this process holds the lock. The kernel can close the
    /// sockets of a dying process before its lock, and `isograph start` takes
    /// the holder of the lock for a running daemon. A daemon that closed only
    /// this connection lives on, so the wait has a deadline.
    fn wait_until_dead(&self) {
        let holder = freddie_single_instance::holder_at(self.lock.as_path());
        if !matches!(holder, Ok(Held::By(Pid(pid))) if pid == self.pid) {
            return;
        }
        let lock = self.lock.clone();
        let (sender, freed) = crossbeam::channel::bounded(1);
        thread::spawn(move || {
            let _ = sender.send(freddie_single_instance::await_free_at(lock.as_path()));
        });
        // `isograph start` reads the same lock and reports its errors.
        let _ = freed.recv_timeout(DEATH_DEADLINE);
    }
}

const DEATH_DEADLINE: Duration = Duration::from_secs(5);

/// Runs `executable start`, which starts the daemon if needed, and connects.
pub(crate) fn connect(
    executable: &Path,
    config: Option<&Path>,
) -> Result<DaemonConnection, ConnectError> {
    let (config, instance) =
        crate::discover::instance_for_config_path(config).map_err(LspError::Discover)?;
    #[cfg(windows)]
    stop_inheriting_stdio().map_err(LspError::Spawn)?;
    let Output { status, stderr, .. } = Command::new(executable)
        .arg("start")
        .arg("--config")
        .arg(config.path().as_path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(LspError::Spawn)?;
    if !status.success() {
        return StartFailed {
            status,
            stderr: String::from_utf8_lossy(stderr.as_slice()).into_owned(),
        }
        .to::<ConnectError>()
        .wrap_err();
    }
    let port_path = crate::discover::port_file(instance.lock_file());
    let port_file = crate::discover::read_port(port_path.reference())?;
    let process = DaemonProcess {
        pid: port_file.pid,
        port_path,
        lock: instance.lock_file().to_owned(),
    };
    let from_daemon = crate::discover::connect_to(port_file.reference())
        .inspect_err(|_| process.wait_until_dead())?;
    DaemonConnection {
        to_daemon: from_daemon.try_clone().map_err(LspError::Clone)?,
        from_daemon,
        process,
    }
    .wrap_ok()
}

/// On Windows a child inherits every inheritable handle, not only its three
/// standard ones, and passes them on. The daemon that `isograph start` spawns
/// would hold this process's output pipe open after this process exits, and a
/// reader of the pipe would never reach its end. `Stdio::piped` still works,
/// because it gives the child an inheritable handle of a new pipe.
#[cfg(windows)]
fn stop_inheriting_stdio() -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{
        HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, SetHandleInformation,
    };

    [
        io::stdin().as_raw_handle(),
        io::stdout().as_raw_handle(),
        io::stderr().as_raw_handle(),
    ]
    .into_iter()
    // A process can run without a standard handle.
    .filter(|handle| !handle.is_null() && *handle != INVALID_HANDLE_VALUE)
    .try_for_each(|handle| {
        // SAFETY: the call changes a flag of a handle that this process owns
        // for its whole run.
        if unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) } == 0 {
            return io::Error::last_os_error().wrap_err();
        }
        ().wrap_ok()
    })
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum LspClientError {
    #[error("could not write the frame: {0}")]
    Write(io::Error),
    #[error("could not read the frame: {0}")]
    Read(io::Error),
    #[error("the lsp connection closed")]
    Closed,
    #[error("{0}")]
    Lsp(String),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum RequestError {
    #[error("{0}")]
    Connect(#[from] ConnectError),
    #[error("{0}")]
    Client(#[from] LspClientError),
    #[error("the daemon answered {0} with no result")]
    NoResult(&'static str),
}

/// Starts the daemon if needed, and returns the open connection with the
/// daemon's answer.
pub(crate) fn request<TRequest: Request<Params = ()>>(
    config: Option<&Path>,
) -> Result<(BufReader<TcpStream>, serde_json::Value), RequestError> {
    let DaemonConnection {
        to_daemon: mut writer,
        from_daemon,
        process: _,
    } = connect(
        current_exe().map_err(ConnectError::NotConnected)?.as_path(),
        config,
    )?;
    let mut reader = BufReader::new(from_daemon);
    initialize(&mut writer, &mut reader)?;
    let id = lsp_server::RequestId::from(2);
    lsp_server::Message::Request(lsp_server::Request {
        id: id.clone(),
        method: TRequest::METHOD.to_owned(),
        params: serde_json::Value::Null,
    })
    .write(&mut writer)
    .map_err(LspClientError::Write)?;
    let result = read_response(&mut reader, id.reference())?
        .ok_or(RequestError::NoResult(TRequest::METHOD))?;
    (reader, result).wrap_ok()
}

pub(crate) fn initialize(
    writer: &mut impl Write,
    reader: &mut impl BufRead,
) -> Result<(), LspClientError> {
    let id = lsp_server::RequestId::from(1);
    lsp_server::Message::Request(lsp_server::Request {
        id: id.clone(),
        method: Initialize::METHOD.to_owned(),
        params: serde_json::json!({ "capabilities": {} }),
    })
    .write(writer)
    .map_err(LspClientError::Write)?;
    read_response(reader, id.reference())?;
    lsp_server::Message::Notification(lsp_server::Notification {
        method: Initialized::METHOD.to_owned(),
        params: serde_json::json!({}),
    })
    .write(writer)
    .map_err(LspClientError::Write)?;
    ().wrap_ok()
}

/// Sends `event` to the daemon on a new connection.
#[cfg(any(windows, test))]
pub(crate) fn notify(
    stream: TcpStream,
    event: crate::event::InternalEvent,
) -> Result<(), LspClientError> {
    let mut writer = stream.reference();
    initialize(&mut writer, &mut BufReader::new(stream.reference()))?;
    lsp_server::Message::Notification(lsp_server::Notification::new(
        crate::lsp_socket::IsographEventNotification::METHOD.to_owned(),
        event,
    ))
    .write(&mut writer)
    .map_err(LspClientError::Write)
}

pub(crate) fn read_response(
    reader: &mut impl BufRead,
    expected: &lsp_server::RequestId,
) -> Result<Option<serde_json::Value>, LspClientError> {
    loop {
        let message = lsp_server::Message::read(reader).map_err(LspClientError::Read)?;
        let Some(message) = message else {
            return LspClientError::Closed.wrap_err();
        };
        let lsp_server::Message::Response(response) = message else {
            continue;
        };
        if response.id.reference() != expected {
            return LspClientError::Lsp(format!("response id {} wanted {}", response.id, expected))
                .wrap_err();
        }
        match response.error {
            None => return response.result.wrap_ok(),
            Some(error) => return LspClientError::Lsp(error.message).wrap_err(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;
    use std::path::{Path, PathBuf};

    use freddie_single_instance::{Held, Instance, acquire_at, holder_at};
    use notify::Watcher;
    use prelude::Postfix;

    #[cfg(unix)]
    use super::{ConnectError, StartFailed};
    use super::{DaemonExit, DaemonProcess};
    use crate::discover::{PortFile, port_file, write_port_file};

    /// Takes the lock of a daemon. Returns the path of the file that a wait for
    /// the lock creates.
    fn hold(lock: &Path) -> (Instance, PathBuf) {
        let held = acquire_at(lock).expect("nothing holds the lock");
        let waiters = lock.with_extension("lock.waiters");
        std::fs::remove_file(waiters.as_path()).expect("taking the lock created the file");
        (held, waiters)
    }

    fn process_with_port_file(lock: &Path, pid: u32) -> DaemonProcess {
        let process = DaemonProcess {
            pid,
            port_path: port_file(lock),
            lock: lock.to_owned(),
        };
        let recorded = PortFile {
            port: NonZeroU16::MIN,
            pid,
            build: None,
        };
        write_port_file(process.port_path.reference(), recorded).expect("the test owns the folder");
        process
    }

    #[cfg(unix)]
    #[test]
    fn a_daemon_that_dies_while_it_starts_is_not_running() {
        use std::os::unix::process::ExitStatusExt;

        let failed = StartFailed {
            status: std::process::ExitStatus::from_raw(1 << 8),
            stderr: String::new(),
        };
        assert!(matches!(failed.to(), ConnectError::NotRunning(_)));
    }

    #[test]
    fn a_crash_is_reported_when_the_lock_of_the_daemon_is_free() {
        let folder = tempfile::tempdir().expect("a test can create a temp directory");
        let lock = folder.path().join("isograph.lock");
        let (held, waiters) = hold(lock.as_path());
        let process = process_with_port_file(lock.as_path(), std::process::id());
        let mut held = held.wrap_some();
        let mut watcher = notify::recommended_watcher(move |_: notify::Result<notify::Event>| {
            if waiters.exists() {
                held.take();
            }
        })
        .expect("a test can create a watcher");
        watcher
            .watch(folder.path(), notify::RecursiveMode::NonRecursive)
            .expect("the folder exists");

        assert!(matches!(process.exit(), DaemonExit::Crashed(_)));
        assert_eq!(
            holder_at(lock.as_path()).expect("the lock file is readable"),
            Held::Free
        );
    }

    #[test]
    fn a_crash_is_reported_while_another_daemon_holds_the_lock() {
        let folder = tempfile::tempdir().expect("a test can create a temp directory");
        let lock = folder.path().join("isograph.lock");
        let (_held, waiters) = hold(lock.as_path());
        let process = process_with_port_file(lock.as_path(), std::process::id() + 1);

        assert!(matches!(process.exit(), DaemonExit::Crashed(_)));
        assert!(!waiters.exists());
    }
}
