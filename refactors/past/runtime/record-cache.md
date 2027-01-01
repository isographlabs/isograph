# When should equal field arguments share one construction?

This is a design discussion. The proposed scope is one construction of one record. The [photo review example](mutable-state.md#how-long-does-an-edit-last) shows how two independent readers can share an edit through local storage even when the runtime constructs the field twice.

## What should a reader observe?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/cache.ts#L462-L520) substitutes variables before forming a field key on a normalized record. It serializes object arguments. In i2 the [compiler](../../../crates/isograph_compiler/src/execution_plan.rs#L239-L327) already substitutes forwarded expressions and merges equal steps using the field declaration and its argument expressions. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L208-L283) substitutes the entrypoint values later. Two different variable positions can therefore cause two calls with identical inputs.

```ts
export const Compare = iso(`
  field Root.Compare(x: Number, y: Number) {
    left: president(x) { name }
    right: president(y) { term }
    exists: president(1)
  }
`)(({ data }) => …);
```

When the application opts into sharing for `president` and passes `(1, 1)`, the field runs once. The [demo resolver](../../../demos/presidents/src/data-layer/promisedRecord.ts#L14-L48) supplies three results. The left reader gets a promise wrapper containing the name selection or null. The right reader gets the term selection or null. The third gets a wrapper containing a Boolean. One cleanup releases the underlying request. Passing `(2, 2)` requires two constructions, as does `(1, 2)`. Passing `(2, 3)` requires three.

## Where should the cost go?

Keep the flat, ordered execution plan and the existing static sharing for every field. The proposed opt-in concerns only calls that become equal at runtime. A field author can promise that equal parameters on the same record may share a result, effects and lifetime. A caller cannot infer that promise from a return type. In particular, two list controllers with equal arguments can represent independent views. A field that needs independent instances even for identical expressions must already provide that distinction, for example by returning a factory.

The compiler can discard impossible collisions. A single occurrence, identical expressions already merged, and different fixed arguments need no comparison. A plan with no eligible group should execute today's code with no new per-step branch, map, key serialization or retention. Generated code can choose a prepared plan at the entrypoint boundary. Argument values come entirely from constants and entrypoint parameters. The same comparison applies to all 500 rows of a list, even though the constructors run separately for each row.

A general `getOrCreate` on every field wastes work on those rows. Calling it on a completed result also fails for the example. A synchronous first call can finish constructing the child before the runtime learns that the second reader needs `term`. A lookup during planning can accumulate reader requests before any field runs. For a pair, a direct comparison and two possible schedules are sufficient. A larger group should compare only candidate arguments and build a replacement schedule only on a collision. Enumerating every possible partition produces 5 schedules for 3 calls, 52 for 5 and 4,140 for 8. Do not generate that family of plans.

## What must the plan preserve?

- The declaration identifies the field. Two declarations may return the same JavaScript function but depend on different data. The [emitter](../../../crates/typescript_artifacts/src/generated_plan.rs#L154-L199) currently emits resolver references. The compiler can group by its existing key before emission. Across separately generated child plans it needs consistent declaration identity, independent of each file's import names.
- Compare arguments in declaration order after substitution. For TypeScript primitive values use `Object.is`. Numeric forms `1`, `1.0` and `1e0` agree, and `-0` differs from `0`. Maps alone conflate those zeros. Static numeric equivalence can reduce the work further but cannot settle the variable case.
- For declared immutable values, compare lists in order, records by declared member, and enums by variant and payload. Compare opaque host objects and callbacks by identity. The type determines which rule applies. Traversing arbitrary JavaScript objects would invoke getters and lose identity. A field that depends on the identity of two structurally equal records cannot opt into structural sharing. The design must settle how to supply type information for generic values and whether to admit cyclic or mutable inputs before extending structural comparison to them.
- Merge demand before the first constructor. Union the nested work and remember whether any reader omitted braces. Reuse each distinct projection once and preserve the aliases of each reader. Two source plans can both call their first result index zero. Remap both the [dependencies and the reader indices](../../../crates/isograph_compiler/src/execution_plan.rs#L406-L504). A child selected by both readers runs once. A child requested only by the other reader must still run.
- Check the dependencies of the field itself. If `Card(x)` reads `label(x)` and `Card(y)` reads `label(y)`, merging the cards after constructing both labels leaves redundant work. An opt-in for a parent also changes which dependencies get constructed. Build from the demanded results, preserve other uses of either label, and reject a sharing policy that would combine incompatible dependency instances. This is the hardest unresolved part of a per-field opt-in.
- Keep construction in dependency order. Prepare nested schedules lazily, once per distinct set of child demands within an execution. A [record plan may refer to itself](../../../crates/isograph_compiler/src/execution_plan.rs#L1541). Eagerly expanding child plans need not terminate. Store only the schedule across rows. Each call to `constructRecord` still owns its own values, even for [two occurrences of the same object](../../../libs/isograph-runtime/test/executionPlan.test.ts#L1067-L1082).
- Keep one cleanup per construction in reverse dependency order. The merged children are released before their parent field. The field still owns children that arrive asynchronously after disposal. No execution holds a second execution's cleanup.

## What did the measurements show?

The December 18 comparison measured caches shared across executions. A rerun on Node 24.12.0 with the current i2 executor used 50 records, 30 cheap fields per record and two root fields. Median construction took 47 µs on the compiled plan, 132 µs with a reference-counted lookup at every step, and 115 µs with a dynamic pull traversal. Disposal cost 1.7 µs, 24.3 µs and 24.5 µs respectively. Repeating an identical still-live entrypoint could hit the root in under 1 µs. The traversal called `mergedSelectionSet` for each demand. The per-step cache included a nested plan ID in its key. Neither demonstrates the three-reader contract above.

A separate experiment used the current TypeScript executor and three numeric calls on each row. Two nested readers selected a common child and one different child each. The third had no braces. It checked output, parent and child call counts and disposal counts for all five equality patterns. Timings include execution and disposal. Each figure is the median of three process medians after warmup. These synthetic measurements exclude network and React work.

- With one row and three different arguments, the original plan took 414 ns. Comparing arguments before preparing anything took 407 ns. Always constructing a map and rebuilding the schedule took 724 ns.
- With one row and all arguments equal, the original took 380 ns. Picking a prebuilt schedule took 283 ns. Rebuilding only on a collision took 506 ns. Fewer constructors can still cost more for cheap fields.
- With 50 rows and all arguments equal, the original took 15.30 µs. Picking a prebuilt schedule took 10.46 µs. Building the shared schedule once took 10.57 µs. With no collisions all three took about 16 µs.
- With 500 rows and all arguments equal, the original took 183 µs and building once took 125 µs.

The experiment supplied the child projections for this fixed case. It gives no cost estimate for a general merger of arbitrary recursive plans. The difference between 414 ns and 407 ns is too small to establish a speedup. The opt-out should avoid the mechanism by construction.

## What would settle the design?

1. Compare a field declaration opt-in with a whole-entrypoint opt-in. Use a shared data field, two independent list controllers and the `Card` dependency case above. The entrypoint option is simpler but forces unrelated stateful fields to accept sharing. Resolve which dependency instances a merged field is allowed to consume before choosing syntax.
2. Compare the emitted schedules for a pair, a group of three, and several independent groups. Measure generated bytes, warm and cold execution, allocation, and disposal for misses, partial matches and full matches. Include the actual Presidents plans. Reject designs that multiply independent choices into whole-plan variants or add a per-row lookup where one comparison suffices.
3. Exercise the nested example with synchronous, delayed, absent and repeated child records. Check the reader shapes, constructor counts and disposal order. Include disposal before arrival, distinct declarations backed by one function and a recursive plan that stops at a leaf. Compare the default path and artifacts against the existing executor.
4. Treat cross-path reuse separately. If two paths reach the same ID, a normalized store can already share their editable data. Sharing a live constructor as well requires a policy for late readers, changed record data, dependency invalidation and last-owner cleanup. A lookup that only returns the first result cannot satisfy those obligations.
