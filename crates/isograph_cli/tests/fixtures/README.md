# Fixtures

Each folder here has one kind of fixtures, and each folder in it is a case.

- [`lsp`](lsp/README.md) has the requests of an editor and the responses of the language server.
- `compile` has projects and what `isograph compile` does with them.
- `format` has projects and what `isograph format` does with them.

## Projects

A case of `compile` or `format` is a project, with the paths that its files have in a real project. The project can have a file `isograph.config.json`. Without this file, `src/**` are its source files. The test copies the project to a temporary folder and runs the command there. A path in an expected file has `/` between its names on every system, and `<project>` stands for the temporary folder.

## Compile fixtures

The test compiles the project with the state, the reader of the disk and the writer of the daemon. The compiler has the plugins `graphql`, `a` and `b`. A plugin does nothing if the config of the project does not contain it. The cases of `graphql` start with `graphql-`, and those of `a` and `b` with `plugin-`.

The config of `a` and of `b` is a list of files. The first file declares the types and fields of the plugin as `iso` literals, and comments in it add errors and files. The documentation of `IsoPlugin` in `src/state/tests/iso_plugin.rs` lists these comments.

In each case, a comment in the source file says what the case does when it works. The expected files show what it does today.

- `compile.expected` is the text that `isograph compile` prints in the folder of the project, without the colors. If the command fails, it is the message of the failure.
- `generated-files.expected` lists the files that the command wrote. A project with errors gets only `built_ins.iso`. If the config does not parse, the output directory is not known, and the command writes no file.
- `entities.expected` lists every entity of the project, including the built-in ones, with the location of each definition that go to definition finds. For example, `String __isograph/sources/built_ins.iso:44:8` says that line 44 of `built_ins.iso` defines `String`. An entity that is defined twice has two lines, and the first one is the definition that the compiler uses.
- Each generated file in `loadables` and `plugins` has its text in a file with the same path and `.expected` at its end. A file in `loadables` is a top-level `fn` with its plan and each plan that it reaches. `plugins/graphql/store.ts` and `plugins/graphql/fetch.ts` are left out, because they are equal in every case. Empty files are left out too.

### The run of a GraphQL case

A case of the plugin `graphql` without a compile error also has a file `server.ts`. It exports `rootValue`, from which the package `graphql` answers each query, and `args`, the arguments of each top-level `fn` by its text. A nested `fn` with parameters has its arguments there too, by its key on the page.

`demos/pets/test/graphqlFixtures.test.ts` calls each top-level `fn` twice with the same store, and each nested `fn` on the page after the response. It does not compile anything, because it imports the expected files of `loadables` and `plugins`. `run.expected` shows the result:

- Each query with line breaks added, with its variables and its response. The test fails if a query is not valid for the schema.
- The store after all responses. `Pet 1.name` is the field `name` of the `Pet` with the ID `1`.
- The page after all responses, without its cells and promises. `requests` in a nested `fn` are the numbers of the requests that its call sent.
- For the second call, also the page before the response, with the values that the store has already. It has `…` for each nested `fn`, because nothing has called them yet.

A field without a value is `waits` in the store and on the page.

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

The first command checks all fixtures. The second one rewrites their `*.expected` files, and also writes the missing ones, so a new case starts with only its source files. After it, `pnpm --filter pets-demo test --update` does the same for each `run.expected`. The diff shows the changes of behavior. Git and the commit hooks leave the line endings and the whitespace of a case as they are.
