use std::path::Path;
use std::process::{Command, Output};

fn isograph_test_plugin(directory: &Path, args: &[&str]) -> Output {
    let home = directory.join("home");
    std::fs::create_dir_all(home.as_path()).expect("a test can create its private HOME");
    Command::new(env!("CARGO_BIN_EXE_isograph-test-plugin"))
        .args(args)
        .current_dir(directory)
        .env("HOME", home.as_path())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .env("NO_COLOR", "1")
        .output()
        .expect("the binary runs")
}

fn project(config: &str) -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("a test can create a temp directory");
    std::fs::write(directory.path().join("isograph.config.json"), config)
        .expect("a test can write a config file");
    directory
}

#[test]
fn start_prints_every_error_of_the_config() {
    let project = project(
        r#"{ "source_files": ["/a"], "plugins": { "other": {}, "test": { "file": "a.txt", "a": 1 } } }"#,
    );
    let start = isograph_test_plugin(project.path(), &["start"]);
    assert_eq!(start.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(start.stderr.as_slice());
    let errors = stderr
        .lines()
        .filter(|line| line.contains("isograph.config.json:1:"));
    assert_eq!(errors.count(), 3, "{stderr}");
}

#[test]
fn the_config_can_name_the_test_plugin() {
    let project = project(r#"{ "source_files": [], "plugins": { "test": { "file": "a.txt" } } }"#);
    let directory = project.path();
    std::fs::write(directory.join("a.txt"), "").expect("a test can write a file");
    let errors = isograph_test_plugin(directory, &["errors"]);
    isograph_test_plugin(directory, &["stop", "--force"]);
    assert_eq!(
        (
            String::from_utf8_lossy(errors.stdout.as_slice()).as_ref(),
            String::from_utf8_lossy(errors.stderr.as_slice()).as_ref(),
            errors.status.success(),
        ),
        ("0 errors\n", "", true)
    );
}
