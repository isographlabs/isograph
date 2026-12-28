# What a plan captures

This doc compares two designs. Nothing in it is approved, and [captured-values.md](../../pending/runtime/captured-values.md) does not wait for it.

A plan is a list of steps that run on one record. This doc is about what a plan reads from the plan around it.

## Which plans read something from outside

| In the source | Runs on | Runs when | Variables of the parent | Values of the parent |
| --- | --- | --- | --- | --- |
| `details: { name }` | the same record | with the parent | it is a part of the parent's plan | it is a part of the parent's plan |
| `owner { name }` | another record | with the parent | all of them | none |
| `when Some { name }`, `match` arms | the payload | with the parent | all of them | none |
| `load: fn() => { name }` | the same record | at each call | the ones that it lists | the ones that it lists |

- A nested selection set has no plan. Its selections are steps of the parent, so a field that both select is constructed once. Its object is made from positions in the values of the parent.
- `owner { name }` cannot use the parent's `name`, because that is the name of another record. If `owner` returns the same record, only a store can know it.
- A `fn` runs on the same record but at another time. It is the only plan that can use values of its parent.

So capturing values is unique to a `fn`. [super-and-root.md](../../pending/language/super-and-root.md) and [field-arguments.md](../../pending/language/field-arguments.md) would change that. Both let the plan of a child record read values of an ancestor. If one of them is approved, compare the designs again.

Capturing variables is not unique to a `fn`: the plan of `owner` receives the whole array of variables, and a `fn` lists the ones that it uses.

## Design A: two rules, as in captured-values.md

A nested plan receives all variables of its parent. A `fn` lists its variables and its values.

- The runtime has two arrays, `variables` and `values`.
- Only the step of a `fn` has lists.

## Design B: one rule

Each step that has a plan lists what the plan captures, and each plan has one array. The array starts with what the plan captured, then has the arguments of a call, then the values of the steps.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, design B
// `owner(size: $size) { Portrait(size: $size) }`. Position 0 is `$size`.
{ kind: 'ConstructField', field: owner, args: [{ kind: 'Value', index: 0 }], data: null, nested: ownerPlan, captured: [0] }
// `load: fn($other) => ...` with the variable at 0 and `name` at 1.
{ kind: 'Loadable', plan: loadPlan, captured: [0, 1] }
```

- The runtime loses the separate array of variables, and `args`, `data` and `captured` are all positions in the same array.
- The plan of `owner` no longer depends on how its parent numbers the variables, so two places can share one file.
- Each step with a nested plan gets a list, which is usually empty.
- The planner has to find the variables that a nested plan uses, after it has merged all readers of the field, and number them again. Today only a `fn` needs that.

## What the demo shows

71 steps in the generated files of the presidents demo have a nested plan, and 3 are a `fn`. 5 of the 36 record plans use a variable. No two plans are equal apart from the numbers of their variables, so design B does not save a file there.

## Recommendation

Design A for now. Design B is the simpler model for the runtime, but it moves work into the planner and adds 71 lists to the demo without a benefit that can be measured there. It becomes worth it when projects have many plans that differ only in the numbers of their variables.
