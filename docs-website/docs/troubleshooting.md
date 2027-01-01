# Troubleshooting

`isograph errors` prints the errors of the project. `isograph logs` follows the daemon’s log.

## Debug logging

The first command restarts the daemon with debug logging enabled. The second shows the recorded debug events as you reproduce the problem. The `--level` flag only changes what you see.

```sh
ISOGRAPH_LOG_LEVEL=debug isograph restart
isograph logs --level debug
```

Afterward, `isograph restart` restores the default log level. The file can contain source text, so read it before you share it.

## The compiler does not run

### `no isograph.config.json, isograph.config.js, or isograph.config.ts at or above ...`

The command found no config. Run it in the folder of the project, or name the config with `--config <path>`.

### `the running daemon is a different build of isograph`

The daemon was started by another version of the `isograph` program. Run `isograph restart`.

### `The config is not valid: unknown field ...`

The config has a key that the compiler does not accept. `schema`, `project_root`, `artifact_directory` and `options` are keys of an older version. [The config page](./isograph-config.md) lists the keys.

### `node failed on .../isograph.config.ts: ...`

The program that runs the config reported an error, which follows in the message. An older version of Node cannot run TypeScript. Install `tsx` in the project, or write the config as `isograph.config.json`. The start of the message is `bun` or `deno` if the compiler found one of these programs. [The config page](./isograph-config.md#a-config-in-javascript-or-typescript) has the details.

### The daemon does not answer

`isograph restart --force` kills the daemon and starts a new one.

## The generated files are missing or old

- The compiler does not update the generated files while the project has an error. Run `isograph errors`.
- The generated files are in the folder `__isograph` inside `output_directory`. Without this key, `__isograph` is next to the config.
- The daemon stops when nothing uses it for 60 minutes. Run `isograph status`, and `isograph start` if it is not running.
- The patterns in `source_files` may not match the file. A `.tsx` file needs a pattern such as `src/**/*.tsx`.

## Errors in a literal

### ``Field `Pet.age` is not defined.``

`Pet` has neither a member nor a field with this name. Check the name. If the field exists, check that the file that declares it matches `source_files`. Otherwise add a member to the struct, or [declare a field](./fields.md#fields).

### ``Field `Pet.name` is defined more than once.``

Two literals declare the field, or `Pet` has a member with this name. A selection reads a member without a field, so remove a field that only returns the member. If the field does something else, give it another name.

### `Expected a comma, a line break, or '}'`

Two selections are on one line. Write each selection on its own line, or put a comma between them.

### `Expected a selection, found unsupported character.`

The literal contains a character that the language does not have, such as `$`. The first words of the message say what the compiler expected at that place. For `pet($id)`, the message is `Expected a value, found unsupported character.` Write `pet(id)`.

### `A comment is not allowed here.`

Write the comment above the literal, or outside of the declarations of a `.iso` file.

### ``This isograph field literal must be exported, for example as `export const name` ``

The generated files import the function of the field, so the file has to export it, as in `export const name = iso(...)(...)`.

### `Isograph literals must be immediately called, and passed a function`

A `field` literal needs its function in the same expression, directly after the literal.

### ``The names of the fields `Pet.Card` and `Pet.card` differ only in case.``

The two fields would get the same folder on macOS and Windows. Rename one of them.

### ``The parameter `id` is not used.``

The selection of a `fn` does not use one of its parameters. Remove the parameter, or pass it to a selection.

### `This selection needs an alias`

A group of selections needs a key, for example `details: { name }`.

### ``This match needs an arm for `None`.``

A `match` needs one arm for each variant. `_ => {}` as the last arm covers the variants that remain.

### `... selects itself on the same record`

The field needs its own value, directly or through other fields of the record, so it cannot be constructed first. Remove one of the selections. A field can select itself on another record, as in the example with `allNames` below.

## Errors from TypeScript

### `An import path can only end with a '.tsx' extension when 'allowImportingTsExtensions' is enabled.`

The generated files import your source files with their extension. Add the option to `tsconfig.json`. [The quickstart](./quickstart.md#allow-imports-with-a-typescript-extension) explains which option your project needs.

### `Function implicitly has return type 'any' because it does not have a return type annotation`

This is error TS7024. It appears for a field that selects itself on another record and computes its value from the selected value. Several other errors appear next to it. Add a return type to the function, and all of them go away:

```iso title="src/categories/categories.iso"
struct Category {
  name: String
  children: Array<Category>
}
```

```ts title="src/categories/categories.ts"
import { iso } from '../__isograph/iso';

export const allNames = iso(`
  field Category.allNames => {
    name
    children {
      allNames
    }
  }
`)(
  ({ data }): ReadonlyArray<string> => [
    data.name,
    ...data.children.flatMap((child) => child.allNames),
  ],
);
```

If several fields select each other, a return type on one of them is enough.

### A string does not fit a type such as `PetId`

TypeScript does not accept a plain string as a `PetId`. Write `brand<PetId>('p1')`, with `brand` from `@isograph/runtime`.

## Errors in the build and at runtime

### `iso: Unexpected invocation at runtime.`

The [Babel plugin](./how-isograph-works/babel-plugin.md) did not replace the call. Check that the plugin is in the config of the bundler.

### `.../babel_isograph_plugin.wasm does not exist.`

The Babel plugin is not built. [The quickstart](./quickstart.md#build-the-babel-plugin) has the command.

### `The iso function cannot be renamed.`

The compiler and the plugins find the calls by the name `iso`, so `import { iso as other }` is an error. Write `import { iso }`.

### `Failed to load url ./__isograph/loadables/.../loadable.ts`

This is the message of Vite. The generated file of a `fn` literal does not exist. Run `isograph errors`. If there are no errors, check that no other tool changes the text of the literal before Babel reads the file.

### `No config found. Do you have an isograph.config.json, ...`

The Babel plugin searches from the folder in which the build runs. Start the build in the folder of the config, or set the option `searchFrom`.

### A request is sent twice

Each call of the function of a `fn` literal constructs its fields again. If a component makes the call while it renders, React can make the call more than once. Make the call outside of rendering, for example when the route changes, and call the cleanup when the page closes.
