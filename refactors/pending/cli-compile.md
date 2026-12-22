# Compiling from the terminal with a warm Pico database

A developer saves a file and immediately runs `isograph compile`. The command must include the save and finish writing generated files before the next command runs. [The watcher](../../crates/isograph_cli/src/watch.rs#L21) can still be waiting for more events when the compiler receives the request. Running the pending compile early can produce stale output and report success.

## Who runs the compiler?

[Upstream’s command](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/batch_compile.rs#L25-L38) creates fresh state and shares a compile pass with [watch mode](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/watch.rs#L26-L62). [#1233](https://github.com/isographlabs/isograph/pull/1233) currently starts each compile with a fresh Pico database, even when the project’s daemon is running. We propose revising the command to send `isograph/compile` through [the client used by `isograph errors`](../../crates/isograph_cli/src/lsp_client.rs#L28-L47). The client starts the daemon if necessary and leaves it running. Later requests reuse the same Pico database. A connection failure fails the command. The daemon may already be writing files when the connection breaks, so a local retry could overwrite newer output.

## What does a flush include?

The [watcher task](file-watcher.md) processes the request in order with file events. It rereads the config and scans the matching files, including paths whose events have yet to arrive. It removes vanished sources and updates only changed inputs. Delayed removals require a fresh check of the path. [Config reload](https://github.com/isographlabs/isograph/pull/1235) should share this scan. Invalid config or unreadable inputs fail the request before any writes. Editors keep their last valid project.

The daemon cancels the pending compile timer and runs [the same pass as watch mode](../../crates/isograph_cli/src/compile.rs#L139-L188) with the compiler’s disk view. Unsaved buffers stay private to editors. Diagnostics prevent writes. Without an output directory the pass ends after validation.

The daemon can share one scan among requests already queued when the scan begins. A request that arrives after the scan starts waits for the next scan. The first scan may already have read a file the developer just saved.

After earlier writes finish, the daemon reads the output directory so it can restore missing files and delete stale ones. The [write effect](../../crates/isograph_cli/src/daemon.rs#L253-L270) returns its result as an event. The handler completes the [pending request](../../crates/isograph_cli/src/event.rs#L78-L103) only after writes and deletions finish. A partial failure requires rereading the directory before retrying. The CLI uses [the existing terminal printer](../../crates/isograph_cli/src/errors.rs#L107-L126) and exits unsuccessfully on diagnostics, generation errors or I/O failures.

## How does CI stop its daemon?

[The CI job in #1234](https://github.com/isographlabs/isograph/pull/1234) unpacks the Presidents demo into a fresh directory from `mktemp -d`. The [config path identifies the daemon](../../crates/isograph_cli/src/discover.rs#L188-L209), so each job has its own instance. The exit trap runs `isograph stop --config "$project/demos/presidents/isograph.config.json"` before removing the directory, even if compilation or the artifact comparison fails.
