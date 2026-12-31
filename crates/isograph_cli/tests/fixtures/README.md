# Fixtures

Each folder here has one kind of fixtures, and each folder in it is a case.

- [`lsp`](lsp/README.md) has the requests of an editor and the responses of the language server.
- `compile` has projects and what `isograph compile` does with them.
- `format` has projects and what `isograph format` does with them.

## Projects

A case of `compile` or `format` is a project, with the paths that its files have in a real project. The project can have a file `isograph.config.json`. Without this file, `src/**` are its source files. The test copies the project to a temporary folder and runs the command there. A path in an expected file has `/` between its names on every system, and `<project>` stands for the temporary folder.

## Compile fixtures

The test compiles the project with the state, the reader of the disk and the writer of the daemon. The compiler has the plugin `graphql`, which does nothing if the config of the project does not contain it. The cases of this plugin start with `graphql-`, and a comment in the source file says what the case does when it works. The expected files show what it does today.

- `compile.expected` is the text that `isograph compile` prints in the folder of the project, without the colors.
- `generated-files.expected` lists the files that the command wrote. A project with errors gets only `built_ins.iso`. If the config does not parse, the output directory is not known, and the command writes no file.
- `entities.expected` lists every entity of the project, including the built-in ones, with the location of each definition that go to definition finds. For example, `String __isograph/sources/built_ins.iso:44:8` says that line 44 of `built_ins.iso` defines `String`. An entity that is defined twice has two lines, and the first one is the definition that the compiler uses.
- Each generated file in `loadables`, `record_plans` and `plugins` has its text in a file with the same path and `.expected` at its end. A file in `loadables` is a top-level `fn`, and it imports its plan from `record_plans`. `plugins/graphql/store.ts` and `plugins/graphql/fetch.ts` are left out, because they are equal in every case.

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

## Format fixtures

- `check.expected` is the text that `isograph format --check` prints. The test fails if this command changes a file.
- `format.expected` is the text that `isograph format` prints after that.
- A file that `isograph format` changes has its new text beside it, for example `src/page.ts.expected` beside `src/page.ts`. A file without an expected file does not change.

Both texts are empty if every file is formatted. Otherwise each line is a message, and the exit status is 1. The messages are in the order of the paths. The cases show what the command does with the files of a project. The layout of each syntax is in the `format-*` cases of `lsp`.

## Add or change a case

```sh
cargo test -p isograph_cli --lib fixtures
scripts/regenerate-lsp-fixtures.sh
git diff -- crates/isograph_cli/tests/fixtures
```

The first command checks all fixtures. The second one rewrites their `*.expected` files, and also writes the missing ones, so a new case starts with only its source files. The diff shows the changes of behavior. Git and the commit hooks leave the line endings and the whitespace of a case as they are.
