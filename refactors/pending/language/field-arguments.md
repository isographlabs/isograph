# Passing one field’s result to another

```text
// from refactors/pending/language/field-arguments.md
field Root.Page {
  president(.successor(1).id) {
    Card
  }
}
```

This is a syntax proposal. Suppose `successor(1)` reads a local index and returns a record whose `id` is the number 2. The page calls `president(2)` and gets its usual result. The page only exposes `president` to its component.

We should let an argument read a field on the current record. The argument gets exactly the value a component would receive from that selection. The executor never waits for a promise, unwraps an option or chooses a default.

## Why the leading dot?

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_types/src/declarations/selection_argument.rs#L49-L61) accepts variables and input values. In [i2](../../../crates/isograph_parser/src/arguments.rs#L393-L423), `successor(1)` in argument position already means a constructor. Resolving it as a field when a field exists would let a new declaration change an existing program.

- `president(number)` reads a parameter. `president(.number)` reads a field on the parent of `president`.
- `president(.successor(1).id)` reads `successor` on that parent and `id` on the successor. The second dot follows the [dotted selection proposal](dotted-selections.md).
- In `president(.lookup(.number).id)`, both leading dots start on the same parent. An argument to `id` would start on the lookup result.

[Trustfall](https://github.com/obi1kenobi/trustfall/blob/5040324f52b8384db0427935d8b15e409b3c7d2e/docs/docs/language_reference/querying/filter.md#L41-L59) lets a query name a value with `@tag` and refer to it in a later filter. Its [edge arguments](https://github.com/obi1kenobi/trustfall/blob/5040324f52b8384db0427935d8b15e409b3c7d2e/trustfall_core/src/graphql_query/query.rs#L357-L381) take values directly. For iso, a path identifies the dependency without making sibling aliases into variables. Reordering selections or renaming a reader property leaves the call unchanged.

## What happens in Presidents?

The [demo](../../../demos/presidents/src/data-layer/fields.ts#L89-L117) already fetches the successor’s entire record. To show the successor’s card, the page can select it directly today.

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx
    successor: neighbor(number, Neighbor.Successor) {
      Card
    }
```

The proposed type check rejects `president(.neighbor(1, Neighbor.Successor).number)`. The [neighbor reader](../../../demos/presidents/src/data-layer/promisedRecord.ts#L28-L48) would give the path type `PromiseWrapper<number | null>`. The lookup can fail or find no successor. `president` needs a number. Even if we waited and extracted the number, the second call would fetch the same president again.

If a second operation genuinely depends on that number, a field on `President` can select `number` and start the operation when the record arrives. [The predecessor field](../../../demos/presidents/src/data-layer/fields.ts#L119-L137) already works this way. When there is no record the nested field never runs. If the consumer needs to observe absence or failure itself, its parameter must accept the whole result.

A better use in the demo would be `portraitAtSize(.number, 136)` on `President`. The [number field](../../../demos/presidents/src/data-layer/fields.ts#L14-L21) returns a number immediately. This lets a reusable image lookup take its ID from the record and its width from the caller.

## What does the compiler check?

The [reader contract](../../../libs/isograph-runtime/src/executionPlan.ts#L121-L182) lets a field with `to President` return a Boolean when selected alone and a wrapped record when selected with children. Neither result has to be a `President`. Inferring the argument type from `to` would be unsound even for a single segment.

I propose checking the field path, type arguments and parameter positions in iso. The host generator would also check that the complete reader output is assignable to the parameter type after substitution. In TypeScript the check must use the [generated output type](../../../crates/typescript_artifacts/src/output_type.rs#L58-L79) before the execution plan erases values to `unknown`. An error known only to TypeScript would initially appear in generated code. Getting that error in iso would require a declared output contract or host type information.

Completion after a leading dot lists fields on the current parent. After `.successor(1).` it lists fields on the declared target. Each segment has its own resolution path for hover and definition, even if the next segment is incomplete.

## How would the plan run?

- The [planner](../../../crates/isograph_compiler/src/execution_plan.rs#L288-L323) would visit argument dependencies before the consuming field. A finite expression such as `double(.double(1))` calls one field twice. A declaration of `a` that depends on `b(.a)` on the same record forms a cycle and must fail. An ordinary selection and an argument that request the same result share construction and cleanup.
- The consumer refers to the producer’s reader result by position in the current record’s values. An entrypoint variable indexes a different array. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L350) would need to pass the record’s values into argument substitution alongside the entrypoint variables. A direct reference needs no name lookup or record cache.
- If the consumer forwards that argument to a nested record, the nested plan must receive the original value. Index 0 in a child can mean something entirely different. The [nested call](../../../libs/isograph-runtime/src/executionPlan.ts#L298-L318) currently passes only entrypoint variables and the child record. It would need to pass the referenced parent values too.
- Identical paths on one record can share a result. Sharing `president(.selectedNumber)` with `president(2)` when the field returns 2 is a separate [record cache decision](../runtime/record-cache.md). A later edit does not rerun either constructor. If the producer returns a getter, the consumer receives the getter itself.

We can try `president(.selectedNumber)` independently of dotted selections. The longer example requires the dotted reader to preserve every wrapper. Both cases need the host type check and correct forwarding into child records.
