use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use prelude::Postfix;

/// Runs the binary with its lock and its log in `directory`.
fn isograph_graphql(directory: &Path, arguments: &[&str]) -> Output {
    let home = directory.join("home");
    std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
    Command::new(env!("CARGO_BIN_EXE_isograph-graphql"))
        .args(arguments)
        .current_dir(directory)
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output()
        .expect("the binary runs")
}

fn port_file(folder: &Path) -> Option<PathBuf> {
    std::fs::read_dir(folder)
        .expect("the folder exists")
        .map(|entry| entry.expect("the entry is readable").path())
        .find_map(|path| {
            if path.is_dir() {
                port_file(path.reference())
            } else {
                path.extension()
                    .is_some_and(|extension| extension == "port")
                    .to_option()
                    .map(|()| path)
            }
        })
}

#[test]
fn the_error_of_another_build_names_this_executable() {
    let directory = tempfile::tempdir().expect("a test can create a temp directory");
    let directory = directory.path();
    std::fs::write(
        directory.join("isograph.config.json"),
        r#"{ "source_files": [] }"#,
    )
    .expect("a test can write a config file");
    isograph_graphql(directory, &["start"]);
    let path = port_file(directory).expect("the daemon wrote its port file");
    let text = std::fs::read_to_string(path.reference()).expect("the port file is UTF-8");
    let mut port_file =
        serde_json::from_str::<serde_json::Value>(text.as_str()).expect("the port file is JSON");
    port_file["build"] = "another-build".to();
    std::fs::write(path, port_file.to_string()).expect("a test can write the port file");
    let errors = isograph_graphql(directory, &["errors"]);
    isograph_graphql(directory, &["stop", "--force"]);
    let message = String::from_utf8_lossy(errors.stderr.as_slice());
    assert!(
        message.contains("Run `isograph-graphql restart --config "),
        "{message}"
    );
}

#[test]
fn a_schema_compiles_to_the_expected_declarations() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let directory = tempfile::tempdir().expect("a test can create a temp directory");
    let directory = directory.path();
    std::fs::write(
        directory.join("isograph.config.json"),
        r#"{ "source_files": ["*.ts"], "plugins": { "graphql": { "schema": "schema.graphql" } } }"#,
    )
    .expect("a test can write a config file");
    for file in ["schema.graphql", "scalars.ts"] {
        std::fs::copy(fixtures.join(file), directory.join(file))
            .expect("a test can copy a fixture");
    }
    let output = isograph_graphql(directory, &["compile"]);
    isograph_graphql(directory, &["stop", "--force"]);
    assert_eq!(
        (
            String::from_utf8_lossy(output.stdout.as_slice()).as_ref(),
            String::from_utf8_lossy(output.stderr.as_slice()).as_ref(),
            output.status.success(),
        ),
        ("0 errors\n", "", true)
    );
    let read = |path: PathBuf| std::fs::read_to_string(path).expect("the file is UTF-8");
    assert_eq!(
        read(directory.join("__isograph/sources/graphql.iso")),
        read(fixtures.join("graphql.iso"))
    );
}
