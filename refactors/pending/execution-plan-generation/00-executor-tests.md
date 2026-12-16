# Step 0: unit tests of the executor

Overview: [overview.md](overview.md).

`libs/isograph-runtime/src/executionPlan.ts` has no test. This step adds `libs/isograph-runtime/test/executionPlan.test.ts`. Each test writes a plan by hand as a fixture, runs it with `executeEntrypoint`, and asserts the order in which fields are constructed, what each field receives, what waits on what, what is constructed when a wait ends, and what is disposed in which order.

The tests call fields that keep the contract (`../pico/plan-iso/i2/contracts.md`). No test asserts what the executor does with a field that breaks it: a field that returns the wrong shape, a plan with a wrong `valueIndex`, a `readerSelectionSet` that ignores `constructed`.

The tests run in CI today with no further change: `.github/workflows/js.yml` runs `pnpm --filter @isograph/runtime test`, and the pre-commit hooks run the same command. `libs/isograph-runtime/vitest.config.ts` typechecks the test files with `tsconfig.test.json`.

This step changes no file under `src/`. If a test shows that the executor does something other than what this document states, the step stops and reports the difference. It does not change the executor and does not change the assertion to match.

## The helpers, at the top of the test file

Every field writes to one log, which `beforeEach` empties. The fields are written inline in the test file. They use only what `@isograph/runtime` and `@isograph/disposable-types` export.

```ts
// hypothetical libs/isograph-runtime/test/executionPlan.test.ts
import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import { beforeEach, describe, expect, test } from 'vitest';
import {
  applyDirectly,
  executeEntrypoint,
  getPromiseState,
  transpose,
  wrapPromise,
  type ArgumentName,
  type ExecutionPlan,
  type PromiseWrapper,
  type SelectionName,
  type VariableName,
} from '../src/index';

let log: Array<string> = [];
beforeEach(() => {
  log = [];
});

type Input = {
  readonly data: { readonly [alias: string]: unknown } | null;
  readonly parameters: { readonly [name: string]: unknown };
  readonly self: unknown;
};

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex,
});

/** A promise and the function that resolves it, which only the test calls. */
function deferred<T>(): {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: unknown) => void;
} {
  let resolve: (value: T) => void = () => {};
  let reject: (error: unknown) => void = () => {};
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

/** A field declared without `to`. */
const opaque =
  (name: string, value: (input: Input) => unknown) => (input: Input) => {
    log.push(`construct ${name}`);
    return value(input);
  };

/** A field declared without `to` and with `@disposable`. */
const disposableOpaque =
  (name: string, value: (input: Input) => unknown) =>
  (input: Input): ItemCleanupPair<unknown> => {
    log.push(`construct ${name}`);
    return [value(input), () => log.push(`dispose ${name}`)];
  };

/** A field declared with `to` that leads directly to `record(input)`. A reader without braces gets `record(input)`. */
const direct =
  (name: string, record: (input: Input) => unknown) => (input: Input) => {
    log.push(`construct ${name}`);
    return applyDirectly(record(input), record(input));
  };

/** A field declared with `to` that leads to a record that arrives later. A reader without braces gets `'bare'`. */
const promised =
  <R>(name: string, record: Promise<R>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      noSelectionSet: () => 'bare',
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<PromiseWrapper<C>> =>
        transpose(wrapPromise(record.then(constructRecord))),
      readerSelectionSet: <C, T extends object>(
        constructed: PromiseWrapper<C>,
        read: (constructedRecord: C) => T,
      ): PromiseWrapper<T> => wrapPromise(constructed.promise.then(read)),
    };
  };

/** A field declared with `to` that leads to a list of records. A reader without braces gets the list's length. */
const list =
  <R>(name: string, records: ReadonlyArray<R>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      noSelectionSet: () => records.length,
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<ReadonlyArray<C>> =>
        joinCleanups(...records.map(constructRecord)),
      readerSelectionSet: <C, T extends object>(
        constructed: ReadonlyArray<C>,
        read: (constructedRecord: C) => T,
      ): ReadonlyArray<T> => constructed.map(read),
    };
  };

/** `field` with `@disposable`: the pair of what `field` returns and a cleanup that writes to the log. */
const disposable =
  <TInput, TField>(name: string, field: (input: TInput) => TField) =>
  (input: TInput): ItemCleanupPair<TField> => [
    field(input),
    () => log.push(`dispose ${name}`),
  ];
```

If `joinCleanups` or `transpose` does not accept these calls as typed, the helper gets the narrowest annotation that makes it typecheck. It does not get `any`.

A test awaits a resolved promise with `await promise` on the deferred promise and then one `await Promise.resolve()` per `.then` between that promise and the assertion. A test does not use timers or `setTimeout`.

## One test in full, as the pattern

```ts
// hypothetical libs/isograph-runtime/test/executionPlan.test.ts
test('the steps under a field run when its record arrives, and its siblings do not wait', async () => {
  const user = deferred<{ readonly name: string }>();
  const plan: ExecutionPlan = [
    // value 0: the braces { name } under `user`
    {
      kind: 'ConstructField',
      field: promised('user', user.promise),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: {
        steps: [
          // value 0
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as { name: string }).name),
            args: [],
            data: null,
          },
        ],
        selectionSets: [[select('name', 0)]],
      },
    },
    // value 1
    {
      kind: 'ConstructOpaqueField',
      field: opaque('Page', ({ data }) => data),
      args: [],
      data: [select('user', 0)],
    },
  ];

  const [value] = executeEntrypoint(plan, {}, null);
  const page = value as { readonly user: PromiseWrapper<{ readonly name: string }> };
  expect(log).toEqual(['construct user', 'construct Page']);
  expect(getPromiseState(page.user).kind).toBe('Pending');

  user.resolve({ name: 'Sam' });
  await expect(page.user.promise).resolves.toEqual({ name: 'Sam' });
  expect(log).toEqual(['construct user', 'construct Page', 'construct name']);
});
```

## The tests

One `describe('executeEntrypoint')`. Each row is one `test`. "Log" is the exact content of `log` at that point.

### One record

| Test | Fixture | Asserted |
| --- | --- | --- |
| steps run in plan order | three `opaque` steps `a`, `b`, `c` with `data: null` | Log `construct a`, `construct b`, `construct c`. |
| the entrypoint's value is the last step's value | the same plan, `c` returns `'c'` | The first element of the returned pair is `'c'`. |
| a field receives the object built from its braces | `a` returns `1`, `b` returns `2`, `c` has `data: [select('first', 0), select('second', 1)]` and returns its `data` | `c`'s value equals `{ first: 1, second: 2 }`. |
| a field without braces receives null as data | one `opaque` step that returns its `data` | The value is `null`. |
| a field receives the record as self | one `opaque` step that returns `self`; the record passed is an object | The value is that same object (`toBe`). |
| a field receives its arguments with variables substituted | one `opaque` step that returns `parameters`, with one argument of each `ArgumentValue` kind: `Variable`, `Literal`, `String`, `Object` holding a `Variable`, `List` holding a `Variable`; `variables` gives the variable a value | The value equals the object with every variable replaced. |
| the same plan runs twice independently | the three-step plan run twice | Log has the three lines twice, and neither run's cleanup throws. |

### A field with `to`

| Test | Fixture | Asserted |
| --- | --- | --- |
| a selection without braces gets noSelectionSet's value | `direct('user', () => 'record')` with `selectedWithoutSelectionSet: true`, `nested: null`; a reader `opaque` that returns `data` | The reader's `data.user` is `'record'`. |
| the steps under a field run on the record it leads to | `direct('user', () => userRecord)` with one nested `opaque('name')` that returns `self`, and one selection set | The reader gets `{ name: userRecord }`, and `name`'s `self` is `userRecord` (`toBe`). |
| the steps under a field run inside the field's step | the same, plus a sibling `opaque('after')` after `user` | Log `construct user`, `construct name`, `construct after`. |
| positions: without braces first, then one per selection set | `direct('user')` with `selectedWithoutSelectionSet: true`, nested steps `a` and `b`, and two selection sets `[select('a', 0)]` and `[select('b', 1)]`; a reader with `data: [select('bare', 0), select('first', 1), select('second', 2)]` | The reader's data equals `{ bare: record, first: { a: … }, second: { b: … } }`. |
| two readers of one field share one construction | the same fixture | Log has `construct user`, `construct a` and `construct b` once each. |
| a field under a field | `direct('user')` whose nested steps hold `direct('name')` whose nested steps hold `opaque('upper')`; each level has one selection set | The reader gets `{ user: { name: { upper: … } } }`. Log `construct user`, `construct name`, `construct upper`. |
| a nested field reads its own braces from its own record's values | under `user`: `opaque('id')` then `opaque('friend')` with `data: [select('id', 0)]` | `friend` receives `{ id: … }` built from the nested plan's values, not from the outer plan's. |

### A record that arrives later

| Test | Fixture | Asserted |
| --- | --- | --- |
| the steps under a field run when its record arrives, and its siblings do not wait | the test in full above | As written above. |
| each reader's wrapper resolves to that reader's object | `promised('user')` with nested `a`, `b` and two selection sets, read by two `opaque` readers | Before the resolve both wrappers are pending. After it, the first resolves to `{ a: … }` and the second to `{ b: … }`. Log has `construct a` and `construct b` once each. |
| a record that arrives under a record that arrives | `promised('user')` whose nested steps hold `promised('bestFriend')` whose nested steps hold `opaque('name')` | After `user` resolves: log gains `construct bestFriend` and not `construct name`. After `bestFriend` resolves: log gains `construct name`. |
| two fields wait independently | siblings `promised('first')` and `promised('second')`, each with one nested `opaque`; `second` resolves before `first` | The nested step of `second` is logged before the nested step of `first`. |
| a null record constructs nothing | a variant of `promised` written in the test, whose `mergedSelectionSet` constructs nothing when the record is `null` and whose reader gets `null`; the promise resolves to `null` | The reader's wrapper resolves to `null`, and the log has no line for a nested field. |

### A list of records

| Test | Fixture | Asserted |
| --- | --- | --- |
| the steps under a list run once per record, in list order | `list('friends', [r1, r2, r3])` with nested `opaque('name')` that logs and returns `self` | Log `construct friends`, then `construct name` three times. The reader gets `[{ name: r1 }, { name: r2 }, { name: r3 }]`. |
| equal records are constructed separately | `list('friends', [r1, r1])` | `construct name` is logged twice, and the reader gets two objects that are not the same object. |
| an empty list constructs nothing | `list('friends', [])` | The reader gets `[]`, and the log has only `construct friends`. |
| a list of records that arrive later | a field written in the test that leads to a list of promises, as the demo's `mountRushmore` does (`demos/construction/src/data-layer/promisedRecord.ts`, `promisedRecords`); the second record arrives first | `construct name` is logged for the second record before the first, and each wrapper resolves to its own record's object. |

### Disposal

| Test | Fixture | Asserted |
| --- | --- | --- |
| cleanups run in reverse order of construction | `disposableOpaque` steps `a`, `b`, `c` | After the returned cleanup: log ends `dispose c`, `dispose b`, `dispose a`. |
| a plan without a disposable field has a cleanup that does nothing | three `opaque` steps | The cleanup does not throw, and the log is unchanged. |
| what is constructed under a field is disposed before the field | `disposable('user', direct('user', …))` with a nested `disposableOpaque('name')`, then a sibling `disposableOpaque('after')` | Log after the cleanup ends `dispose after`, `dispose name`, `dispose user`. |
| every record of a list is disposed | `list('friends', [r1, r2])` with a nested `disposableOpaque('name')` | `dispose name` is logged twice. |
| disposal after the record arrived disposes what was constructed on it | `promised('user')` with a nested `disposableOpaque('name')`; resolve, then cleanup | Log ends `construct name`, `dispose name`. |
| disposal before the record arrives disposes its fields when it arrives | the same; cleanup, then resolve | After the cleanup the log has no `name` line. After the resolve it ends `construct name`, `dispose name`. |

### The plan of a page and a header that select one president

One test builds, with the helpers above, the plan of `entrypoint Query.HomePage` for the literals of `DEMO` in `crates/isograph_compiler/src/test_profile.rs`: `featuredPresident` is `disposable('featuredPresident', promised(…))`, `predecessor` is the same with its own deferred, `othersOnMountRushmore` is `disposable('othersOnMountRushmore', …)` over the field that leads to a list of promises, `name`, `yearsInOffice`, `number`, `asString` and `uppercase` are `direct`, `Header` is `disposableOpaque('Header', ({ data }) => data)`, as `DEMO` declares Header `@disposable`, and `HomePage` is an `opaque` field that returns its `data`. The steps, positions and selection sets are those of that plan. It asserts:

1. After `executeEntrypoint`: log `construct featuredPresident`, `construct Header`, `construct HomePage`. Both readers' `featuredPresident` wrappers are pending.
2. After `featuredPresident` resolves: the log gains, in order, `construct name`, `construct asString`, `construct uppercase`, `construct yearsInOffice`, `construct number`, `construct predecessor`, `construct othersOnMountRushmore`. Header's wrapper resolves to an object with exactly the keys `yearsInOffice` and `name`. HomePage's resolves to an object with exactly the keys `name`, `predecessor` and `othersOnMountRushmore`.
3. After `predecessor` resolves: the log gains `construct name`, and HomePage's `predecessor` wrapper resolves to `{ name: … }`.
4. After each record of `othersOnMountRushmore` resolves: the log gains one `construct name`.
5. After the cleanup: the log ends `dispose Header`, `dispose othersOnMountRushmore`, `dispose predecessor`, `dispose featuredPresident`.

## Checks

```sh
pnpm --filter @isograph/runtime test
pnpm --filter @isograph/runtime tsc
pnpm lint
```

One commit: `Test the execution plan executor`.
