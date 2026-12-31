use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use isograph_compiler::FileOffset;
use isograph_lsp::LineIndex;
use lsp_types::request::{Completion, GotoDefinition, HoverRequest, Request};
use prelude::Postfix;
use serde::Deserialize;
use serde_json::{Value, json};

use super::fixtures::{check_fixtures, read_folder};
use super::project_fixtures::{Project, compile};
use super::{live_client, request_result};

struct Answers {
    compile: String,
    generated: BTreeMap<String, String>,
    editor: BTreeMap<String, String>,
    completion: BTreeMap<String, String>,
}

#[test]
fn plugin_fixtures() {
    check_fixtures("plugin", |case| {
        let plugins = [("a", "a.ts"), ("b", "b.ts")]
            .into_iter()
            .filter(|(_, declarations)| case.join(declarations).exists())
            .map(|(name, declarations)| {
                let files = [declarations, "schema.graphql"]
                    .into_iter()
                    .filter(|file| case.join(file).exists());
                (name.to_owned(), files.collect::<Value>())
            });
        let config = json!({
            "source_files": ["src/**"],
            "plugins": plugins.collect::<serde_json::Map<_, _>>(),
        });
        let plugins = answers(case, config.reference());
        let mut literals = answers(
            case,
            json!({ "source_files": ["src/**", "*.ts"] }).reference(),
        );
        literals.generated.retain(|path, _| {
            let is_type_of_call =
                path.ends_with("/param_type.ts") || path.ends_with("/parameters_type.ts");
            !is_type_of_call || plugins.generated.contains_key(path)
        });
        let compile = |text: &String| BTreeMap::from([("compile".to_owned(), text.clone())]);
        let differences = [
            (
                compile(literals.compile.reference()).reference(),
                compile(plugins.compile.reference()).reference(),
            ),
            (
                literals.generated.reference(),
                plugins.generated.reference(),
            ),
            (literals.editor.reference(), plugins.editor.reference()),
            (
                literals.completion.reference(),
                plugins.completion.reference(),
            ),
        ]
        .map(|(literals, plugins)| differences(literals, plugins))
        .concat();
        let editor = plugins
            .editor
            .iter()
            .map(|(place, answer)| format!("{place}\n{answer}"))
            .collect::<Vec<_>>()
            .concat();
        BTreeMap::from([
            ("compile".to_owned(), plugins.compile),
            ("editor".to_owned(), editor),
            ("differences".to_owned(), differences),
        ])
    });
}

fn answers(case: &Path, config: &Value) -> Answers {
    let project = Project::with_default_config(case, config.to_string().as_str());
    let (mut state, reports) = compile(project.config_path.reference());
    let reports = reports.expect("the generated files of a case can be made");
    let client = live_client(&mut state);
    let folder = project.config_path.directory().as_path().join("src");
    let mut editor = BTreeMap::new();
    let mut completion = BTreeMap::new();
    for (path, contents) in read_folder(case.join("src").as_path()) {
        let text = String::from_utf8(contents).expect("the file is UTF-8");
        let lines = LineIndex::new(text.as_str());
        let file = folder.join(path.as_str());
        let uri = format!("file://{}", file.to_str().expect("the folder is UTF-8"));
        for (start, name) in identifiers(text.as_str()) {
            let position = lines.position(FileOffset(start as u32));
            let line = position.line + 1;
            let column = position.character + 1;
            let place = format!("src/{path}:{line:0>2}:{column:0>2} {name}");
            let mut request = |method| {
                let params = json!({ "textDocument": { "uri": uri }, "position": position });
                request_result(&mut state, client.reference(), method, params)
            };
            let hover = hover_text(request(HoverRequest::METHOD).reference());
            let definition = definition_text(request(GotoDefinition::METHOD).reference());
            let items = completion_text(request(Completion::METHOD).reference());
            if !hover.is_empty() || !definition.is_empty() {
                editor.insert(place.clone(), project.portable(hover + definition.as_str()));
            }
            completion.insert(place, project.portable(items));
        }
    }
    Answers {
        compile: project.printed(reports.as_slice()),
        generated: project
            .changed_files()
            .into_iter()
            .filter(|(path, _)| !path.contains("/plugins/") && path != "__isograph/iso.ts")
            .map(|(path, contents)| {
                let text = String::from_utf8(contents).expect("the generated text is UTF-8");
                (path, with_equal_imports(text.as_str()))
            })
            .collect(),
        editor,
        completion,
    }
}

fn with_equal_imports(text: &str) -> String {
    let (imports, rest) = text
        .split_inclusive("';\n")
        .partition::<Vec<_>, _>(|statement| statement.starts_with("import "));
    let imports = imports.into_iter().map(|import| {
        let (names, path) = import.split_once(" from '").expect("an import has a path");
        let path = match path.trim_start_matches("./").trim_start_matches("../") {
            "a.ts';\n" | "plugins/a/functions';\n" => "a\n",
            "b.ts';\n" | "plugins/b/functions';\n" => "b\n",
            path => path,
        };
        format!("{names} from {path}")
    });
    imports
        .collect::<BTreeSet<_>>()
        .into_iter()
        .chain(rest.into_iter().map(str::to_owned))
        .collect()
}

fn hover_text(hover: &Value) -> String {
    let text = hover["contents"]["value"].as_str().unwrap_or_default();
    let lines = text.lines().map(|line| format!("  {line}\n"));
    lines.collect::<Vec<_>>().concat()
}

fn definition_text(definition: &Value) -> String {
    let locations = definition.as_array().into_iter().flatten();
    locations
        .map(|location| {
            let location =
                lsp_types::Location::deserialize(location).expect("the request returns locations");
            let file = location
                .uri
                .as_str()
                .trim_start_matches("file://")
                .to_owned();
            let start = location.range.start;
            let (line, column) = (start.line + 1, start.character + 1);
            format!("  defined at {file}:{line}:{column}\n")
        })
        .collect::<Vec<_>>()
        .concat()
}

fn completion_text(items: &Value) -> String {
    let items = items.as_array().into_iter().flatten();
    let items = items.map(|item| format!("  {item}\n"));
    items.collect::<Vec<_>>().concat()
}

fn identifiers(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.char_indices()
        .filter(|(start, character)| {
            let before = text[..start.dereference()].chars().next_back();
            character.is_ascii_alphabetic() && !before.is_some_and(|c| c.is_ascii_alphanumeric())
        })
        .map(|(start, _)| {
            let rest = &text[start..];
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric());
            (start, &rest[..end.unwrap_or(rest.len())])
        })
}

fn differences(literals: &BTreeMap<String, String>, plugins: &BTreeMap<String, String>) -> String {
    literals
        .keys()
        .chain(plugins.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|name| match (literals.get(name), plugins.get(name)) {
            (Some(_), None) => format!("- {name}\n").wrap_some(),
            (None, Some(_)) => format!("+ {name}\n").wrap_some(),
            (Some(literals), Some(plugins)) if literals != plugins => {
                format!("{name}\n{}", changed_lines(literals, plugins)).wrap_some()
            }
            (_, _) => None,
        })
        .collect()
}

fn changed_lines(literals: &str, plugins: &str) -> String {
    let removed = lines_without(literals, plugins);
    let added = lines_without(plugins, literals);
    if removed.is_empty() && added.is_empty() {
        return "  another order\n".to_owned();
    }
    let removed = removed.iter().map(|line| format!("  - {line}\n"));
    let added = added.iter().map(|line| format!("  + {line}\n"));
    removed.chain(added).collect()
}

fn lines_without<'a>(text: &'a str, other: &'a str) -> Vec<&'a str> {
    let mut other = other.lines().collect::<Vec<_>>();
    text.lines()
        .filter(|line| match other.iter().position(|found| found == line) {
            Some(index) => {
                other.remove(index);
                false
            }
            None => true,
        })
        .collect()
}
