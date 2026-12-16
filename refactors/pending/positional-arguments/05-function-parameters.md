# A field's function receives its arguments as its own parameters

This is change 5 of [../positional-arguments.md](../positional-arguments.md). It ships after [04-positional-values.md](../../past/positional-arguments/04-positional-values.md), and it is the runtime's half of arguments. After it, the runtime calls a field's function with `(input, ...arguments)`, a step's `args` are values without names, a variable in a plan is a position, and the `iso` types accept a tuple type for the arguments. The compiler still writes `args: []` on every step and names no tuple type. [06-plan-arguments.md](06-plan-arguments.md) changes that.

## What this doc rests on

- The owner decided what the function receives in these words: "Parameters containing a tuple seems like the right move. Actually, no, I think you're right: a tuple after the object seems fine." This doc reads "a tuple after the object" as the arguments following the object as the function's own parameters, `({ data }, size) => ...`, with one generated tuple type for all of them. The other reading is one second parameter that holds a tuple, `({ data }, [size]) => ...`. Under that reading the rest parameters of this doc become one parameter, in `isoTypes.ts`, in the four step function types and at the four calls in `runPlan`, and nothing else changes.
- The owner decided that nothing is omitted, so every position of a step's `args` and of the entrypoint's arguments has a value, and the runtime has no default and no absent case.
- The discussion doc has no open question, so nothing in this change waits for an answer.
- `context` and `item`, which [../runtime/parameters.md](../runtime/parameters.md) plans as properties of the object, are not part of this work. This doc neither adds them nor reserves a place for them.

## Upstream

Upstream's function receives one object, `{ data, parameters, startUpdate }` (`../isograph/libs/isograph-react/src/core/reader.ts:53-55`), in which `parameters` is keyed by name, and upstream's runtime composes variables by name at each field (`generateChildVariableMap`, `../isograph/libs/isograph-react/src/core/read.ts:464-487`). This doc deviates on the owner's decision. The closest thing in upstream is the second parameter of a component's function, which holds the component's props (`reader.ts:46-49`).

## What the user writes and sees

```tsx
// from demos/construction/src/HomePage.tsx, an example of change 6; the demo's literals are not changed by this doc
export const president = iso(`
  field Query.president(number: Int!) to President @disposable
`)((_input, number) => fetchPresident(number));
```

After this change alone, no field can declare an argument yet, because the planner still rejects it. What a user can observe is the type of the input. `({ parameters }) => ...` is a TypeScript error, because the input has no `parameters` property. A function that reads no argument is written as today.

## The `iso` types

Each of the four types gains a last type parameter, the tuple of the arguments, with the default `readonly []`. The generated overload of a field without arguments names no tuple, so it is unchanged.

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type IdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => TConstructedField,
) => (input: TInput) => TConstructedField;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
export type IdentityWithInputTo<
  TInput,
  TRecord,
  TParameters extends ReadonlyArray<unknown> = readonly [],
> = <TConstructedField extends ConstructedField<TRecord>>(
  field: (input: TInput, ...parameters: TParameters) => TConstructedField,
) => (input: TInput, ...parameters: TParameters) => TConstructedField;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type DisposableIdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => ItemCleanupPair<TConstructedField>,
) => (input: TInput) => ItemCleanupPair<TConstructedField>;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
export type DisposableIdentityWithInputTo<
  TInput,
  TRecord,
  TParameters extends ReadonlyArray<unknown> = readonly [],
> = <TConstructedField extends ConstructedField<TRecord>>(
  field: (
    input: TInput,
    ...parameters: TParameters
  ) => ItemCleanupPair<TConstructedField>,
) => (
  input: TInput,
  ...parameters: TParameters
) => ItemCleanupPair<TConstructedField>;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type IdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => TValue,
) => (input: TInput) => TValue;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
export type IdentityWithInput<
  TInput,
  TParameters extends ReadonlyArray<unknown> = readonly [],
> = <TValue>(
  field: (input: TInput, ...parameters: TParameters) => TValue,
) => (input: TInput, ...parameters: TParameters) => TValue;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type DisposableIdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => ItemCleanupPair<TValue>,
) => (input: TInput) => ItemCleanupPair<TValue>;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
export type DisposableIdentityWithInput<
  TInput,
  TParameters extends ReadonlyArray<unknown> = readonly [],
> = <TValue>(
  field: (input: TInput, ...parameters: TParameters) => ItemCleanupPair<TValue>,
) => (input: TInput, ...parameters: TParameters) => ItemCleanupPair<TValue>;
```

A function that declares fewer parameters than the tuple has is accepted, as TypeScript accepts it for every callback, and a function that declares more, or one of another type, is an error.

## A step's arguments and the variables

```ts
// from libs/isograph-runtime/src/executionPlan.ts
declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

type Args = ReadonlyArray<{
  readonly name: ArgumentName;
  readonly value: ArgumentValue;
}>;
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
/** One value for each argument definition of the step's field, in order. */
type Args = ReadonlyArray<ArgumentValue>;
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts
type FieldParameters = { readonly [name: ArgumentName]: JsonValue };

type ArgumentValue =
  | { readonly kind: 'Variable'; readonly name: VariableName }
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
/**
 * The `index` of a `Variable` is a position in the arguments that
 * `executeEntrypoint` receives.
 */
type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: number }
```

The other four kinds of `ArgumentValue` (`Literal`, `String`, `Object`, `List`) do not change.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
declare const variableNameBrand: unique symbol;
export type VariableName = string & { readonly [variableNameBrand]: true };

type Variables = { readonly [name: VariableName]: JsonValue };

type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue };

type FieldInput = {
  readonly data: { readonly [alias: SelectionName]: unknown } | null;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
type Variables = ReadonlyArray<unknown>;

type FieldInput = {
  readonly data: { readonly [alias: SelectionName]: unknown } | null;
  readonly self: unknown;
};
```

A variable's value is `unknown` where it is `JsonValue` today. The type of an argument is the backing type of an entity, which is any TypeScript type, and the runtime knows nothing about the values that it passes (`AGENTS.md`, "Invariants"). `JsonValue`, `FieldParameters`, `ArgumentName` and `VariableName` have no reader left and are deleted, and `libs/isograph-runtime/src/index.ts` drops its two lines `  type ArgumentName,` and `  type VariableName,`.

`executeEntrypoint`, `runPlan` and `pushSelectionSetResults` keep their signatures, in which `variables: Variables` is now the list. One list serves a whole execution, as one object does today.

## The call

Each of the four function types gains the type of the rest parameters. A step stores its field with `never` for it, as it does for the input.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
type FieldFn<TInput, TConstructed> = (
  input: TInput,
) => ConstructedField<unknown, TConstructed>;

type DisposableFieldFn<TInput, TConstructed> = (
  input: TInput,
) => ItemCleanupPair<ConstructedField<unknown, TConstructed>>;

type OpaqueFieldFn<TInput> = (input: TInput) => unknown;

type DisposableOpaqueFieldFn<TInput> = (
  input: TInput,
) => ItemCleanupPair<unknown>;
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
type FieldFn<
  TInput,
  TParameters extends ReadonlyArray<unknown>,
  TConstructed,
> = (
  input: TInput,
  ...parameters: TParameters
) => ConstructedField<unknown, TConstructed>;

type DisposableFieldFn<
  TInput,
  TParameters extends ReadonlyArray<unknown>,
  TConstructed,
> = (
  input: TInput,
  ...parameters: TParameters
) => ItemCleanupPair<ConstructedField<unknown, TConstructed>>;

type OpaqueFieldFn<TInput, TParameters extends ReadonlyArray<unknown>> = (
  input: TInput,
  ...parameters: TParameters
) => unknown;

type DisposableOpaqueFieldFn<
  TInput,
  TParameters extends ReadonlyArray<unknown>,
> = (input: TInput, ...parameters: TParameters) => ItemCleanupPair<unknown>;
```

The four step types store `FieldFn<never, never, never>`, `DisposableFieldFn<never, never, never>`, `OpaqueFieldFn<never, never>` and `DisposableOpaqueFieldFn<never, never>`. The comment above these types gains the sentence "The same holds for the type of the parameters."

`runPlan` substitutes once per step and spreads the result after the input.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables),
      self: record,
    };
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      self: record,
    };
    const parameters = substitute(step.args, variables);
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          input,
        );
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
        const constructedField = (
          step.field as FieldFn<FieldInput, ReadonlyArray<unknown>, unknown>
        )(input, ...parameters);
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(input);
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<
            FieldInput,
            ReadonlyArray<unknown>,
            unknown
          >
        )(input, ...parameters);
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts
        values.push((step.field as OpaqueFieldFn<FieldInput>)(input));
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
        values.push(
          (step.field as OpaqueFieldFn<FieldInput, ReadonlyArray<unknown>>)(
            input,
            ...parameters,
          ),
        );
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(input);
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<
            FieldInput,
            ReadonlyArray<unknown>
          >
        )(input, ...parameters);
```

`substitute` returns a list, and `argumentValue` reads a variable by its position. Every position has a value, so the `undefined` and `?? null` cases go.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
function substitute(args: Args, variables: Variables): FieldParameters {
  const parameters: { [name: ArgumentName]: JsonValue } = {};
  for (const { name, value } of args) {
    const substituted = argumentValue(value, variables);
    if (substituted !== undefined) {
      parameters[name] = substituted;
    }
  }
  return parameters;
}

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
): JsonValue | undefined {
  switch (value.kind) {
    case 'Variable':
      return Object.hasOwn(variables, value.name)
        ? variables[value.name]
        : undefined;
    case 'Literal':
    case 'String':
      return value.value;
    case 'Object': {
      const object: { [key: string]: JsonValue } = {};
      for (const [name, entry] of value.value) {
        object[name] = argumentValue(entry, variables) ?? null;
      }
      return object;
    }
    case 'List':
      return value.value.map((item) => argumentValue(item, variables) ?? null);
  }
}
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after this change
function substitute(args: Args, variables: Variables): ReadonlyArray<unknown> {
  return args.map((value) => argumentValue(value, variables));
}

function argumentValue(value: ArgumentValue, variables: Variables): unknown {
  switch (value.kind) {
    case 'Variable':
      return variables[value.index];
    case 'Literal':
    case 'String':
      return value.value;
    case 'Object':
      return Object.fromEntries(
        value.value.map(([name, entry]) => [
          name,
          argumentValue(entry, variables),
        ]),
      );
    case 'List':
      return value.value.map((item) => argumentValue(item, variables));
  }
}
```

The two source files with every change of this doc applied were formatted with prettier 3.6.2 and compiled with `tsc` 5.6.3 outside the repository, under the options of `tsconfig.build.json` (`strict`, `exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`, `noPropertyAccessFromIndexSignature`, `noUnusedLocals`, `noUnusedParameters`). The same compilation held the generated shapes of [06-plan-arguments.md](06-plan-arguments.md) and a field's function for each of the four `iso` types, with and without arguments.

## The compiler

Two lines of the printer change, so that the generated files match the runtime's types.

`param_type.rs` no longer writes the `parameters` property. The helper `empty_object` keeps its other caller.

```rust
// from crates/typescript_artifacts/src/param_type.rs
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type),
            property("parameters", empty_object()),
            property("self", self_type),
        ])),
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after this change
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type),
            property("self", self_type),
        ])),
```

`entrypoint.rs` passes an empty list where it passes an empty object.

```rust
// from crates/typescript_artifacts/src/entrypoint.rs
                Expression::Object(Vec::new()),
```

```rust
// from crates/typescript_artifacts/src/entrypoint.rs, after this change
                Expression::Array(Vec::new()),
```

`step_expression` in `crates/typescript_artifacts/src/execution_plan.rs` still writes `property("args", Expression::Array(Vec::new()))`, which is a valid `Args` before and after. The parser, validation, the planner, `iso.rs`, the transforms and the editor extensions do not change.

## The demo

No literal of the demo changes. One comment of the hand-written code changes, and 18 generated files are regenerated.

```tsx
// from demos/construction/src/HomePage.tsx
// A field receives `{ data, parameters, self }`: its braces' value, its
// arguments, and its record's backing data. A field declared without `to`
```

```tsx
// from demos/construction/src/HomePage.tsx, after this change
// A field receives `{ data, self }`, its braces' value and its record's
// backing data, and then its arguments. A field declared without `to`
```

- Each of the 14 `param_type.ts` files under `demos/construction/src/__isograph` loses the line `  readonly parameters: Record<PropertyKey, never>;`. No function of the demo reads `parameters`.
- Each of the 4 `entrypoint.ts` files passes `[]` where it passes `{}`.

```ts
// from demos/construction/src/__isograph/Query/fields/ProfilePage/entrypoint.ts
export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<
    Query__ProfilePage__output_type
  >;
```

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs: demos/construction/src/__isograph/Query/fields/ProfilePage/entrypoint.ts, the default export after this change
export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), [], record) as ItemCleanupPair<
    Query__ProfilePage__output_type
  >;
```

`DEMO` in `crates/isograph_compiler/src/test_profile.rs` does not change. The demo type-checks and runs as before, because `App.tsx` calls each entrypoint with the record only.

## Tests

- In `libs/isograph-runtime/test/executionPlan.test.ts` the helper type `Input` loses `readonly parameters: { readonly [name: string]: unknown };`. The 33 calls `executeEntrypoint(plan, {}, ...)` pass `[]`. The 112 `args: []` do not change. The imports of `ArgumentName` and `VariableName` go.
- The test "a field receives its arguments with variables substituted" is rewritten. Its step has `args: [{ kind: 'Variable', index: 0 }, { kind: 'Literal', value: 3 }, { kind: 'String', value: 'text' }, { kind: 'Object', value: [['key', { kind: 'Variable', index: 0 }]] }, { kind: 'List', value: [{ kind: 'Variable', index: 0 }] }]`, its field is `opaque('a', (_input, ...parameters) => parameters)` with the helper `opaque` widened to pass rest parameters on, it calls `executeEntrypoint(plan, ['value'], null)`, and it expects `['value', 3, 'text', { key: 'value' }, ['value']]`.
- One new test asserts the degenerate case, in which a step with `args: []` calls its field with the input only, so `parameters` has length 0.
- In `crates/typescript_artifacts/tests/generate_artifacts.rs`, the test `an_entrypoint_passes_an_empty_object_of_variables` asserts `executeEntrypoint(executionPlan(),[],record)`, and its name says an empty list. No test of that file asserts the `parameters` property, and no Rust test of another crate changes.
- The checks of the demo are `pnpm --filter construction-demo typecheck`, `pnpm --filter construction-demo build`, and `the_construction_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs`, which asserts that the demo's literals have no error and that the compiler writes its artifacts.
