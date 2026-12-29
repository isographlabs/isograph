# Keeping the compiler’s files in sync with disk

The daemon reads each batch of file changes once and compares it with the disk.

## Symbolic links

A source file is a real file at its own path below the folder of the config. A path that is a link, or that goes through a linked folder, is not a source file. [The watcher](../../crates/isograph_cli/src/watch.rs) and `isograph format` use the same walk, which skips every link.

An event can name a link, or a path below one. Before the daemon reads a changed path, it checks that path and each folder above it, up to the folder of the config. If one of them is a link, the daemon reads nothing. The replacement of a real file or folder by a link is a change of its path, so the source files that were there leave the compiler.

The watcher does not follow links below the folder of the config. If it did, Linux would report a change in a folder that a link also leads to under only one of the two paths, and that can be the path through the link.

The config file, a folder above it and the `output_directory` can be links. The daemon resolves the path of the config when it starts. If the `output_directory` leads out of the folder of the config, the daemon watches it separately, through the link. If it leads to another folder in the folder of the config, the events have the path without links, so the daemon does not notice a manual edit of a generated file there.
