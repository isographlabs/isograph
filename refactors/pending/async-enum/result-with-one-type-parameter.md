# `Result<T>` has one type parameter

This PR changes the built-in enum `Result<T, E>` to `Result<T>`, whose `Err` holds a value of unknown type, and it adds the built-in entity for that value. No production code uses `Result` or `E` today. Only tests and docs do.

## The declarations

```iso
enum Result<T> @readonly @description(
  "The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err` with an error."
) {
  Err(Unknown)
  Ok(T)
}

entity Unknown @readonly @provided @description(
  "A value of any type. Nothing in iso reads it."
)
```

```rust
// crates/iso_types/src/built_in.rs
pub enum OpaqueBuiltIn {
    Array,
    Boolean,
    Number,
    Root,
    String,
    Unit,
    Unknown,
}

// crates/typescript_artifacts/src/native_type.rs
pub(crate) enum NativeType {
    String,
    Number,
    Boolean,
    Array,
    Null,
    Unknown,
}
```

## What follows

- `types.ts` of every project has this type, and the type of `Unknown` in TypeScript is `unknown`:

```ts
export type Result<$T> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: unknown;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $T) => $T];
  };
```

- `@provided` is valid on `Unknown`, because validation asks `OpaqueBuiltIn` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L542)).
- The value checker gets no rule for `Unknown`. Like every opaque entity without a literal form, only a variable of the type `Unknown` fits it, so an iso literal cannot write `Result.Err("text")`.
- An arm `Err => { … }` selects fields on `Unknown`. Only a field on every type, such as `field<T> T.luckyNumber`, is on it.
- `Result<T, E>` in the TypeScript of `@isograph/runtime` is another type ([PromiseWrapper.ts](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L3-L11)). This PR does not change it.

## The files

- `crates/isograph_compiler/src/built_ins.iso`, `crates/iso_types/src/built_in.rs`, `crates/typescript_artifacts/src/native_type.rs`.
- The tests that use `Result` as an enum with two type parameters declare an enum of their own: `crates/isograph_compiler/src/iso_type_tests/fields.rs`, `crates/isograph_compiler/src/iso_type_tests/matches.rs`, `crates/iso_types/src/iso_type.rs`, `crates/iso_types/src/matching.rs`, and the tests of `crates/isograph_lsp` in `completion.rs`, `definition.rs`, `file_diagnostics.rs` and `reference_index.rs`.
- The generated `sources/built_ins.iso` and `types.ts` of both demos.
- `docs-website/docs/design-docs/mental-model.md`, `docs-website/docs/fields.md` and `docs-website/docs/isograph-rules.md`. The sentence about `Result<Pet, Never>` in `fields.md` goes away.

## Not decided

- The name `Unknown` is a proposal.
