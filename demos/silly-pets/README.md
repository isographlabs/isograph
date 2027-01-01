# Silly pets demo

A page that selects the fields and types of the plugin [`isograph_test_plugin`](../../crates/isograph_test_plugin/src/lib.rs), which has no use outside this demo and the tests. [Writing a plugin](../../docs-website/docs/plugins/writing-a-plugin.md) explains how a plugin works.

`pnpm watch` in the root of the repository builds everything and starts the app at <http://localhost:5201>. To start it without that command, build the Babel plugin as in [the quickstart](../../docs-website/docs/quickstart.md), and run these commands in this folder:

```sh
cargo build --bin isograph-test-plugin
pnpm iso start
pnpm dev
```

The program `isograph` does not have this plugin, so `isograph-test-plugin` compiles the demo.

## What the plugin defines

- `Root.silly` is the text of [`silly.txt`](./silly.txt). An edit of this file changes the page. An exclamation mark in the file is an error.
- `Root.sillyPet` is a `SillyPet`. This struct has the members `name` and `toys`, which is a `Cell`, and the plugin defines the fields `shout`, `birthday` and `bring` on it. `shout` has the global `voice`, which [`main.tsx`](./src/main.tsx) passes. `bring<U>(toy: U)` returns its argument.
- `log(text: String)` is a field of every type. It prints its text to the console of the browser when it is constructed and at its cleanup.

The plugin also adds a `log` to the start and the end of each `fn` and of each record of `Root.sillyPet`.

## What the demo adds

The demo declares fields of its own on `SillyPet`, which are `greeting`, `mood` and `Wish`. The enum `SillyMood<T> @unwrappable` is in [`sillyMood.iso`](./src/sillyMood.iso), and [`Wish`](./src/Wish.tsx) has the unwrap `SillyMood*`.
