# Watch mode fixture tests

This doc describes how Relay tests incremental compilation with fixtures, and specifies one end-to-end test for i2. The test changes files of a project and runs the `isograph` binary with the real OS watcher. The tests in `crates/isograph_cli/src/disk_change_tests.rs` cover the same changes without the watcher.

Relay paths are relative to the Relay checkout at commit `4a6b10a6ad8e`. i2 code and line numbers refer to commit `b881cf5ba`, so the code below has to be adapted to the current writer before it is built.

## How Relay tests incremental compilation

### No Relay fixture test runs the watch loop

Relay's fixture tests exercise incremental recompilation. They do not run watch mode. The harness calls `Compiler::build_with_changed_files` directly, and the harness config uses `FileSourceKind::WalkDir` (`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs:211`), for which `subscribe` is unimplemented:

```rust
// external relay/compiler/crates/relay-compiler/src/file_source.rs
            Self::External(_) | Self::WalkDir(_) => {
                unimplemented!(
                    "watch-mode (subscribe) is not available for non-watchman file sources."
                )
            }
```

One unit test runs the watch loop (`relay/compiler/crates/relay-compiler/src/compiler.rs:1077`). That test changes no file. The section "Other Relay tests of watch or incremental behavior" quotes it.

### Fixture format

One `.input` file holds a whole project. The `project-fixture` crate defines the format:

```rust
// external relay/compiler/crates/project-fixture/src/lib.rs
pub enum FileChange {
    Change(String),
    Delete,
}

/// A file format that supports encoding multiple files in a directory as a
/// single file. Useful for encoding a multi-file setup as input into a
/// compiler test.
///
/// Inspired by rust-analyzer's fixture format:
/// https://github.com/rust-lang/rust-analyzer/blob/d3cc3bc00e310ff49268ce0c593eaa6bf4724bbd/crates/test-utils/src/fixture.rs
///
/// ## Format
///
/// Files are defined with `//- filename`:
/// ```text
/// //- foo.js
/// content of foo.js
/// //- bar.js
/// content of bar.js
/// ```
///
/// File changes (for incremental compilation tests) are defined with `//-++ filename`:
/// ```text
/// //-++ foo.js
/// updated content of foo.js
/// ```
///
/// File deletions are defined with `//-xx filename`:
/// ```text
/// //-xx bar.js
/// ```
/// Deletions have no content body — just the path.
pub struct ProjectFixture {
    // Relative path to file contents
    files: FnvHashMap<PathBuf, String>,
    // Relative path to file change (update or deletion)
    file_changes: FnvHashMap<PathBuf, FileChange>,
}
```

`ProjectFixture::deserialize` (`relay/compiler/crates/project-fixture/src/lib.rs:81`) reads the file line by line. A line that starts with `//- ` opens a file, `//-++ ` opens a changed file, and `//-xx ` names a deleted file. A fixture has one set of changes. The format has no way to express a second set of changes that follows the first.

`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration/fixtures/` holds 443 `.input` files and 443 `.expected` files. 51 of the inputs contain `//-++` or `//-xx`, and 6 contain `//-xx`. 10 of the 51 are `.invalid.input` fixtures whose expected output is a compiler error. This is one of the 51, in full:

```text
//- foo.js
graphql`
  query fooQuery {
     me { name }
  }`;

//- bar.js
graphql`
  query barQuery {
     me { name }
  }`;

//- relay.config.json
{
   "language": "typescript",
   "schema": "./schema.graphql"
}

//- schema.graphql
type Query { me: User }
type User { name: String }

//-xx bar.js
```

### Discovery and the test harness

A proc macro reads the fixture directory at compile time and emits one `#[tokio::test]` per `.input` file. The test root is three lines of code:

```rust
// external relay/compiler/crates/relay-compiler/tests/relay_compiler_integration_test.rs
mod relay_compiler_integration;

use relay_compiler_integration::transform_fixture;

fixture_tests::fixture_tests!("relay_compiler_integration");
```

`fixture_tests!` (`relay/compiler/crates/fixture-tests-macros/src/lib.rs:44`) calls `read_test_cases` (line 148) and then emits this for each case:

```rust
// external relay/compiler/crates/fixture-tests-macros/src/lib.rs
fn test_code(name: &str, test_name: &str, input: &str, expected: Option<&str>) -> String {
    let input_path = format!("{name}/fixtures/{input}");
    let expected_file = expected.map_or_else(
        || {
            Path::new(input)
                .with_extension(EXPECTED_EXTENSION)
                .to_string_lossy()
                .into_owned()
        },
        str::to_string,
    );
    let expected_path = format!("{name}/fixtures/{expected_file}");
    let expected_content = match expected {
        Some(_) => format!("include_str!({expected_path:?})"),
        None => "\"\"".to_string(),
    };
    format!(
        "#[::tokio::test]
async fn {test_name}() {{
    let input = include_str!({input_path:?});
    let expected = {expected_content};
    ::fixture_tests::test_fixture(transform_fixture, file!(), {input:?}, {expected_path:?}, input, expected).await;
}}
"
    )
}
```

Relay also keeps an older path. `relay/scripts/update-fixtures.sh` runs the binary `fixture_tests_bin` (`relay/compiler/crates/fixture-tests/src/main.rs`) over the 110 directories listed in `relay/compiler/fixture_dirs.txt` (line 38 is this directory). The binary writes the `*_test.rs` file and a placeholder `.expected` for each new input (`main.rs:95`). CI runs the script and then fails if the working tree changed (`relay/.github/workflows/ci.yml:184-191`).

### How the changes reach the compiler

`transform_fixture` is the function every generated test calls:

```rust
// external relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs
pub async fn transform_fixture(fixture: &Fixture<'_>) -> Result<String, String> {
    let project_fixture = ProjectFixture::deserialize(fixture.content);
    let has_extra_artifacts = !fixture.content.contains("%without_extra_artifacts%");

    if project_fixture.file_changes().is_empty() {
        return transform_project_fixture_with_extra_artifacts(
            &project_fixture,
            has_extra_artifacts,
        )
        .await;
    }

    let incremental_result =
        transform_project_fixture_with_extra_artifacts(&project_fixture, has_extra_artifacts).await;
    let full_result = transform_project_fixture_with_extra_artifacts(
        &project_fixture.with_file_changes_applied(),
        has_extra_artifacts,
    )
    .await;

    if incremental_result == full_result {
        return incremental_result;
    }

    let incremental_string = match incremental_result {
        Ok(incremental_result) => incremental_result,
        Err(incremental_error) => incremental_error,
    };
    let full_string = match full_result {
        Ok(full_result) => full_result,
        Err(full_error) => full_error,
    };

    Err(format!(
        "INCREMENTAL COMPILATION BUG DETECTED!\n\nIncremental and full results differ!\n\nIncremental:\n{}\n\nFull:\n{}\n",
        incremental_string, full_string
    ))
}
```

`transform_project_fixture_with_extra_artifacts` (lines 93-198) creates a real temp directory (`TestDir::new()`, line 99), writes the fixture's files into it (line 101), finds the config (line 109), and runs a full build (line 120). For a fixture with changes it then writes the changes to disk, pushes the list of changed paths into the compiler state by hand, and calls the incremental build:

```rust
// external relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs
        let compiler = Compiler::new(Arc::clone(&config), Arc::new(ConsoleLogger));
        let compiler_result = compiler.compile().await;

        match compiler_result {
            Ok(mut state) => {
                // If there are file changes, apply them and do an incremental rebuild
                if has_file_changes {
                    // Write file changes to disk
                    project_fixture.flush_file_changes_to_dir(test_dir.path());

                    // Build the list of changed files for the compiler
                    let changed_files: Vec<File> = project_fixture
                        .file_changes()
                        .iter()
                        .map(|(path, change)| File {
                            name: path.clone(),
                            exists: match change {
                                FileChange::Change(_) => true,
                                FileChange::Delete => false,
                            },
                        })
                        .collect();

                    // Push file changes to compiler state
                    state.pending_file_source_changes.write().unwrap().push(
                        FileSourceResult::WalkDir(WalkDirFileSourceResult {
                            files: changed_files,
                            resolved_root: config.root_dir.clone(),
                        }),
                    );

                    // Do incremental build
                    let incremental_result = compiler.build_with_changed_files(&mut state).await;
```

The harness panics when the initial build of a fixture with changes fails (line 173). A fixture therefore cannot start from a project with an error and fix that error in its change set.

`build_with_changed_files` is a public method of the production `Compiler`. Its doc comment says why it is public:

```rust
// external relay/compiler/crates/relay-compiler/src/compiler.rs
    /// Exposed for testing.
    ///
    /// Perform an incremental build using an existing compiler state.
    ///
    /// This method is useful for testing incremental compilation. The caller should:
    /// 1. Push file source changes to `compiler_state.pending_file_source_changes`
    /// 2. Call this method to merge changes and rebuild
    pub async fn build_with_changed_files(&self, compiler_state: &mut CompilerState) -> Result<()> {
```

### What is asserted

A fixture with changes gets two assertions.

- `transform_fixture` compares the output of the incremental build with the output of a full build of a second project that `with_file_changes_applied()` produces (lines 53-78 above). When the two strings differ, the test fails with `INCREMENTAL COMPILATION BUG DETECTED!`.
- `test_fixture` (`relay/compiler/crates/fixture-tests/src/lib.rs:114`) then compares the output with the `.expected` file.

The output string is built by `format_successful_output` (lines 246-268). The string is every generated file in `//-++ path` form, with `@generated` replaced by `<auto-generated>` (line 261), followed by `Artifact Map:` and the debug print of `state.artifacts` (line 266). When the compile fails, the output is the error text with the temp directory replaced by `<TEST_DIR>` (line 275).

### How expected output is stored and updated

The `.expected` file sits next to the `.input` file. It holds `==== INPUT ====`, the input, `==== OUTPUT ====` (or `==== ERROR ====`), and the output. `assert_file_contains` compares and updates:

```rust
// external relay/compiler/crates/fixture-tests/src/lib.rs
pub fn assert_file_contains(actual: &str, expected_file_path: PathBuf, expected: &str) {
    if actual != expected {
        {
            let _guard = LOCK.lock();
            print_diff::print_diff(expected, actual);
        }

        if env::var_os("UPDATE_SNAPSHOTS").is_some() {
            File::create(&expected_file_path)
                .unwrap_or_else(|e| {
                    panic!(
                        "Unable to create {} due to error: {:?}",
                        expected_file_path.display(),
                        e
                    )
                })
                .write_all(actual.as_bytes())
                .unwrap();
        } else {
            panic!(
                "Snapshot did not match. Run with UPDATE_SNAPSHOTS=1 to update.\nIf using Buck you can use `buck test <YOUR_TEST_TARGET> -- --env UPDATE_SNAPSHOTS=1"
            );
        }
    }
}
```

A person who changes compiler output runs the tests with `UPDATE_SNAPSHOTS=1` and commits the rewritten `.expected` files.

### Other Relay tests of watch or incremental behavior

The watch loop has one unit test. It uses a file source kind that exists in the production config enum for tests (`FileSourceKind::Test(TestFileSourceConfig)`, `relay/compiler/crates/relay-compiler/src/config.rs:436-496`). The test sends a reload request and checks that setup ran twice. `TestFileSourceConfig::notify` and `send_event` (config.rs:482, 487), which would deliver a file change to the loop, have no caller in the repository.

```rust
// external relay/compiler/crates/relay-compiler/src/compiler.rs
    #[tokio::test]
    async fn reload_request_reruns_watch_setup() {
        let root = tempfile::tempdir().expect("should create root dir");
        fs::create_dir(root.path().join("src")).expect("should create src dir");
        for (path, content) in [
            (
                "relay.config.json",
                r#"{"sources": {"src": "test"}, "projects": {"test": {"schema": "schema.graphql", "language": "typescript"}}, "noSourceControl": true}"#,
            ),
            ("schema.graphql", "type Query { greeting: String }"),
            ("src/foo.ts", "graphql`query fooQuery { greeting }`;"),
        ] {
            fs::write(root.path().join(path), content).expect("should write test file");
        }

        let mut config = Config::search(root.path()).expect("should load config");
        config.file_source_config = FileSourceKind::Test(TestFileSourceConfig::new());
        let (setup_runs_sender, mut setup_runs) = mpsc::unbounded_channel();
        config.initialize_resources = Some(Box::new(move || {
            setup_runs_sender
                .send(())
                .expect("test should receive setup runs");
        }));
        let compiler = Compiler::new(Arc::new(config), Arc::new(NoopPerfLogger));

        // Requested before the first build, so the build loop must keep the
        // request until the first build is done.
        let reload_requests = Notify::new();
        reload_requests.notify_one();

        let setup_ran_twice = async {
            setup_runs.recv().await;
            setup_runs.recv().await;
        };
        tokio::select! {
            result = compiler.watch_with_reload_requests(Some(&reload_requests)) => {
                panic!("watch should not exit: {result:?}");
            }
            result = tokio::time::timeout(Duration::from_secs(60), setup_ran_twice) => {
                result.expect("the reload request should run the watch setup again");
            }
        }
    }
}
```

`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration/rsc_contract_tests.rs` uses the same harness without snapshots. Each test reads a fixture from `rsc_fixtures/` (12 inputs, no `.expected` files, no change markers) and asserts substrings of the output:

```rust
// external relay/compiler/crates/relay-compiler/tests/relay_compiler_integration/rsc_contract_tests.rs
#[tokio::test]
async fn client_rsc_resolver_unsupported() {
    let input = include_str!("rsc_fixtures/client_rsc_resolver_unsupported.input");
    let project = graphql_test_helpers::ProjectFixture::deserialize(input);
    let output = transform_project_fixture(&project)
        .await
        .expect("the compiler diagnostic should be rendered");
    assert!(output.contains(
        "Operation `ClientRscResolverQuery` reaches a server-resolved field, but client-rooted execution of that field is not supported here."
    ));
}
```

`relay/compiler/crates/dependency-analyzer/tests/ir.rs` tests the function that decides which definitions an incremental build must rebuild. Its 26 fixtures in `tests/ir/fixtures/` are snapshot tests. The first line of a fixture lists the changed definitions, and a `%extensions%` section lists schema changes (`# Enum: TestEnum`). The expected output is the sorted list of affected definitions. The file carries the comment `// TODO: Test without using snapshot tests` (line 85) and four plain `#[test]` functions that assert facts.

`relay/compiler/crates/schema-diff/tests/diff_schema_tests.rs` has 91 unit tests that classify a schema change (for example `SchemaChangeSafety::SafeWithIncrementalBuild`). `relay/compiler/crates/relay-compiler/src/compiler_state.rs` has unit tests of `merge_file_source_changes` (line 936), for example `merge_changed_pending_sources_skips_only_unchanged_files_that_were_not_pending`.

## Upstream isograph

Upstream isograph has no watch test and no incremental test. Its only fixture tests are parser snapshots: `isograph/crates/isograph_fixture_tests/src/main.rs` reads `*.input.js` files from `isograph/crates/isograph_lang_parser/fixtures/` and writes `.output` files, and CI fails when the generated files differ. That pattern is a snapshot test, which the i2 rules ban, so this doc takes nothing from it.

## End-to-end test

This test goes in `crates/ts_graphql_react_isograph_cli/tests/cli.rs`. It uses `Daemon.log` and `LogFollow::await_containing` from `refactors/pending/no-poll-in-tests.md`, which has not landed. `await_containing` reads forward and consumes lines, so the three waits below match three different log lines in order.

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
const HOME_ROUTE: &str = "export const Query = iso(`entity Query`);\nexport const id = iso(`field Query.id`)(() => null);\nexport const HomeRoute = iso(`field Query.HomeRoute => { id }`)(() => null);\niso(`entrypoint Query.HomeRoute`)\n";
const SELECTS_NOPE: &str = "export const Other = iso(`field Query.Other => { nope }`)(() => null);\n";

#[test]
fn watch_writes_the_artifact_folder_and_recompiles_after_each_change() {
    let mut daemon =
        Daemon::start_watch(r#"{"source_files":["src/**/*.ts"],"output_directory":"src"}"#);
    let src = daemon.dir.path().join("src");
    std::fs::create_dir_all(src.reference()).expect("a test can create src");
    std::fs::write(src.join("Home.ts"), HOME_ROUTE).expect("a test can write Home.ts");
    daemon.log.await_containing("artifacts written");
    assert!(src.join("__isograph/iso.ts").is_file());
    assert!(src.join("__isograph/tsconfig.json").is_file());
    std::fs::write(src.join("Other.ts"), SELECTS_NOPE).expect("a test can write Other.ts");
    daemon.log.await_containing(r#""errors":1"#);
    std::fs::remove_file(src.join("Other.ts")).expect("the test wrote Other.ts");
    daemon.log.await_containing(r#""errors":0"#);
}
```

The `"errors":N` text is the existing `compiled` log line (`crates/isograph_cli/src/compile.rs:65`). The test needs one production change.

### Log line after a successful artifact write

The test must wait until the files are on disk. `perform` logs nothing when `write_artifacts` succeeds. `no-poll-in-tests.md` sets the precedent of a production log line that a test waits on ("Intern is a log line").

Before:

```rust
// from crates/isograph_cli/src/daemon.rs
        IsographEffect::WriteArtifacts(write) => {
            let folder = write.folder.clone();
            crate::write_artifacts::write_artifacts(*write).unwrap_or_else(|error| {
                tracing::error!(%error, "could not write the artifacts");
                let _ = event_tx.send(
                    crate::event::InternalEvent::ArtifactFilesRead(
                        crate::write_artifacts::read_artifact_files(folder.reference()),
                    )
                    .to(),
                );
            });
            ControlFlow::Continue(())
        }
```

After:

```rust
// from crates/isograph_cli/src/daemon.rs
        IsographEffect::WriteArtifacts(write) => {
            let folder = write.folder.clone();
            crate::write_artifacts::write_artifacts(*write).map_or_else(
                |error| {
                    tracing::error!(%error, "could not write the artifacts");
                    let _ = event_tx.send(
                        crate::event::InternalEvent::ArtifactFilesRead(
                            crate::write_artifacts::read_artifact_files(folder.reference()),
                        )
                        .to(),
                    );
                },
                |()| tracing::info!(folder = %folder.0.display(), "artifacts written"),
            );
            ControlFlow::Continue(())
        }
```

## Open decisions

- Whether the daemon should log "artifacts written" so that the end-to-end test can wait for the files.

## Not verified

- No Relay test was run. The description of Relay comes from reading the source at the commit named above.
- The end-to-end test was run with the existing `poll` helper in place of `LogFollow`, because `no-poll-in-tests.md` has not landed. It was not run on Linux or Windows.
