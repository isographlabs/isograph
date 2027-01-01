use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use lsp_server::{ErrorCode, Message, Notification, Request, RequestId, Response, ResponseError};
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, Exit, Initialized,
    Notification as _, PublishDiagnostics,
};
use lsp_types::request::{Initialize, Request as _, Shutdown};
use prelude::Postfix;
use serde::Deserialize;

use crate::discover::ConfigPath;
use crate::lsp_client::{ConnectError, DaemonExit, DaemonNotRunning};
use crate::lsp_frame::{Frame, ReadMessageError};
use crate::lsp_without_daemon::NoDaemon;

const PROXY_INITIALIZE_ID: &str = "isograph-lsp/initialize";

/// The number of crashes within one `CRASH_PERIOD` after which the proxy still
/// starts a new daemon. An open document can crash every new daemon. A failed
/// start counts too.
pub(crate) const MAX_RESTARTS: usize = 4;
pub(crate) const CRASH_PERIOD: Duration = Duration::from_mins(3);

#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Connected(ConfigPath),
    DaemonMessage(Frame),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

#[derive(Debug)]
pub(crate) struct DaemonClosedEvent {
    pub exit: DaemonExit,
    pub error: Option<ReadMessageError>,
}

#[derive(Debug)]
pub(crate) struct ReconnectFailedEvent {
    pub at: Instant,
    pub error: ConnectError,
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
    Reconnect,
    CapabilitiesChanged(ConfigPath),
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
    #[error(
        "the isograph daemon crashed and is started again; `{} logs` shows its log",
        crate::executable_name()
    )]
    DaemonCrashed,
    #[error("{0}")]
    ReconnectFailed(DaemonNotRunning),
    #[error("{0}")]
    NoDaemon(NoDaemon),
}

pub(crate) struct ProxyState {
    config: ConfigPath,
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    server: ServerConnection,
    connection: Connection,
    recent_crashes: Vec<Instant>,
    shutdown: Option<RequestId>,
    next_proxy_request: u64,
}

#[derive(Default)]
struct ServerConnection {
    pending: BTreeSet<RequestId>,
    diagnosed: BTreeSet<lsp_types::Uri>,
    requests_to_editor: BTreeMap<RequestId, RequestId>,
}

impl ProxyState {
    pub(crate) fn new(config: ConfigPath) -> Self {
        Self {
            config,
            handshake: Handshake::NotStarted,
            documents: BTreeMap::new(),
            server: ServerConnection::default(),
            connection: Connection::Open,
            recent_crashes: Vec::new(),
            shutdown: None,
            next_proxy_request: 0,
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        matches!(self.connection, Connection::Open)
            && matches!(
                self.handshake,
                Handshake::Answered(_) | Handshake::Initialized(_)
            )
    }
}

#[derive(Default)]
enum Handshake {
    #[default]
    NotStarted,
    Requested(InitializeRequest),
    Answered(InitializedServer),
    Initialized(InitializedServer),
}

struct InitializeRequest {
    id: RequestId,
    initialize: EditorInitialize,
}

struct EditorInitialize(serde_json::Value);

struct InitializedServer {
    initialize: EditorInitialize,
    capabilities: serde_json::Value,
}

#[derive(Default)]
enum Connection {
    #[default]
    Open,
    /// Editor messages wait here, in order.
    Replaying(Vec<Frame>),
    /// There is no daemon, and the editor has not sent `initialize`. Before
    /// that request, the protocol allows no message to the editor.
    Lost(NoDaemon),
}

pub(crate) fn handle(state: &mut ProxyState, event: ProxyEvent) -> Vec<ProxyEffect> {
    match event {
        ProxyEvent::Connected(config) => {
            state.config = config;
            Vec::new()
        }
        ProxyEvent::Editor(StreamEvent::Message(frame)) => from_editor(state, frame),
        ProxyEvent::Editor(StreamEvent::Ended) => ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec(),
        ProxyEvent::Editor(StreamEvent::Failed(error)) => vec![
            ProxyEffect::Report(ProxyError::Editor(error)),
            ProxyEffect::Exit(ExitCode::FAILURE),
        ],
        ProxyEvent::DaemonMessage(frame) => from_daemon(state, frame),
        ProxyEvent::DaemonClosed(_) | ProxyEvent::ReconnectFailed(_)
            if state.shutdown.is_some() =>
        {
            without_daemon_after_shutdown(state)
        }
        ProxyEvent::DaemonClosed(DaemonClosedEvent { exit, error }) => {
            let effects = match exit {
                DaemonExit::Stopped => daemon_closed(state),
                DaemonExit::Crashed(at) => daemon_crashed(state, at),
            };
            error
                .map(|error| ProxyEffect::Report(ProxyError::Daemon(error)))
                .into_iter()
                .chain(effects)
                .collect::<Vec<_>>()
        }
        ProxyEvent::ReconnectFailed(ReconnectFailedEvent { at, error }) => match error {
            ConnectError::NotRunning(error) => daemon_not_running(state, at, error),
            ConnectError::NotConnected(error) => give_up(state, NoDaemon::NotConnected(error)),
        },
    }
}

fn without_daemon_after_shutdown(state: &mut ProxyState) -> Vec<ProxyEffect> {
    match mem::take(&mut state.connection) {
        Connection::Open | Connection::Lost(_) => {}
        Connection::Replaying(queue) => queue
            .iter()
            .for_each(|frame| record(state, frame.message.reference())),
    }
    state.server.discard_session(state.shutdown.as_ref())
}

enum NextStep {
    Reconnect,
    GiveUp,
}

fn next_step(state: &mut ProxyState, at: Instant) -> NextStep {
    state
        .recent_crashes
        .retain(|crash| at.duration_since(*crash) <= CRASH_PERIOD);
    state.recent_crashes.push(at);
    if state.recent_crashes.len() > MAX_RESTARTS {
        NextStep::GiveUp
    } else {
        NextStep::Reconnect
    }
}

fn daemon_crashed(state: &mut ProxyState, at: Instant) -> Vec<ProxyEffect> {
    match next_step(state, at) {
        NextStep::Reconnect => report_and_reconnect(state, ProxyError::DaemonCrashed),
        NextStep::GiveUp => give_up(state, NoDaemon::CrashedRepeatedly),
    }
}

fn daemon_not_running(
    state: &mut ProxyState,
    at: Instant,
    error: DaemonNotRunning,
) -> Vec<ProxyEffect> {
    match next_step(state, at) {
        NextStep::Reconnect => report_and_reconnect(state, ProxyError::ReconnectFailed(error)),
        NextStep::GiveUp => give_up(
            state,
            match error {
                DaemonNotRunning::Start(_) => NoDaemon::NotRunning(error),
                // The daemon was ready and is gone again.
                DaemonNotRunning::Connect(_) => NoDaemon::CrashedRepeatedly,
            },
        ),
    }
}

fn report_and_reconnect(state: &mut ProxyState, error: ProxyError) -> Vec<ProxyEffect> {
    let mut effects = ProxyEffect::Report(error).wrap_vec();
    effects.extend(daemon_closed(state));
    effects
}

fn give_up(state: &mut ProxyState, reason: NoDaemon) -> Vec<ProxyEffect> {
    // VS Code keeps the diagnostics when it starts the proxy again.
    let mut effects = state.server.clear_diagnostics().collect::<Vec<_>>();
    match state.handshake {
        Handshake::NotStarted => state.connection = Connection::Lost(reason),
        Handshake::Requested(_) | Handshake::Answered(_) | Handshake::Initialized(_) => {
            let code = reason.exit_code();
            effects.extend([
                ProxyEffect::WriteEditor(Outgoing::Composed(reason.show_message())),
                ProxyEffect::Report(ProxyError::NoDaemon(reason)),
                ProxyEffect::Exit(code),
            ]);
        }
    }
    effects
}

fn from_editor(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect> {
    if let Message::Response(response) = frame.message.reference() {
        let Some(id) = state
            .server
            .requests_to_editor
            .remove(response.id.reference())
        else {
            return Vec::new();
        };
        return match frame.with_id(id) {
            Ok(bytes) => ProxyEffect::WriteDaemon(Outgoing::Forwarded(bytes)).wrap_vec(),
            Err(error) => handle(state, ProxyEvent::Editor(StreamEvent::Failed(error))),
        };
    }
    if let Message::Request(request) = frame.message.reference()
        && request.method == Shutdown::METHOD
    {
        state.shutdown = request.id.clone().wrap_some();
    }
    match frame.message.reference() {
        Message::Notification(notification) if notification.method == Exit::METHOD => {
            match state.connection {
                Connection::Open => vec![
                    ProxyEffect::WriteDaemon(Outgoing::Forwarded(frame.bytes)),
                    ProxyEffect::Exit(ExitCode::SUCCESS),
                ],
                Connection::Replaying(_) | Connection::Lost(_) => {
                    ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec()
                }
            }
        }
        _ => match mem::take(&mut state.connection) {
            Connection::Open => to_daemon(state, frame).wrap_vec(),
            Connection::Replaying(mut queue) => {
                queue.push(frame);
                state.connection = Connection::Replaying(queue);
                Vec::new()
            }
            Connection::Lost(reason) => {
                record(state, frame.message.reference());
                give_up(state, reason)
            }
        },
    }
}

fn to_daemon(state: &mut ProxyState, frame: Frame) -> ProxyEffect {
    record(state, frame.message.reference());
    ProxyEffect::WriteDaemon(Outgoing::Forwarded(frame.bytes))
}

fn record(state: &mut ProxyState, message: &Message) {
    match message {
        Message::Request(request) if request.method == Initialize::METHOD => {
            state.handshake = Handshake::Requested(InitializeRequest {
                id: request.id.clone(),
                initialize: EditorInitialize(request.params.clone()),
            });
        }
        Message::Request(request) => {
            state.server.pending.insert(request.id.clone());
        }
        Message::Notification(notification) => record_notification(state, notification),
        Message::Response(_) => {}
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
            if let Ok(params) =
                lsp_types::DidOpenTextDocumentParams::deserialize(notification.params.reference())
            {
                state
                    .documents
                    .insert(params.text_document.uri.clone(), params.text_document);
            }
        }
        DidChangeTextDocument::METHOD => {
            if let Ok(params) =
                lsp_types::DidChangeTextDocumentParams::deserialize(notification.params.reference())
            {
                record_change(state, params);
            }
        }
        DidCloseTextDocument::METHOD => {
            if let Ok(params) =
                lsp_types::DidCloseTextDocumentParams::deserialize(notification.params.reference())
            {
                state.documents.remove(params.text_document.uri.reference());
            }
        }
        _ => {}
    }
}

/// With full sync, each change has the whole text.
fn record_change(state: &mut ProxyState, params: lsp_types::DidChangeTextDocumentParams) {
    if let Some(change) = params.content_changes.into_iter().next_back()
        && let Some(document) = state
            .documents
            .get_mut(params.text_document.uri.reference())
    {
        document.version = params.text_document.version;
        document.text = change.text;
    }
}

fn from_daemon(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect> {
    match frame.message {
        Message::Response(response)
            if matches!(state.connection, Connection::Replaying(_))
                && response.id == proxy_initialize_id() =>
        {
            match response.error {
                Some(error) => give_up(state, NoDaemon::Initialize(error.message)),
                None => finish_replay(state, response.reference()),
            }
        }
        Message::Response(response) => {
            state.handshake = match mem::take(&mut state.handshake) {
                Handshake::Requested(request) if request.id == response.id => {
                    if response.error.is_some() {
                        Handshake::NotStarted
                    } else {
                        Handshake::Answered(InitializedServer {
                            initialize: request.initialize,
                            capabilities: capabilities(response.reference()).clone(),
                        })
                    }
                }
                handshake => handshake,
            };
            state.server.pending.remove(response.id.reference());
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
        Message::Notification(notification)
            if notification.method == PublishDiagnostics::METHOD =>
        {
            if let Ok(params) =
                lsp_types::PublishDiagnosticsParams::deserialize(notification.params.reference())
            {
                if params.diagnostics.is_empty() {
                    state.server.diagnosed.remove(params.uri.reference());
                } else {
                    state.server.diagnosed.insert(params.uri);
                }
            }
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
        Message::Request(mut request) => {
            let id = next_proxy_request(state);
            state
                .server
                .requests_to_editor
                .insert(id.clone(), request.id);
            request.id = id;
            ProxyEffect::WriteEditor(Outgoing::Composed(request.to())).wrap_vec()
        }
        Message::Notification(_) => {
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
    }
}

impl ServerConnection {
    fn discard_session(&mut self, shutdown: Option<&RequestId>) -> Vec<ProxyEffect> {
        self.requests_to_editor.clear();
        let mut effects = mem::take(&mut self.pending)
            .into_iter()
            .map(|id| {
                let response = if shutdown == id.reference().wrap_some() {
                    Response::new_ok(id, ())
                } else {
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
                };
                ProxyEffect::WriteEditor(Outgoing::Composed(response.to()))
            })
            .collect::<Vec<_>>();
        effects.extend(self.clear_diagnostics());
        effects
    }

    fn clear_diagnostics(&mut self) -> impl Iterator<Item = ProxyEffect> {
        mem::take(&mut self.diagnosed).into_iter().map(|uri| {
            ProxyEffect::WriteEditor(Outgoing::Composed(
                Notification {
                    method: PublishDiagnostics::METHOD.to_owned(),
                    params: serde_json::json!({ "uri": uri, "diagnostics": [] }),
                }
                .to(),
            ))
        })
    }
}

fn daemon_closed(state: &mut ProxyState) -> Vec<ProxyEffect> {
    let mut effects = state.server.discard_session(state.shutdown.as_ref());
    effects.push(ProxyEffect::Reconnect);
    let queue = match mem::take(&mut state.connection) {
        Connection::Open | Connection::Lost(_) => Vec::new(),
        Connection::Replaying(queue) => queue,
    };
    match state.handshake.reference() {
        Handshake::NotStarted => {}
        Handshake::Requested(request) => {
            effects.push(ProxyEffect::WriteDaemon(Outgoing::Composed(
                Request {
                    id: request.id.clone(),
                    method: Initialize::METHOD.to_owned(),
                    params: request.initialize.0.clone(),
                }
                .to(),
            )));
        }
        Handshake::Answered(server) | Handshake::Initialized(server) => {
            effects.push(ProxyEffect::WriteDaemon(Outgoing::Composed(
                Request {
                    id: proxy_initialize_id(),
                    method: Initialize::METHOD.to_owned(),
                    params: server.initialize.0.clone(),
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

fn finish_replay(state: &mut ProxyState, response: &Response) -> Vec<ProxyEffect> {
    let queue = match mem::take(&mut state.connection) {
        Connection::Open | Connection::Lost(_) => Vec::new(),
        Connection::Replaying(queue) => queue,
    };
    let mut effects = Vec::new();
    if let Handshake::Answered(server) | Handshake::Initialized(server) = &state.handshake
        && server.capabilities.reference() != capabilities(response)
    {
        effects.push(ProxyEffect::CapabilitiesChanged(state.config.clone()));
    }
    if let Handshake::Initialized(_) = state.handshake {
        effects.extend(
            std::iter::once(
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
            .map(|message| ProxyEffect::WriteDaemon(Outgoing::Composed(message))),
        );
    }
    effects.extend(queue.into_iter().map(|frame| to_daemon(state, frame)));
    effects
}

fn proxy_initialize_id() -> RequestId {
    RequestId::from(PROXY_INITIALIZE_ID.to_owned())
}

fn capabilities(response: &Response) -> &serde_json::Value {
    response
        .result
        .as_ref()
        .map_or(&serde_json::Value::Null, |result| &result["capabilities"])
}

fn next_proxy_request(state: &mut ProxyState) -> RequestId {
    let id = format!("isograph/proxy/{}", state.next_proxy_request);
    state.next_proxy_request += 1;
    id.to()
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::ExitCode;
    use std::time::{Duration, Instant};

    use lsp_server::{ErrorCode, Message, Notification, Request, RequestId, Response};
    use lsp_types::notification::{
        DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, Initialized,
        Notification as _, PublishDiagnostics, ShowMessage,
    };
    use lsp_types::request::{
        HoverRequest, Initialize, Request as _, SemanticTokensRefresh, Shutdown,
    };
    use prelude::Postfix;

    use super::{
        CRASH_PERIOD, DaemonClosedEvent, MAX_RESTARTS, Outgoing, ProxyEffect, ProxyEvent,
        ProxyState, ReconnectFailedEvent, StreamEvent, handle, proxy_initialize_id,
    };
    use crate::discover::{PortError, config_path_for_test};
    use crate::lsp_client::{ConnectError, DaemonExit};
    use crate::lsp_frame::{Frame, frame_bytes};

    fn proxy_state() -> ProxyState {
        ProxyState::new(config_path_for_test(Path::new(env!("CARGO_MANIFEST_DIR"))))
    }

    fn from_editor(message: impl Into<Message>) -> ProxyEvent {
        ProxyEvent::Editor(StreamEvent::Message(Frame {
            bytes: Vec::new(),
            message: message.to(),
        }))
    }

    fn initialized_by_daemon(id: RequestId) -> ProxyEvent {
        initialize_response(id, serde_json::json!({ "capabilities": {} }))
    }

    fn initialize_response(id: RequestId, result: serde_json::Value) -> ProxyEvent {
        ProxyEvent::DaemonMessage(Frame {
            bytes: Vec::new(),
            message: Response::new_ok(id, result).to(),
        })
    }

    fn initialize() -> ProxyEvent {
        from_editor(Request {
            id: RequestId::from(1),
            method: Initialize::METHOD.to_owned(),
            params: serde_json::json!({ "capabilities": {} }),
        })
    }

    fn crash(state: &mut ProxyState, at: Instant) -> Vec<ProxyEffect> {
        let closed = DaemonClosedEvent {
            exit: DaemonExit::Crashed(at),
            error: None,
        };
        handle(state, ProxyEvent::DaemonClosed(closed))
    }

    fn crash_until_the_limit(state: &mut ProxyState, at: Instant) {
        for _ in 0..MAX_RESTARTS {
            assert!(
                crash(state, at)
                    .iter()
                    .any(|effect| matches!(effect, ProxyEffect::Reconnect))
            );
        }
    }

    #[test]
    fn a_late_refresh_response_cannot_answer_a_replacement_daemons_request() {
        let mut state = proxy_state();
        handle(&mut state, initialize());
        handle(&mut state, initialized_by_daemon(RequestId::from(1)));
        let daemon_id = RequestId::from("isograph/refresh/0".to_owned());
        let refresh = |state: &mut ProxyState| {
            let request = Request::new(
                daemon_id.clone(),
                SemanticTokensRefresh::METHOD.to_owned(),
                (),
            );
            let frame = Frame {
                bytes: Vec::new(),
                message: request.to(),
            };
            let effects = handle(state, ProxyEvent::DaemonMessage(frame));
            let [ProxyEffect::WriteEditor(Outgoing::Composed(Message::Request(sent)))] =
                effects.as_slice()
            else {
                panic!("the editor receives the refresh");
            };
            sent.id.clone()
        };
        let first = refresh(&mut state);
        crash(&mut state, Instant::now());
        handle(&mut state, initialized_by_daemon(proxy_initialize_id()));
        let answer = |body: &serde_json::Value| {
            let bytes = frame_bytes(serde_json::to_vec(body).unwrap());
            let frame = Frame::read(&mut bytes.as_slice()).unwrap().unwrap();
            ProxyEvent::Editor(StreamEvent::Message(frame))
        };
        for mut response in [
            serde_json::json!({"result": null}),
            serde_json::json!({"error": { "code": -1, "message": "é", "data": null }}),
            serde_json::json!({"error": { "code": -1, "message": "failed" }}),
            serde_json::json!({"result": { "id": 7 }, "extension": null}),
        ] {
            let current = refresh(&mut state);
            assert_ne!(first, current);
            response["jsonrpc"] = serde_json::json!("2.0");
            response["id"] = serde_json::json!(first);
            assert!(handle(&mut state, answer(response.reference())).is_empty());
            response["id"] = serde_json::json!(current);
            let effects = handle(&mut state, answer(response.reference()));
            let [ProxyEffect::WriteDaemon(Outgoing::Forwarded(bytes))] = effects.as_slice() else {
                panic!("the daemon receives the current response");
            };
            let (header, body) = str::from_utf8(bytes)
                .unwrap()
                .split_once("\r\n\r\n")
                .unwrap();
            assert_eq!(header, format!("Content-Length: {}", body.len()));
            response["id"] = serde_json::json!(daemon_id);
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(body).unwrap(),
                response
            );
        }
    }

    #[test]
    fn the_crash_after_the_last_restart_clears_the_diagnostics_and_ends_the_proxy() {
        let mut state = proxy_state();
        let start = Instant::now();
        handle(&mut state, initialize());
        crash_until_the_limit(&mut state, start);
        let uri = "file:///tmp/proj/src/x.ts";
        let range = lsp_types::Range::default();
        let published = Frame {
            bytes: Vec::new(),
            message: Notification {
                method: PublishDiagnostics::METHOD.to_owned(),
                params: serde_json::json!({
                    "uri": uri,
                    "diagnostics": [{ "range": range, "message": "an error" }]
                }),
            }
            .to(),
        };
        handle(&mut state, ProxyEvent::DaemonMessage(published));

        let effects = crash(&mut state, start + CRASH_PERIOD);
        let [
            ProxyEffect::WriteEditor(Outgoing::Composed(Message::Notification(cleared))),
            ProxyEffect::WriteEditor(Outgoing::Composed(Message::Notification(shown))),
            ProxyEffect::Report(_),
            ProxyEffect::Exit(_),
        ] = effects.as_slice()
        else {
            panic!("the proxy clears one file, shows and reports the crash, and exits");
        };
        assert_eq!(shown.method, ShowMessage::METHOD);
        assert_eq!(cleared.method, PublishDiagnostics::METHOD);
        assert_eq!(
            cleared.params,
            serde_json::json!({ "uri": uri, "diagnostics": [] })
        );
    }

    #[test]
    fn a_crash_before_the_crash_period_does_not_count() {
        let mut state = proxy_state();
        let start = Instant::now();
        crash(&mut state, start);
        crash_until_the_limit(&mut state, start + CRASH_PERIOD + Duration::from_secs(1));
    }

    #[test]
    fn a_daemon_that_dies_before_the_connection_opens_counts_as_a_crash() {
        let mut state = proxy_state();
        let at = Instant::now();
        handle(&mut state, initialize());
        crash(&mut state, at);
        let mut dies_early = || {
            let failed = ReconnectFailedEvent {
                at,
                error: ConnectError::from(PortError::NoPort),
            };
            handle(&mut state, ProxyEvent::ReconnectFailed(failed))
        };
        for _ in 1..MAX_RESTARTS {
            assert!(
                dies_early()
                    .iter()
                    .any(|effect| matches!(effect, ProxyEffect::Reconnect))
            );
        }
        assert!(matches!(
            dies_early().as_slice(),
            [
                ProxyEffect::WriteEditor(_),
                ProxyEffect::Report(_),
                ProxyEffect::Exit(_),
            ]
        ));
    }

    #[test]
    fn a_crash_after_shutdown_answers_it_and_starts_no_daemon() {
        let mut state = proxy_state();
        handle(&mut state, initialize());
        let shutdown = Request {
            id: RequestId::from(2),
            method: Shutdown::METHOD.to_owned(),
            params: serde_json::Value::Null,
        };
        handle(&mut state, from_editor(shutdown));
        let effects = crash(&mut state, Instant::now());
        let [ProxyEffect::WriteEditor(Outgoing::Composed(Message::Response(answer)))] =
            effects.as_slice()
        else {
            panic!("the proxy only answers the request");
        };
        assert_eq!(answer.id, RequestId::from(2));
        assert_eq!(answer.result, serde_json::Value::Null.wrap_some());
    }

    #[test]
    fn the_message_about_the_crashes_waits_for_the_editor_to_send_initialize() {
        let mut state = proxy_state();
        let start = Instant::now();
        crash_until_the_limit(&mut state, start);
        assert!(crash(&mut state, start).is_empty());
        assert!(matches!(
            handle(&mut state, initialize()).as_slice(),
            [
                ProxyEffect::WriteEditor(Outgoing::Composed(Message::Notification(shown))),
                ProxyEffect::Report(_),
                ProxyEffect::Exit(_),
            ] if shown.method == ShowMessage::METHOD
        ));
    }

    #[test]
    fn the_proxy_reports_a_failed_private_initialize_before_replaying_requests() {
        let mut state = proxy_state();
        handle(
            &mut state,
            from_editor(Request::new(
                proxy_initialize_id(),
                Initialize::METHOD.to_owned(),
                serde_json::json!({ "capabilities": {} }),
            )),
        );
        assert!(matches!(
            handle(&mut state, initialized_by_daemon(proxy_initialize_id())).as_slice(),
            [ProxyEffect::WriteEditor(Outgoing::Forwarded(_))]
        ));
        handle(
            &mut state,
            from_editor(Notification::new(
                Initialized::METHOD.to_owned(),
                serde_json::json!({}),
            )),
        );
        crash(&mut state, Instant::now());
        let hover = Request::new(
            RequestId::from(2),
            HoverRequest::METHOD.to_owned(),
            serde_json::json!({}),
        );
        assert!(handle(&mut state, from_editor(hover)).is_empty());

        let error = Response::new_err(
            proxy_initialize_id(),
            ErrorCode::InvalidParams as i32,
            "Invalid parameters".to_owned(),
        );
        let effects = handle(
            &mut state,
            ProxyEvent::DaemonMessage(Frame {
                bytes: Vec::new(),
                message: error.to(),
            }),
        );
        let [
            ProxyEffect::WriteEditor(Outgoing::Composed(Message::Notification(shown))),
            ProxyEffect::Report(report),
            ProxyEffect::Exit(code),
        ] = effects.as_slice()
        else {
            panic!("the proxy shows and reports the initialization error and exits");
        };
        assert_eq!(shown.method, ShowMessage::METHOD);
        assert_eq!(shown.params["message"], "Invalid parameters");
        assert_eq!(report.to_string(), "Invalid parameters");
        assert_eq!(*code, ExitCode::FAILURE);
    }

    #[test]
    fn a_new_daemon_receives_the_last_text_of_each_open_document() {
        let mut state = proxy_state();
        handle(&mut state, initialize());
        let legend = |types: [&str; 2]| {
            serde_json::json!({
                "capabilities": { "semanticTokensProvider": { "legend": { "tokenTypes": types, "tokenModifiers": [] } } }
            })
        };
        handle(
            &mut state,
            initialize_response(RequestId::from(1), legend(["keyword", "type"])),
        );
        let document = |uri: &str, version: i32, text: &str| {
            serde_json::json!({
                "uri": uri, "languageId": "typescript", "version": version, "text": text
            })
        };
        let open = "file:///tmp/proj/src/open.ts";
        let closed = "file:///tmp/proj/src/closed.ts";
        for (method, params) in [
            (Initialized::METHOD, serde_json::json!({})),
            (
                DidOpenTextDocument::METHOD,
                serde_json::json!({ "textDocument": document(open, 1, "a") }),
            ),
            (
                DidChangeTextDocument::METHOD,
                serde_json::json!({
                    "textDocument": { "uri": open, "version": 2 },
                    "contentChanges": [{ "text": "b" }]
                }),
            ),
            (
                DidOpenTextDocument::METHOD,
                serde_json::json!({ "textDocument": document(closed, 1, "c") }),
            ),
            (
                DidCloseTextDocument::METHOD,
                serde_json::json!({ "textDocument": { "uri": closed } }),
            ),
        ] {
            let notification = Notification {
                method: method.to_owned(),
                params,
            };
            handle(&mut state, from_editor(notification));
        }
        let stopped = DaemonClosedEvent {
            exit: DaemonExit::Stopped,
            error: None,
        };
        let reconnect = handle(&mut state, ProxyEvent::DaemonClosed(stopped));
        assert!(matches!(reconnect.as_slice(), [
            ProxyEffect::Reconnect,
            ProxyEffect::WriteDaemon(Outgoing::Composed(Message::Request(request)))
        ] if request.id == proxy_initialize_id()));
        let changed = Notification::new(
            DidChangeTextDocument::METHOD.to_owned(),
            serde_json::json!({
                "textDocument": { "uri": open, "version": 3 },
                "contentChanges": [{ "text": "d" }]
            }),
        )
        .to::<Message>();
        let hover = Request::new(
            RequestId::from(2),
            HoverRequest::METHOD.to_owned(),
            serde_json::json!({
                "textDocument": { "uri": open }, "position": { "line": 0, "character": 0 }
            }),
        )
        .to::<Message>();
        let [changed_bytes, hover_bytes] = [changed, hover].map(|message| {
            let mut bytes = Vec::new();
            message.clone().write(&mut bytes).unwrap();
            let frame = Frame {
                bytes: bytes.clone(),
                message,
            };
            assert!(handle(&mut state, ProxyEvent::Editor(StreamEvent::Message(frame))).is_empty());
            bytes
        });
        let config = config_path_for_test(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("replacement")
                .as_path(),
        );
        assert!(handle(&mut state, ProxyEvent::Connected(config.clone())).is_empty());

        let effects = handle(
            &mut state,
            initialize_response(proxy_initialize_id(), legend(["type", "keyword"])),
        );
        let [
            ProxyEffect::CapabilitiesChanged(warned_config),
            ProxyEffect::WriteDaemon(Outgoing::Composed(Message::Notification(initialized))),
            ProxyEffect::WriteDaemon(Outgoing::Composed(Message::Notification(opened))),
            ProxyEffect::WriteDaemon(Outgoing::Forwarded(change)),
            ProxyEffect::WriteDaemon(Outgoing::Forwarded(request)),
        ] = effects.as_slice()
        else {
            panic!("the proxy initializes, opens the document and forwards the queued messages");
        };
        assert_eq!(warned_config, &config);
        assert_eq!(initialized.method, Initialized::METHOD);
        assert_eq!(opened.method, DidOpenTextDocument::METHOD);
        assert_eq!(change, &changed_bytes);
        assert_eq!(request, &hover_bytes);
        assert_eq!(
            opened.params,
            serde_json::json!({ "textDocument": document(open, 2, "b") })
        );
    }

    #[test]
    fn a_replacement_daemon_with_different_server_info_does_not_warn_the_editor() {
        let mut state = proxy_state();
        handle(&mut state, initialize());
        handle(&mut state, initialized_by_daemon(RequestId::from(1)));
        crash(&mut state, Instant::now());
        let response = initialize_response(
            proxy_initialize_id(),
            serde_json::json!({
                "capabilities": {}, "serverInfo": { "name": "replacement" }
            }),
        );
        assert!(handle(&mut state, response).is_empty());
    }
}
