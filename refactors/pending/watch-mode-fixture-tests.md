# Watch mode fixture tests

This doc describes how Relay tests incremental compilation with fixtures, and specifies tests for i2 that cover the same ground under i2's test rules. The i2 tests are a `#[cfg(test)]` module in `isograph_cli` that applies file changes to a project on disk, lets the daemon state settle, asserts facts, and then checks that a daemon restarted on the same directory reports the same errors and changes no artifact. One end-to-end test runs the same kind of sequence through the real OS watcher and the `isograph` binary.

Relay paths are relative to the Relay checkout at commit `4a6b10a6ad8e`. i2 line numbers refer to commit `b881cf5ba`.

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

## What i2 has today

- `crates/isograph_cli/src/watch.rs:650` has a test module with a `Harness` on a temp directory. Each test passes one `SourceFileEvent` to `watch::apply` and asserts what the database holds. These tests use a host language that produces no artifacts, and they never fire the compile timer.
- `crates/isograph_cli/src/compile.rs:444` (`mod generation_tests`) builds a state from `DiskChanged` events, calls `compile` or `handle` with the timer event, and asserts the `WriteArtifacts` effect. The files exist only in the database. Nothing is written to disk and nothing restarts.
- `crates/isograph_cli/src/state.rs` tests which events arm which timers and that a superseded timer returns no effects.
- `crates/isograph_cli/src/write_artifacts.rs` tests `write_artifacts` and `read_artifact_files` on a temp directory.
- `crates/ts_graphql_react_isograph_cli/tests/cli.rs` starts the binary with the real watcher in three tests. They assert log lines and semantic tokens. No test in that file sets `output_directory`, removes or renames a source file, or reads the artifact folder.

Two facts about current behavior shape the design.

- The artifact set does not depend on the source files. `TProfile::HostLanguage::generate_artifacts()` takes no arguments (`crates/isograph_compiler/src/host_language.rs:81`) and the TypeScript implementation returns `iso.ts` and `tsconfig.json` (`crates/typescript_artifacts/src/lib.rs:19-28`). `refactors/pending/artifact-generation.md` changes that. Until it lands, the compiler errors are the only output that varies with the source.
- A compile runs only when the compile debounce timer fires, and only an applied `DiskChanged` arms that timer (`crates/isograph_cli/src/state.rs:338`). A daemon that boots on a directory with no matching source file never compiles.

## Design

Each decision states what Relay does, then the option this doc holds.

### What the tests run

Relay skips the watch loop and calls the incremental build with a hand-built list of changed paths (`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs:130-151`).

The i2 module tests do the equivalent. They skip the OS watcher and the timers. A test performs a file operation on disk and passes the corresponding `SourceFileEvent` to `watch::apply`, which is the function `serve` calls with what the watcher sends (`crates/isograph_cli/src/daemon.rs:119`). The harness passes every event `apply` posts to `handle`, then passes the `TimerFired` event of every returned `Timer` effect to `handle`, then runs every returned `WriteArtifacts` effect with `write_artifacts`. Everything from `SourceFileEvent` to the bytes in the artifact folder is production code. The harness does not model which notify event the OS produces for a file operation, and it does not model the 100 ms debounce.

This doc adds one end-to-end test that has no Relay counterpart. It runs the binary with the real watcher. The reason is that the mapping from notify events to `SourceFileEvent` is i2 code (`categorize_and_filter_events`, `crates/isograph_cli/src/watch.rs:296`) that the module tests skip. A trial of that test found a lost file removal (see "Watcher fix").

### A real directory

Relay writes the fixture into a real temp directory (`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs:99-101`). i2 does the same with `tempfile::TempDir`, as the `Harness` in `watch.rs` does. `apply` reads file text from disk, and the restart check needs the artifact folder on disk.

### Inputs are Rust values

Relay parses a `//- ` fixture file (`relay/compiler/crates/project-fixture/src/lib.rs:81-131`).

i2 tests pass `&[(&str, &str)]` (path and text) and `&[FileOperation]`. The source files these tests need are one to four lines long, and the existing tests already hold such files in string constants (`HOME_ROUTE` at `crates/isograph_cli/src/compile.rs:459`). A fixture file format would add a parser and a way to discover files, and the only reader of both would be this module. The i2 rule "Fixtures are inputs only" permits input files, so this choice does not follow from a rule. "Open decisions" lists it.

### Several change sets

A Relay fixture has one change set (`relay/compiler/crates/project-fixture/src/lib.rs:60-65`).

An i2 test calls `change` any number of times. Each call is one burst that settles before the next. The existing i2 tests break a file and then fix it (`a_parse_error_writes_nothing_until_it_is_fixed`, `crates/isograph_cli/src/compile.rs:588`), and that shape needs two bursts. Starting from a project that has errors is also allowed. Relay's harness panics in that case (line 173).

### Assertions are facts

Relay compares the whole output with a checked-in `.expected` file (`relay/compiler/crates/fixture-tests/src/lib.rs:190-214`).

i2 tests assert facts about `Settled`: the path and message of each compiler error, the artifact paths written, and the artifact paths deleted. There is no `.expected` file and no update command. "Rules that conflict with Relay's approach" states what this loses.

### The restart check

Relay compares the incremental output with a full build of a second directory that holds the fixture with its changes applied, and fails when the two output strings differ (`relay/compiler/crates/relay-compiler/tests/relay_compiler_integration.rs:53-78`).

i2 keeps the comparison and changes how the second build is made. After boot and after every burst, the harness boots a second daemon state on the same directory and asserts two things. The second state reports the same `project_errors` as the first. The second state's compile writes no artifact and deletes none. The statement to the user is "restarting the daemon changes nothing".

The reasons for the deviation are these. The test does not need its own record of which files exist after the changes, because the disk is that record. The error reports hold absolute paths, and one directory means the two sides can be compared with `==` without path rewriting. The check runs after every burst without any code in the test.

The check has limits. When the project has errors, neither state writes artifacts, so only the errors are compared. Relay has the same limit: an `.invalid` fixture compares error text. When no source file exists, the restarted state never compiles, so the artifact half of the check cannot fail. A defect that makes the incremental build and the full build wrong in the same way passes the check; the fact assertions exist for that case.

### No discovery macro

Relay generates one test per fixture file with a proc macro (`relay/compiler/crates/fixture-tests-macros/src/lib.rs:44`). i2 tests are plain `#[test]` functions, so the test runner discovers them. No macro and no code generator are added.

### Where the code lives

Relay makes test entry points part of the production API: `build_with_changed_files` is `pub` and documented as "Exposed for testing." (`relay/compiler/crates/relay-compiler/src/compiler.rs:119`), and `FileSourceKind::Test` is a variant of the production config enum (`relay/compiler/crates/relay-compiler/src/config.rs:436`).

The i2 rule "An API only tests call should not exist" forbids both. The harness is a `#[cfg(test)]` module inside `isograph_cli`, `crates/isograph_cli/src/disk_change_tests.rs`. It needs `IsographState::new`, `compile_input`, `project_errors`, `ProjectGlobs`, `write_artifacts`, and `read_artifact_files`, which are all `pub(crate)`. The `crates/tests` crate could call them only if they became `pub` for the tests' benefit.

The harness adds no production API. It needs one prefactor: the boot scan is inline in `watch::start`, which also starts the OS watcher. The prefactor extracts the scan into `boot_scan`, which `start` calls. The harness calls `boot_scan` too.

## Prefactor: `boot_scan`

Before:

```rust
// from crates/isograph_cli/src/watch.rs
    let mut paths = Vec::new();
    visit_dirs_skipping_isograph(
        config_directory.reference(),
        globs.reference(),
        &mut |entry| {
            paths.push(entry.path());
        },
    );
    let boot: Vec<SourceFileEvent> = paths
        .into_iter()
        .filter_map(|path| {
            categorize_file(path.reference(), globs.reference(), config_path).and_then(|kind| {
                match kind {
                    ChangedFileKind::File => {
                        (SourceEventKind::CreateOrModify(path), ChangedFileKind::File).wrap_some()
                    }
                    _ => None,
                }
            })
        })
        .collect();
    info!(n = boot.len(), "scan finished");
    StartedWatcher {
        watcher: Watcher {
            _debouncer: debouncer,
        },
        boot,
    }
    .wrap_ok()
}
```

After:

```rust
// from crates/isograph_cli/src/watch.rs
    let boot = boot_scan(config_path, config_directory.reference(), globs.reference());
    info!(n = boot.len(), "scan finished");
    StartedWatcher {
        watcher: Watcher {
            _debouncer: debouncer,
        },
        boot,
    }
    .wrap_ok()
}

/// A `CreateOrModify` for every file under `config_directory` that matches the globs.
pub(crate) fn boot_scan(
    config_path: &Path,
    config_directory: &Path,
    globs: &ProjectGlobs,
) -> Vec<SourceFileEvent> {
    let mut paths = Vec::new();
    visit_dirs_skipping_isograph(config_directory, globs, &mut |entry| {
        paths.push(entry.path());
    });
    paths
        .into_iter()
        .filter_map(|path| {
            categorize_file(path.reference(), globs, config_path).and_then(|kind| match kind {
                ChangedFileKind::File => {
                    (SourceEventKind::CreateOrModify(path), ChangedFileKind::File).wrap_some()
                }
                _ => None,
            })
        })
        .collect()
}
```

The body of `boot_scan` is the removed statements, copied. The delta is that `config_directory` and `globs` are parameters of type `&Path` and `&ProjectGlobs` in place of the locals `config_directory: PathBuf` and `globs: ProjectGlobs`, so the `.reference()` calls on them go away. `start` is the production caller. The log line stays in `start`. No behavior changes.

## The harness

`lib.rs` gains the module:

```rust
// from crates/isograph_cli/src/lib.rs
mod discover;
#[cfg(test)]
mod disk_change_tests;
mod effect;
```

The types, most important first:

```rust
// from crates/isograph_cli/src/disk_change_tests.rs
use std::path::{Path, PathBuf};

use isograph_compiler::ArtifactPath;
use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::compile::{CompilerErrorReport, ProjectErrorsError, project_errors};
use crate::effect::{IsographEffect, WriteArtifactsEffect};
use crate::event::{InternalEvent, IsographEvent};
use crate::state::{ArtifactFolder, IsographState, handle, intern_config_directory};
use crate::test_profile::TestProfile;
use crate::watch::{ChangedFileKind, ProjectGlobs, SourceEventKind, SourceFileEvent};

const SOURCE_FILES: &str = "src/**/*.ts";
const OUTPUT_DIRECTORY: &str = "src";

/// A project directory, and the state of a daemon that booted on it and then received every
/// change this type made to it.
struct WatchedProject {
    directory: ProjectDirectory,
    daemon: DaemonState,
}

/// A project on disk: the config file, its directory, the globs of its config, and its
/// artifact folder.
struct ProjectDirectory {
    _dir: tempfile::TempDir,
    config_path: PathBuf,
    config_directory: PathBuf,
    globs: ProjectGlobs,
    artifact_folder: ArtifactFolder,
}

/// One daemon's state, and the channel its watcher posts to.
struct DaemonState {
    state: IsographState<TestProfile>,
    event_tx: UnboundedSender<IsographEvent>,
    event_rx: UnboundedReceiver<IsographEvent>,
}

/// What a daemon reports and what it wrote, after every event posted to it was handled and
/// every timer those events armed fired.
#[derive(Debug, PartialEq, Eq)]
struct Settled {
    /// `project_errors` of the state.
    errors: Result<Vec<CompilerErrorReport>, ProjectErrorsError>,
    /// The paths the compile fire wrote, in the order of `ArtifactChanges::writes`.
    written: Vec<ArtifactPath>,
    /// The paths the compile fire deleted, in the order of `ArtifactChanges::deletes`.
    deleted: Vec<ArtifactPath>,
}

/// One change to a file or folder under the project directory. Paths are relative to the
/// config file's directory.
enum FileOperation<'a> {
    /// Path, then text. Creates the file and its folders, or replaces its text.
    Write((&'a str, &'a str)),
    RemoveFile(&'a str),
    RemoveFolder(&'a str),
    /// From, then to.
    RenameFile((&'a str, &'a str)),
}
```

`ProjectDirectory` derives from `Harness` in `crates/isograph_cli/src/watch.rs:722`. The delta is that it uses `TestProfile` (the TypeScript host language) in place of `InHostProfile`, the globs are `src/**/*.ts` with output directory `src`, it holds an `ArtifactFolder`, and the daemon state is a separate type so that a second state can boot on the same directory.

`FileOperation` has one variant per operation that a listed test performs. `perform` returns the `SourceFileEvent` that `categorize_and_filter_events` returns for the notify event of the matching kind: `Create(File)` and `Modify(Data)` give `(CreateOrModify, File)`, `Remove(File)` gives `(Remove, File)`, `Remove(Folder)` gives `(Remove, Folder)`, and `Modify(Name(Both))` gives `(Rename, File)`.

`WatchedProject` is what a test holds. Tests call `boot`, `change`, and `abs`:

```rust
// from crates/isograph_cli/src/disk_change_tests.rs
impl WatchedProject {
    /// Writes `files` into a new project directory, boots a daemon on it, and checks the
    /// restart.
    fn boot(files: &[(&str, &str)]) -> (Self, Settled) {
        let directory = ProjectDirectory::new(files);
        let (daemon, settled) = directory.boot();
        assert_a_restart_changes_nothing(directory.reference(), settled.reference());
        (Self { directory, daemon }, settled)
    }

    /// Performs `operations` on disk as one burst, posts the watcher's event for each, lets
    /// the daemon settle, and checks the restart.
    fn change(&mut self, operations: &[FileOperation<'_>]) -> Settled {
        let events: Vec<SourceFileEvent> = operations
            .iter()
            .map(|operation| self.directory.perform(operation))
            .collect();
        crate::watch::apply::<TestProfile>(
            self.daemon.event_tx.reference(),
            self.directory.config_directory.reference(),
            events,
            self.directory.globs.reference(),
        );
        let settled = self.daemon.settle();
        assert_a_restart_changes_nothing(self.directory.reference(), settled.reference());
        settled
    }

    fn abs(&self, relative: &str) -> PathBuf {
        self.directory.abs(relative)
    }
}

/// A daemon that boots on `directory` now reports the errors of `settled` and writes and
/// deletes no artifact.
fn assert_a_restart_changes_nothing(directory: &ProjectDirectory, settled: &Settled) {
    let (_restarted, after_restart) = directory.boot();
    assert_eq!(
        after_restart.errors, settled.errors,
        "a restarted daemon reports different errors"
    );
    assert_eq!(
        (after_restart.written, after_restart.deleted),
        (Vec::new(), Vec::new()),
        "a restarted daemon changes the artifact folder"
    );
}
```

`ProjectDirectory::boot` repeats what `serve` does at `crates/isograph_cli/src/daemon.rs:99-132`: `IsographState::new`, `intern_config_directory`, `apply` of the boot events, then `ArtifactFilesRead(read_artifact_files(folder))`. The delta is that the artifact folder is not optional here and the boot events come from `boot_scan` in place of `StartedWatcher.boot`.

```rust
// from crates/isograph_cli/src/disk_change_tests.rs
impl ProjectDirectory {
    /// A new temp directory that holds a config file and `files`.
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config_path = dir.path().join("isograph.config.json");
        std::fs::write(config_path.reference(), "{}\n").expect("a test can write a config");
        let config_path = config_path.canonicalize().expect("the config exists");
        let config_directory = config_path
            .parent()
            .expect("a config file path has a parent directory")
            .to_owned();
        let directory = Self {
            _dir: dir,
            globs: ProjectGlobs::parse(
                &[SOURCE_FILES.to_owned()],
                Path::new(OUTPUT_DIRECTORY).wrap_some(),
            )
            .expect("the test glob is valid"),
            artifact_folder: ArtifactFolder(
                config_directory.join(Path::new(OUTPUT_DIRECTORY).join(ISOGRAPH_FOLDER)),
            ),
            config_path,
            config_directory,
        };
        for (relative, contents) in files {
            directory.write(relative, contents);
        }
        directory
    }

    fn abs(&self, relative: &str) -> PathBuf {
        self.config_directory.join(relative)
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.abs(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("a test can create directories");
        }
        std::fs::write(path.reference(), contents).expect("a test can write a file");
    }

    /// Performs `operation` on disk and returns the event `categorize_and_filter_events`
    /// returns for it when the path matches the globs.
    fn perform(&self, operation: &FileOperation<'_>) -> SourceFileEvent {
        match operation {
            FileOperation::Write((relative, contents)) => {
                self.write(relative, contents);
                (
                    SourceEventKind::CreateOrModify(self.abs(relative)),
                    ChangedFileKind::File,
                )
            }
            FileOperation::RemoveFile(relative) => {
                std::fs::remove_file(self.abs(relative)).expect("the test wrote this file");
                (
                    SourceEventKind::Remove(self.abs(relative)),
                    ChangedFileKind::File,
                )
            }
            FileOperation::RemoveFolder(relative) => {
                std::fs::remove_dir_all(self.abs(relative))
                    .expect("the test wrote a file in this folder");
                (
                    SourceEventKind::Remove(self.abs(relative)),
                    ChangedFileKind::Folder,
                )
            }
            FileOperation::RenameFile((from, to)) => {
                std::fs::rename(self.abs(from), self.abs(to))
                    .expect("the test wrote the file it renames");
                (
                    SourceEventKind::Rename((self.abs(from), self.abs(to))),
                    ChangedFileKind::File,
                )
            }
        }
    }

    /// A daemon state that has handled what `serve` posts when it starts on this directory:
    /// a `DiskChanged` for each file of the boot scan, then the artifact folder's files.
    fn boot(&self) -> (DaemonState, Settled) {
        let (event_tx, event_rx) = unbounded_channel();
        let mut state = IsographState::<TestProfile>::new(
            self.globs.clone(),
            self.artifact_folder.clone().wrap_some(),
        );
        intern_config_directory(&mut state.db, self.config_path.reference());
        crate::watch::apply::<TestProfile>(
            event_tx.reference(),
            self.config_directory.reference(),
            crate::watch::boot_scan(
                self.config_path.reference(),
                self.config_directory.reference(),
                self.globs.reference(),
            ),
            self.globs.reference(),
        );
        event_tx
            .send(
                InternalEvent::ArtifactFilesRead(crate::write_artifacts::read_artifact_files(
                    self.artifact_folder.reference(),
                ))
                .to(),
            )
            .expect("this function holds the receiver");
        let mut daemon = DaemonState {
            state,
            event_tx,
            event_rx,
        };
        let settled = daemon.settle();
        (daemon, settled)
    }
}
```

`DaemonState::settle` handles all posted events before it fires any timer. The daemon does the same for a burst, because the timer delay is 100 ms and the events of one burst are already queued. A superseded timer needs no special case: `handle` returns no effects for it. `fire` matches every variant of `IsographEffect`, so a new variant is a compile error in this function.

```rust
// from crates/isograph_cli/src/disk_change_tests.rs
impl DaemonState {
    /// Handles every posted event, then fires every timer those events armed, then writes
    /// the artifact changes the fires returned.
    fn settle(&mut self) -> Settled {
        // Collected because the daemon handles every event of a burst before the first
        // timer of that burst fires.
        let armed: Vec<IsographEffect> = std::iter::from_fn(|| self.event_rx.try_recv().ok())
            .flat_map(|event| handle(&mut self.state, event))
            .collect();
        let writes: Vec<WriteArtifactsEffect> = armed
            .into_iter()
            .flat_map(|effect| self.fire(effect))
            .collect();
        let written = writes
            .iter()
            .flat_map(|write| write.changes.writes.iter().map(|(path, _)| path.clone()))
            .collect();
        let deleted = writes
            .iter()
            .flat_map(|write| write.changes.deletes.iter().cloned())
            .collect();
        for write in writes {
            crate::write_artifacts::write_artifacts(write)
                .expect("the test created the directory that holds the artifact folder");
        }
        Settled {
            errors: project_errors(self.state.compile_input().reference()),
            written,
            deleted,
        }
    }

    /// The artifact writes that result from `effect`: a timer fires at once, and the effects
    /// of that fire are followed the same way.
    fn fire(&mut self, effect: IsographEffect) -> Vec<WriteArtifactsEffect> {
        match effect {
            IsographEffect::Timer(timer) => handle(&mut self.state, timer.event.to())
                .into_iter()
                .flat_map(|effect| self.fire(effect))
                .collect(),
            IsographEffect::WriteArtifacts(write) => (*write).wrap_vec(),
            IsographEffect::LogHelloWorld
            | IsographEffect::Kill
            | IsographEffect::SendLspResponse(_)
            | IsographEffect::PublishDiagnostics(_)
            | IsographEffect::AssignClientId(_) => {
                panic!("a disk change with no client connected returns only timers and writes")
            }
        }
    }
}
```

## The tests

```rust
// from crates/isograph_cli/src/disk_change_tests.rs
const QUERY: &str = "export const Query = iso(`entity Query`);\nexport const id = iso(`field Query.id`)(() => null);\n";
const HOME: &str = "export const HomeRoute = iso(`field Query.HomeRoute { id }`)(() => null);\niso(`entrypoint Query.HomeRoute`)\n";
const SELECTS_NOPE: &str = "export const Other = iso(`field Query.Other { nope }`)(() => null);\n";

const ARTIFACT_FILES: [&str; 2] = ["iso.ts", "tsconfig.json"];

fn paths(artifact_paths: &[ArtifactPath]) -> Vec<&str> {
    artifact_paths.iter().map(|path| path.0.as_str()).collect()
}

/// The path and message of each report.
fn messages(settled: &Settled) -> Vec<(&Path, &str)> {
    settled
        .errors
        .as_ref()
        .expect("the harness interns the config directory and lists only files with text")
        .iter()
        .map(|report| (report.path.as_path(), report.message.as_str()))
        .collect()
}

#[test]
fn boot_of_a_clean_project_writes_the_artifacts() {
    let (_project, booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Home.ts", HOME)]);
    assert_eq!(messages(booted.reference()), vec![]);
    assert_eq!(paths(booted.written.as_slice()), ARTIFACT_FILES);
    assert!(booted.deleted.is_empty());
}

#[test]
fn removing_the_file_that_declares_an_entity_is_an_error_where_another_file_names_it() {
    let (mut project, _booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Home.ts", HOME)]);
    let removed = project.change(&[FileOperation::RemoveFile("src/Query.ts")]);
    let home = project.abs("src/Home.ts");
    assert_eq!(
        messages(removed.reference()),
        [
            (home.as_path(), "Entity `Query` is not defined."),
            (home.as_path(), "Entity `Query` is not defined."),
        ]
    );
    assert!(removed.written.is_empty());
    let restored = project.change(&[FileOperation::Write(("src/Query.ts", QUERY))]);
    assert_eq!(messages(restored.reference()), vec![]);
}

#[test]
fn renaming_a_declared_field_is_an_error_at_its_selection_in_another_file() {
    let (mut project, _booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Home.ts", HOME)]);
    let renamed = project.change(&[FileOperation::Write((
        "src/Query.ts",
        QUERY.replace("Query.id", "Query.identifier").as_str(),
    ))]);
    let start = HOME.find("id }").expect("the fixture selects id") as u32;
    assert_eq!(
        renamed.errors,
        CompilerErrorReport {
            path: project.abs("src/Home.ts"),
            range: lsp_types::Range::new(
                lsp_types::Position::new(0, start),
                lsp_types::Position::new(0, start + 2)
            ),
            message: "Field `Query.id` is not defined.".to_owned(),
        }
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn removing_a_folder_removes_the_errors_of_its_files_and_the_next_fire_writes() {
    let (mut project, booted) = WatchedProject::boot(&[
        ("src/Query.ts", QUERY),
        ("src/pages/Other.ts", SELECTS_NOPE),
    ]);
    let other = project.abs("src/pages/Other.ts");
    assert_eq!(
        messages(booted.reference()),
        [(other.as_path(), "Field `Query.nope` is not defined.")]
    );
    assert!(booted.written.is_empty());
    let removed = project.change(&[FileOperation::RemoveFolder("src/pages")]);
    assert_eq!(messages(removed.reference()), vec![]);
    assert_eq!(paths(removed.written.as_slice()), ARTIFACT_FILES);
}

#[test]
fn renaming_a_file_reports_its_errors_at_the_new_path() {
    let (mut project, _booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Other.ts", SELECTS_NOPE)]);
    let renamed = project.change(&[FileOperation::RenameFile((
        "src/Other.ts",
        "src/Renamed.ts",
    ))]);
    let new_path = project.abs("src/Renamed.ts");
    assert_eq!(
        messages(renamed.reference()),
        [(new_path.as_path(), "Field `Query.nope` is not defined.")]
    );
}

#[test]
fn a_second_definition_in_a_new_file_is_an_error_in_both_files_until_one_is_removed() {
    let (mut project, _booted) = WatchedProject::boot(&[("src/Query.ts", QUERY)]);
    let duplicated = project.change(&[FileOperation::Write((
        "src/Duplicate.ts",
        "export const id = iso(`field Query.id`)(() => null);\n",
    ))]);
    let duplicate = project.abs("src/Duplicate.ts");
    let query = project.abs("src/Query.ts");
    assert_eq!(
        messages(duplicated.reference()),
        [
            (
                duplicate.as_path(),
                "Field `Query.id` is defined more than once."
            ),
            (
                query.as_path(),
                "Field `Query.id` is defined more than once."
            ),
        ]
    );
    let removed = project.change(&[FileOperation::RemoveFile("src/Duplicate.ts")]);
    assert_eq!(messages(removed.reference()), vec![]);
}

#[test]
fn moving_a_declaration_to_another_file_in_one_burst_is_not_an_error() {
    let (mut project, _booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Home.ts", HOME)]);
    let moved = project.change(&[
        FileOperation::Write((
            "src/Query.ts",
            "export const Query = iso(`entity Query`);\n",
        )),
        FileOperation::Write((
            "src/id.ts",
            "export const id = iso(`field Query.id`)(() => null);\n",
        )),
    ]);
    assert_eq!(messages(moved.reference()), vec![]);
}

#[test]
fn writing_the_same_text_again_reports_and_writes_nothing() {
    let (mut project, _booted) =
        WatchedProject::boot(&[("src/Query.ts", QUERY), ("src/Home.ts", HOME)]);
    assert_eq!(
        project.change(&[FileOperation::Write(("src/Home.ts", HOME))]),
        Settled {
            errors: Vec::new().wrap_ok(),
            written: Vec::new(),
            deleted: Vec::new(),
        }
    );
}

#[test]
fn a_file_written_and_removed_in_one_burst_is_absent() {
    let (mut project, _booted) = WatchedProject::boot(&[("src/Query.ts", QUERY)]);
    let settled = project.change(&[
        FileOperation::Write(("src/Other.ts", SELECTS_NOPE)),
        FileOperation::RemoveFile("src/Other.ts"),
    ]);
    assert_eq!(messages(settled.reference()), vec![]);
}
```

Every `boot` and every `change` in these tests also runs the restart check.

## End-to-end test

This test goes in `crates/ts_graphql_react_isograph_cli/tests/cli.rs`. It uses `Daemon.log` and `LogFollow::await_containing` from `refactors/pending/no-poll-in-tests.md`, which has not landed. `await_containing` reads forward and consumes lines, so the three waits below match three different log lines in order.

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
const HOME_ROUTE: &str = "export const Query = iso(`entity Query`);\nexport const id = iso(`field Query.id`)(() => null);\nexport const HomeRoute = iso(`field Query.HomeRoute { id }`)(() => null);\niso(`entrypoint Query.HomeRoute`)\n";
const SELECTS_NOPE: &str = "export const Other = iso(`field Query.Other { nope }`)(() => null);\n";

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

The `"errors":N` text is the existing `compiled` log line (`crates/isograph_cli/src/compile.rs:65`). The test needs two production changes.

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

### Watcher fix

On macOS, the removal step of this test failed in 13 of 15 runs on current code. The daemon's debouncer delivered one event for the removed file, `Modify(Data(Content))`, and no `Remove` event. `process_modify_event` drops a data modification of a path that is not a file, so the daemon kept the removed file's text and kept reporting its error. Upstream isograph has the same branch (`isograph/crates/isograph_compiler/src/watch.rs:141-153`). The deviation from upstream is the fix for the lost removal.

Before:

```rust
// from crates/isograph_cli/src/watch.rs
        ModifyKind::Data(_) => {
            let path = paths.first()?;
            if path.is_file() {
                process_create_or_modify(globs, config_path, path)
            } else {
                None
            }
        }
```

After:

```rust
// from crates/isograph_cli/src/watch.rs
        ModifyKind::Data(_) => {
            let path = paths.first()?;
            if path.is_file() {
                process_create_or_modify(globs, config_path, path)
            } else if path.exists() {
                None
            } else {
                process_remove_path(globs, config_path, path)
            }
        }
```

A path that does not exist is handled the way the `ModifyKind::Any` arm below it already handles one. With this change the test passed in 6 of 6 runs alone and in 3 of 3 runs of the whole `cli.rs` suite.

## What a person writing a new test does and sees

The person adds a `#[test]` function to `crates/isograph_cli/src/disk_change_tests.rs`. The function calls `WatchedProject::boot` with the starting files, calls `project.change` with one slice of `FileOperation` per burst, and asserts on each returned `Settled` with `messages`, `paths`, or `==`. The person runs `cargo test -p isograph_cli disk_change_tests`. The nine tests run in about 0.02 s.

A failed fact assertion prints the two values, as any `assert_eq!` does. A failed restart check names the check. This is the output of one test when `source_file_paths` is changed to iterate `untracked()`:

```text
thread 'disk_change_tests::renaming_a_file_reports_its_errors_at_the_new_path' panicked at crates/isograph_cli/src/disk_change_tests.rs:102:5:
assertion `left == right` failed: a restarted daemon reports different errors
  left: Ok([CompilerErrorReport { path: "<temp dir>/src/Renamed.ts", range: Range { start: Position { line: 0, character: 46 }, end: Position { line: 0, character: 50 } }, message: "Field `Query.nope` is not defined." }])
 right: Err(ListedPathWithoutText(RelativePathToSourceFile("src/Other.ts")))
```

`left` is the restarted state and `right` is the state that received the changes.

## Coverage

Scenarios that these tests cover and no existing i2 test covers:

- After any change, a daemon restarted on the same directory reports the same errors as the running daemon. No existing test compares a state that received changes with a fresh state.
- After any change, a restart writes and deletes no artifact. No existing test writes artifacts to disk and then boots a second state on that folder.
- Removing the file that declares an entity produces `Entity ... is not defined.` in a different file, and writing the file back clears the error. No test in `isograph_compiler`, `isograph_lsp`, or `isograph_cli` removes or rewrites one file and then reads the errors of another.
- Renaming a field in the declaring file produces `Field ... is not defined.` at the selection in another file.
- A second definition in a new file produces an error in both files, and removing the new file clears both.
- Removing a folder is followed by a compile: the errors of the folder's files go away and the first artifact write happens.
- Renaming a file moves its error reports to the new path.
- A declaration that moves from one file to another in one burst produces no error.
- A file written and removed in one burst is absent afterwards.
- Through the binary and the real watcher: the artifact folder is written to disk when `output_directory` is set, and a file removal reaches the compiler.

Scenarios that existing tests already cover:

- Each `SourceFileEvent` kind updates the database (`watch.rs` tests).
- A `DiskChanged` arms the two timers, and a superseded timer does nothing (`state.rs` tests).
- One file breaks and is fixed, and the artifact write waits for the fix; identical text writes nothing; a resolver body edit writes nothing (`compile.rs` `generation_tests`, on database state only).
- `write_artifacts` and `read_artifact_files` round-trip on disk (`write_artifacts.rs` tests).
- The real watcher interns a created file and skips a non-matching one (`cli.rs`, by log line).

One measurement supports the first group. Three defects were introduced one at a time into a copy of the repository, and the existing tests of `isograph_compiler`, `isograph_lsp`, `isograph_extract_typescript`, `isograph_cli`, and `ts_graphql_react_isograph_cli` were run against each.

- `source_file_paths` iterates `untracked()` in place of `tracked()` (`crates/isograph_compiler/src/database.rs:104`). AGENTS.md "pico tracked maps" names this defect. Every existing test passed. Five of the nine module tests failed, all in the restart check, and the end-to-end test failed.
- `remove_disk_file` leaves the path in the source path map. Three existing tests failed and three of the nine module tests failed.
- `remove_disk_files_from_path` leaves the paths in the source path map. One existing test failed and one module test failed.

## Rules that conflict with Relay's approach

AGENTS.md "Tests" says "No snapshot tests" and "Fixtures are inputs only. Expected results are assertions in the test, never checked-in expected-output files." Relay's `.expected` files and `UPDATE_SNAPSHOTS=1` cannot be had under these rules. This design follows the rules. Following them loses three things.

- A full record of every artifact and every error for each scenario. A fact assertion checks only what its author listed.
- An update in one command. A change to an error message means editing each assertion that quotes the message.
- Detection of a difference nobody thought to assert. The restart check recovers part of this for differences between an incremental state and a fresh state. It does not detect output that is wrong in both.

AGENTS.md "We do not have anything we do not use" and "An API only tests call should not exist" rule out Relay's `pub` test entry point and its test variant in a production enum. This design follows the rules: the harness is under `#[cfg(test)]`, and `boot_scan` has a production caller. The log line "artifacts written" is production code whose first reader is a test. A person who reads the daemon log is a second reader. "Open decisions" lists it.

## Changes, in order

Each change ships alone.

- Change 1, prefactor: extract `boot_scan` from `watch::start`.
- Change 2: add `disk_change_tests.rs` with the harness and the nine tests. It depends on change 1.
- Change 3: the watcher fix in `process_modify_event`.
- Change 4: the "artifacts written" log line and the end-to-end test. It depends on change 3 and on `refactors/pending/no-poll-in-tests.md`.

## Open decisions

- Whether to accept the loss of a full output record that the "No snapshot tests" rule causes, or to make an exception for this module.
- Whether test inputs are Rust values, as specified here, or `//- ` fixture files read with `include_str!`, which the rules permit as long as no expected output is checked in.
- Whether the restart check boots on the same directory, as specified here, or builds a second directory and compares, as Relay does.
- Whether to extract `boot_scan`, as specified here, or to have the harness call `watch::start` and drop the OS watcher that `start` creates.
- Whether a daemon that boots on a directory with no source file should compile. Today it does not, so it writes no `iso.ts` and deletes no stale artifact, while `refactors/pending/artifact-generation.md` line 21 says the daemon generates every artifact after the boot scan. A module test for this case boots with `&[]` and asserts the chosen behavior. With today's behavior, the returned `Settled` has no errors, no written paths, and no deleted paths; that test was run in the copy of the repository and is left out of the list above until this is decided.
- Whether `process_modify_event` should treat a data modification of a missing path as a removal, which changes production watcher behavior and deviates from upstream.
- Whether the daemon should log "artifacts written" so that the end-to-end test can wait for the files.
- Whether to build the module tests now, while the artifact set is constant and only the errors vary, or after `artifact-generation.md` lands and the restart check can also catch a stale or missing artifact.
- Whether these tests should also cover editor buffers and LSP sessions. This doc covers disk changes only.

## Not verified

- No Relay test was run. The description of Relay comes from reading the source at the commit named above.
- The harness, the nine tests, `boot_scan`, the watcher fix, and the log line were compiled and run in a copy of the repository at `b881cf5ba`, on macOS only. `cargo clippy -p isograph_cli --tests` and the postfix lint passed there.
- The end-to-end test was run with the existing `poll` helper in place of `LogFollow`, because `no-poll-in-tests.md` has not landed. It was not run on Linux or Windows.
- The cause of the lost removal inside notify was read from source and was not confirmed by tracing. In `notify` 7.0.0, `translate_flags` in `src/fsevent.rs` emits `Create`, then `Remove`, then `Modify` for one FSEvents record that carries all three flags. In `notify-debouncer-full` 0.4.0, `push_remove_event` drops the queue of a path whose first queued event is a `Create`, and the later `Modify` is then queued alone. Whether the FSEvents record carried all three flags was not observed. The observed fact is the single `Modify(Data(Content))` event for the removed path.
- Upstream isograph was not run. Whether it loses the same removal is inferred from the identical branch.
