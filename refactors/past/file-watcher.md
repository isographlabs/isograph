# Keeping the compiler’s files in sync with disk

The daemon reads each batch of file changes once and compares it with the disk. This doc covers a deleted symbolic link whose target still exists.

## How should we handle symbolic links?

[The watcher](../../crates/isograph_cli/src/watch.rs) follows links and stores a file under its path without links. If the links `src/a` and `src/b` lead to the same folder outside the project, the files in it have to stay in the compiler after `a` is deleted, because `b` still leads to them. The path of a deleted link no longer says where it led.

Only a file outside the project needs this care. A scan finds a source file in the project at its own path, also when a link leads to it.

A scan therefore returns the paths in the project that lead to a source file outside it, and the folders above them:

```rust
pub(crate) type LinkedPaths = BTreeSet<RelativePathToSourceFile>;

pub(crate) fn scan<TProfile: CompilationProfile>(
    config_path: &ConfigPath,
    globs: &ProjectGlobs,
    changes: BTreeMap<RelativePathToSourceFile, SourceFileEvent>,
    on_unreadable: impl FnMut(UnreadableFileError),
) -> (DiskScanEvent, LinkedPaths);
```

For `src/a -> ../../shared` and the file `../shared/x.iso`, these are `src/a/x.iso`, `src/a`, `src` and the config directory.

The `Watcher` keeps the linked paths. When one of them is created, deleted, moved or replaced, the daemon scans the whole project, as it does when it starts.

- A scan of the whole project that lists every folder replaces the linked paths. Any other scan only adds to them.
- If a folder cannot be listed, the scan removes no file and no linked path. The next change of the link scans the project again.
- A change of the text of a file in the project reads only that file.

The cost of a save of a file below a linked folder depends on the system:

- On Linux, the watcher follows links and reports the change at the linked path. An editor that saves through a rename replaces that path, so each such save scans the whole project.
- On macOS, the watcher does not report a change of a file outside the project. The save scans nothing, and the daemon reads the new text with the next scan of the whole project.

A link that leads to a source file through a second link is a limit. If the second link is in the project but not on the linked path, its deletion scans nothing more. The next command that reads the project, such as `isograph compile`, corrects the files.
