use lsp_types::Range;
use prelude::Postfix;
use serde_json::{Value, json};

use super::{
    ProxyEvent, StreamEvent, close, closed, config, connection, daemon, editor, frame, handle,
    initialized, messages_to_editor, open, ready,
};
use crate::adapter::file_uri;
use crate::discover::{ConfigPath, absolute_path_for_test};
use crate::lsp_client::DaemonExit;

fn document(config: &ConfigPath) -> String {
    let path = absolute_path_for_test(config.directory().as_path().join("Card.ts"));
    file_uri(&path).unwrap().as_str().to_owned()
}

fn publication<'a>(uri: &str, messages: impl IntoIterator<Item = &'a str>) -> Value {
    let diagnostics = messages
        .into_iter()
        .map(|message| {
            json!({
                "range": Range::default(), "message": message
            })
        })
        .collect::<Vec<_>>();
    json!({
        "jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
        "params": { "uri": uri, "diagnostics": diagnostics }
    })
}

#[test]
fn a_closed_file_shows_the_nearest_connected_projects_diagnostics() {
    let mut state = initialized();
    let outer = config("outer");
    let nested = config("outer/nested");
    let uri = document(&nested);
    let outer_id = connection(&open(&mut state, outer, "file:///outer.ts"));
    ready(&mut state, &outer_id);
    let outer_error = publication(&uri, "outer".wrap_some());
    let nested_error = publication(&uri, "nested".wrap_some());
    let empty = publication(&uri, None);
    assert_eq!(
        messages_to_editor(&daemon(&mut state, &outer_id, outer_error.clone())),
        std::slice::from_ref(&outer_error)
    );

    let nested_id = connection(&open(&mut state, nested, "file:///nested.ts"));
    assert_eq!(
        messages_to_editor(&ready(&mut state, &nested_id)),
        std::slice::from_ref(&empty)
    );
    assert_eq!(
        messages_to_editor(&daemon(&mut state, &nested_id, nested_error.clone())),
        [nested_error]
    );
    assert!(messages_to_editor(&daemon(&mut state, &outer_id, empty)).is_empty());
    assert!(messages_to_editor(&daemon(&mut state, &outer_id, outer_error.clone())).is_empty());

    editor(&mut state, close("file:///nested.ts"));
    assert_eq!(
        messages_to_editor(&closed(&mut state, &nested_id, DaemonExit::Stopped)),
        [outer_error]
    );
}

#[test]
fn a_closed_external_file_keeps_the_other_projects_diagnostics_on_clear_and_disconnect() {
    let mut state = initialized();
    let first = connection(&open(&mut state, config("app"), "file:///app.ts"));
    let second = connection(&open(&mut state, config("admin"), "file:///admin.ts"));
    ready(&mut state, &first);
    ready(&mut state, &second);
    let uri = document(&config("shared"));
    let app = publication(&uri, ["app error"]);
    let admin = publication(&uri, ["admin error"]);
    daemon(&mut state, &first, app.clone());
    assert_eq!(
        messages_to_editor(&daemon(&mut state, &second, admin.clone())),
        [publication(&uri, ["admin error", "app error"])]
    );
    assert_eq!(
        messages_to_editor(&daemon(&mut state, &first, publication(&uri, []))),
        std::slice::from_ref(&admin)
    );
    daemon(&mut state, &first, app.clone());
    assert_eq!(
        messages_to_editor(&closed(&mut state, &second, DaemonExit::Stopped)),
        [app]
    );
}

#[test]
fn closing_a_fallback_document_restores_the_project_diagnostics_and_forgets_its_buffer_errors() {
    let mut state = initialized();
    let project = config("app");
    let uri = document(&project);
    let id = connection(&open(&mut state, project, "file:///app.ts"));
    ready(&mut state, &id);
    let project_error = publication(&uri, "project".wrap_some());
    daemon(&mut state, &id, project_error.clone());

    let empty = publication(&uri, None);
    assert_eq!(
        messages_to_editor(&open(&mut state, None, &uri)),
        std::slice::from_ref(&empty)
    );
    let buffer_error = publication(&uri, "buffer".wrap_some());
    let publish = |body| ProxyEvent::InProcess(StreamEvent::Message(frame(body)));
    assert_eq!(
        messages_to_editor(&handle(&mut state, publish(buffer_error.clone()))),
        [buffer_error]
    );
    assert_eq!(
        messages_to_editor(&editor(&mut state, close(&uri))),
        [project_error]
    );
    assert!(messages_to_editor(&handle(&mut state, publish(empty.clone()))).is_empty());
    assert_eq!(messages_to_editor(&open(&mut state, None, &uri)), [empty]);
}

#[test]
fn a_file_publication_uses_each_open_editor_uri_for_the_same_path() {
    let mut state = initialized();
    let project = config("app");
    let canonical = document(&project);
    let git = canonical.replacen("file://", "git:", 1);
    let first = canonical.replace("Card.ts", "%43ard.ts");
    let second = canonical.replace("Card.ts", "C%61rd.ts");
    let id = connection(&open(&mut state, project, "file:///app.ts"));
    ready(&mut state, &id);
    open(&mut state, None, &first);
    open(&mut state, None, &second);
    open(&mut state, None, &git);
    let project_error = publication(&canonical, "project".wrap_some());
    assert!(messages_to_editor(&daemon(&mut state, &id, project_error.clone())).is_empty());
    let publish = |body| ProxyEvent::InProcess(StreamEvent::Message(frame(body)));
    assert_eq!(
        messages_to_editor(&handle(
            &mut state,
            publish(publication(&canonical, "buffer".wrap_some()))
        )),
        [
            publication(&first, "buffer".wrap_some()),
            publication(&second, "buffer".wrap_some())
        ]
    );
    assert_eq!(
        messages_to_editor(&editor(&mut state, close(&first))),
        [publication(&first, None)]
    );
    assert_eq!(
        messages_to_editor(&editor(&mut state, close(&second))),
        [publication(&second, None), project_error]
    );
}
