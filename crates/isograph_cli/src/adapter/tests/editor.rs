use std::path::Path;

use isograph_compiler::{LiteralSpan, parsed_iso_literals_in_file};
use isograph_lsp::LineIndex;
use prelude::Postfix;
use serde_json::json;

use super::{client, db_with, path, uri_for_path};
use crate::adapter::{
    definition_response, document_highlight_response, hover_response, semantic_tokens_response,
};

#[test]
fn editor_responses() {
    let source = include_str!("../../../tests/fixtures/editor.ts");
    let db = db_with(source.to_owned());
    let db = db.reference();
    let path = path();
    let client = client();
    let document = json!({"uri": uri_for_path(db, path).expect("the fixture has a config")});
    let index = LineIndex::new(source);
    let literals = parsed_iso_literals_in_file(db, client, path)
        .as_ref()
        .expect("the fixture is in the database");
    let mut output = String::new();
    for (literal, parsed) in literals {
        for span in parsed.tokens.iter().filter_map(|token| token.location) {
            let range = index.range(LiteralSpan(span).in_file(literal.iso_literal_start_index));
            let params = json!({"textDocument": document, "position": range.start});
            let hover = hover_response(
                db,
                client,
                serde_json::from_value(params.clone()).expect("hover params"),
            )
            .expect("hover response");
            let definition = definition_response(
                db,
                client,
                serde_json::from_value(params.clone()).expect("definition params"),
            )
            .expect("definition response");
            let highlight = document_highlight_response(
                db,
                client,
                serde_json::from_value(params).expect("highlight params"),
            )
            .expect("highlight response");
            let response = json!({
                "token": &literal.iso_literal_text[span.as_usize_range()],
                "position": range.start,
                "hover": hover,
                "definition": definition,
                "highlight": highlight,
            });
            output.push_str(&response.to_string());
            output.push('\n');
        }
    }
    let params = serde_json::from_value(json!({"textDocument": document})).expect("token params");
    let tokens = semantic_tokens_response(db, client, params).expect("semantic tokens response");
    output.push_str(&json!({"semanticTokens": tokens}).to_string());
    output.push('\n');

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/editor.jsonl");
    if std::env::var("UPDATE_EDITOR_FIXTURES").is_ok_and(|value| value == "1") {
        std::fs::write(fixture, output).expect("write the editor fixture");
        return;
    }
    let expected = std::fs::read_to_string(fixture).expect("read the editor fixture");
    let mut lines = expected.lines();
    for (i, actual) in output.lines().enumerate() {
        assert_eq!(
            lines.next(),
            actual.wrap_some(),
            "tests/fixtures/editor.jsonl line {}. Regenerate with UPDATE_EDITOR_FIXTURES=1 cargo test -p isograph_cli editor_responses",
            i + 1
        );
    }
    assert_eq!(lines.next(), None, "editor.jsonl has stale responses");
}
