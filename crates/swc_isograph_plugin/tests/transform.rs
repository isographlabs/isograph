use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use isograph_config::{IsographProjectConfig, RelativePathToArtifactFolder};
use prelude::Postfix;
use swc_core::{
    common::{FileName, Mark, SyntaxContext, errors::HANDLER},
    ecma::{
        ast::{EsVersion, Program, TplElement},
        parser::{EsSyntax, Syntax, TsSyntax, parse_file_as_module},
        transforms::{base::resolver, testing::test_transform},
        visit::{Visit, VisitWith},
    },
    testing::Tester,
};
use swc_isograph_plugin::compile_iso_literal_visitor;

const ROOT_DIR: &str = "/project";
const FILE: &str = "/project/src/components/HomeRoute.tsx";

fn syntax() -> Syntax {
    Syntax::Es(EsSyntax {
        jsx: true,
        ..Default::default()
    })
}

fn config(output_directory: &str) -> IsographProjectConfig {
    IsographProjectConfig {
        json_schema: None,
        source_files: vec![],
        artifact_folder: PathBuf::from(output_directory)
            .try_into()
            .expect("the directory is relative"),
    }
}

fn no_output_directory() -> IsographProjectConfig {
    IsographProjectConfig {
        json_schema: None,
        source_files: vec![],
        artifact_folder: RelativePathToArtifactFolder::default(),
    }
}

enum SourceType {
    Module,
    Script,
}

fn assert_transform(
    config: &IsographProjectConfig,
    file: &str,
    source_type: SourceType,
    input: &str,
    expected: &str,
) {
    assert_transform_with_syntax(syntax(), config, file, source_type, input, expected);
}

fn assert_transform_with_syntax(
    syntax: Syntax,
    config: &IsographProjectConfig,
    file: &str,
    source_type: SourceType,
    input: &str,
    expected: &str,
) {
    let is_module = match source_type {
        SourceType::Module => true,
        SourceType::Script => false,
    };
    test_transform(
        syntax,
        is_module.wrap_some(),
        |_| {
            let unresolved = Mark::new();
            (
                resolver(unresolved, Mark::new(), true),
                compile_iso_literal_visitor(
                    config,
                    Path::new(file),
                    Path::new(ROOT_DIR),
                    SyntaxContext::empty().apply_mark(unresolved),
                ),
            )
        },
        input,
        expected,
    );
}

fn transform_errors(input: &str) -> Vec<String> {
    transform_errors_in(FILE, input)
}

/// Transforms `input` as the module `file` and returns the messages of the errors it emits.
/// Asserts that the transform left the program unchanged.
fn transform_errors_in(file: &str, input: &str) -> Vec<String> {
    transform_errors_in_project(ROOT_DIR, file, input)
}

fn transform_errors_in_project(root_dir: &str, file: &str, input: &str) -> Vec<String> {
    let (program, transformed, errors) = transform(syntax(), root_dir, file, input);
    assert_eq!(transformed, program);
    errors
}

/// Returns the program before and after the transform, and the messages of the
/// errors it emits.
fn transform(
    syntax: Syntax,
    root_dir: &str,
    file: &str,
    input: &str,
) -> (Program, Program, Vec<String>) {
    let config = no_output_directory();
    let mut programs = None;
    let diagnostics = Tester::new()
        .errors(|cm, handler| {
            HANDLER.set(handler.reference(), || {
                let source_file = cm.new_source_file(
                    FileName::Real(PathBuf::from("input.js")).to(),
                    input.to_string(),
                );
                let module = parse_file_as_module(
                    source_file.reference(),
                    syntax,
                    EsVersion::latest(),
                    None,
                    &mut vec![],
                )
                .expect("the test input is valid JavaScript");
                let unresolved = Mark::new();
                let program =
                    Program::Module(module).apply(resolver(unresolved, Mark::new(), true));
                let transformed = program.clone().apply(compile_iso_literal_visitor(
                    config.reference(),
                    Path::new(file),
                    Path::new(root_dir),
                    SyntaxContext::empty().apply_mark(unresolved),
                ));
                programs = (program, transformed).wrap_some();
            });
            ().wrap_err::<()>()
        })
        .expect_err("returning Err from the closure yields the emitted diagnostics");
    let (program, transformed) = programs.expect("the closure sets the programs");
    let errors = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message())
        .collect();
    (program, transformed, errors)
}

#[derive(serde::Deserialize)]
struct Example {
    source: String,
    ignored: Vec<String>,
    mistakes: Vec<String>,
}

struct Templates(Vec<String>);

impl Visit for Templates {
    fn visit_tpl_element(&mut self, element: &TplElement) {
        self.0.push(element.raw.to_string());
    }
}

#[test]
fn the_examples_of_calls_are_replaced_or_have_their_mistakes() {
    let examples = serde_json::from_str::<Vec<Example>>(include_str!(
        "../../iso_calls/tests/fixtures/iso_calls.json"
    ))
    .expect("the fixture is a list of examples");
    for example in examples {
        let (_, program, errors) = transform(
            Syntax::Typescript(TsSyntax::default()),
            ROOT_DIR,
            FILE,
            example.source.as_str(),
        );
        assert_eq!(errors, example.mistakes, "{}", example.source);
        if example.mistakes.is_empty() {
            let mut templates = Templates(Vec::new());
            program.visit_with(&mut templates);
            assert_eq!(templates.0, example.ignored, "{}", example.source);
        }
    }
}

#[test]
fn a_called_field_literal_becomes_its_argument() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        r#"
import { iso } from "@iso";
export const HomeRoute = iso(`
  field Root.HomeRoute @component {
    pets {
      id
    }
  }
`)(function HomeRouteComponent(iso) {
  return iso("Render");
});
"#,
        r#"
import { iso } from "@iso";
export const HomeRoute = function HomeRouteComponent(iso) {
  return iso("Render");
};
"#,
    );
}

#[test]
fn a_pointer_literal_is_an_error() {
    let errors = transform_errors("export const p = iso(`pointer Root.p to Pet { id }`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'."]
    );
}

#[test]
fn a_loadable_in_a_module_becomes_a_hoisted_import() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        r#"
function test() {
  const a = iso(`fn() => HomeRoute`);
}
"#,
        r#"
import _loadable__ec89c1d503b6a7b9 from "../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

function test() {
  const a = _loadable__ec89c1d503b6a7b9;
}
"#,
    );
}

#[test]
fn the_folder_of_a_loadable_is_the_hash_of_its_text() {
    let folders = serde_json::from_str::<BTreeMap<String, String>>(include_str!(
        "../../typescript_artifacts/tests/fixtures/loadable_folders.json"
    ))
    .expect("the fixture maps texts to folders");
    for (text, folder) in folders.reference() {
        assert_transform(
            no_output_directory().reference(),
            FILE,
            SourceType::Module,
            format!("const a = iso(`{text}`);").as_str(),
            format!(
                "import _loadable__{folder} from \"../../__isograph/loadables/{folder}/loadable.ts\";\nconst a = _loadable__{folder};"
            )
            .as_str(),
        );
    }
}

#[test]
fn a_loadable_in_a_script_becomes_a_require_call() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Script,
        r#"
const { fragmentReference } = useLazyReference(
  iso(`fn() => HomeRoute`),
  {},
);
"#,
        r#"
const { fragmentReference } = useLazyReference(require("../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts").default, {});
"#,
    );
}

#[test]
fn a_loadable_inside_a_field_function_is_transformed() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        r#"
export const HomeRoute = iso(`
  field Root.HomeRoute @component {
    pets {
      id
    }
  }
`)(function HomeRouteComponent({ data }) {
  const { fragmentReference } = useImperativeReference(
    iso(`fn() => PetFavoritePhrase`),
  );
  return "Render";
});
"#,
        r#"
import _loadable__8b3c9465bb424237 from "../../__isograph/loadables/8b3c9465bb424237/loadable.ts";

export const HomeRoute = function HomeRouteComponent({ data }) {
  const { fragmentReference } = useImperativeReference(_loadable__8b3c9465bb424237);
  return "Render";
};
"#,
    );
}

#[test]
fn two_literals_of_one_loadable_produce_one_import() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        r#"
const a = iso(`fn() => HomeRoute`);
const b = iso(`fn() => HomeRoute`);
"#,
        r#"
import _loadable__ec89c1d503b6a7b9 from "../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9;
const b = _loadable__ec89c1d503b6a7b9;
"#,
    );
}

#[test]
fn the_artifact_is_under_the_output_directory() {
    assert_transform(
        config("src/generated").reference(),
        "/project/src/pages/Home.tsx",
        SourceType::Module,
        "const a = iso(`fn() => HomeRoute`);",
        r#"
import _loadable__ec89c1d503b6a7b9 from "../generated/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9;
"#,
    );
}

#[test]
fn the_path_of_the_artifact_has_no_unresolved_parent() {
    assert_transform(
        config("lib/../../gen").reference(),
        "/gen/File.tsx",
        SourceType::Module,
        "const a = iso(`fn() => HomeRoute`);",
        r#"
import _loadable__ec89c1d503b6a7b9 from "./__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9;
"#,
    );
}

#[test]
fn an_artifact_in_the_files_directory_gets_a_dot_slash_prefix() {
    assert_transform(
        no_output_directory().reference(),
        "/project/File.tsx",
        SourceType::Module,
        "const a = iso(`fn() => HomeRoute`);",
        r#"
import _loadable__ec89c1d503b6a7b9 from "./__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9;
"#,
    );
}

#[test]
fn an_artifact_below_the_file_gets_a_dot_slash_prefix() {
    assert_transform(
        config("src/generated").reference(),
        "/project/File.tsx",
        SourceType::Module,
        "const a = iso(`fn() => HomeRoute`);",
        r#"
import _loadable__ec89c1d503b6a7b9 from "./src/generated/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9;
"#,
    );
}

#[test]
fn a_called_entity_literal_becomes_undefined() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        r#"
iso(`entity Owner`)();
const a = iso(`
  entity Owner
`)();
"#,
        r#"
void 0;
const a = void 0;
"#,
    );
}

#[test]
fn a_called_entity_literal_with_a_backing_type_becomes_undefined() {
    assert_transform_with_syntax(
        Syntax::Typescript(TsSyntax::default()),
        no_output_directory().reference(),
        "/project/src/components/HomeRoute.ts",
        SourceType::Module,
        "export const Owner = iso(`entity Owner`)<{ readonly id: string }>();",
        "export const Owner = void 0;",
    );
}

#[test]
fn an_entity_literal_called_with_a_comparison_becomes_the_comparison() {
    assert_transform_with_syntax(
        Syntax::Typescript(TsSyntax::default()),
        no_output_directory().reference(),
        "/project/src/components/HomeRoute.ts",
        SourceType::Module,
        "export const Draft = iso(`entity Draft`)<DraftValue>((a, b) => a.id === b.id);",
        "export const Draft = (a, b) => a.id === b.id;",
    );
}

#[test]
fn a_called_entity_literal_in_a_script_becomes_undefined() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Script,
        "iso(`entity Owner`)();",
        "void 0;",
    );
}

#[test]
fn a_called_loadable_in_a_module_stays_a_call_of_the_import() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "const a = iso(`fn() => HomeRoute`)(id, iso(`fn() => Other`));",
        r#"
import _loadable__ec89c1d503b6a7b9 from "../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts";
import _loadable__9e013c88bbd51009 from "../../__isograph/loadables/9e013c88bbd51009/loadable.ts";

const a = _loadable__ec89c1d503b6a7b9(id, _loadable__9e013c88bbd51009);
"#,
    );
}

#[test]
fn a_called_loadable_in_a_script_stays_a_call_of_the_require() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Script,
        "const a = iso(`fn() => HomeRoute`)(id);",
        r#"
const a = require("../../__isograph/loadables/ec89c1d503b6a7b9/loadable.ts").default(id);
"#,
    );
}

#[test]
fn an_unknown_keyword_is_an_error() {
    let errors = transform_errors(
        r#"
export const HomeRoute = iso(`
  unknown Root.HomeRoute @component {
    pets {
      id
    }
  }
`)(function Test() {
  return 'Render';
});
"#,
    );
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'."]
    );
}

#[test]
fn an_unknown_keyword_before_field_text_is_an_error() {
    let errors = transform_errors("export const p = iso(`unknown fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'."]
    );
}

#[test]
fn a_keyword_joined_to_the_next_name_is_an_error() {
    for text in ["fieldx.y", "fnx"] {
        let errors = transform_errors(format!("export const p = iso(`{text}`)(f);").as_str());
        assert_eq!(
            errors,
            ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'."],
            "{text}"
        );
    }
}

#[test]
fn a_spread_supplies_the_field_function() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "const a = iso(`field Root.HomeRoute`)(...fields);",
        "const a = ((x) => x)(...fields);",
    );
}

#[test]
fn windows_paths_give_an_import_with_slashes() {
    let config = config(r"src\gen");
    test_transform(
        syntax(),
        true.wrap_some(),
        |_| {
            compile_iso_literal_visitor(
                config.reference(),
                Path::new(r"C:\project\src\pages\Home.tsx"),
                Path::new("C:/project"),
                SyntaxContext::empty(),
            )
        },
        "const a = iso(`fn() => HomeRoute`);",
        "import _loadable__ec89c1d503b6a7b9 from \"../gen/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts\";\nconst a = _loadable__ec89c1d503b6a7b9;",
    );
}

#[test]
fn a_drive_in_another_letter_case_is_the_same_drive() {
    let config = config(r"src\gen");
    test_transform(
        syntax(),
        true.wrap_some(),
        |_| {
            compile_iso_literal_visitor(
                config.reference(),
                Path::new(r"c:\project\src\pages\Home.tsx"),
                Path::new(r"C:\project"),
                SyntaxContext::empty(),
            )
        },
        "const a = iso(`fn() => HomeRoute`);",
        "import _loadable__ec89c1d503b6a7b9 from \"../gen/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts\";\nconst a = _loadable__ec89c1d503b6a7b9;",
    );
}

const ARTIFACT_PATH_UNAVAILABLE: &str = "Cannot compute the path from this file to the artifact of the function. root_dir and the file name must both be absolute.";

#[test]
fn a_file_on_another_drive_cannot_reach_the_artifact() {
    let errors = transform_errors_in_project(
        r"C:\project",
        r"D:\work\pages\Home.tsx",
        "const a = iso(`fn() => HomeRoute`);",
    );
    assert_eq!(errors, [ARTIFACT_PATH_UNAVAILABLE]);
}

#[test]
fn a_file_on_another_server_cannot_reach_the_artifact() {
    let errors = transform_errors_in_project(
        r"\\one\share",
        r"\\two\share\pages\Home.tsx",
        "const a = iso(`fn() => HomeRoute`);",
    );
    assert_eq!(errors, [ARTIFACT_PATH_UNAVAILABLE]);
}

#[test]
fn an_absolute_windows_output_directory_is_not_below_the_root_dir() {
    let config = config(r"C:\gen");
    test_transform(
        syntax(),
        true.wrap_some(),
        |_| {
            compile_iso_literal_visitor(
                config.reference(),
                Path::new(r"C:\project\src\Home.tsx"),
                Path::new(r"C:\project"),
                SyntaxContext::empty(),
            )
        },
        "const a = iso(`fn() => HomeRoute`);",
        "import _loadable__ec89c1d503b6a7b9 from \"../../gen/__isograph/loadables/ec89c1d503b6a7b9/loadable.ts\";\nconst a = _loadable__ec89c1d503b6a7b9;",
    );
}

#[test]
fn a_relative_windows_file_name_cannot_reach_the_artifact() {
    let errors = transform_errors_in_project(
        r"C:\project",
        r"src\pages\Home.tsx",
        "const a = iso(`fn() => HomeRoute`);",
    );
    assert_eq!(errors, [ARTIFACT_PATH_UNAVAILABLE]);
}

#[test]
fn a_relative_file_name_cannot_reach_the_artifact() {
    let errors = transform_errors_in("src/File.tsx", "const a = iso(`fn() => HomeRoute`);");
    assert_eq!(
        errors,
        [
            "Cannot compute the path from this file to the artifact of the function. root_dir and the file name must both be absolute."
        ]
    );
}

#[test]
fn a_struct_statement_is_removed() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "iso(`struct Cursor(String)`);\nconst a = 1;\nfunction f() {\n  iso(`struct Range(Number)`);\n}",
        "const a = 1;\nfunction f() {}",
    );
}

#[test]
fn a_struct_statement_that_is_the_body_of_another_statement_becomes_an_empty_block() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "if (x) iso(`struct Cursor(String)`);",
        "if (x) {}",
    );
}

#[test]
fn an_enum_statement_is_removed() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "iso(`  enum Size { Compact, Full }`);\nconst a = 1;",
        "const a = 1;",
    );
}

#[test]
fn an_enum_statement_that_is_the_body_of_another_statement_becomes_an_empty_block() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "if (x) iso(`enum Void {}`);",
        "if (x) {}",
    );
}
