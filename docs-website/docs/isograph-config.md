# The Isograph config

A project that uses Isograph has a config file. The compiler, the editors and the Babel plugin read it.

## Example

```json
{
  "source_files": [
    "src/**/*.iso",
    "src/**/*.ts",
    "src/**/*.tsx",
    "!src/**/*.test.ts"
  ],
  "output_directory": "src"
}
```

With this config, the compiler reads the `iso` literals of the files in `src` and writes the generated files into `src/__isograph`.

## Name and location

The file is named `isograph.config.json`, `isograph.config.js` or `isograph.config.ts`. If one folder contains several of them, the first name in this list wins.

A command uses the nearest config in the current folder or a folder above it. `isograph config-path` prints the path of that config. The flag `--config <path>` names another file. Its name can be different, but its extension must be `.json`, `.js` or `.ts`. The Babel plugin finds only the three standard names.

## Keys

The config has three keys. The compiler rejects any other key.

### `source_files`

This key is required. It is a list of patterns, relative to the folder of the config.

- `*` matches any characters except `/`, so `src/*.ts` matches `src/name.ts` and not `src/pets/name.ts`. `**` matches any number of folders.
- A pattern that starts with `!` excludes files. If several patterns match a file, the last one decides.
- A source file has the extension `.iso`, `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs` or `.cjs`. The compiler ignores other files, even if a pattern matches them.
- The compiler ignores files outside the folder of the config, and the files in `__isograph`.

### `output_directory`

This key is optional. It is a path relative to the folder of the config. The compiler creates the folder `__isograph` inside it.

:::warning
The compiler deletes every file in `__isograph` that it did not generate from this config. Do not put your own files there, and use another `output_directory` for each config.
:::

Without this key, the compiler checks the project and writes no files.

### `$schema`

This key is optional. It is the path or the URL of a JSON schema, and an editor uses it to complete and check the config. The compiler ignores its value. The schema is [`libs/isograph-compiler/isograph-config-schema.json`](https://github.com/isographlabs/isograph/blob/i2/libs/isograph-compiler/isograph-config-schema.json) in the Isograph repository.

## A config in JavaScript or TypeScript

The file exports the config as its default export. This is an `isograph.config.ts`:

```ts
const folder: string = 'src';

export default {
  source_files: [`${folder}/**/*.ts`, `${folder}/**/*.tsx`],
  output_directory: folder,
};
```

The compiler runs the file with the first of these programs that it finds: `bun`, `deno`, `node` with an installed `tsx`, `pnpm exec tsx`, `npx tsx`, `yarn exec tsx`, and `node` alone. We recommend that you install `tsx` in the project:

```sh
pnpm add --save-dev tsx
```

## Changing the config

The daemon reads the config again when the file changes. If the new config is not valid, `isograph errors` prints the reason, for example for a config on one line with the key `output_dir`:

```text
isograph.config.json: The config is not valid: unknown field `output_dir`, expected one of `$schema`, `source_files`, `output_directory` at line 1 column 47
```

After a change of `output_directory`, the compiler writes a new `__isograph` folder and leaves the old one in place. Delete the old folder yourself.
