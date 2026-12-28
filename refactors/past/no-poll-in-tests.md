# Tests await a wake

The tests in `cli.rs` do not poll.

A poll is a loop that retries a predicate until it holds or a deadline fires (`poll` in `cli.rs`), or a sleep before a check. Tests do not do that. The consumer parks on the thing that will wake it.

Waiting for the release of a lock comes from freddie: `watch_for_free` and `await_free_at`.

One shippable change.

## What the user does

Same verbs. `cargo test` still drives the binary. A test that used to retry a check now blocks until the daemon reports the event.

## Types

This change adds no type. It deletes `poll`. `wait_until` takes the folder that it watches.

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
fn wait_until(folder: &Path, condition: impl Fn() -> bool)
```

## Tests

### `cli.rs`

`isograph errors` reads the config and the source files before it answers. One call after the edit is therefore enough in `errors_prints_the_invalid_config_of_a_running_daemon` and `a_config_that_is_invalid_at_startup_can_be_fixed`.

`an_edit_of_the_config_changes_the_source_files` and `an_edit_during_startup_is_applied` cover the watcher, which such a call does not need. They run `isograph errors --watch` and read its lines until one contains `a.ts:1:`. `semantic_tokens_see_the_boot_scan_and_a_later_edit_on_disk` already waits in this way.

`isograph stop` returns when the daemon has released its lock, which is after its last line in the log. `stop_then_status_reports_not_running`, `stop_when_not_running_exits_0` and `stop_with_no_port_exits_1_and_force_destroys` check the status and the log once.

`watch_interns_matching_files_and_skips_the_rest` covers the watcher too. Each of its source files has an error, so `isograph errors --watch` prints a line with the name of a file after the daemon has read that file. The test runs the command and reads its lines until one contains `Home.ts:1:`. It writes `Other.ts` and reads until `Other.ts:1:`. It writes `skip.rs`, `Home.test.ts` and `Later.ts`, and reads until `Later.ts:1:`. The daemon appends a line to its log when it reads a source file, and the append is complete before the daemon compiles. Then `log_text()` contains `Later.ts`, and it does not contain `skip.rs` or `Home.test.ts`. If the daemon had read those, their lines would be in the log before the line of `Later.ts`.

`an_edit_of_the_output_directory_writes_every_file_to_the_new_folder` and `stop_works_while_a_config_script_runs` wait for files in the project. They call `wait_until`, which watches the project. `an_edited_generated_file_outside_the_project_is_corrected_without_a_save` waits for a file outside of it, so `wait_until` takes the folder to watch.

`the_proxy_starts_a_crashed_daemon_4_times_and_then_shows_a_message` calls `child.wait()`. Its other poll waits until the crashed daemon has released its lock. The test calls `await_free_at` of `freddie_single_instance`, which blocks until then, and checks the status once.
