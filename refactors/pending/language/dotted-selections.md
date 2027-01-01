# What does a dotted selection return?

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_parser/src/parse_iso_literal.rs#L436-L481) and [i2](../../../crates/isograph_parser/src/selections.rs#L62-L188) give each selection one field name, an optional alias and an optional nested selection set. In [Nameplate](../../../demos/presidents/src/application/components/Nameplate.tsx#L13-L17), `name { asString { uppercase } }` gives the component `president.name.asString.uppercase`.

Expanding dots into braces would shorten the literal and leave the component unchanged. The reason to add dots is to let the component ask for a single value. With `name: name.asString.uppercase`, the component reads a string at `data.name`. The [closed prototype](https://github.com/isographlabs/isograph/pull/1475) tried this second meaning. The proposal below requires a decision about the reader API before implementation.

## Which names belong to the reader?

- The alias names the entire path. Without an alias, the reader uses the final field’s name. Both `author.name` and `editor.name` would produce `data.name`, so the [ordinary duplicate alias rule](../../../docs-website/docs/design-docs/mental-model.md#selectionset) requires an alias on at least one.
- Each segment takes its own type arguments, arguments and directives. If `page<User>(1)` leads to `Page<User>` and `field<T> Page<T>.first to T` exists, `page<User>(1).first.name` looks up `name` on `User`. Every intermediate field needs a `to` target. Without braces, the final field returns its ordinary unselected value (the record, for a field with `to`). In `page<User>(1).first { name, email }`, the braces belong to `first`.
- I propose reserving `.` for traversal and `::` for a future namespace. In `foo.bar`, `foo` runs. In `foo::bar`, `foo` only qualifies a field on the current record. Trying both lookups would let a new namespace change the meaning of existing code. The parser would need to distinguish `::` from the alias colon.
- [Resolution paths](../../../crates/isograph_compiler/src/selectable_for_path.rs#L221-L307) should preserve every segment. Completion in `foo.` and `foo.b` needs only the substituted target of `foo`. Completion in `foo::` would list namespace members. Hover, references and go-to-definition use the segment under the cursor. A broken suffix leaves earlier segments navigable.

## Who owns the result shape?

The [runtime](../../../libs/isograph-runtime/src/executionPlan.ts#L214-L222) gives each field a `read` callback, which returns what the reader receives for one record. It can return any value, because a reader without braces receives the record itself. A dot would let `read` return the next field's value, including primitives and null. The type of `read` does not change.

The enclosing field still chooses how to deliver that result. [Presidents](https://github.com/isographlabs/isograph/blob/55f1802affb2838b62e3a8e80dac2b8d0c41d5c7/demos/presidents/src/data-layer/promisedRecord.ts#L8-L16) would give `president(1).name.asString.uppercase` the type `PromiseWrapper<string | null>`. If a different leaf can itself return null, the reader loses the distinction between a missing record and a null leaf. Braces distinguish `null` from `{ name: null }`.

A promise returned by the leaf exposes another problem. [The pending reader](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L108-L132) passes the result through `.then`, which adopts a thenable. The resolved reader can [store the thenable itself](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L56-L68). The same selection could yield different values depending on timing. An asynchronous reader needs a way to preserve the value, such as boxing it, or to reject that projection. The runtime cannot infer a safe conversion from `to`.

A field targeting `Array<User>` exposes fields of the array. Its reader determines whether a promise wraps the array or each element. Traversing its elements would require a field such as `each`. Likewise, `Option<User>` requires a choice of variant. An exhaustive `match` would preserve `kind` and `value` and allow dots inside the `Some` arm. A dot alone cannot decide what `None` returns.

## What can be shared?

In `{ author { name }, byline: author.name }`, both readers should share [construction and cleanup](../../../libs/isograph-runtime/src/executionPlan.ts#L483-L503) for the same [field and arguments on one record](../../../crates/isograph_compiler/src/execution_plan.rs#L105). Their results differ. One reader builds an object and the other reads a single value. Identical projections under different outer aliases can share a result.

## What fails on long paths?

The [prototype's generated TypeScript](https://github.com/isographlabs/isograph/blob/956b14c3f/demos/presidents/src/__isograph/President/fields/Nameplate/param_type.ts#L9-L19) nests a `ReturnType` for each reader. Repeating a field that returns its parent crashed dprint at 130 dotted steps and at 75 braced levels. The generated files now share repeated and deep types through private aliases ([#1493](https://github.com/isographlabs/isograph/pull/1493)). Whether both examples finish and typecheck with it has not been tested. Replacing the chain with the leaf type would lose the promise wrapper in the Presidents example.
