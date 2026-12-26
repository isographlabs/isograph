# Fixtures

Each folder here has one kind of fixtures, and each folder in it is a case.

- [`lsp`](lsp/README.md) has the requests of an editor and the responses of the language server.
- `compile` has projects and what `isograph compile` does with them.

## Compile fixtures

A case is a project, with the paths that its files have in a real project. The project can have a file `isograph.config.json`. Without this file, `src/**` are its source files. The test copies the project to a temporary folder and compiles it with the state, the reader of the disk and the writer of the daemon.

- `compile.expected` is the text that `isograph compile` prints in the folder of the project, without the colors.
- `generated-files.expected` lists the files that the command wrote. A project with errors gets only `built_ins.iso`. If the config does not parse, the output directory is not known, and the command writes no file.

For example, this is the `compile.expected` of a project whose file `src/b.iso` defines an entity again:

```text
src/b.iso:1:6: Entity `User` is defined more than once.
enum User {
     ^^^^
  Guest
}

src/a.iso:1:8: The earlier declaration.
struct User {
       ^^^^
  name: String
}

1 error
```

A path has `/` between its names on every system.

## Add or change a case

```sh
cargo test -p isograph_cli --lib fixtures
scripts/regenerate-lsp-fixtures.sh
git diff -- crates/isograph_cli/tests/fixtures
```

The first command checks all fixtures. The second one rewrites their `*.expected` files, and also writes the missing ones, so a new case starts with only its source files. The diff shows the changes of behavior. Git and the commit hooks leave the line endings and the whitespace of a case as they are.
