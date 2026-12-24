# Compiling from the terminal with a warm Pico database

A developer saves a file and immediately runs `isograph compile`. The command must include the save and finish writing generated files before the next command runs. [The watcher](../../crates/isograph_cli/src/watch.rs#L22) can still be waiting for more events when the compiler receives the request. Running the pending compile early can produce stale output and report success.

## Who runs the compiler?

[Upstream’s command](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/batch_compile.rs#L25-L38) creates fresh state and shares a compile pass with [watch mode](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/watch.rs#L26-L62). The command in [#1233](https://github.com/isographlabs/isograph/pull/1233) sends `isograph/compile` through [the client used by `isograph errors`](../../crates/isograph_cli/src/lsp_client.rs#L32-L57). The client starts the daemon if necessary and leaves it running. Later requests reuse the same Pico database. A connection failure fails the command. The daemon may already be writing files when the connection breaks, so a local retry could overwrite newer output.

## What does a flush include?

The [watcher task](file-watcher.md) processes the request in order with file events. It rereads the config and scans the matching files, including paths whose events have yet to arrive. It removes vanished sources and updates only changed inputs. Delayed removals require a fresh check of the path. An edit of the config uses the same scan. An unreadable file or directory that can hold sources, or a matching path that is not UTF-8, fails the request before any writes, and the daemon applies nothing from that scan. An invalid config is a compiler error, as in `isograph errors`. The command prints it and writes nothing. If no daemon is running, the command cannot start one with an invalid config and fails. The scan enters a directory only if it is above or below the literal prefix of an include glob, such as `src` for `src/**/*.ts`. It skips a directory if a later exclude glob that ends in `/**` matches everything in it. It skips a link that points back to a directory on the current walk. On Linux, an unreadable directory anywhere below the config stops the daemon from starting, even outside the globs, because the watch covers the whole directory. The terminal does not say why. The daemon's log has the permission error. The daemon loads one config at a time, so a config script that never ends keeps the command waiting until the daemon is stopped. A daemon started with `Filesystem::Injected` loads the config, does not read the sources, and compiles the files it was sent.

The daemon cancels the pending compile timer and runs [the same pass as watch mode](../../crates/isograph_cli/src/compile.rs#L153-L252) with the compiler’s disk view. Unsaved buffers stay private to editors. Diagnostics prevent writes. Without an output directory the pass ends after validation.

Each request has its own scan, which starts after the request arrives. A request that arrives during a scan waits for the next one, because the current scan may already have read a file the developer just saved.

After earlier writes finish, the daemon reads the output directory so it can restore missing files and delete stale ones. The [write effect](../../crates/isograph_cli/src/daemon.rs#L324-L348) returns its result as an event. The handler completes the [pending request](../../crates/isograph_cli/src/event.rs#L56-L124) only after writes and deletions finish. If the output directory holds anything that the daemon cannot have written, such as a link, or cannot read, the daemon deletes the directory and writes every file again. The daemon panics if it cannot delete the directory. After a failure, the next write reads the directory again. The CLI uses [the existing terminal printer](../../crates/isograph_cli/src/errors.rs#L141-L175) and the exit codes of `isograph errors`: 0 for a clean project, 1 for diagnostics, and 2 for a start, generation, connection or I/O failure.

## How does CI stop its daemon?

[The CI job in #1234](https://github.com/isographlabs/isograph/pull/1234) unpacks the Presidents demo into a fresh directory from `mktemp -d`. The [config path identifies the daemon](../../crates/isograph_cli/src/discover.rs#L229-L243), so each job has its own instance. The exit trap runs `isograph stop --config "$project/demos/presidents/isograph.config.json"` before removing the directory, even if compilation or the artifact comparison fails.

## When does an unused daemon stop?

The daemon quits after 60 minutes without activity. The delay is a constant. A connected client counts as activity for as long as it is connected, so an open editor, `isograph errors --watch` and a request in progress each keep the daemon running. With no client connected, a change to a source file or a save of the config restarts the 60 minutes, and other file events do not. The timer is an effect whose guard is in `IsographState`, like the compile debounce, so the daemon does not poll.

A daemon that only regenerates files on save, with no editor connected, also stops after 60 minutes without a source change. Later saves generate nothing until a command or an editor starts the daemon again.
