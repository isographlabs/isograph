use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use isograph_compiler::ClientId;
use lsp_server::Message;
use prelude::Postfix;
use serde_json::{Value, json};

use super::{
    did_open_with_language, document_notification, fire_project, handle, lsp_request,
    only_response, perform_all, start_with_capabilities, with_config,
};
use crate::effect::IsographEffect;
use crate::event::IsographEvent;
use crate::state::IsographState;
use crate::test_profile::{TestProfile, armed_timer, fire_timer};
use crate::timer::TimerPayload;

#[test]
fn lsp_fixtures() -> std::fmt::Result {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lsp");
    let mut changed = Vec::new();
    let mut cases = fs::read_dir(root)
        .expect("the fixture root exists")
        .map(|entry| entry.expect("the fixture entry is readable").path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();
    assert!(!cases.is_empty());
    cases.sort();
    for case in cases {
        let actual = responses(case.as_path())?;
        let output = case.join("responses.expected");
        if std::env::var("UPDATE_ISOGRAPH_LSP_FIXTURES").is_ok_and(|value| value == "1") {
            fs::write(output, actual).expect("the fixture directory is writable");
        } else if fs::read_to_string(output.as_path()).as_deref().ok()
            != actual.as_str().wrap_some()
        {
            changed.push(output.display().to_string());
        }
    }
    assert!(
        changed.is_empty(),
        "LSP responses changed. Run scripts/regenerate-lsp-fixtures.sh and review the diff.\n{}",
        changed.join("\n")
    );
    ().wrap_ok()
}

fn responses(case: &Path) -> Result<String, std::fmt::Error> {
    let mut state = with_config();
    let (client, rx) = start_with_capabilities(
        &mut state,
        serde_json::from_value(json!({
            "textDocument": {"publishDiagnostics": {"relatedInformation": true}}
        }))
        .expect("the fixture client supports related locations"),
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
    let requests = requests
        .filter(|lines| !lines.is_empty())
        .unwrap_or_else(|| panic!("no requests in {case:?}"));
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
        perform_all(fire_timer(state, open_files));
        perform_all(fire_project(state, armed));
        rx.try_iter()
            .try_for_each(|message| record(output, message))
    };
    diagnostics(&mut state, armed, &mut output)?;

    for line in requests.lines() {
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
                let response = only_response(handle(&mut state, event), rx.reference());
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
    output.wrap_ok()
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

/// The texts of the files of `case` that end with `suffix`, keyed by file name
/// without `suffix`.
fn files(case: &Path, suffix: &str) -> BTreeMap<String, String> {
    fs::read_dir(case)
        .expect("the fixture exists")
        .filter_map(|entry| {
            let path = entry.expect("the file is readable").path();
            let name = path.file_name()?.to_str()?.strip_suffix(suffix)?;
            let text = fs::read_to_string(path.as_path()).expect("the file is UTF-8");
            (name.to_owned(), text).wrap_some()
        })
        .collect::<BTreeMap<_, _>>()
}

fn record(output: &mut String, message: Message) -> std::fmt::Result {
    let mut body = json!(message);
    body["jsonrpc"] = json!("2.0");
    body.sort_all_objects();
    writeln!(output, "{body}")
}
