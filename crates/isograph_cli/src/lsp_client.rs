use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output, Stdio};

use lsp_types::notification::{Initialized, Notification};
use lsp_types::request::{Initialize, Request};
use prelude::Postfix;

use crate::discover::DiscoverError;

#[derive(Debug, thiserror::Error)]
pub(crate) enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn isograph start: {0}")]
    Spawn(io::Error),
    #[error("{0}")]
    Start(StartFailed),
    #[error("{0}")]
    Port(#[from] crate::discover::PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
}

#[derive(Debug, thiserror::Error)]
#[error("isograph start failed ({status}): {}", .stderr.trim_end())]
pub(crate) struct StartFailed {
    pub status: ExitStatus,
    stderr: String,
}

pub(crate) fn current_exe() -> Result<PathBuf, LspError> {
    std::env::current_exe().map_err(LspError::CurrentExe)
}

/// Runs `executable start`, which starts the daemon if needed, and returns the
/// write and read streams.
pub(crate) fn connect(
    executable: &Path,
    config: Option<&Path>,
) -> Result<(TcpStream, TcpStream), LspError> {
    let (config, instance) = crate::discover::instance_for_config_path(config)?;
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
        return LspError::Start(StartFailed {
            status,
            stderr: String::from_utf8_lossy(stderr.as_slice()).into_owned(),
        })
        .wrap_err();
    }
    let stream =
        crate::discover::connect_to_daemon(&crate::discover::port_file(instance.lock_file()))?;
    let to_daemon = stream.try_clone().map_err(LspError::Clone)?;
    (to_daemon, stream).wrap_ok()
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
