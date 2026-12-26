use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use lsp_server::{ErrorCode, Message, Notification, Request, Response};
use lsp_types::notification::{Exit, Notification as _, ShowMessage};
use lsp_types::request::{Initialize, Request as _, Shutdown};
use lsp_types::{InitializeResult, MessageType, ShowMessageParams};
use prelude::Postfix;

use crate::executable_name;
use crate::lsp_client::{DaemonNotRunning, LspError};
use crate::lsp_proxy::{CRASH_PERIOD, MAX_RESTARTS};

/// Why the editor has no daemon, in the words that the editor shows.
#[derive(Debug, thiserror::Error)]
pub(crate) enum NoDaemon {
    #[error("{}", not_connected(.0))]
    NotConnected(LspError),
    #[error(
        "Isograph could not start its daemon, so its editor features do not work.\n\
         {0}\n\
         `{name} logs`, run in the project folder, shows its log.\n\
         To start it again, {RESTART}.",
        name = executable_name()
    )]
    NotRunning(DaemonNotRunning),
    #[error(
        "The isograph daemon crashed or did not start {} times in {} minutes, so Isograph does not \
         start it again and its editor features do not work.\n\
         `{} logs`, run in the project folder, shows its log.\n\
         To start it again, {RESTART}.",
        MAX_RESTARTS + 1,
        CRASH_PERIOD.as_secs() / 60,
        executable_name()
    )]
    CrashedRepeatedly,
}

const RESTART: &str = "restart the language server (in VS Code, reload the window)";

fn not_connected(error: &LspError) -> String {
    let (failed, correction) = match error {
        LspError::Discover(_)
        | LspError::CurrentExe(_)
        | LspError::Spawn(_)
        | LspError::Start(_) => ("start", "Correct this error".to_owned()),
        LspError::Port(_) | LspError::Clone(_) => (
            "connect to",
            format!("Run `{} restart` in the project folder", executable_name()),
        ),
    };
    format!(
        "Isograph could not {failed} its daemon, so its editor features do not work.\n\
         {error}\n\
         {correction}, then {RESTART}."
    )
}

impl NoDaemon {
    pub(crate) fn exit_code(&self) -> ExitCode {
        match self {
            NoDaemon::NotConnected(error) => error.exit_code(),
            NoDaemon::NotRunning(_) | NoDaemon::CrashedRepeatedly => ExitCode::FAILURE,
        }
    }

    pub(crate) fn show_message(&self) -> Message {
        Notification::new(
            ShowMessage::METHOD.to_owned(),
            ShowMessageParams {
                typ: MessageType::ERROR,
                message: self.to_string(),
            },
        )
        .to()
    }
}

/// Speaks LSP without a daemon. The editor shows `reason` once, and no feature
/// is available. Returns when the editor exits or closes its stream.
pub(crate) fn serve(
    reason: &NoDaemon,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> io::Result<()> {
    while let Some(message) = Message::read(reader)? {
        match message {
            Message::Request(request) => answer(request, reason)
                .into_iter()
                .try_for_each(|message| message.write(writer))?,
            Message::Notification(notification) if notification.method == Exit::METHOD => break,
            Message::Notification(_) | Message::Response(_) => {}
        }
    }
    ().wrap_ok()
}

fn answer(request: Request, reason: &NoDaemon) -> Vec<Message> {
    match request.method.as_str() {
        // An editor shows an error response to `initialize` several times.
        Initialize::METHOD => vec![
            Response::new_ok(request.id, InitializeResult::default()).to(),
            reason.show_message(),
        ],
        Shutdown::METHOD => Response::new_ok(request.id, ()).to::<Message>().wrap_vec(),
        _ => Response::new_err(
            request.id,
            ErrorCode::MethodNotFound as i32,
            "the isograph daemon does not run".to_owned(),
        )
        .to::<Message>()
        .wrap_vec(),
    }
}
