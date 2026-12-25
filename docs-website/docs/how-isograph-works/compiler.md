# The Isograph compiler

The compiler is a program written in Rust, named `isograph`. This page describes what it does, for people who use it and for people who want to read its [source code](https://github.com/isographlabs/isograph/tree/i2/crates).

## One process for each config

`isograph start` starts a process in the background, the daemon. There is one daemon for each config file. The other commands and the editors connect to it:

- `isograph compile` and `isograph errors` start the daemon if it is not running, and print the errors that it finds.
- An editor starts `isograph lsp`, which passes messages between the editor and the daemon.

`isograph format` is an exception. It reads the files itself and needs no daemon.

[The workflow page](../workflow.md) describes the commands.

## From a change to the generated files

1. The daemon watches the folder of the config. When a source file changes, it reads the file again. For a file that is open in an editor, it uses the text in the editor for the answers to that editor. The generated files come from the files on disk.
2. It finds the `iso` calls in each JavaScript and TypeScript file. A `.iso` file contains only declarations.
3. It parses each literal. A literal with a syntax error does not affect the parsing of the other literals.
4. It checks the project. For example, each selected field must exist, and each argument must fit the type of its parameter.
5. If there are no errors, it generates the files and writes them. If there are errors, it writes nothing. [Generated files](./generated-artifacts.md) describes the files.

The daemon waits until 100 milliseconds have passed without another change before it compiles.

## Incremental compilation

The daemon keeps the results of earlier computations in memory. After a change, it computes again only what depends on the changed text. The library that does this is described in [its design doc](../design-docs/pico.md).

## What the compiler does not check

- It does not know TypeScript types. It does not check what the function of a field returns. The generated types let `tsc` check that, so a project needs both `isograph compile` and `tsc`.
- It ignores a call that it cannot read as an `iso` literal, for example a call whose argument contains `${...}`. The [Babel plugin](./babel-plugin.md#what-the-plugin-accepts) stops the build at such a call.

## Crates

- `isograph_cli` has the commands and the daemon. `ts_graphql_react_isograph_cli` builds the program `isograph` from it.
- `isograph_config` has the type of the config.
- `isograph_extract_typescript` finds the `iso` calls in a source file.
- `isograph_parser` parses literals and `.iso` files.
- `isograph_compiler` looks up the definitions, finds the errors and creates the plans.
- `iso_types` and `iso_value_check` have the types of the `iso` language and the check of a value against a type.
- `typescript_artifacts` creates the text of the generated files.
- `isograph_lsp` answers the requests of the editors.
- `pico` and `pico_macros` are the library for incremental computation.
- `swc_isograph_plugin` is the SWC plugin.

[The mental model](../design-docs/mental-model.md) defines the terms that the code uses. [The development workflow](../development-workflow.md) explains how to build it.
