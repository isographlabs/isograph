# `Result<T>` has one type parameter

This PR changes the built-in enum `Result<T, E>` to `Result<T>`, whose `Err` holds no value. No production code uses `Result` or `E` today. Only tests and docs do.

## The declaration

```iso
enum Result<T> @readonly @description(
  "The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err`."
) {
  Err
  Ok(T)
}
```

## What follows

- `types.ts` of every project has this type:

```ts
export type Result<$T> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: null;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $T) => $T];
  };
```

- An iso literal writes `Result.Err`, as it writes `Option.None`.
- An arm `Err => { … }` selects fields on `Unit`, as an arm of every variant without a payload does.
- `Result<T, E>` in the TypeScript of `@isograph/runtime` is another type ([PromiseWrapper.ts](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L3-L11)). This PR does not change it.

## The files

- `crates/isograph_compiler/src/built_ins.iso`.
- The tests that need an enum with two type parameters declare their own, `enum Either<T, E> { Ok(T), Err(E) }`. The other tests use `Result<T>`.
- The generated `sources/built_ins.iso` and `types.ts` of both demos.
- `docs-website/docs/design-docs/mental-model.md`, `docs-website/docs/fields.md` and `docs-website/docs/isograph-rules.md`. The sentence about `Result<Pet, Never>` in `fields.md` goes away.
