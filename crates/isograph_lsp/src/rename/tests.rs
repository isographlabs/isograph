use common_lang_types::RelativePathToSourceFile;
use intern::string_key::Intern;
use isograph_compiler::ClientId;
use lsp_types::{Position, Range};
use prelude::Postfix;

use super::{LSPRuntimeError, prepare_rename, rename};
use crate::test_profile::db_with;

const CLIENT: ClientId = ClientId(1);
const FIELD: &str = "src/page.ts";

fn path(name: &str) -> RelativePathToSourceFile {
    name.intern().to()
}

fn occurrence(text: &str, name: &str, index: usize) -> Range {
    let start = text
        .match_indices(name)
        .nth(index)
        .expect("the fixture contains this name")
        .0;
    let column = text[..start].encode_utf16().count() as u32;
    Range::new(
        Position::new(0, column),
        Position::new(0, column + name.len() as u32),
    )
}

#[test]
fn a_parameter_rename_stays_inside_its_literal() {
    let text = "iso(`field String.a<T>(arg: T) { use(arg) }`); iso(`field String.b<T>(arg: T) { use(arg) }`)";
    let db = db_with(&[(FIELD, text)]);
    for (name, replacement) in [("T", "Item"), ("arg", "count")] {
        let declaration = occurrence(text, name, 0);
        let usage = occurrence(text, name, 1);
        assert_eq!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), usage.start),
            usage.wrap_some()
        );
        let edits = rename(
            db.reference(),
            CLIENT,
            path(FIELD),
            usage.start,
            replacement,
        )
        .expect("the parameter has one declaration and one use in the first field");
        assert_eq!(edits.len(), 1);
        let ranges = edits[path(FIELD).reference()].reference();
        assert_eq!(ranges.len(), 2);
        assert!(ranges.contains(declaration.reference()));
        assert!(ranges.contains(usage.reference()));
    }
}

#[test]
fn a_standalone_type_parameter_has_an_editable_declaration_and_use() {
    let text = "struct Box<T>(T)";
    let model = path("src/box.iso");
    let db = db_with(&[("src/box.iso", text)]);
    let usage = occurrence(text, "T", 1);
    let edits = rename(db.reference(), CLIENT, model, usage.start, "item")
        .expect("Box has one generic parameter");
    let ranges = edits[model.reference()].reference();
    assert_eq!(ranges.len(), 2);
    assert!(ranges.contains(occurrence(text, "T", 0).reference()));
    assert!(ranges.contains(usage.reference()));
}

#[test]
fn a_parameter_requires_a_unique_declaration_in_an_editable_literal() {
    for text in [
        "iso(`field String.page(arg: String, arg: Number)`)",
        "import { iso } from 'other'; iso(`field String.page(arg: Number)`)",
        "function other(iso) { iso(`field String.page(arg: Number)`);",
    ] {
        let db = db_with(&[(FIELD, text)]);
        let cursor = occurrence(text, "arg", 0).start;
        assert_eq!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
            None,
            "{text}"
        );
        assert_eq!(
            rename(db.reference(), CLIENT, path(FIELD), cursor, "other"),
            LSPRuntimeError::ExpectedError.wrap_err(),
            "{text}"
        );
    }
}

#[test]
fn renaming_a_parameter_cannot_capture_a_name_or_change_its_token_kind() {
    let text = "iso(`field String.page<T>(arg: T) { use(arg, missing) }`)";
    let db = db_with(&[(FIELD, text)]);
    for (name, replacement) in [
        ("T", "Number"),
        ("arg", "true"),
        ("arg", "missing"),
        ("arg", " two"),
        ("arg", "x.y"),
    ] {
        let cursor = occurrence(text, name, 0).start;
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, replacement),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{name} to {replacement}"
        );
    }
}
