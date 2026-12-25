# Keeping the compiler’s files in sync with disk

The daemon reads each batch of file changes once and compares it with the disk. This doc covers the open case: a symbolic link to a source file is removed while its target still exists. `isograph errors` then keeps reporting the file until `isograph compile` runs.

## How should we handle symbolic links?

The watcher [follows links](../../crates/isograph_cli/src/watch.rs#L359) and [keys files by canonical path](../../crates/isograph_cli/src/watch.rs#L515). If `src/a` and `src/b` point to the same folder, removing `a` must leave the sources reachable through `b`. After removal, the reader can no longer resolve `a` to its old target.

I propose keeping directory links. During discovery the reader records the link paths it follows and their targets. A batch that removes or replaces a known link, or a directory containing one, triggers a full discovery pass. That pass checks which canonical paths remain reachable. An incomplete pass preserves uncertain entries, including the link information needed to retry. Ordinary edits need no full scan.

The simpler alternative is to [skip links as the formatter does](../../crates/isograph_cli/src/format.rs#L62). Projects would lose sources reachable only through links. That change needs a separate decision.
