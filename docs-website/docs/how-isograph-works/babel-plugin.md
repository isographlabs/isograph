# The Babel plugin

The `iso` function throws an error when it runs. The Babel plugin `@isograph/babel-plugin` replaces each call of `iso` during the build, so the call never runs.

## Setup

The plugin needs an [Isograph config](../isograph-config.md) named `isograph.config.json`, `isograph.config.js` or `isograph.config.ts`. It searches for the config in the folder in which the build runs and then in each parent folder.

This config adds the plugin to Vite with `@vitejs/plugin-react`:

```ts title="vite.config.ts"
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react({ babel: { plugins: ['@isograph/babel-plugin'] } })],
});
```

The option `searchFrom` names another folder to start the search from:

```json
{
  "plugins": [["@isograph/babel-plugin", { "searchFrom": "./packages/app" }]]
}
```

## What the plugin does

### `fn` literals

The plugin replaces a `fn` literal with an import of its generated file. This is a part of `src/main.tsx` from [the introduction](../index.md#starting-the-app):

```tsx
const loadPetPage = iso(`fn(id: PetId) => PetPage(id)`);
```

The plugin changes it to this code:

```js
import _loadable from './__isograph/loadables/e41582c70e86fda3/loadable.ts';

const loadPetPage = _loadable;
```

The plugin computes the name of the folder from the exact text of the literal. Two things follow from this:

- The compiler must have generated the file before the bundler reads the import.
- Nothing may change the text of the literal before the plugin runs. For example, a plugin that removes whitespace from template literals has to run later.

### `field` literals

The plugin replaces a `field` literal and its call with the function:

```ts
export const name = iso(`
  field Pet.name to String
`)(({ self }) => applyDirectly(self.name));
```

```js
export const name = ({ self }) => applyDirectly(self.name);
```

### Type declarations

An `entity` literal becomes `void 0`. A `struct` or `enum` literal is a statement of its own, and the plugin removes the statement.

## What the plugin accepts

- `iso` must be a named import with the name `iso`. The plugin ignores `import { iso as other }`, and the call then throws at runtime. The compiler ignores the call too.
- The argument must be one template literal without `${...}`. For anything else, the plugin stops the build with an error.
- The result of a `struct` or `enum` literal cannot be assigned to a variable.

## The SWC plugin

`@isograph/plugin-swc` makes the same changes in a build that uses SWC. It cannot read the config itself, so its options contain the config:

```json
[
  "@isograph/plugin-swc",
  {
    "root_dir": "/absolute/path/of/the/folder/of/the/config",
    "config": {
      "source_files": ["src/**/*.ts", "src/**/*.tsx"],
      "output_directory": "src"
    }
  }
]
```
