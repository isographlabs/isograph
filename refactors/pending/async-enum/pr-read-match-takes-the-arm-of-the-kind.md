# `readMatch` takes the arm whose `kind` is the `kind` of the record

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from `i2` at commit 3a1c9a05b4.

```ts
const readOption = readMatch([
  { kind: 'Option.None', valueIndex: 0 as ValueIndex },
  { kind: 'Option.Some', valueIndex: 1 as ValueIndex },
]);

readOption({
  values: [null, null],
  record: { kind: 'Option.None', value: null },
});
// Before this PR, it throws 'The record did not match any declared variant.'
// After it, it returns { kind: 'Option.None', value: null }.

readOption({
  values: [{}, null],
  record: { kind: 'Option.None', value: null },
});
// It returns { kind: 'Option.None', value: {} } before and after.
```

The first call changes its result. No generated plan makes it, because the arm of the variant of a record has an object or a `{ kind, value }` as its value today, so no reader of a project gets another value.

## What

```ts
// libs/isograph-runtime/src/executionPlan.ts. The signature stays.
export function readMatch(arms: ReadonlyArray<MatchArm>): Reader;
```

The reader that `readMatch` returns gets `{ values, record }`. It finds the arm whose `kind` is `record.kind` and returns `{ kind, value: values[valueIndex] }`. It throws the error of today if no arm has that `kind`. Before this PR, it returns the first arm whose value is not `null`.

## Why

In [pr-braces-are-on-the-type-without-removed-layers.md](./pr-braces-are-on-the-type-without-removed-layers.md), the arm of `Async.Pending` reads the payload of the variant, which is `null`. The reader of today finds no arm for that record.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts): `readMatch`, as above.
2. [executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts): in the test of a record without an active arm, `readOption` gets a record with the `kind` `'Option.Other'`, and `readMatch([])` gets a record with the `kind` `'Option.None'`. Both pass `record: null` today.

## Tests and demo

A test in `executionPlan.test.ts` asserts the first call above. No demo changes.

## Checks

```sh
pnpm compile-libs && pnpm --filter @isograph/runtime test
pnpm --filter pets-demo test && pnpm --filter presidents-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
```

## Depends on

It depends on no PR that is not on `i2`.

## Approval

`libs/isograph-runtime` is none of the core libraries of `AGENTS.md`, and the change is one function, so a subagent that did not write the PR reviews it, and it needs no approval of the owner.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- The executor passes the record on which a nested plan ran as `record`, so `readMatch` needs no new argument.
