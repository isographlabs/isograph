use std::collections::BTreeSet;
use std::path::Path;

use isograph_compiler::{ClientId, ConfigFile, ConfigText};
use lsp_types::request::{GotoDefinition, HoverRequest, Request};
use prelude::Postfix;
use serde_json::{Value, json};

use super::iso_plugin::{Call, calls};
use super::project_fixtures::PLUGINS;
use super::{TestClient, change, did_open, live_client, request_result};
use crate::cli_test_profile::{TestProfile, file_saved, path_deleted};
use crate::compile::compile;
use crate::discover::config_path_for_test;
use crate::event::{ConfigChangedEvent, DiskScanEvent, IsographEvent};
use crate::state::{IsographState, handle};

const COMPILER: ClientId = ClientId(0);

const PETS: &str = "
iso(`struct Pet { name: String, toy: Toy }`);
iso(`enum Mood { Happy }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
";
const TOYS: &str = "
iso(`struct Toy { name: String }`);
export const color = iso(`field Toy.color`)(read);
";
const PAGE: &str = "
export const Page = iso(`field Root.Page => { pet { name } }`)(read);
export const Card = iso(`field Toy.Card`)(read);
iso(`fn() => Page`);
";
const OTHER: &str = "
export const Other = iso(`field Root.Other => { pet { sound } }`)(read);
";
const PETS_URI: &str = "file:///tmp/proj/a.ts";
const PAGE_URI: &str = "file:///tmp/proj/src/page.ts";

fn config(text: &str) -> IsographEvent {
    ConfigChangedEvent {
        config: ConfigFile::Readable(ConfigText::Json(text.to_owned())),
        scan: DiskScanEvent::default(),
    }
    .to()
}

fn project() -> IsographState<TestProfile> {
    let config_path = config_path_for_test(Path::new("/tmp/proj"));
    let mut state = IsographState::new(config_path, COMPILER, PLUGINS);
    let first = r#"{"source_files":["src/**"],"plugins":{"a":["a.ts"],"b":["b.ts"]}}"#;
    handle(&mut state, config(first));
    let files = [
        ("a.ts", PETS),
        ("b.ts", TOYS),
        ("src/page.ts", PAGE),
        ("src/other.ts", OTHER),
    ];
    for (path, text) in files {
        handle(&mut state, file_saved(path, text));
    }
    compile(&mut state);
    state
}

fn calls_after(
    state: &mut IsographState<TestProfile>,
    edits: impl IntoIterator<Item = IsographEvent>,
) -> BTreeSet<String> {
    let calls = calls(|| {
        edits.into_iter().for_each(|edit| {
            handle(state, edit);
        });
        compile(state);
    });
    calls
        .into_iter()
        .map(|(client, call)| {
            assert!(client.is_none_or(|client| client == COMPILER), "{call}");
            call
        })
        .collect()
}

fn functions_for_names(calls: &BTreeSet<String>) -> BTreeSet<&str> {
    calls
        .iter()
        .filter_map(|call| call.split(' ').next())
        .filter(|function| function.contains("entity") || function.contains("field"))
        .collect()
}

const ALL_FOR_NAMES: [&str; 8] = [
    "a.entity",
    "a.entity_names",
    "a.field",
    "a.field_names",
    "b.entity",
    "b.entity_names",
    "b.field",
    "b.field_names",
];

fn page(text: &str) -> IsographEvent {
    file_saved("src/page.ts", text)
}

fn new_file(text: &str) -> IsographEvent {
    file_saved("src/new.ts", text)
}

#[test]
fn an_edit_that_adds_and_removes_no_name_does_not_ask_the_plugins() {
    let cases = [
        ("the same text", page(PAGE)),
        ("a line above", page(format!("\n{PAGE}").as_str())),
        ("a space", page(PAGE.replace("{ pet", "{  pet").as_str())),
        ("the function", page(PAGE.replace("read", "write").as_str())),
        ("an alias", page(PAGE.replace("{ pet", "{ p: pet").as_str())),
        ("less", page(PAGE.replace("pet { name }", "").as_str())),
        ("more", page(PAGE.replace("name", "name, sound").as_str())),
        ("a file without a literal", new_file("read();")),
        ("no source file", file_saved("text.ts", PAGE)),
    ];
    for (name, edit) in cases {
        let calls = calls_after(&mut project(), edit.wrap_some());
        assert_eq!(calls, BTreeSet::new(), "{name}");
    }
}

#[test]
fn an_edit_that_adds_or_removes_a_name_asks_each_plugin_about_the_names() {
    let cases = [
        (
            "a new field",
            new_file("export const New = iso(`field Root.New`)(read);"),
        ),
        ("a deleted field", path_deleted("src/other.ts")),
        (
            "a new type",
            new_file("iso(`struct New { name: String }`);"),
        ),
    ];
    for (name, edit) in cases {
        let calls = calls_after(&mut project(), edit.wrap_some());
        let functions = functions_for_names(calls.reference());
        assert_eq!(functions, BTreeSet::from(ALL_FOR_NAMES), "{name}");
        assert!(!calls.contains("a.errors a.ts"), "{name}");
    }
}

#[test]
fn a_new_entrypoint_does_not_ask_for_the_names_of_fields() {
    let calls = calls_after(
        &mut project(),
        new_file("iso(`fn() => Other`);").wrap_some(),
    );
    let mut expected = BTreeSet::from(ALL_FOR_NAMES);
    expected.remove("a.field_names");
    expected.remove("b.field_names");
    assert_eq!(functions_for_names(calls.reference()), expected);
    assert!(!calls.contains("a.errors a.ts"));
}

#[test]
fn an_edit_of_the_file_of_a_plugin_asks_only_this_plugin_for_its_errors() {
    let calls = calls_after(
        &mut project(),
        file_saved("a.ts", format!("\n{PETS}").as_str()).wrap_some(),
    );
    assert_eq!(
        functions_for_names(calls.reference()),
        BTreeSet::from(ALL_FOR_NAMES)
    );
    assert!(calls.contains("a.errors a.ts"));
    assert!(!calls.contains("b.errors b.ts"));
}

#[test]
fn an_edit_of_the_config_asks_the_plugins_that_it_contains() {
    let after = |text| calls_after(&mut project(), config(text).wrap_some());
    let same = after(r#"{"source_files":["src/**"],"plugins":{"a":["a.ts"],"b":["b.ts"]}}"#);
    assert_eq!(same, BTreeSet::new());
    let cases = [
        r#"{"source_files":["src/**"], "plugins":{"a":["a.ts"],"b":["b.ts"]}}"#,
        r#"{"source_files":["src/**"],"plugins":{"b":["b.ts"],"a":["a.ts"]}}"#,
        r#"{"source_files":["src/**","lib/**"],"plugins":{"a":["a.ts"],"b":["b.ts"]}}"#,
        r#"{"source_files":["src/**"],"plugins":{"a":["a.ts","schema.graphql"],"b":["b.ts"]}}"#,
    ];
    for text in cases {
        let calls = after(text);
        assert!(calls.contains("a.files"), "{text}");
        let functions = functions_for_names(calls.reference());
        assert_eq!(functions, BTreeSet::from(ALL_FOR_NAMES), "{text}");
    }
    let without_b = after(r#"{"source_files":["src/**"],"plugins":{"a":["a.ts"]}}"#);
    let asked = without_b.iter().map(|call| &call[..2]);
    assert_eq!(asked.collect::<BTreeSet<_>>(), BTreeSet::from(["a."]));
}

fn answer_at(
    state: &mut IsographState<TestProfile>,
    client: &TestClient,
    method: &str,
    text: &str,
) -> (Value, BTreeSet<Call>) {
    let (line, start) = PAGE
        .lines()
        .enumerate()
        .find_map(|(line, content)| (line, content.find(text)?).wrap_some())
        .expect("the page has the text");
    let params = json!({
        "textDocument": { "uri": PAGE_URI },
        "position": { "line": line, "character": start },
    });
    let mut answer = Value::Null;
    let calls = calls(|| answer = request_result(state, client, method, params));
    (answer, calls)
}

#[test]
fn each_definition_asks_for_the_location_in_the_text_of_the_client() {
    let mut state = project();
    let client = live_client(&mut state);
    let assert_definition = |state: &mut _, name: &str, call: &str, line: u64| {
        let (locations, calls) = answer_at(state, client.reference(), GotoDefinition::METHOD, name);
        assert_eq!(locations[0]["range"]["start"]["line"], line, "{name}");
        let for_client = (client.client.wrap_some(), call.to_owned());
        assert!(calls.contains(for_client.reference()), "{calls:?}");
    };
    let assert_definitions = |state: &mut _, added: u64| {
        assert_definition(state, "pet", "a.field_location Root.pet", 3 + added);
        assert_definition(state, "name", "a.field_location Pet.name", 1 + added);
        assert_definition(state, "Toy", "b.entity_location Toy", 1);
    };
    assert_definitions(&mut state, 0);
    assert_definitions(&mut state, 0);
    let moved = format!("\n{PETS}");
    handle(
        &mut state,
        did_open(client.client, PETS_URI, moved.as_str()),
    );
    assert_definitions(&mut state, 1);
}

fn hover_of_pet(state: &mut IsographState<TestProfile>, client: &TestClient) -> (String, bool) {
    let (hover, calls) = answer_at(state, client, HoverRequest::METHOD, "pet");
    assert!(
        calls
            .iter()
            .all(|(asked_for, _)| { asked_for.is_none_or(|asked_for| asked_for == client.client) })
    );
    let text = hover["contents"]["value"]
        .as_str()
        .expect("`pet` has a hover");
    (text.to_owned(), !calls.is_empty())
}

#[test]
fn two_clients_with_different_unsaved_texts_receive_different_answers() {
    let mut state = project();
    let first = live_client(&mut state);
    let second = live_client(&mut state);
    let with_parameter =
        |type_: &str| PETS.replace("Root.pet", format!("Root.pet(id: {type_})").as_str());
    let texts = [
        (first.reference(), "String"),
        (second.reference(), "Number"),
    ];
    for (client, type_) in texts {
        let text = with_parameter(type_);
        handle(&mut state, did_open(client.client, PETS_URI, text.as_str()));
    }
    for (client, type_) in texts {
        let expected = format!("`field Root.pet(id: {type_}) to Pet`");
        assert_eq!(hover_of_pet(&mut state, client), (expected, true));
    }
    handle(&mut state, change(second.client, PETS_URI, PETS));
    let of_first = "`field Root.pet(id: String) to Pet`".to_owned();
    assert_eq!(
        hover_of_pet(&mut state, first.reference()),
        (of_first, false)
    );
    let of_second = "field **Root.pet**: **Pet**".to_owned();
    assert_eq!(
        hover_of_pet(&mut state, second.reference()),
        (of_second, true)
    );
    assert_eq!(calls_after(&mut state, None), BTreeSet::new());
}
