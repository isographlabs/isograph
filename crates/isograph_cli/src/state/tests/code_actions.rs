use isograph_compiler::iso_literal_parse_errors_in_file;
use lsp_types::request::{CodeActionRequest, Request};
use lsp_types::{CodeAction, CodeActionKind, Position, Range, TextEdit};
use prelude::Postfix;
use serde_json::json;

use super::{
    TestClient, X_URI, Y_URI, change, diagnostics_client, did_open, fire, handle, interned,
    published, request_result, started, with_config,
};
use crate::adapter::tests::apply_text_edits;

fn quick_fixes(buffer: &str, problem: &str) -> Vec<CodeAction> {
    code_actions(buffer, problem, CodeActionKind::QUICKFIX, None)
}

fn code_actions(
    buffer: &str,
    problem: &str,
    kind: CodeActionKind,
    range: Option<Range>,
) -> Vec<CodeAction> {
    let mut state = with_config();
    let (client, rx) = diagnostics_client(&mut state);
    let armed = handle(&mut state, did_open(client, X_URI, buffer));
    let diagnostics = published(fire(&mut state, armed), rx.reference());
    let problems = diagnostics[X_URI]
        .iter()
        .filter(|diagnostic| diagnostic.message.contains(problem))
        .cloned()
        .collect::<Vec<_>>();
    assert!(
        !problems.is_empty(),
        "{problem:?} missing in {diagnostics:?}"
    );
    let range = range.unwrap_or_else(|| {
        Range::new(
            problems[0].range.start,
            problems[problems.len() - 1].range.end,
        )
    });
    let result = request_result(
        &mut state,
        &TestClient { client, rx },
        CodeActionRequest::METHOD,
        json!({
            "textDocument": { "uri": X_URI },
            "range": range,
            "context": { "diagnostics": problems, "only": [kind] }
        }),
    );
    let actions = serde_json::from_value::<Option<Vec<CodeAction>>>(result)
        .expect("the editor requested code actions for an open file")
        .unwrap_or_default();
    for action in &actions {
        assert_eq!(
            action.diagnostics.as_deref(),
            problems.as_slice().wrap_some()
        );
    }
    actions
}

fn after_quick_fix(buffer: &str, problem: &str) -> String {
    let [action] =
        <[_; 1]>::try_from(quick_fixes(buffer, problem)).expect("the fixture has one repair");
    assert_eq!(action.kind, CodeActionKind::QUICKFIX.wrap_some());
    let mut changes = action
        .edit
        .and_then(|edit| edit.changes)
        .expect("the repair edits the document")
        .into_iter();
    assert_eq!(changes.len(), 1);
    let (uri, edits) = changes.next().expect("one document changed");
    assert_eq!(uri.as_str(), X_URI);
    assert_eq!(edits.len(), 1);
    let edited = apply_text_edits(buffer, edits.as_slice());
    let mut state = with_config();
    let client = started(&mut state);
    handle(&mut state, did_open(client, X_URI, edited.as_str()));
    let errors =
        iso_literal_parse_errors_in_file(state.db.reference(), client, interned("src/x.ts"))
            .as_ref()
            .expect("the edited file is open");
    assert!(errors.is_empty(), "{errors:?}");
    edited
}

#[test]
fn one_fix_removes_all_surplus_arguments_after_a_utf16_surrogate_pair() {
    let buffer = "export const take = iso(`field String.take(n: Number)`)(read);\n\
                  const clef = '𝄞'; export const page = iso(`field String.page { take(1, [2, 3], 4), next: take(5) }`)(view);";
    assert_eq!(
        after_quick_fix(buffer, "Too many arguments"),
        buffer.replace("take(1, [2, 3], 4)", "take(1)")
    );
}

#[test]
fn removing_an_argument_inside_a_variant_preserves_both_branches() {
    let buffer = "export const name = iso(`field String.name`)(read);\n\
                  export const page = iso(`field Option<String>.page { when Some { name(1) }, when None {} }`)(view);";
    assert_eq!(
        after_quick_fix(buffer, "Too many arguments"),
        buffer.replace("name(1)", "name")
    );
}

const SURPLUS: &str = "export const name = iso(`field String.name`)(read);\n\
                        export const page = iso(`field String.page { first: name(1) }`)(view);";

#[test]
fn a_field_without_parameters_loses_the_entire_argument_list() {
    assert_eq!(
        after_quick_fix(SURPLUS, "Too many arguments"),
        SURPLUS.replace("name(1)", "name")
    );
}

#[test]
fn a_refactor_request_excludes_quick_fixes() {
    assert!(
        code_actions(
            SURPLUS,
            "Too many arguments",
            CodeActionKind::REFACTOR,
            None
        )
        .is_empty()
    );
}

#[test]
fn a_quick_fix_request_outside_the_diagnostic_returns_no_edits() {
    assert!(
        code_actions(
            SURPLUS,
            "Too many arguments",
            CodeActionKind::QUICKFIX,
            Range::new(Position::new(0, 0), Position::new(0, 6)).wrap_some()
        )
        .is_empty()
    );
}

#[test]
fn a_stale_diagnostic_cannot_remove_an_argument_the_field_now_accepts() {
    let mut state = with_config();
    let (client, rx) = diagnostics_client(&mut state);
    let armed = handle(&mut state, did_open(client, X_URI, SURPLUS));
    let previous = published(fire(&mut state, armed), rx.reference());
    let diagnostics = previous[X_URI].as_slice();
    assert_eq!(diagnostics.len(), 1);
    let updated = SURPLUS.replace("String.name", "String.name(n: Number)");
    handle(&mut state, change(client, X_URI, updated.as_str()));
    let result = request_result(
        &mut state,
        &TestClient { client, rx },
        CodeActionRequest::METHOD,
        json!({
            "textDocument": { "uri": X_URI },
            "range": diagnostics[0].range,
            "context": { "diagnostics": diagnostics }
        }),
    );
    assert_eq!(result, json!([]));
}

#[test]
fn a_quick_fix_after_a_blank_line_is_added_above_edits_the_same_text() {
    let mut state = with_config();
    let (client, rx) = diagnostics_client(&mut state);
    let armed = handle(&mut state, did_open(client, X_URI, SURPLUS));
    published(fire(&mut state, armed), rx.reference());
    let moved = format!("\n{SURPLUS}");
    handle(&mut state, change(client, X_URI, moved.as_str()));
    let result = request_result(
        &mut state,
        &TestClient { client, rx },
        CodeActionRequest::METHOD,
        json!({
            "textDocument": { "uri": X_URI },
            "range": Range::new(Position::new(0, 0), Position::new(3, 0)),
            "context": { "diagnostics": [] }
        }),
    );
    let edits =
        serde_json::from_value::<Vec<TextEdit>>(result[0]["edit"]["changes"][X_URI].clone())
            .expect("the surplus argument has a fix");
    assert_eq!(
        apply_text_edits(moved.as_str(), edits.as_slice()),
        moved.replace("name(1)", "name")
    );
}

#[test]
fn duplicate_field_declarations_suppress_argument_removal() {
    let buffer = "export const one = iso(`field String.take(n: Number)`)(read);\n\
                  export const two = iso(`field String.take(n: Number, m: Number)`)(read);\n\
                  export const page = iso(`field String.page { take(1, 2) }`)(view);";
    assert!(quick_fixes(buffer, "Too many arguments").is_empty());
}

#[test]
fn a_missing_argument_has_no_fix_even_with_a_matching_variable_in_scope() {
    let buffer = "export const take = iso(`field String.take(n: Number)`)(read);\n\
                  export const page = iso(`field String.page(n: Number) { take }`)(view);";
    assert!(quick_fixes(buffer, "Missing argument").is_empty());
}

#[test]
fn a_broken_argument_list_cannot_be_edited() {
    let buffer = "export const take = iso(`field String.take(n: Number)`)(read);\n\
                  export const page = iso(`field String.page { take(1, 2 extra) }`)(view);";
    assert!(quick_fixes(buffer, "Too many arguments").is_empty());
}

#[test]
fn invalid_typescript_prevents_edits_to_a_guessed_literal() {
    let buffer = "export const name = iso(`field String.name`)(read);\n\
                  export const page = iso(`field String.page { name(1) }`)(view);\nconst broken = ;";
    assert!(quick_fixes(buffer, "Too many arguments").is_empty());
}

#[test]
fn invalid_typescript_in_the_file_of_the_declaration_keeps_the_edit() {
    let mut state = with_config();
    let (client, rx) = diagnostics_client(&mut state);
    let declaration = "export const name = iso(`field String.name`)(read); const broken = ;";
    let page = "export const page = iso(`field String.page { name(1) }`)(view);";
    handle(&mut state, did_open(client, Y_URI, declaration));
    let armed = handle(&mut state, did_open(client, X_URI, page));
    let diagnostics = published(fire(&mut state, armed), rx.reference());
    let [problem] = diagnostics[X_URI].as_slice() else {
        panic!("the page passes one surplus argument");
    };
    assert!(problem.message.contains("Too many arguments"));
    let result = request_result(
        &mut state,
        &TestClient { client, rx },
        CodeActionRequest::METHOD,
        json!({
            "textDocument": { "uri": X_URI },
            "range": problem.range,
            "context": { "diagnostics": [problem] }
        }),
    );
    assert_eq!(result[0]["title"], "Remove extra arguments from `name`");
}

#[test]
fn removing_an_opaque_selection_set_preserves_the_directive_and_sibling() {
    let buffer = "export const take = iso(`field String.take(n: Number)`)(read);\n\
                  const clef = '𝄞'; export const page = iso(`field String.page { first: take(1) @loadable {\n\
                  nested { name }\n\
                  }, second: take(2) }`)(view);";
    assert_eq!(
        after_quick_fix(buffer, "has no target"),
        buffer.replace(" @loadable {\nnested { name }\n}", " @loadable")
    );
}

#[test]
fn a_selection_set_with_a_parse_error_can_be_removed() {
    let buffer = "export const name = iso(`field String.name`)(read);\n\
                  export const page = iso(`field String.page { name { first last } }`)(view);";
    assert_eq!(
        after_quick_fix(buffer, "has no target"),
        buffer.replace("name { first last }", "name")
    );
}

#[test]
fn a_selection_set_without_a_closing_brace_cannot_be_removed() {
    let buffer = "export const name = iso(`field String.name`)(read);\n\
                  export const page = iso(`field String.page { name { \"first } , last }`)(view);";
    assert!(quick_fixes(buffer, "has no target").is_empty());
}

#[test]
fn a_selection_set_in_an_unclosed_set_or_match_cannot_be_removed() {
    for literal in [
        "field String.page {\n  name { \"first }\n  other\n}",
        "fn() => match text {\n  Some => {\n    name { \"first }\n    other\n  }\n}",
    ] {
        let buffer = format!(
            "export const name = iso(`field String.name`)(read);\n\
             export const text = iso(`field Root.text to Option<String>`)(read);\n\
             export const page = iso(`{literal}`)(view);"
        );
        let fixes = quick_fixes(buffer.as_str(), "has no target");
        assert!(fixes.is_empty(), "{literal}");
    }
}

#[test]
fn text_that_did_not_parse_after_a_declaration_prevents_an_edit_of_its_selections() {
    let buffer = "export const next = iso(`field String.next too String`)(read);\n\
                  export const page = iso(`field String.page { next { name } }`)(view);";
    assert!(quick_fixes(buffer, "has no target").is_empty());
}

#[test]
fn a_unit_variant_keeps_its_required_braces() {
    let buffer =
        "export const page = iso(`field Option<String>.page { when None { name } }`)(view);";
    assert!(quick_fixes(buffer, "has no payload").is_empty());
}
