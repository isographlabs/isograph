use std::process::ExitCode;

use lsp_server::{Message, Notification};
use lsp_types::notification::{Notification as _, ShowMessage};
use lsp_types::{MessageType, ShowMessageParams};
use prelude::Postfix;

use crate::executable_name;
use crate::lsp_client::{DaemonNotRunning, LspError};
use crate::lsp_proxy::{CRASH_PERIOD, MAX_RESTARTS};

#[derive(Debug, thiserror::Error)]
pub(crate) enum NoDaemon {
    #[error("{}", not_connected(.0))]
    NotConnected(LspError),
    #[error(
        "Isograph could not start its daemon.\n\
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
    #[error("{0}")]
    Initialize(String),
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
        "Isograph could not {failed} its daemon.\n\
         {error}\n\
         {correction}, then {RESTART}."
    )
}

impl NoDaemon {
    pub(crate) fn exit_code(&self) -> ExitCode {
        match self {
            NoDaemon::NotConnected(error) => error.exit_code(),
            NoDaemon::NotRunning(_) | NoDaemon::CrashedRepeatedly | NoDaemon::Initialize(_) => {
                ExitCode::FAILURE
            }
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
