# Passing one field’s result to another

This proposal is deferred. The examples explore syntax and execution. No implementation is planned.

```text
// from refactors/pending/language/field-arguments.md
field Root.Page => {
  president(.successor(1).id) {
    Card
  }
}
```

Suppose `successor(1)` reads a local index and returns a record whose `id` is the number 2. The page calls `president(2)` and gets its usual result. The page only exposes `president` to its component.

We should let an argument read a field on the current record. The argument gets exactly the value a component would receive from that selection. The executor never waits for a promise, unwraps an option or chooses a default.

## Why the leading dot?

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_types/src/declarations/selection_argument.rs#L49-L61) accepts variables and input values. In [i2](../../../crates/isograph_parser/src/arguments.rs#L394-L413), `successor(1)` in argument position already means a constructor. Resolving it as a field when a field exists would let a new declaration change an existing program.

- `president(number)` reads a parameter. `president(.number)` reads a field on the parent of `president`.
- `president(.successor(1).id)` reads `successor` on that parent and `id` on the successor. The second dot follows the [dotted selection proposal](dotted-selections.md).
- In `president(.lookup(.number).id)`, both leading dots start on the same parent. An argument to `id` would start on the lookup result.

[Trustfall](https://github.com/obi1kenobi/trustfall/blob/5040324f52b8384db0427935d8b15e409b3c7d2e/docs/docs/language_reference/querying/filter.md#L41-L59) lets a query name a value with `@tag` and refer to it in a later filter. Its [edge arguments](https://github.com/obi1kenobi/trustfall/blob/5040324f52b8384db0427935d8b15e409b3c7d2e/trustfall_core/src/graphql_query/query.rs#L357-L381) take values directly. The proposed iso syntax borrows the distinction between a parameter and a value found during execution. Here the value becomes an argument to another field.

## Can an argument use a sibling result?

```text
// from refactors/pending/language/field-arguments.md
field Root.Compare(number: Number) => {
  first: localPresident(number) {
    next: successor {
      id
    }
  }
  second: president(%first.next.id) {
    Card
  }
}
```

Suppose the local index returns Washington and his successor’s ID is 2. The second selection calls `president(2)`. Only `localPresident` and `president` need to exist on `Root`. The lookup of `successor` starts on Washington. The reader receives both `first` and `second`.

The proposed `%` prefix introduces a reference to a selection result. The [lexer](../../../crates/isograph_parser/src/token_kind.rs#L15-L78) leaves that character available. In the example, `next` is the alias. Writing `%first.successor.id` is an error. Removing `id` also makes the reference invalid. A reference never adds an unrequested child to an existing selection. In the example, the ID must pass through two readers before the call to `president`.

- `president(number)` uses a parameter.
- `president(.number)` requests a field on the current record without adding it to the component’s data.
- `president(%number)` uses a selection named `number`. Both `number` and `number: selectedNumber` introduce that name.
- `president(%first.next.id)` reuses the path’s arguments and type arguments. A caller who wants a different argument must write another selection.

A sibling reference is useful when both calls need the same intermediate result. A leading dot is shorter when only the consumer needs it. Inlining a path that starts on the same parent can express the same lookup, but repeats its arguments and can drift when the author changes one copy.

## What can a nested selection see?

```text
// from refactors/pending/language/field-arguments.md
field Root.Search(query: String) => {
  results(query) {
    each {
      id
      score(%id, %preferences.language)
    }
  }
  preferences: viewer {
    language
  }
}
```

Each row supplies its own `id`. All rows share the language read on the enclosing page. The compiler resolves the first name against the [selection sets](../../../docs-website/docs/design-docs/mental-model.md#selectionset) that lexically contain the argument. It resolves every later segment inside the preceding selection. Source order has no meaning, so the reference to `preferences` works before its declaration.

- If two visible selection sets define `id`, `%id` is ambiguous. The author gives one selection a distinct alias. This preserves existing programs with repeated names and prevents adding a closer selection from silently changing a reference.
- A child alias stays in its selection set. The page can use `%preferences.language` but cannot use `%language` to reach into `viewer`. A separately declared field cannot read its caller’s aliases. It needs a parameter.
- A reference inside a list, record or constructor argument uses the same scope as the containing argument. A match arm can see enclosing selections. An alias local to one arm is unavailable in another arm or after the match.
- A name in a different reader is invisible even when both readers share construction. The compiler resolves names before merging plans. Moving a selection to another reader can therefore require passing a parameter.

An alternative is to mark the exact enclosing scope with one caret per level. Adding a pair of braces would change what the reference means. A separate binding such as `@tag` would let a reader rename an output independently of the argument reference, at the cost of a second namespace and another name to maintain.

## What value crosses the boundary?

`%first` passes the exact result of the selection, including its nested reader object. `%first.next.id` requests a projection along an existing path. With direct readers it yields the number. With a custom reader the compiler must preserve each enclosing field’s behavior, just as for [dotted selections](dotted-selections.md). The executor cannot implement this by indexing arbitrary JavaScript objects.

A projection may require another call to `readerSelectionSet` on the same constructed record. That shares construction, but a reader can allocate a new wrapper each time. If identity matters, passing the whole named result preserves it. A projection through an array keeps the collection shape supplied by its reader. A consumer expecting one ID cannot silently pick the first element. The `score` call above runs inside `each` for that reason.

This distinction limits the first useful experiment. Whole references such as `%id` work with an existing reader result. Paths such as `%first.next.id` also need a way to project a leaf through the reader of each field on the path. Until that is designed, the compiler should reject an unsupported projection at the first affected segment.

## How do dependencies affect construction?

The planner orders producers before consumers. In `Search`, it must obtain the language before starting the part of `results` that can construct rows. A parent can call `constructRecord` synchronously, so discovering that dependency when the first row runs is too late. The [nested plan](../../../crates/isograph_compiler/src/execution_plan.rs#L769-L826) needs the captured values in a stable order. Every row receives the language captured for that execution. A reusable plan cannot store one viewer’s actual language.

A reference identifies a particular reader result, including its projection. Two aliases bound to the same result can share the consumer. Two projections on one constructed field can yield different values. Keying the consumer by the producer’s field name alone would merge those calls incorrectly. An alias rename with all uses updated preserves sharing.

- `a: f(%b)` and `b: g(%a)` form a cycle. The diagnostic should show `a → b → a` at the offending references. A self-reference is the one-node case.
- `first: user { badge(%first) }` needs the completed user reader to construct one of its own children. That is also a cycle. Two aliases of a shared construction can hide the same dependency, so the planner must check again after merging.
- `user { id, badge(%id) }` is valid. The child already has its own record. The badge depends only on that record’s ID.
- Independent calls can start as soon as their inputs exist. Consumers release their resources before the producer they use. An asynchronous field still owns cleanup for records that arrive after disposal.

Completion after `%` lists visible aliases. Completion after `%first.` lists only the children of `first`. Go-to-definition on `next` visits the alias in the selection. On `successor` it visits the field declaration. Renaming the alias updates references bound to that selection. An unknown suffix leaves earlier segments navigable.

## What happens in Presidents?

The [demo](../../../demos/presidents/src/data-layer/fields.ts#L240-L257) already fetches the successor’s entire record. To show the successor’s card, the page can select it directly today.

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx
    successor: neighbor(termId, Neighbor.Successor) {
      when Some {
        Card
      }
    }
```

The proposed type check rejects `president(.neighbor(1, Neighbor.Successor).number)`. The [neighbor reader](https://github.com/isographlabs/isograph/blob/55f1802affb2838b62e3a8e80dac2b8d0c41d5c7/demos/presidents/src/data-layer/promisedRecord.ts#L8-L16) would give the path type `PromiseWrapper<number | null>`. The lookup can fail or find no successor. `president` needs a number. Even if we waited and extracted the number, the second call would fetch the same president again.

If a second operation genuinely depends on that number, a field on `President` can select `number` and start the operation when the record arrives. [The predecessor field](../../../demos/presidents/src/data-layer/fields.ts#L259-L272) already works this way. When there is no record the nested field never runs. If the consumer needs to observe absence or failure itself, its parameter must accept the whole result.

A better use in the demo would be `portraitAtSize(.number, 136)` on `President`. The [number field](../../../demos/presidents/src/data-layer/fields.ts#L14-L21) returns a number immediately. This lets a reusable image lookup take its ID from the record and its width from the caller.

## What does the compiler check?

A field with `to President` can give its reader a promise wrapper of a president, with or without a selection set. The type after `to` is therefore not the type of the value. Inferring the argument type from `to` would be unsound even for a single segment.

I propose checking the field path, type arguments and parameter positions in iso. The host generator would also check that the complete reader output is assignable to the parameter type after substitution. In TypeScript the check must use the [generated output type](../../../crates/typescript_artifacts/src/output_type.rs#L31-L75) before the execution plan erases values to `unknown`. An error known only to TypeScript would initially appear in generated code. Getting that error in iso would require a declared output contract or host type information.

Completion after a leading dot lists fields on the current parent. After `.successor(1).` it lists fields on the declared target. Each segment has its own resolution path for hover and definition, even if the next segment is incomplete.

## How would the plan run?

- The [planner](../../../crates/isograph_compiler/src/execution_plan.rs#L440-L498) would visit argument dependencies before the consuming field. A finite expression such as `double(.double(1))` calls one field twice. A declaration of `a` that depends on `b(.a)` on the same record forms a cycle and must fail. An ordinary selection and an argument that request the same result share construction and cleanup.
- The consumer refers to the producer’s reader result by position in the current record’s values. An entrypoint variable indexes a different array. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L565-L595) would need to pass the record’s values into argument substitution alongside the entrypoint variables. A direct reference needs no name lookup or record cache.
- If the consumer forwards that argument to a nested record, the nested plan must receive the original value. Index 0 in a child can mean something entirely different. The [nested call](../../../libs/isograph-runtime/src/executionPlan.ts#L483-L503) currently passes the entrypoint variables, the globals, the child record and an empty list of captured values. It would need to pass the referenced parent values too.
- Identical paths on one record can share a result. Sharing `president(.selectedNumber)` with `president(2)` when the field returns 2 is decided by the [store](../runtime/runtime-stores.md). A later edit does not rerun either constructor. If the producer returns a getter, the consumer receives the getter itself.

## When should we revisit this?

A concrete use that needs the same value in two sibling calls would justify trying `%id` first. That experiment would need to handle forwarding, wrong argument types and cycles. Enclosing references add captured values to nested plans. Projecting through custom readers also depends on the dotted selection design. A use case that only needs the successor’s card already works with braces. Step 7 of [runtime-stores.md](../runtime/runtime-stores.md), a request that depends on a field that can change, needs an answer to the same question.
