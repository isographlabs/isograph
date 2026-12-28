# `@isograph/babel-plugin`

This package exposes a babel plugin for use with Isograph. It is highly recommended.

## Installation:

First, install the package:

```bash
yarn add @isograph/babel-plugin
```

Next, add it to your `.babelrc`:

```js
module.exports = {
  plugins: ['@isograph'],
};
```

## What does it do?

This package replaces a `fn` literal with an import of its generated artifact. For example, ``iso(`fn(id: UserId) => UserPage(id)`)`` might get replaced with an import of `"../__isograph/loadables/46516f03646f85a6/loadable.ts"`. In a file Babel parses as a script, it becomes `require("../__isograph/loadables/46516f03646f85a6/loadable.ts").default` instead.

The folder is named by a hash of the text between the backticks. The plugin therefore has to run on the source file, before another tool rewrites the literal.

A `field` literal called with the field's function becomes that function. An `entity` literal, such as ``iso(`entity Owner`)()``, becomes `void 0`, since it declares an entity and has no runtime value.

The artifact is under `output_directory` from the config, relative to the config file. Without `output_directory`, it is under the config file's directory.

## How does it find the literals?

The plugin passes the text of each file to `babel_isograph_plugin.wasm`, which contains the Rust code with which the compiler finds the literals and checks the config. A wrong call of `iso`, such as one without a template literal, and a config that is not valid are errors of the plugin too. So is a syntax error in a file that calls `iso`, also for syntax that Babel can parse with a plugin and the compiler cannot, such as `a |> f`.

The text must be the one that Babel parsed. A program that calls `transformFromAst` has to pass the text as the second argument.

In the repository of Isograph, the WASM file is not in Git. `pnpm --filter @isograph/babel-plugin build` creates it, and needs the Rust target from `rustup target add wasm32-unknown-unknown`. Run the command again after a change of the Rust code.

## Where does it go in the list of plugins?

The plugin replaces the calls in `pre`, before the visitor of any plugin runs. The React Compiler can therefore be the first plugin in the list, as React recommends. A plugin that changes the calls in its own `pre` has to come after this one.

## Requirements

For this babel plugin to work, it must find an `isograph.config.json`, `isograph.config.js` or `isograph.config.ts` file. It is safe to put one at the root of your project. If a folder has more than one of them, the first name in that list wins, as in the compiler. The plugin evaluates a `.js` or `.ts` config with the same programs as the compiler: `bun`, `deno` (version 2), or `node`. Node runs the config with `tsx` if the project has `tsx` installed. Without `tsx`, a `.ts` config needs Node 22.18 or later, and not 23.0 to 23.5.

:::warning
The commands of the compiler have the option `--config` for a config with another name. The Babel plugin has no such option. Its option `searchFrom` names only the folder where the search starts, which is by default the folder in which the build runs.
:::
