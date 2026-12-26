# Tests await a wake

Only the tests in `cli.rs` still poll.

A poll is a loop that retries a predicate until it holds or a deadline fires (`poll` in `cli.rs`), or a sleep before a check. Tests do not do that. The consumer parks on the thing that will wake it.

The rule is "Wake on events" in `AGENTS.md`. Origin of the follow cursor: freddie `crates/freddie_cli/src/client.rs` `follow`. Origin of waiting for a lock release: freddie `watch_for_free` / `await_free_at`. Origin of the log wake: `notify` on the log file. Delta: isograph parks; it does not copy freddie's idle sleep at EOF.

One shippable change.

## What the user does

Same verbs. `cargo test` still drives the binary. A test that used to spin on `log_text()` now blocks until the record arrives.

## Types

Most important first.

### CLI: the log file

A test that waits for a line that the daemon writes on its own follows the file until that line. Origin of the follow cursor: freddie `follow`. Origin of the wake: `notify` (already a dev dependency of this crate). Delta: stop when the line contains the needle; do not print; park on the watcher, never `sleep`. The test opens the follow before the edit that causes the line.

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
struct LogFollow {
    reader: std::io::BufReader<std::fs::File>,
    line: String,
    rx: std::sync::mpsc::Receiver<Result<notify::Event, notify::Error>>,
    _watcher: notify::RecommendedWatcher,
}

impl LogFollow {
    fn open(path: &std::path::Path) -> Self {
        let parent = path.parent().expect("a log path has a parent");
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher =
            notify::recommended_watcher(tx).expect("a test can watch the log directory");
        watcher
            .watch(parent, notify::RecursiveMode::NonRecursive)
            .expect("a test can watch the log directory");
        let file = loop {
            match std::fs::File::open(path) {
                Ok(file) => break file,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    let _ = rx.recv().expect("the log directory is watched");
                }
                Err(error) => panic!("opening the log: {error}"),
            }
        };
        watcher
            .watch(path, notify::RecursiveMode::NonRecursive)
            .expect("a test can watch the log file");
        Self {
            reader: std::io::BufReader::new(file),
            line: String::new(),
            rx,
            _watcher: watcher,
        }
    }

    fn await_containing(&mut self, needle: &str) {
        loop {
            match self.reader.read_line(&mut self.line) {
                Ok(0) => {
                    let _ = self.rx.recv().expect("the log file is watched");
                }
                Ok(_) if self.line.ends_with('\n') => {
                    let hit = self.line.contains(needle);
                    self.line.clear();
                    if hit {
                        return;
                    }
                }
                Ok(_) => {
                    let _ = self.rx.recv().expect("the log file is watched");
                }
                Err(error) => panic!("reading the log: {error}"),
            }
        }
    }
}
```

`log_path` is the one `.log` under the private HOME that `log_text` already finds. Extract it; `log_text` still concatenates for assertions that read the whole file. Directory events for other files are spurious wakes: `read_line` returns 0 and the next `recv` parks again.

Delete `poll`.

## Tests

### `cli.rs`

`isograph errors` reads the config and the source files before it answers. One call after the edit is therefore enough in `errors_prints_the_invalid_config_of_a_running_daemon` and `a_config_that_is_invalid_at_startup_can_be_fixed`.

`an_edit_of_the_config_changes_the_source_files` and `an_edit_during_startup_is_applied` cover the watcher, which such a call does not need. They run `isograph errors --watch` and read its lines until one contains `a.ts:1:`. `semantic_tokens_see_the_boot_scan_and_a_later_edit_on_disk` already waits in this way.

`isograph stop` returns when the daemon has released its lock, which is after its last line in the log. `stop_then_status_reports_not_running`, `stop_when_not_running_exits_0` and `stop_with_no_port_exits_1_and_force_destroys` check the status and the log once.

`watch_interns_matching_files_and_skips_the_rest`: `isograph errors` has answered, so `log_text()` contains `Home.ts`. The test opens a `LogFollow`, writes `Other.ts` and calls `await_containing("Other.ts")`. It writes `skip.rs`, `Home.test.ts` and `Later.ts`, and calls `await_containing("Later.ts")`. Then `log_text()` does not contain `skip.rs` or `Home.test.ts`. If the daemon had read those, their lines would have arrived before `Later.ts`.

`an_edit_of_the_output_directory_writes_every_file_to_the_new_folder` and `stop_works_while_a_config_script_runs` wait for files in the project. They call `wait_until`, which watches the project. `an_edited_generated_file_outside_the_project_is_corrected_without_a_save` waits for a file outside of it, so `wait_until` takes the folder to watch.

`the_proxy_starts_a_crashed_daemon_4_times_and_then_shows_a_message` calls `child.wait()`. Its other poll waits until the crashed daemon has released its lock. The test calls `await_free_at` of `freddie_single_instance`, which blocks until then, and checks the status once.
