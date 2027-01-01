# `Async<T>` is a built-in enum

This PR declares the enum `Async<T>` in `built_ins.iso`. It changes no field and no demo code, and the PRs in [async-enum-prs.md](../../pending/async-enum/async-enum-prs.md) use the enum.

## The declaration

```iso
enum Async<T> @readonly @description(
  "A value that can still be loading. It is `Pending`, or `Ready` with a value of type `T`."
) {
  Pending
  Ready(T)
}
```

The declaration stands after `Array` in [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso), which is in the order of the alphabet.

## What follows

- `types.ts` of every project gets the type, as it has `Option` today:

```ts
export type Async<T> =
  & ({
    readonly kind: 'Async.Pending';
    readonly value: null;
  } | {
    readonly kind: 'Async.Ready';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Async', (value: T) => T];
  };
```

- A type, a `match`, a `when` and a value in an iso literal can use `Async` like every other enum. The compiler has no code for this enum.
- A project that declares an entity `Async` of its own gets the error that the name is defined more than once. Neither demo declares one.

## The files

- `crates/isograph_compiler/src/built_ins.iso`.
- The tests that list the built-in names: `crates/isograph_compiler/src/built_ins_file.rs`, the completion tests of `crates/isograph_lsp` and `crates/isograph_cli/tests/fixtures/lsp/type-completion`.
- The generated `sources/built_ins.iso` and `types.ts` of both demos.
- The lists of built-in types in `docs-website/docs/design-docs/mental-model.md`, `docs-website/docs/fields.md` and `docs-website/docs/isograph-rules.md`.
