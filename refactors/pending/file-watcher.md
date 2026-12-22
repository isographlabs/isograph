# Keeping the compiler’s files in sync with disk

An editor deletes `src/card.ts` and saves a replacement before the daemon handles the deletion. The compiler should read the replacement. Today [the removal handler](../../crates/isograph_cli/src/watch.rs#L619-L660) can resolve the replacement’s path and still report it absent. If the OS drops events and requests a rescan, [the directory walk](../../crates/isograph_cli/src/watch.rs#L508-L527) reports the files it finds and leaves deleted files in the compiler.

[Upstream classifies each notification as a create, change or removal](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/watch.rs#L82-L102). In i2 [the watcher](../../crates/isograph_cli/src/watch.rs#L277-L365) also checks whether paths exist before [another task](../../crates/isograph_cli/src/daemon.rs#L209-L223) reads them. I propose queuing the paths to check. The task that reads disk decides what’s there.

## Which paths need a read?

The watcher keeps its debounce interval. It collects the paths from create, modify, remove and unspecified notifications, then drops duplicates. A rename contributes both paths. If the old name exists again, we read it too. A rename into or out of the project can affect just one side. Access notifications require no work. An OS rescan request replaces the batch with a scan of the config directory.

At startup the daemon still [subscribes before walking](../../crates/isograph_cli/src/watch.rs#L112-L130) and [queues the initial files before accepting clients](../../crates/isograph_cli/src/daemon.rs#L125-L157). Changes during the walk arrive in later batches. No periodic scan is needed.

## What changes in Pico?

The reader uses the same [discovery rules](../../crates/isograph_cli/src/watch.rs#L201-L222) at startup, on a rescan and for individual changes. It excludes the config and generated artifacts, applies the ordered source globs and checks the host language’s file filter. A directory can contain sources even when its own name matches no glob.

- For a file, the reader reports the current text if the file belongs to the project. A file that replaces a directory displaces all its descendants, even if the new file is outside the source globs.
- For a directory, the reader walks its subtree. The daemon compares the discovered files with the disk keys under that path and removes missing keys, including a former file at the directory’s own path. An empty directory clears the whole subtree.
- If the path no longer exists, the daemon removes the exact key and its descendants.
- On any other read error, the reader logs the failure. The daemon keeps the last text for an unreadable file. If directory enumeration fails partway through, the daemon applies successful reads but infers no deletions from that incomplete listing.

[The state handler](../../crates/isograph_cli/src/state.rs#L354-L395) applies the batch in one event. If any disk entries changed, it updates those [Pico sources](../../docs-website/docs/design-docs/pico.md#source) and schedules compilation and diagnostics once. [Each client’s open buffer](../../crates/isograph_compiler/src/database.rs#L95-L108) still takes precedence, even after a deletion. Closing the buffer reveals the latest disk text or absence.

## What does it cost?

Editing a known file takes one file read and a lookup by key. A directory scan reads the files in that subtree. Checking for former descendants of a removed or replaced path can require [walking the disk keys](../../crates/isograph_compiler/src/database.rs#L352-L375) once per batch. A full scan holds the discovered paths and text until the daemon applies the batch.

## What remains open?

The watcher [follows links](../../crates/isograph_cli/src/watch.rs#L120-L126) and [keys files by canonical path](../../crates/isograph_cli/src/watch.rs#L587-L616). A deleted link no longer tells us which target it named. I would keep canonical keys and leave a linked target alone while another project path still reaches it. Should the watcher continue to follow directory links? The [formatter skips links](../../crates/isograph_cli/src/format.rs#L60-L67). Skipping them during discovery would drop files reachable only through a link. The watch root and config reload behavior stay unchanged.
