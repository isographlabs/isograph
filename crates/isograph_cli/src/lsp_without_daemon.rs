use std::io::{self, BufRead, Write};

use lsp_server::{ErrorCode, Message, Notification, Request, Response};
use lsp_types::notification::{Exit, Notification as _, ShowMessage};
use lsp_types::request::{Initialize, Request as _, Shutdown};
use lsp_types::{InitializeResult, MessageType, ShowMessageParams};
use prelude::Postfix;

/// Speaks LSP without a daemon. The editor shows `reason` once, and no feature
/// is available. Returns when the editor exits or closes its stream.
pub(crate) fn serve(
    reason: &str,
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

fn answer(request: Request, reason: &str) -> Vec<Message> {
    match request.method.as_str() {
        // An editor shows an error response to `initialize` several times.
        Initialize::METHOD => vec![
            Response::new_ok(request.id, InitializeResult::default()).to(),
            Notification::new(
                ShowMessage::METHOD.to_owned(),
                ShowMessageParams {
                    typ: MessageType::ERROR,
                    message: format!(
                        "{reason}\nAfter the correction, restart the language server."
                    ),
                },
            )
            .to(),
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
