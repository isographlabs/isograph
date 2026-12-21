use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::process::ExitCode;

use lsp_server::{ErrorCode, Message, Notification, Request, RequestId, Response, ResponseError};
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, Exit, Initialized,
    Notification as _, PublishDiagnostics,
};
use lsp_types::request::{Initialize, Request as _, SemanticTokensRefresh};
use prelude::Postfix;

use crate::lsp_frame::{Frame, ReadMessageError};

const PROXY_INITIALIZE_ID: &str = "isograph-lsp/initialize";

#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Daemon(StreamEvent),
}

#[derive(Debug)]
pub(crate) enum StreamEvent {
    Message(Frame),
    Ended,
    Failed(ReadMessageError),
}

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteDaemon(Outgoing),
    /// Runs `isograph start`, connects, and makes the new connection the one
    /// that `WriteDaemon` writes to.
    Reconnect,
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) enum Outgoing {
    Forwarded(Vec<u8>),
    Composed(Message),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ProxyError {
    #[error("reading from the editor: {0}")]
    Editor(ReadMessageError),
    #[error("reading from the daemon: {0}")]
    Daemon(ReadMessageError),
}

/// What the editor sent that a new daemon connection needs to be sent again.
#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    /// Editor requests written to the daemon that the daemon has not answered.
    pending: BTreeSet<RequestId>,
    /// The documents whose last diagnostics from the daemon were not empty.
    diagnosed: BTreeSet<lsp_types::Uri>,
    connection: Connection,
    /// Requests from the proxy to the editor that the editor has not answered.
    proxy_requests: BTreeSet<RequestId>,
    next_proxy_request: u64,
}

#[derive(Default)]
enum Handshake {
    #[default]
    NotStarted,
    /// The editor sent `initialize`, and the daemon has not answered it.
    Requested(InitializeRequest),
    /// The daemon answered the editor's `initialize`, and the editor has not
    /// sent `initialized`.
    Answered(EditorInitialize),
    Initialized(EditorInitialize),
}

struct InitializeRequest {
    id: RequestId,
    initialize: EditorInitialize,
}

struct EditorInitialize {
    params: serde_json::Value,
    semantic_tokens_refresh: SemanticTokensRefreshSupport,
}

#[derive(Clone, Copy)]
enum SemanticTokensRefreshSupport {
    Supported,
    Unsupported,
}

#[derive(Default)]
enum Connection {
    #[default]
    Open,
    /// The proxy sent its own `initialize` to a new daemon and waits for the
    /// answer. Editor messages wait here, in order.
    Replaying(Vec<Frame>),
}

pub(crate) fn handle(state: &mut ProxyState, event: ProxyEvent) -> Vec<ProxyEffect> {
    match event {
        ProxyEvent::Editor(StreamEvent::Message(frame)) => from_editor(state, frame),
        ProxyEvent::Editor(StreamEvent::Ended) => ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec(),
        ProxyEvent::Editor(StreamEvent::Failed(error)) => vec![
            ProxyEffect::Report(ProxyError::Editor(error)),
            ProxyEffect::Exit(ExitCode::FAILURE),
        ],
        ProxyEvent::Daemon(StreamEvent::Message(frame)) => from_daemon(state, frame),
        ProxyEvent::Daemon(StreamEvent::Ended) => daemon_closed(state),
        ProxyEvent::Daemon(StreamEvent::Failed(error)) => {
            let mut effects = ProxyEffect::Report(ProxyError::Daemon(error)).wrap_vec();
            effects.extend(daemon_closed(state));
            effects
        }
    }
}

fn from_editor(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect> {
    match frame.message.reference() {
        Message::Notification(notification) if notification.method == Exit::METHOD => {
            match state.connection {
                Connection::Open => vec![
                    ProxyEffect::WriteDaemon(Outgoing::Forwarded(frame.bytes)),
                    ProxyEffect::Exit(ExitCode::SUCCESS),
                ],
                Connection::Replaying(_) => ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec(),
            }
        }
        Message::Response(response) if state.proxy_requests.remove(response.id.reference()) => {
            Vec::new()
        }
        _ => match &mut state.connection {
            Connection::Open => to_daemon(state, frame).wrap_vec(),
            Connection::Replaying(queue) => {
                queue.push(frame);
                Vec::new()
            }
        },
    }
}

/// Records what `frame` tells a later replay and returns the effect that
/// writes it to the daemon.
fn to_daemon(state: &mut ProxyState, frame: Frame) -> ProxyEffect {
    match frame.message.reference() {
        Message::Request(request) if request.method == Initialize::METHOD => {
            state.handshake = Handshake::Requested(InitializeRequest {
                id: request.id.clone(),
                initialize: editor_initialize(request.params.clone()),
            });
        }
        Message::Request(request) => {
            state.pending.insert(request.id.clone());
        }
        Message::Notification(notification) => record_notification(state, notification),
        Message::Response(_) => {}
    }
    ProxyEffect::WriteDaemon(Outgoing::Forwarded(frame.bytes))
}

fn editor_initialize(params: serde_json::Value) -> EditorInitialize {
    let semantic_tokens_refresh =
        match serde_json::from_value::<lsp_types::InitializeParams>(params.clone())
            .ok()
            .and_then(|params| {
                params
                    .capabilities
                    .workspace?
                    .semantic_tokens?
                    .refresh_support
            }) {
            Some(true) => SemanticTokensRefreshSupport::Supported,
            Some(false) | None => SemanticTokensRefreshSupport::Unsupported,
        };
    EditorInitialize {
        params,
        semantic_tokens_refresh,
    }
}

fn record_notification(state: &mut ProxyState, notification: &Notification) {
    match notification.method.as_str() {
        Initialized::METHOD => {
            state.handshake = match mem::take(&mut state.handshake) {
                Handshake::Answered(initialize) => Handshake::Initialized(initialize),
                handshake @ (Handshake::NotStarted
                | Handshake::Requested(_)
                | Handshake::Initialized(_)) => handshake,
            };
        }
        DidOpenTextDocument::METHOD => {
            if let Ok(params) = serde_json::from_value::<lsp_types::DidOpenTextDocumentParams>(
                notification.params.clone(),
            ) {
                state
                    .documents
                    .insert(params.text_document.uri.clone(), params.text_document);
            }
        }
        DidChangeTextDocument::METHOD => {
            if let Ok(params) = serde_json::from_value::<lsp_types::DidChangeTextDocumentParams>(
                notification.params.clone(),
            ) {
                record_change(state, params);
            }
        }
        DidCloseTextDocument::METHOD => {
            if let Ok(params) = serde_json::from_value::<lsp_types::DidCloseTextDocumentParams>(
                notification.params.clone(),
            ) {
                state.documents.remove(params.text_document.uri.reference());
            }
        }
        _ => {}
    }
}

/// Applies a full-sync change: one content change with no range. The daemon
/// ignores any other change, and so does this.
fn record_change(state: &mut ProxyState, params: lsp_types::DidChangeTextDocumentParams) {
    let Ok([change]) =
        <[lsp_types::TextDocumentContentChangeEvent; 1]>::try_from(params.content_changes)
    else {
        return;
    };
    if change.range.is_some() {
        return;
    }
    if let Some(document) = state
        .documents
        .get_mut(params.text_document.uri.reference())
    {
        document.version = params.text_document.version;
        document.text = change.text;
    }
}

fn from_daemon(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect> {
    match frame.message.reference() {
        Message::Response(response) if response.id == proxy_initialize_id() => finish_replay(state),
        Message::Response(response) => {
            state.handshake = match mem::take(&mut state.handshake) {
                Handshake::Requested(request) if request.id == response.id => {
                    if response.error.is_some() {
                        Handshake::NotStarted
                    } else {
                        Handshake::Answered(request.initialize)
                    }
                }
                handshake => handshake,
            };
            state.pending.remove(response.id.reference());
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
        Message::Notification(notification)
            if notification.method == PublishDiagnostics::METHOD =>
        {
            if let Ok(params) = serde_json::from_value::<lsp_types::PublishDiagnosticsParams>(
                notification.params.clone(),
            ) {
                if params.diagnostics.is_empty() {
                    state.diagnosed.remove(params.uri.reference());
                } else {
                    state.diagnosed.insert(params.uri);
                }
            }
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
        Message::Notification(_) | Message::Request(_) => {
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
    }
}

/// Answers every pending request, clears the diagnostics the old daemon
/// published, reconnects, and starts the replay.
fn daemon_closed(state: &mut ProxyState) -> Vec<ProxyEffect> {
    let mut effects = mem::take(&mut state.pending)
        .into_iter()
        .map(|id| {
            ProxyEffect::WriteEditor(Outgoing::Composed(
                Response {
                    id,
                    result: None,
                    error: ResponseError {
                        code: ErrorCode::ContentModified as i32,
                        message: "the isograph daemon restarted before it answered".to_owned(),
                        data: None,
                    }
                    .wrap_some(),
                }
                .to(),
            ))
        })
        .chain(mem::take(&mut state.diagnosed).into_iter().map(|uri| {
            ProxyEffect::WriteEditor(Outgoing::Composed(
                Notification {
                    method: PublishDiagnostics::METHOD.to_owned(),
                    params: serde_json::json!({ "uri": uri, "diagnostics": [] }),
                }
                .to(),
            ))
        }))
        .collect::<Vec<_>>();
    effects.push(ProxyEffect::Reconnect);
    let queue = match mem::take(&mut state.connection) {
        Connection::Open => Vec::new(),
        Connection::Replaying(queue) => queue,
    };
    match state.handshake.reference() {
        Handshake::NotStarted => {}
        Handshake::Requested(request) => {
            effects.push(ProxyEffect::WriteDaemon(Outgoing::Composed(
                Request {
                    id: request.id.clone(),
                    method: Initialize::METHOD.to_owned(),
                    params: request.initialize.params.clone(),
                }
                .to(),
            )));
        }
        Handshake::Answered(initialize) | Handshake::Initialized(initialize) => {
            effects.push(ProxyEffect::WriteDaemon(Outgoing::Composed(
                Request {
                    id: proxy_initialize_id(),
                    method: Initialize::METHOD.to_owned(),
                    params: initialize.params.clone(),
                }
                .to(),
            )));
            state.connection = Connection::Replaying(queue);
            return effects;
        }
    }
    effects.extend(queue.into_iter().map(|frame| to_daemon(state, frame)));
    effects
}

/// Sends `initialized` and a `didOpen` per open document when the editor had
/// sent `initialized`, then the queued editor messages, then a semantic tokens
/// refresh to an editor that supports it.
fn finish_replay(state: &mut ProxyState) -> Vec<ProxyEffect> {
    let queue = match mem::take(&mut state.connection) {
        Connection::Open => Vec::new(),
        Connection::Replaying(queue) => queue,
    };
    let refresh = match state.handshake.reference() {
        Handshake::Initialized(initialize) => initialize.semantic_tokens_refresh,
        Handshake::NotStarted | Handshake::Requested(_) | Handshake::Answered(_) => {
            SemanticTokensRefreshSupport::Unsupported
        }
    };
    let mut effects = match state.handshake {
        Handshake::Initialized(_) => std::iter::once(
            Notification {
                method: Initialized::METHOD.to_owned(),
                params: serde_json::json!({}),
            }
            .to::<Message>(),
        )
        .chain(state.documents.values().map(|document| {
            Notification {
                method: DidOpenTextDocument::METHOD.to_owned(),
                params: serde_json::json!({ "textDocument": document }),
            }
            .to()
        }))
        .map(|message| ProxyEffect::WriteDaemon(Outgoing::Composed(message)))
        .collect::<Vec<_>>(),
        Handshake::NotStarted | Handshake::Requested(_) | Handshake::Answered(_) => Vec::new(),
    };
    effects.extend(queue.into_iter().map(|frame| to_daemon(state, frame)));
    match refresh {
        SemanticTokensRefreshSupport::Supported => {
            let id = RequestId::from(format!("isograph-lsp/refresh/{}", state.next_proxy_request));
            state.next_proxy_request += 1;
            state.proxy_requests.insert(id.clone());
            effects.push(ProxyEffect::WriteEditor(Outgoing::Composed(
                Request {
                    id,
                    method: SemanticTokensRefresh::METHOD.to_owned(),
                    params: serde_json::Value::Null,
                }
                .to(),
            )));
        }
        SemanticTokensRefreshSupport::Unsupported => {}
    }
    effects
}

fn proxy_initialize_id() -> RequestId {
    RequestId::from(PROXY_INITIALIZE_ID.to_owned())
}
