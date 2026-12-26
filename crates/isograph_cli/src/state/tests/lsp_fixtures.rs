use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use common_lang_types::Diagnostic;
use isograph_compiler::{ClientId, ConfigFile, ConfigText};
use lsp_server::Message;
use prelude::Postfix;
use serde_json::{Value, json};

use super::fixtures::{check_fixtures, files};
use super::{
    TestClient, did_change, did_open_with_language, document_notification, fire_project,
    formatting_edits, handle, lsp_request, notifications, read, response_to,
    start_with_capabilities, with_config,
};
use crate::adapter::tests::apply_text_edits;
use crate::discover::config_for_test;
use crate::effect::IsographEffect;
use crate::event::{ConfigChangedEvent, DiskScanEvent, IsographEvent};
use crate::state::IsographState;
use crate::test_profile::{TestProfile, armed_timer, fire_timer, first_config, source_path};
use crate::timer::TimerPayload;

#[test]
fn lsp_fixtures() {
    check_fixtures("lsp", |case| {
        outputs(case).expect("writing to a String succeeds")
    });
}

/// The responses to the requests of `case`, and the formatted text of each
/// document after the last request.
fn outputs(case: &Path) -> Result<BTreeMap<String, String>, std::fmt::Error> {
    let mut state = with_config();
    handle(&mut state, project_on_disk(case).to());
    let (client, sender) = start_with_capabilities(
        &mut state,
        serde_json::from_value(json!({
            "textDocument": {
                "completion": {"completionItem": {"snippetSupport": true}},
                "publishDiagnostics": {"relatedInformation": true}
            }
        }))
        .expect("the fixture client supports related locations and snippets"),
    );
    let mut requests = None;
    let sources = files(case, ".input")
        .into_iter()
        .map(|(name, text)| {
            let source = match text
                .split_once("--- requests\n")
                .or_else(|| text.split_once("--- requests\r\n"))
            {
                Some((source, lines)) => {
                    assert!(
                        source.is_empty() || source.ends_with(['\n', '\r']),
                        "{name}"
                    );
                    assert!(
                        requests.replace(lines.to_owned()).is_none(),
                        "two scripts in {case:?}"
                    );
                    source.to_owned()
                }
                None => text,
            };
            (name, source)
        })
        .collect::<BTreeMap<_, _>>();
    let armed = sources
        .iter()
        .map(|(name, source)| handle(&mut state, open(client, name, source)))
        .reduce(|_, last| last)
        .expect("each fixture has a document");
    let mut output = String::new();
    let diagnostics = |state: &mut IsographState<TestProfile>,
                       armed: Vec<IsographEffect>,
                       output: &mut String| {
        let guard = state.timers.guard(TimerPayload::DiagnosticsDebounce);
        let open_files = armed_timer(armed.as_slice(), guard).event;
        let effects = [fire_timer(state, open_files), fire_project(state, armed)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        notifications(effects.as_slice(), sender.reference())
            .try_for_each(|notification| record(output, notification.clone().to()))
    };
    diagnostics(&mut state, armed, &mut output)?;

    for line in requests.unwrap_or_default().lines() {
        let event: Value =
            serde_json::from_str(line).unwrap_or_else(|error| panic!("{case:?} {line}: {error}"));
        assert_eq!(event["jsonrpc"], "2.0", "{case:?} {line}");
        match serde_json::from_value(event)
            .unwrap_or_else(|error| panic!("{case:?} {line}: {error}"))
        {
            Message::Request(request) => {
                let event = lsp_request(
                    client,
                    request.id.clone(),
                    request.method.as_str(),
                    request.params,
                );
                let response = response_to(handle(&mut state, event), sender.reference());
                assert_eq!(response.id, request.id);
                assert!(
                    response.error.as_ref().is_none_or(|error| {
                        error.code == lsp_server::ErrorCode::RequestFailed as i32
                    }),
                    "{case:?} {line}: {:?}",
                    response.error
                );
                record(&mut output, Message::Response(response))?;
            }
            Message::Notification(notification) => {
                let event = document_notification(
                    client,
                    notification.method.as_str(),
                    notification.params,
                );
                let armed = handle(&mut state, event);
                diagnostics(&mut state, armed, &mut output)?;
            }
            Message::Response(_) => panic!("expected a client event in {case:?}: {line}"),
        }
    }
    let client = TestClient { client, sender };
    let mut outputs = sources
        .into_iter()
        .map(|(name, source)| {
            let text = formatted(&mut state, client.reference(), case, name.as_str(), source);
            (name, text)
        })
        .collect::<BTreeMap<_, _>>();
    outputs.insert("responses".to_owned(), output);
    outputs.wrap_ok()
}

/// Formats a document as an editor does, and asserts that the formatted text
/// has no further edits.
fn formatted(
    state: &mut IsographState<TestProfile>,
    client: &TestClient,
    case: &Path,
    name: &str,
    source: String,
) -> String {
    // The server has no text for a document that the client closed.
    let text = read(state, client.client, format!("src/{name}").as_str()).unwrap_or_else(|| {
        handle(state, open(client.client, name, source.as_str()));
        source
    });
    let uri = uri(name);
    let uri = uri.as_str();
    let edits = formatting_edits(state, client, uri).unwrap_or_default();
    let formatted = apply_text_edits(text.as_str(), edits.as_slice());
    handle(
        state,
        did_change(client.client, uri, json!([{ "text": formatted }])),
    );
    let edits = formatting_edits(state, client, uri).unwrap_or_default();
    assert_eq!(edits, [], "{name} in {case:?} changes again:\n{formatted}");
    formatted
}

/// The config of `case` and the source files that the client does not open.
fn project_on_disk(case: &Path) -> ConfigChangedEvent {
    let config = files(case, "isograph.config.json")
        .into_values()
        .next()
        .map_or_else(
            || config_for_test(&["src/**"], "."),
            |text| ConfigFile::Readable(ConfigText::Json(text)),
        );
    let readable = files(case, ".disk")
        .into_iter()
        .map(|(name, text)| (name, text.wrap_ok()));
    let unreadable = files(case, ".unreadable")
        .into_iter()
        .map(|(name, error)| (name, Diagnostic::new(error.trim_end(), None).wrap_err()));
    first_config(
        config,
        DiskScanEvent {
            complete_subtrees: BTreeSet::new(),
            files: readable
                .chain(unreadable)
                .map(|(name, contents)| (source_path(format!("src/{name}").as_str()), contents))
                .collect(),
        },
    )
}

fn open(client: ClientId, name: &str, source: &str) -> IsographEvent {
    let language = if name.ends_with(".md") {
        "markdown"
    } else {
        "typescript"
    };
    did_open_with_language(client, uri(name).as_str(), language, source)
}

fn uri(name: &str) -> String {
    format!("file:///tmp/proj/src/{name}")
}

fn record(output: &mut String, message: Message) -> std::fmt::Result {
    let mut body = json!(message);
    body["jsonrpc"] = json!("2.0");
    body.sort_all_objects();
    writeln!(output, "{body}")
}
