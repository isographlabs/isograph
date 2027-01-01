use std::path::Path;
use std::time::Instant;

use lsp_server::ErrorCode;
use lsp_types::TextDocumentItem;
use prelude::Postfix;
use serde_json::{Value, json};

use super::{
    CRASH_PERIOD, ConnectionId, DaemonClosedEvent, DaemonMessageEvent, MAX_RESTARTS, OpenEvent,
    Outgoing, ProxyEffect, ProxyEvent, ProxyState, ReconnectFailedEvent, StreamEvent, handle,
    proxy_initialize_id,
};
use crate::discover::{ConfigPath, PortError, config_path_for_test};
use crate::lsp_client::DaemonExit;
use crate::lsp_frame::{Frame, frame_bytes};

#[path = "lsp_proxy_diagnostics_tests.rs"]
mod diagnostics;

fn frame(mut body: Value) -> Frame {
    body["jsonrpc"] = json!("2.0");
    let bytes = frame_bytes(serde_json::to_vec(&body).unwrap());
    Frame::read(&mut bytes.as_slice()).unwrap().unwrap()
}

fn json_body(outgoing: &Outgoing) -> Value {
    let bytes = match outgoing {
        Outgoing::Forwarded(bytes) => bytes.clone(),
        Outgoing::Composed(message) => {
            let mut bytes = Vec::new();
            message.clone().write(&mut bytes).unwrap();
            bytes
        }
    };
    let (header, body) = str::from_utf8(&bytes)
        .unwrap()
        .split_once("\r\n\r\n")
        .unwrap();
    assert_eq!(header, format!("Content-Length: {}", body.len()));
    serde_json::from_str(body).unwrap()
}

fn editor(state: &mut ProxyState, body: Value) -> Vec<ProxyEffect> {
    handle(state, ProxyEvent::Editor(StreamEvent::Message(frame(body))))
}

fn assert_forwarded_to_in_process(state: &mut ProxyState, body: Value) {
    let message = frame(body);
    let bytes = message.bytes.clone();
    let effects = handle(state, ProxyEvent::Editor(StreamEvent::Message(message)));
    assert!(matches!(&effects[..],
        [ProxyEffect::WriteInProcess(Outgoing::Forwarded(sent))] if sent == &bytes));
}

fn daemon(state: &mut ProxyState, id: &ConnectionId, body: Value) -> Vec<ProxyEffect> {
    handle(
        state,
        ProxyEvent::DaemonMessage(DaemonMessageEvent {
            id: id.clone(),
            frame: frame(body),
        }),
    )
}

fn initialized() -> ProxyState {
    let mut state = ProxyState::default();
    editor(
        &mut state,
        json!({"id": 1, "method": "initialize", "params": {"capabilities": {}}}),
    );
    handle(
        &mut state,
        ProxyEvent::InProcess(StreamEvent::Message(frame(
            json!({"id": 1, "result": {"capabilities": {}}}),
        ))),
    );
    editor(&mut state, json!({"method": "initialized", "params": {}}));
    state
}

fn config(project: &str) -> ConfigPath {
    config_path_for_test(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(project)
            .as_path(),
    )
}

fn open(
    state: &mut ProxyState,
    config: impl Into<Option<ConfigPath>>,
    uri: &str,
) -> Vec<ProxyEffect> {
    let item = TextDocumentItem::new(
        uri.parse().unwrap(),
        "typescript".to_owned(),
        1,
        "a".to_owned(),
    );
    handle(
        state,
        ProxyEvent::Open(OpenEvent {
            frame: frame(json!({
                "method":"textDocument/didOpen", "params":{"textDocument":item}, "extension":true
            })),
            item,
            config: config.to::<Option<ConfigPath>>().wrap_ok(),
        }),
    )
}

impl ProxyState {
    pub(crate) fn with_connected_daemon(config: &ConfigPath) -> Self {
        let mut state = initialized();
        let id = connection(&open(&mut state, config.clone(), "file:///app/Card.ts"));
        ready(&mut state, &id);
        state
    }
}

fn connection(effects: &[ProxyEffect]) -> ConnectionId {
    effects
        .iter()
        .find_map(|effect| match effect {
            ProxyEffect::Connect(id) => id.clone().wrap_some(),
            _ => None,
        })
        .expect("the proxy connects to the daemon")
}

fn ready(state: &mut ProxyState, id: &ConnectionId) -> Vec<ProxyEffect> {
    daemon(
        state,
        id,
        json!({
            "id": proxy_initialize_id(), "result": {"capabilities": {}, "serverInfo": {"name":"project"}}
        }),
    )
}

fn closed(state: &mut ProxyState, id: &ConnectionId, exit: DaemonExit) -> Vec<ProxyEffect> {
    handle(
        state,
        ProxyEvent::DaemonClosed(DaemonClosedEvent {
            id: id.clone(),
            exit,
            error: None,
        }),
    )
}

fn messages_to_daemon(effects: &[ProxyEffect], config: &ConfigPath) -> Vec<Value> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            ProxyEffect::WriteDaemon(write) => {
                assert_eq!(&write.config, config);
                json_body(&write.outgoing).wrap_some()
            }
            _ => None,
        })
        .collect()
}

fn messages_to_editor(effects: &[ProxyEffect]) -> Vec<Value> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            ProxyEffect::WriteEditor(outgoing) => json_body(outgoing).wrap_some(),
            _ => None,
        })
        .collect()
}

fn hover(uri: &str, id: i32) -> Value {
    json!({"id": id, "method": "textDocument/hover", "params": {
        "textDocument": {"uri": uri}, "position": {"line": 0, "character": 0}
    }})
}

fn edit(uri: &str) -> Value {
    json!({"method": "textDocument/didChange", "params": {
        "textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text":"b"}]
    }})
}

fn close(uri: &str) -> Value {
    json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}})
}

#[test]
fn a_connecting_project_queues_its_own_messages_and_reopens_the_latest_text() {
    let mut state = initialized();
    let app_uri = "file:///app/src/Card.ts";
    let admin_uri = "file:///admin/src/Card.ts";
    let app = connection(&open(&mut state, config("app"), app_uri));
    let admin = connection(&open(&mut state, config("admin"), admin_uri));
    ready(&mut state, &admin);
    assert!(editor(&mut state, edit(app_uri)).is_empty());
    let request_bytes = frame_bytes(
        br#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///app/src/Card.ts"},"position":{"line":0,"character":0}},"extension":18446744073709551617}"#.to_vec()
    );
    let request = Frame::read(&mut request_bytes.as_slice()).unwrap().unwrap();
    assert!(
        handle(
            &mut state,
            ProxyEvent::Editor(StreamEvent::Message(request))
        )
        .is_empty()
    );
    let effects = editor(&mut state, hover(admin_uri, 3));
    assert_eq!(messages_to_daemon(&effects, &admin.config)[0]["id"], 3);

    let effects = ready(&mut state, &app);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, ProxyEffect::CapabilitiesChanged(_)))
    );
    let [initialized, opened, changed, request] = &messages_to_daemon(&effects, &app.config)[..]
    else {
        panic!("the daemon receives initialization, the original open, the edit and the hover");
    };
    assert_eq!(initialized["method"], "initialized");
    assert_eq!(opened["params"]["textDocument"]["text"], "a");
    assert_eq!(opened["extension"], true);
    assert_eq!(changed["params"], edit(app_uri)["params"]);
    assert_eq!(request["id"], 2);
    assert!(
        matches!(effects.last(), Some(ProxyEffect::WriteDaemon(write))
        if matches!(&write.outgoing, Outgoing::Forwarded(bytes) if bytes == &request_bytes))
    );

    let effects = closed(&mut state, &app, DaemonExit::Stopped);
    let [cancelled] = &messages_to_editor(&effects)[..] else {
        panic!("only the app request fails");
    };
    assert_eq!(cancelled["id"], 2);
    assert_eq!(
        cancelled["error"]["code"],
        ErrorCode::ContentModified as i32
    );
    let replacement = connection(&effects);
    let effects = daemon(
        &mut state,
        &replacement,
        json!({
            "id":proxy_initialize_id(), "result":{"capabilities":{"hoverProvider":true}}
        }),
    );
    assert!(effects.iter().any(
        |effect| matches!(effect, ProxyEffect::CapabilitiesChanged(config) if config == &app.config)
    ));
    let [_, opened] = &messages_to_daemon(&effects, &app.config)[..] else {
        panic!("the replacement daemon receives the current open document once");
    };
    assert_eq!(opened["params"]["textDocument"]["version"], 2);
    assert_eq!(opened["params"]["textDocument"]["text"], "b");
    let effects = daemon(&mut state, &admin, json!({"id":3,"result":"admin"}));
    assert_eq!(messages_to_editor(&effects)[0]["result"], "admin");
}

#[test]
fn closing_a_queued_document_removes_its_requests_and_their_cancellations() {
    let mut state = initialized();
    let uri = "file:///app/Card.ts";
    let app = connection(&open(&mut state, config("app"), "file:///app/Page.ts"));
    open(&mut state, app.config.clone(), uri);
    editor(&mut state, hover(uri, 2));
    editor(
        &mut state,
        json!({"method":"$/cancelRequest","params":{"id":2}}),
    );
    let effects = editor(&mut state, close(uri));
    let [cancelled] = &messages_to_editor(&effects)[..] else {
        panic!("the proxy answers the queued hover");
    };
    assert_eq!(cancelled["id"], 2);
    assert_eq!(
        cancelled["error"]["code"],
        ErrorCode::ContentModified as i32
    );
    let effects = ready(&mut state, &app);
    let [_, opened] = &messages_to_daemon(&effects, &app.config)[..] else {
        panic!("the daemon receives only the remaining open document");
    };
    assert_eq!(
        opened["params"]["textDocument"]["uri"],
        "file:///app/Page.ts"
    );
}

#[test]
fn a_reopened_file_cannot_receive_a_hover_response_from_before_it_closed() {
    let mut state = initialized();
    let uri = "file:///app/Card.ts";
    let app = connection(&open(&mut state, config("app"), uri));
    ready(&mut state, &app);
    editor(&mut state, hover(uri, 2));
    let cancel = editor(
        &mut state,
        json!({"method":"$/cancelRequest","params":{"id":2}}),
    );
    let [sent] = &messages_to_daemon(&cancel, &app.config)[..] else {
        panic!("the outstanding request determines the destination of its cancellation");
    };
    assert_eq!(sent["params"]["id"], 2);
    editor(&mut state, close(uri));
    open(&mut state, app.config.clone(), uri);
    let effects = daemon(&mut state, &app, json!({"id":2,"result":"old hover"}));
    let [answer] = &messages_to_editor(&effects)[..] else {
        panic!("the editor receives an answer to the old hover");
    };
    assert_eq!(answer["id"], 2);
    assert_eq!(answer["error"]["code"], ErrorCode::ContentModified as i32);
}

#[test]
fn a_late_refresh_response_cannot_answer_a_replacement_daemons_request() {
    let mut state = initialized();
    let app = connection(&open(&mut state, config("app"), "file:///app/Card.ts"));
    ready(&mut state, &app);
    let daemon_id = "isograph/refresh/0";
    let refresh = |state: &mut ProxyState, id: &ConnectionId| {
        let effects = daemon(
            state,
            id,
            json!({"id":daemon_id,"method":"workspace/semanticTokens/refresh"}),
        );
        let [request] = &messages_to_editor(&effects)[..] else {
            panic!("the editor receives the refresh");
        };
        request["id"].clone()
    };
    let first = refresh(&mut state, &app);
    let replacement = connection(&closed(&mut state, &app, DaemonExit::Stopped));
    ready(&mut state, &replacement);
    for mut response in [
        json!({"result": null}),
        json!({"error": { "code": -1, "message": "é", "data": null }}),
        json!({"error": { "code": -1, "message": "failed" }}),
        json!({"result": { "id": 7 }, "extension": null}),
    ] {
        let current = refresh(&mut state, &replacement);
        assert_ne!(first, current);
        response["jsonrpc"] = json!("2.0");
        response["id"] = first.clone();
        assert!(editor(&mut state, response.clone()).is_empty());
        response["id"] = current;
        let effects = editor(&mut state, response.clone());
        let [ProxyEffect::WriteDaemon(write)] = &effects[..] else {
            panic!("the replacement daemon receives the current response");
        };
        assert_eq!(write.config, app.config);
        response["id"] = json!(daemon_id);
        assert_eq!(json_body(&write.outgoing), response);
    }
}

#[test]
fn a_failed_initialize_delivers_queued_messages_to_the_in_process_server() {
    let mut state = initialized();
    let uri = "file:///app/Card.ts";
    let app = connection(&open(&mut state, config("app"), uri));
    editor(&mut state, hover(uri, 2));
    let definition = json!({"id":3,"method":"textDocument/definition","params":{
        "textDocument":{"uri":uri},"position":{"line":0,"character":0}
    }});
    editor(&mut state, definition);
    let effects = daemon(
        &mut state,
        &app,
        json!({
            "id":proxy_initialize_id(),"error":{"code":-32602,"message":"Invalid parameters"}
        }),
    );
    assert!(
        effects.iter().any(
            |effect| matches!(effect, ProxyEffect::Disconnect(config) if config == &app.config)
        )
    );
    assert!(messages_to_daemon(&effects, &app.config).is_empty());
    let messages = messages_to_editor(&effects);
    let shown = messages
        .iter()
        .find(|message| message["method"] == "window/showMessage")
        .unwrap();
    let text = shown["params"]["message"].as_str().unwrap();
    assert!(text.contains("Invalid parameters"), "{text}");
    assert!(
        text.contains(app.config.path().as_path().to_str().unwrap()),
        "{text}"
    );
    assert!(messages.iter().any(|message| message["id"] == 3
        && message.get("result") == Value::Null.reference().wrap_some()));
    let sent = effects
        .iter()
        .filter_map(|effect| match effect {
            ProxyEffect::WriteInProcess(outgoing) => json_body(outgoing).wrap_some(),
            _ => None,
        })
        .collect::<Vec<_>>();
    let [opened, hover] = &sent[..] else {
        panic!("the in-process server receives the open and the hover");
    };
    assert_eq!(opened["params"]["textDocument"]["uri"], uri);
    assert_eq!(hover["id"], 2);
    assert!(closed(&mut state, &app, DaemonExit::Stopped).is_empty());
    let next = open(&mut state, app.config.clone(), "file:///app/Next.ts");
    assert!(matches!(&next[..], [ProxyEffect::WriteInProcess(_)]));
}

#[test]
fn retrying_an_uninitialized_daemon_keeps_its_queue_and_ignores_a_late_close() {
    let mut state = initialized();
    let uri = "file:///app/Card.ts";
    let original = connection(&open(&mut state, config("app"), uri));
    editor(&mut state, edit(uri));
    let failed = ProxyEvent::ReconnectFailed(ReconnectFailedEvent {
        id: original.clone(),
        at: Instant::now(),
        error: PortError::NoPort.to(),
    });
    let next = connection(&handle(&mut state, failed));
    assert!(closed(&mut state, &original, DaemonExit::Stopped).is_empty());
    let effects = ready(&mut state, &next);
    let [_, opened, changed] = &messages_to_daemon(&effects, &next.config)[..] else {
        panic!("the replacement daemon opens the document and applies the edit once");
    };
    assert_eq!(opened["params"]["textDocument"]["version"], 1);
    assert_eq!(changed["params"]["textDocument"]["version"], 2);
}

#[test]
fn the_restart_limit_applies_to_recent_crashes_of_one_project() {
    let mut state = initialized();
    let mut app = connection(&open(&mut state, config("app"), "file:///app/Card.ts"));
    let admin = connection(&open(&mut state, config("admin"), "file:///admin/Card.ts"));
    let first = Instant::now();
    for _ in 0..MAX_RESTARTS {
        app = connection(&closed(&mut state, &app, DaemonExit::Crashed(first)));
    }
    let later = first + CRASH_PERIOD + std::time::Duration::from_secs(1);
    for _ in 0..MAX_RESTARTS {
        app = connection(&closed(&mut state, &app, DaemonExit::Crashed(later)));
    }
    let stopped = closed(&mut state, &app, DaemonExit::Crashed(later));
    assert!(
        !stopped
            .iter()
            .any(|effect| matches!(effect, ProxyEffect::Connect(_)))
    );
    assert!(
        messages_to_editor(&stopped)
            .iter()
            .any(|message| message["method"] == "window/showMessage")
    );
    let other = connection(&closed(&mut state, &admin, DaemonExit::Crashed(later)));
    assert_eq!(other.config, admin.config);
}

#[test]
fn a_crash_after_shutdown_starts_no_daemon_and_shutdown_still_gets_its_response() {
    let mut state = initialized();
    let app = connection(&open(&mut state, config("app"), "file:///app/Card.ts"));
    ready(&mut state, &app);
    let effects = editor(&mut state, json!({"id":2,"method":"shutdown"}));
    assert!(matches!(&effects[..], [ProxyEffect::WriteInProcess(_)]));
    assert_forwarded_to_in_process(&mut state, hover("file:///app/Card.ts", 3));
    assert_forwarded_to_in_process(&mut state, json!({"id":4,"method":"isograph/compile"}));
    let effects = closed(&mut state, &app, DaemonExit::Crashed(Instant::now()));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, ProxyEffect::Connect(_)))
    );
    let response = json!({"id":2,"result":null,"jsonrpc":"2.0"});
    let effects = handle(
        &mut state,
        ProxyEvent::InProcess(StreamEvent::Message(frame(response.clone()))),
    );
    assert_eq!(messages_to_editor(&effects), [response]);
}

#[test]
fn project_commands_on_stdio_return_method_not_found_after_initialization() {
    assert_forwarded_to_in_process(
        &mut ProxyState::default(),
        json!({"id":2,"method":"isograph/compile"}),
    );
    let mut state = initialized();
    for method in [
        "isograph/compile",
        "isograph/errors",
        "isograph/graph",
        "isograph/watchErrors",
    ] {
        let effects = editor(&mut state, json!({"method":method,"id":2}));
        let [ProxyEffect::WriteEditor(outgoing)] = &effects[..] else {
            panic!("{method} gets its response from the proxy");
        };
        let response = json_body(outgoing);
        assert_eq!(response["id"], 2);
        assert_eq!(response["error"]["code"], ErrorCode::MethodNotFound as i32);
    }
}
