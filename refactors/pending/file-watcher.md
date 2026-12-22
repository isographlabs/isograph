# Keeping the compiler’s files in sync with disk

An editor deletes `src/card.ts` and saves a replacement before the daemon handles the deletion. The compiler should read the replacement. Today [the removal handler](../../crates/isograph_cli/src/watch.rs#L619-L660) can resolve the replacement’s path and still report it absent. If the OS drops events and requests a rescan, [the directory walk](../../crates/isograph_cli/src/watch.rs#L508-L527) reports the files it finds and leaves deleted files in the compiler.

[Upstream classifies each notification as a create, change or removal](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/watch.rs#L82-L102). In i2 [the watcher](../../crates/isograph_cli/src/watch.rs#L277-L365) also checks whether paths exist before [another task](../../crates/isograph_cli/src/daemon.rs#L209-L223) reads them. The proposal moves all filesystem checks to the existing task that reads disk. The watcher sends paths. A notification tells us which paths might have changed, even when the OS [reports a deletion as a write](watch-mode-fixture-tests.md#watcher-fix).

## Which paths need a read?

The watcher keeps its debounce interval. It collects the paths from create, modify, remove and unspecified notifications, then drops duplicates. A rename contributes both paths. If the old name exists again, we read it too. A rename into or out of the project can affect just one side. Access notifications require no work. The watcher discards paths outside the watch root and under the artifact directory before queuing work. An OS rescan request replaces the batch with a scan of the config directory.

One task processes batches in order. Within a batch, the reader visits a directory before its children. A successful walk covers any explicit notifications for paths in that tree. If the walk fails, the reader still checks the named paths it missed. A file can disappear between checking its metadata and opening it. A missing file at either step has the same effect.

At startup the daemon still [subscribes before walking](../../crates/isograph_cli/src/watch.rs#L112-L130) and [queues the initial files before accepting clients](../../crates/isograph_cli/src/daemon.rs#L125-L157). Changes during the walk arrive in later batches. No periodic scan is needed.

## Which disk entries change?

The reader uses the same [discovery rules](../../crates/isograph_cli/src/watch.rs#L201-L222) at startup, on a rescan and for individual changes. It excludes the config and generated artifacts, applies the ordered source globs and checks the host language’s file filter. A directory can contain sources even when its own name matches no glob.

- For a file, the reader reports the current text if the file belongs to the project. A file that replaces a directory displaces all its descendants, even if the new file is outside the source globs.
- For a directory, the reader walks its subtree. The daemon compares the discovered files with the disk keys under that path and removes missing keys, including a former file at the directory’s own path. An empty directory clears the whole subtree.
- If the path no longer exists, the daemon removes the exact key and its descendants.
- On any other read error, the reader logs the failure. The reader counts an unreadable file as present during a scan so the daemon keeps its last text. If directory enumeration fails partway through, the daemon applies successful reads but infers no deletions from that incomplete listing.

Today [the state handler](../../crates/isograph_cli/src/state.rs#L354-L395) processes one file or removed directory per event. Under the proposal, the reader sends one event per batch. The state handler compares the result with the existing disk map. The watcher needs no second copy of that map. If any disk entries changed, it updates those [Pico sources](../../docs-website/docs/design-docs/pico.md#source) and schedules compilation and diagnostics once. [Each client’s open buffer](../../crates/isograph_compiler/src/database.rs#L95-L108) still takes precedence, even after a deletion. Closing the buffer reveals the latest disk text or absence.

## What does it cost?

Editing a known file takes one file read and a lookup by key. A known file cannot have descendants in the disk map. A path comparison uses whole components, so removing `src/card` leaves `src/cards` alone. A directory scan reads the files in that subtree. Checking for former descendants of a removed or replaced path can require [walking the disk keys](../../crates/isograph_compiler/src/database.rs#L352-L375) once per batch. A full scan holds the discovered paths and text until the daemon applies the batch.

## How should we handle symbolic links?

The watcher [follows links](../../crates/isograph_cli/src/watch.rs#L120-L126) and [keys files by canonical path](../../crates/isograph_cli/src/watch.rs#L587-L616). If `src/a` and `src/b` point to the same folder, removing `a` must leave the sources reachable through `b`. After removal, the reader can no longer resolve `a` to its old target.

I propose keeping directory links. During discovery the reader records the link paths it follows and their targets. A batch that removes or replaces a known link, or a directory containing one, triggers a full discovery pass. That pass checks which canonical paths remain reachable. An incomplete pass preserves uncertain entries, including the link information needed to retry. The reader skips a link that points back to a directory already on the current walk. Ordinary edits need no full scan.

The simpler alternative is to [skip links as the formatter does](../../crates/isograph_cli/src/format.rs#L60-L67). Projects would lose sources reachable only through links. That change needs a separate decision.
