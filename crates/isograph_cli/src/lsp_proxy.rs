use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use lsp_server::{ErrorCode, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{
    Cancel, DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, Exit, Initialized,
    Notification as _, PublishDiagnostics,
};
use lsp_types::request::{
    Formatting, GotoDefinition, Initialize, PrepareRenameRequest, References, Rename, Request as _,
    Shutdown, WillSaveWaitUntil,
};
use lsp_types::{PublishDiagnosticsParams, TextDocumentItem, Uri};
use prelude::Postfix;
use serde::Deserialize;

use crate::compile::{CompileRequest, IsographErrorsRequest, WatchErrorsRequest};
use crate::discover::{ConfigPath, DiscoverError};
use crate::graph::GraphRequest;
use crate::lsp_client::{ConnectError, DaemonExit, DaemonNotRunning, LspError};
use crate::lsp_frame::{Frame, ReadMessageError};
use crate::lsp_without_daemon::NoDaemon;

#[path = "lsp_proxy_diagnostics.rs"]
mod diagnostics;

#[cfg(test)]
#[path = "lsp_proxy_tests.rs"]
mod tests;

const PROXY_INITIALIZE_ID: &str = "isograph-lsp/initialize";
pub(crate) const MAX_RESTARTS: usize = 4;
pub(crate) const CRASH_PERIOD: Duration = Duration::from_mins(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ConnectionId {
    pub config: ConfigPath,
    pub serial: u64,
}

#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Open(OpenEvent),
    InProcess(StreamEvent),
    DaemonMessage(DaemonMessageEvent),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

#[derive(Debug)]
pub(crate) struct OpenEvent {
    pub item: TextDocumentItem,
    pub frame: Frame,
    pub config: Result<Option<ConfigPath>, DiscoverError>,
}

#[derive(Debug)]
pub(crate) struct DaemonMessageEvent {
    pub id: ConnectionId,
    pub frame: Frame,
}

#[derive(Debug)]
pub(crate) struct DaemonClosedEvent {
    pub id: ConnectionId,
    pub exit: DaemonExit,
    pub error: Option<ReadMessageError>,
}

#[derive(Debug)]
pub(crate) struct ReconnectFailedEvent {
    pub id: ConnectionId,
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
    WriteInProcess(Outgoing),
    Connect(ConnectionId),
    WriteDaemon(WriteDaemonEffect),
    Disconnect(ConfigPath),
    CapabilitiesChanged(ConfigPath),
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) struct WriteDaemonEffect {
    pub config: ConfigPath,
    pub outgoing: Outgoing,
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
}

#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<Uri, OpenDocument>,
    in_process: ServerConnection,
    daemons: BTreeMap<ConfigPath, Daemon>,
    next_connection: u64,
    next_proxy_request: u64,
    shutdown: Option<RequestId>,
}

struct OpenDocument {
    item: TextDocumentItem,
    config: Result<Option<ConfigPath>, ()>,
}

struct Daemon {
    serial: u64,
    connection: Connection,
    recent_crashes: Vec<Instant>,
}

enum Connection {
    Connecting(Vec<Queued>),
    Connected(ServerConnection),
    NotStarted,
}

#[derive(Default)]
struct ServerConnection {
    pending: BTreeMap<RequestId, PendingRequest>,
    diagnosed: BTreeMap<Uri, PublishDiagnosticsParams>,
    requests_to_editor: BTreeMap<RequestId, RequestId>,
}

enum PendingRequest {
    Document(Uri),
    Closed,
    Other,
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

impl ProxyState {
    pub(crate) fn is_connected(&self, config: &ConfigPath) -> bool {
        matches!(
            self.daemons.get(config).map(|daemon| &daemon.connection),
            Some(Connection::Connected(_))
        )
    }

    fn current(&self, id: &ConnectionId) -> bool {
        self.daemons.get(&id.config).is_some_and(|daemon| {
            daemon.serial == id.serial && !matches!(daemon.connection, Connection::NotStarted)
        })
    }

    fn server_mut(&mut self, config: Option<&ConfigPath>) -> Option<&mut ServerConnection> {
        match config {
            None => (&mut self.in_process).wrap_some(),
            Some(config) => match &mut self.daemons.get_mut(config)?.connection {
                Connection::Connected(server) => server.wrap_some(),
                _ => None,
            },
        }
    }
}

fn write_server(config: Option<&ConfigPath>, outgoing: Outgoing) -> ProxyEffect {
    match config {
        Some(config) => ProxyEffect::WriteDaemon(WriteDaemonEffect {
            config: config.clone(),
            outgoing,
        }),
        None => ProxyEffect::WriteInProcess(outgoing),
    }
}

pub(crate) fn handle(state: &mut ProxyState, event: ProxyEvent) -> Vec<ProxyEffect> {
    match event {
        ProxyEvent::Open(open)
            if !matches!(state.handshake, Handshake::Initialized(_))
                || state.shutdown.is_some() =>
        {
            from_editor(state, open.frame)
        }
        ProxyEvent::Open(open) => {
            open_document(state, open.item, open.config, Queued::Editor(open.frame))
        }
        ProxyEvent::Editor(StreamEvent::Message(frame)) => from_editor(state, frame),
        ProxyEvent::Editor(StreamEvent::Ended) => ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec(),
        ProxyEvent::Editor(StreamEvent::Failed(error)) => vec![
            ProxyEffect::Report(ProxyError::Editor(error)),
            ProxyEffect::Exit(ExitCode::FAILURE),
        ],
        ProxyEvent::InProcess(StreamEvent::Message(frame)) => from_server(state, None, frame),
        ProxyEvent::InProcess(StreamEvent::Ended) => {
            ProxyEffect::Exit(ExitCode::FAILURE).wrap_vec()
        }
        ProxyEvent::InProcess(StreamEvent::Failed(error)) => vec![
            ProxyEffect::Report(ProxyError::Daemon(error)),
            ProxyEffect::Exit(ExitCode::FAILURE),
        ],
        ProxyEvent::DaemonMessage(event) => from_daemon(state, event),
        ProxyEvent::DaemonClosed(event) => daemon_closed(state, event),
        ProxyEvent::ReconnectFailed(event) => reconnect_failed(state, event),
    }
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

fn document_uri(message: &Message) -> Option<Uri> {
    let params = match message {
        Message::Request(request) => &request.params,
        Message::Notification(notification) => &notification.params,
        Message::Response(_) => return None,
    };
    Uri::deserialize(params.get("textDocument")?.get("uri")?).ok()
}

fn cancellation(message: &Message) -> Option<RequestId> {
    let Message::Notification(notification) = message else {
        return None;
    };
    if notification.method != Cancel::METHOD {
        return None;
    }
    RequestId::deserialize(notification.params.get("id")?).ok()
}

fn invalidated(id: RequestId) -> ProxyEffect {
    let response = Response::new_err(
        id,
        ErrorCode::ContentModified as i32,
        "the document changed before the server answered".to_owned(),
    );
    ProxyEffect::WriteEditor(Outgoing::Composed(response.to()))
}

fn open_message(item: &TextDocumentItem) -> Message {
    Notification::new(
        DidOpenTextDocument::METHOD.to_owned(),
        serde_json::json!({"textDocument": item}),
    )
    .to()
}

fn open_document(
    state: &mut ProxyState,
    item: TextDocumentItem,
    config: Result<Option<ConfigPath>, DiscoverError>,
    open: Queued,
) -> Vec<ProxyEffect> {
    let uri = item.uri.clone();
    let mut effects = if state.documents.contains_key(&uri) {
        close_document(state, &uri, None)
    } else {
        Vec::new()
    };
    let before = diagnostics::before_document(state, &uri);
    let lookup = config.map_err(|error| {
        let reason = NoDaemon::NotConnected(LspError::Discover(error));
        effects.push(ProxyEffect::WriteEditor(Outgoing::Composed(
            reason.show_message(None),
        )));
    });
    let config = lookup.as_ref().ok().cloned().flatten();
    state.documents.insert(
        uri,
        OpenDocument {
            item,
            config: lookup,
        },
    );
    if let Some(config) = &config
        && !state.daemons.contains_key(config)
        && state.shutdown.is_none()
    {
        effects.extend(start_connection(state, config, Vec::new()));
    }
    effects.extend(route(state, config.as_ref(), open));
    effects.extend(diagnostics::after_transition(state, before));
    effects
}

fn start_connection(
    state: &mut ProxyState,
    config: &ConfigPath,
    queue: Vec<Queued>,
) -> Vec<ProxyEffect> {
    let Handshake::Initialized(server) = &state.handshake else {
        return Vec::new();
    };
    let initialize = Request::new(
        proxy_initialize_id(),
        Initialize::METHOD.to_owned(),
        &server.initialize.0,
    );
    let serial = state.next_connection;
    state.next_connection += 1;
    let daemon = state
        .daemons
        .entry(config.clone())
        .or_insert_with(|| Daemon {
            serial,
            connection: Connection::NotStarted,
            recent_crashes: Vec::new(),
        });
    daemon.serial = serial;
    daemon.connection = Connection::Connecting(queue);
    vec![
        ProxyEffect::Connect(ConnectionId {
            config: config.clone(),
            serial,
        }),
        write_server(config.wrap_some(), Outgoing::Composed(initialize.to())),
    ]
}

fn document_config<'a>(state: &'a ProxyState, uri: &Uri) -> Option<&'a ConfigPath> {
    let config = state.documents.get(uri)?.config.as_ref().ok()?.as_ref()?;
    match state.daemons.get(config)?.connection {
        Connection::Connecting(_) | Connection::Connected(_) => config.wrap_some(),
        Connection::NotStarted => None,
    }
}

fn close_document(state: &mut ProxyState, uri: &Uri, frame: Option<Frame>) -> Vec<ProxyEffect> {
    let before = diagnostics::before_document(state, uri);
    let config = document_config(state, uri).cloned();
    state.documents.remove(uri);
    diagnostics::forget_buffer(state, uri);
    let mut effects = if let Some(config) = &config
        && let Some(Daemon {
            connection: Connection::Connecting(queue),
            ..
        }) = state.daemons.get_mut(config)
    {
        let ids = queue
            .iter()
            .filter(|entry| document_uri(entry.message()).as_ref() == uri.wrap_some())
            .filter_map(|entry| match entry.message() {
                Message::Request(request) => request.id.clone().wrap_some(),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        queue.retain(|entry| {
            document_uri(entry.message()).as_ref() != uri.wrap_some()
                && !cancellation(entry.message()).is_some_and(|id| ids.contains(&id))
        });
        ids.into_iter().map(invalidated).collect::<Vec<_>>()
    } else {
        if let Some(server) = state.server_mut(config.as_ref()) {
            for pending in server.pending.values_mut() {
                if matches!(pending, PendingRequest::Document(document) if document == uri) {
                    *pending = PendingRequest::Closed;
                }
            }
        }
        let close = frame.map_or_else(
            || {
                Outgoing::Composed(
                    Notification::new(
                        DidCloseTextDocument::METHOD.to_owned(),
                        serde_json::json!({"textDocument":{"uri":uri}}),
                    )
                    .to(),
                )
            },
            |frame| Outgoing::Forwarded(frame.bytes),
        );
        write_server(config.as_ref(), close).wrap_vec()
    };
    effects.extend(diagnostics::after_transition(state, before));
    effects
}

fn from_editor(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect> {
    if let Message::Notification(notification) = &frame.message
        && notification.method == Exit::METHOD
    {
        return vec![
            ProxyEffect::WriteInProcess(Outgoing::Forwarded(frame.bytes)),
            ProxyEffect::Exit(ExitCode::SUCCESS),
        ];
    }
    if !matches!(state.handshake, Handshake::Initialized(_)) {
        match &frame.message {
            Message::Request(request)
                if request.method == Initialize::METHOD
                    && matches!(state.handshake, Handshake::NotStarted) =>
            {
                state.handshake = Handshake::Requested(InitializeRequest {
                    id: request.id.clone(),
                    initialize: EditorInitialize(request.params.clone()),
                });
            }
            Message::Notification(notification) if notification.method == Initialized::METHOD => {
                state.handshake = match mem::take(&mut state.handshake) {
                    Handshake::Answered(server) => Handshake::Initialized(server),
                    handshake => handshake,
                };
            }
            _ => {}
        }
        return send(&mut state.in_process, None, Queued::Editor(frame)).wrap_vec();
    }
    match &frame.message {
        Message::Notification(_) if state.shutdown.is_some() => {
            return ProxyEffect::WriteInProcess(Outgoing::Forwarded(frame.bytes)).wrap_vec();
        }
        Message::Request(request) if state.shutdown.is_some() => {
            state
                .in_process
                .pending
                .insert(request.id.clone(), PendingRequest::Other);
            return ProxyEffect::WriteInProcess(Outgoing::Forwarded(frame.bytes)).wrap_vec();
        }
        Message::Request(request)
            if matches!(
                request.method.as_str(),
                CompileRequest::METHOD
                    | IsographErrorsRequest::METHOD
                    | GraphRequest::METHOD
                    | WatchErrorsRequest::METHOD
            ) =>
        {
            let error = Response::new_err(
                request.id.clone(),
                ErrorCode::MethodNotFound as i32,
                format!("No handler registered for method '{}'", request.method),
            );
            return ProxyEffect::WriteEditor(Outgoing::Composed(error.to())).wrap_vec();
        }
        Message::Request(request) if request.method == Shutdown::METHOD => {
            state.shutdown = request.id.clone().wrap_some();
            return send(&mut state.in_process, None, Queued::Editor(frame)).wrap_vec();
        }
        Message::Request(request) if request.method == Initialize::METHOD => {
            return send(&mut state.in_process, None, Queued::Editor(frame)).wrap_vec();
        }
        Message::Response(response) => {
            let config =
                state
                    .daemons
                    .iter()
                    .find_map(|(config, daemon)| match &daemon.connection {
                        Connection::Connected(server)
                            if server.requests_to_editor.contains_key(&response.id) =>
                        {
                            config.clone().wrap_some()
                        }
                        _ => None,
                    });
            let Some(id) = state
                .server_mut(config.as_ref())
                .and_then(|server| server.requests_to_editor.remove(&response.id))
            else {
                return Vec::new();
            };
            return match frame.with_id(id) {
                Ok(bytes) => write_server(config.as_ref(), Outgoing::Forwarded(bytes)).wrap_vec(),
                Err(error) => handle(state, ProxyEvent::Editor(StreamEvent::Failed(error))),
            };
        }
        Message::Notification(notification)
            if notification.method == DidCloseTextDocument::METHOD =>
        {
            if let Some(uri) = document_uri(&frame.message) {
                return close_document(state, &uri, frame.wrap_some());
            }
        }
        Message::Notification(notification)
            if notification.method == DidChangeTextDocument::METHOD =>
        {
            if let Ok(change) =
                lsp_types::DidChangeTextDocumentParams::deserialize(&notification.params)
                && let Some(document) = state.documents.get_mut(&change.text_document.uri)
                && let Some(text) = change.content_changes.into_iter().next_back()
            {
                document.item.version = change.text_document.version;
                document.item.text = text.text;
            }
        }
        _ => {}
    }
    let config = match cancellation(&frame.message) {
        Some(id) => state.daemons.iter().find_map(|(config, daemon)| {
            let pending = match &daemon.connection {
                Connection::Connecting(queue) => queue.iter().any(|entry| matches!(entry.message(), Message::Request(request) if request.id == id)),
                Connection::Connected(server) => server.pending.contains_key(&id),
                Connection::NotStarted => false,
            };
            pending.to_option().map(|()| config.clone())
        }),
        None => document_uri(&frame.message).and_then(|uri| document_config(state, &uri).cloned()),
    };
    route(state, config.as_ref(), Queued::Editor(frame))
}

fn route(state: &mut ProxyState, config: Option<&ConfigPath>, entry: Queued) -> Vec<ProxyEffect> {
    if let Some(config) = config
        && let Some(daemon) = state.daemons.get_mut(config)
    {
        match &mut daemon.connection {
            Connection::Connecting(queue) => {
                queue.push(entry);
                return Vec::new();
            }
            Connection::Connected(server) => {
                return send(server, config.wrap_some(), entry).wrap_vec();
            }
            Connection::NotStarted => {}
        }
    }
    if let Message::Request(request) = entry.message()
        && matches!(
            request.method.as_str(),
            Formatting::METHOD
                | WillSaveWaitUntil::METHOD
                | GotoDefinition::METHOD
                | References::METHOD
                | PrepareRenameRequest::METHOD
                | Rename::METHOD
        )
    {
        return ProxyEffect::WriteEditor(Outgoing::Composed(
            Response::new_ok(request.id.clone(), ()).to(),
        ))
        .wrap_vec();
    }
    send(&mut state.in_process, None, entry).wrap_vec()
}

fn send(server: &mut ServerConnection, config: Option<&ConfigPath>, entry: Queued) -> ProxyEffect {
    if let Message::Request(request) = entry.message() {
        let pending =
            document_uri(entry.message()).map_or(PendingRequest::Other, PendingRequest::Document);
        server.pending.insert(request.id.clone(), pending);
    }
    write_server(config, entry.outgoing())
}

fn from_daemon(state: &mut ProxyState, event: DaemonMessageEvent) -> Vec<ProxyEffect> {
    if !state.current(&event.id) {
        return Vec::new();
    }
    let config = &event.id.config;
    if !state.is_connected(config) {
        let Message::Response(response) = &event.frame.message else {
            return Vec::new();
        };
        if response.id != proxy_initialize_id() {
            return Vec::new();
        }
        if let Some(error) = &response.error {
            return give_up(state, config, NoDaemon::Initialize(error.message.clone()));
        }
        let before = diagnostics::before_connection(state);
        let Some(daemon) = state.daemons.get_mut(config) else {
            return Vec::new();
        };
        let Connection::Connecting(queue) = mem::replace(
            &mut daemon.connection,
            Connection::Connected(ServerConnection::default()),
        ) else {
            return Vec::new();
        };
        let mut effects = match &state.handshake {
            Handshake::Initialized(initialized)
                if &initialized.capabilities != capabilities(response) =>
            {
                ProxyEffect::CapabilitiesChanged(config.clone()).wrap_vec()
            }
            _ => Vec::new(),
        };
        let initialized = Notification::new(Initialized::METHOD.to_owned(), serde_json::json!({}));
        effects.push(write_server(
            config.wrap_some(),
            Outgoing::Composed(initialized.to()),
        ));
        effects.extend(
            queue
                .into_iter()
                .flat_map(|entry| route(state, config.wrap_some(), entry)),
        );
        effects.extend(diagnostics::after_transition(state, before));
        return effects;
    }
    from_server(state, config.wrap_some(), event.frame)
}

fn from_server(
    state: &mut ProxyState,
    config: Option<&ConfigPath>,
    frame: Frame,
) -> Vec<ProxyEffect> {
    match frame.message {
        Message::Request(mut request) => {
            let id = next_proxy_request(state);
            let Some(server) = state.server_mut(config) else {
                return Vec::new();
            };
            server.requests_to_editor.insert(id.clone(), request.id);
            request.id = id;
            ProxyEffect::WriteEditor(Outgoing::Composed(request.to())).wrap_vec()
        }
        Message::Response(response) => {
            if config.is_none() {
                state.handshake = match mem::take(&mut state.handshake) {
                    Handshake::Requested(request) if request.id == response.id => {
                        if response.error.is_some() {
                            Handshake::NotStarted
                        } else {
                            Handshake::Answered(InitializedServer {
                                initialize: request.initialize,
                                capabilities: capabilities(&response).clone(),
                            })
                        }
                    }
                    handshake => handshake,
                };
            }
            match state
                .server_mut(config)
                .and_then(|server| server.pending.remove(&response.id))
            {
                Some(PendingRequest::Closed) => invalidated(response.id).wrap_vec(),
                Some(PendingRequest::Other | PendingRequest::Document(_)) => {
                    ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
                }
                None => Vec::new(),
            }
        }
        Message::Notification(notification)
            if notification.method == PublishDiagnostics::METHOD =>
        {
            match PublishDiagnosticsParams::deserialize(&notification.params) {
                Ok(params) => diagnostics::publish(state, config, params),
                Err(_) => Vec::new(),
            }
        }
        Message::Notification(_) => {
            ProxyEffect::WriteEditor(Outgoing::Forwarded(frame.bytes)).wrap_vec()
        }
    }
}

enum NextStep {
    Reconnect,
    GiveUp,
}

fn next_step(daemon: &mut Daemon, at: Instant) -> NextStep {
    daemon
        .recent_crashes
        .retain(|crash| at.duration_since(*crash) <= CRASH_PERIOD);
    daemon.recent_crashes.push(at);
    if daemon.recent_crashes.len() > MAX_RESTARTS {
        NextStep::GiveUp
    } else {
        NextStep::Reconnect
    }
}

fn daemon_closed(state: &mut ProxyState, event: DaemonClosedEvent) -> Vec<ProxyEffect> {
    if !state.current(&event.id) {
        return Vec::new();
    }
    let config = &event.id.config;
    let mut effects = event
        .error
        .into_iter()
        .map(|error| ProxyEffect::Report(ProxyError::Daemon(error)))
        .collect::<Vec<_>>();
    if state.shutdown.is_some()
        || !state.documents.values().any(|document| {
            document.config.as_ref().ok().and_then(Option::as_ref) == config.wrap_some()
        })
    {
        effects.extend(disconnect(state, config));
        return effects;
    }
    let retry = match event.exit {
        DaemonExit::Stopped => NextStep::Reconnect,
        DaemonExit::Crashed(at) => {
            let Some(daemon) = state.daemons.get_mut(config) else {
                return effects;
            };
            let retry = next_step(daemon, at);
            if matches!(retry, NextStep::Reconnect) {
                effects.push(ProxyEffect::Report(ProxyError::DaemonCrashed));
            }
            retry
        }
    };
    effects.extend(match retry {
        NextStep::Reconnect => reconnect(state, config),
        NextStep::GiveUp => give_up(state, config, NoDaemon::CrashedRepeatedly),
    });
    effects
}

fn reconnect_failed(state: &mut ProxyState, event: ReconnectFailedEvent) -> Vec<ProxyEffect> {
    if !state.current(&event.id) {
        return Vec::new();
    }
    let config = &event.id.config;
    if state.shutdown.is_some()
        || !state.documents.values().any(|document| {
            document.config.as_ref().ok().and_then(Option::as_ref) == config.wrap_some()
        })
    {
        return disconnect(state, config);
    }
    match event.error {
        ConnectError::NotConnected(error) => give_up(state, config, NoDaemon::NotConnected(error)),
        ConnectError::NotRunning(error) => {
            let Some(daemon) = state.daemons.get_mut(config) else {
                return Vec::new();
            };
            match next_step(daemon, event.at) {
                NextStep::Reconnect => {
                    let mut effects =
                        ProxyEffect::Report(ProxyError::ReconnectFailed(error)).wrap_vec();
                    effects.extend(reconnect(state, config));
                    effects
                }
                NextStep::GiveUp => give_up(
                    state,
                    config,
                    match error {
                        DaemonNotRunning::Start(_) => NoDaemon::NotRunning(error),
                        DaemonNotRunning::Connect(_) => NoDaemon::CrashedRepeatedly,
                    },
                ),
            }
        }
    }
}

fn discard_connection(
    state: &mut ProxyState,
    config: &ConfigPath,
    effects: &mut Vec<ProxyEffect>,
) -> Vec<Queued> {
    let Some(daemon) = state.daemons.get_mut(config) else {
        return Vec::new();
    };
    let queue = match mem::replace(&mut daemon.connection, Connection::NotStarted) {
        Connection::Connected(server) => {
            effects.extend(server.pending.into_keys().map(invalidated));
            state
                .documents
                .values()
                .filter(|document| {
                    document.config.as_ref().ok().and_then(Option::as_ref) == config.wrap_some()
                })
                .map(|document| Queued::Composed(open_message(&document.item)))
                .collect::<Vec<_>>()
        }
        Connection::Connecting(queue) => queue,
        Connection::NotStarted => Vec::new(),
    };
    effects.push(ProxyEffect::Disconnect(config.clone()));
    queue
}

fn disconnect(state: &mut ProxyState, config: &ConfigPath) -> Vec<ProxyEffect> {
    let before = diagnostics::before_connection(state);
    let mut effects = Vec::new();
    let queue = discard_connection(state, config, &mut effects);
    effects.extend(queue.into_iter().filter_map(|entry| match entry.message() {
        Message::Request(request) => invalidated(request.id.clone()).wrap_some(),
        _ => None,
    }));
    state.daemons.remove(config);
    effects.extend(diagnostics::after_transition(state, before));
    effects
}

fn reconnect(state: &mut ProxyState, config: &ConfigPath) -> Vec<ProxyEffect> {
    let before = diagnostics::before_connection(state);
    let mut effects = Vec::new();
    let queue = discard_connection(state, config, &mut effects);
    effects.extend(start_connection(state, config, queue));
    effects.extend(diagnostics::after_transition(state, before));
    effects
}

fn give_up(state: &mut ProxyState, config: &ConfigPath, reason: NoDaemon) -> Vec<ProxyEffect> {
    let before = diagnostics::before_connection(state);
    let mut effects = Vec::new();
    let queue = discard_connection(state, config, &mut effects);
    effects.push(ProxyEffect::WriteEditor(Outgoing::Composed(
        reason.show_message(config.wrap_some()),
    )));
    effects.extend(
        queue
            .into_iter()
            .flat_map(|entry| route(state, None, entry)),
    );
    effects.extend(diagnostics::after_transition(state, before));
    effects
}

enum Queued {
    Editor(Frame),
    Composed(Message),
}

impl Queued {
    fn message(&self) -> &Message {
        match self {
            Self::Editor(frame) => &frame.message,
            Self::Composed(message) => message,
        }
    }

    fn outgoing(self) -> Outgoing {
        match self {
            Self::Editor(frame) => Outgoing::Forwarded(frame.bytes),
            Self::Composed(message) => Outgoing::Composed(message),
        }
    }
}
