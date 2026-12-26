# Why `Type0` does not fix type growth

The [Stepper artifact](../../../demos/presidents/src/__isograph/Root/fields/Stepper/param_type.ts#L6-L14) defines `Type0__Term` once and uses it for both neighbors. That saves space in the generated file. [SWC extracts aliases](../../../crates/typescript_artifacts/src/swc.rs#L37-L44) after Rust has already built the Isograph type and converted it to TypeScript syntax. Validation alone can exhaust memory without generating a file.

## Where the copies come from

[Upstream annotations](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs#L25-L30) have no generic applications. In i2 a field can use its parent's type twice.

```ts
// from refactors/pending/language/type-growth.md
iso(`struct Pair<A, B> { a: A, b: B }`)
iso(`field<T> T.dup to Pair<T, T>`)
iso(`entity Query`)
iso(`field Query.x { dup { dup { dup } } }`)
```

The first `dup` binds `T` to `Query`. The second binds it to `Pair<Query, Query>` and returns `Pair<Pair<Query, Query>, Pair<Query, Query>>`. Each [nested selection](../../../crates/isograph_compiler/src/validation.rs#L552-L602) repeats the operation.

At depth 22 the result contains 4,194,304 copies of `Query`. Only 23 types are distinct, counting `Query` itself. The December 22 audit measured peak resident memory during validation on [`2187c006e`](https://github.com/isographlabs/isograph/commit/2187c006e). The process used 476 MB at depth 20 and 1.89 GB at depth 22. The depth 22 input was 300 bytes. A depth limit above 22 would still allow this input.

A release build at `e382889db` measured the daemon after `isograph errors` on the same chain.

- At depth 10 it used 14 MB.
- At depth 14 it used 17 MB.
- At depth 18 it used 70 MB.
- At depth 20 it used 247 MB, and the generated `param_type.ts` was 3,684 bytes.

The owner deferred the fix because only a deep chain of fields that repeat their type parameter reaches these sizes. The [hover fixture](../../../crates/isograph_cli/tests/fixtures/lsp/generic-selection/main.ts.input) shows the type doubling over three levels.

## What needs to change, in order

### Share applied types in Rust

[`EntityType`](../../../crates/iso_types/src/iso_type.rs#L9-L22) currently owns a vector of complete child types. The compiler could intern one immutable node per entity name and ordered list of arguments. Each `IsoType` would hold a node handle or a type parameter name. [`EntityHead::apply`](../../../crates/iso_types/src/iso_type.rs#L55-L86) would still check arity. `map_arguments` would use the same constructor. The second pair would store the first pair’s handle in both positions.

Today [`bind`](../../../crates/iso_types/src/matching.rs#L22-L38), [`instantiate`](../../../crates/isograph_compiler/src/resolve_selection.rs#L388-L408) and [`IsoType::substitute_with`](../../../crates/iso_types/src/iso_type.rs#L97-L111) clone entire trees. They would copy handles instead. [`resolve_selection`](../../../crates/isograph_compiler/src/resolve_selection.rs#L490-L518) would still substitute the exact parameter and target types. Equality and hashing could use handles within the same database. When order matters, the compiler must order types by their contents, never by allocation order.

### Avoid expanding shared children

[`concrete_entity`](../../../crates/isograph_compiler/src/selectable_for_path.rs#L34-L43) and [`check_parent_type` during rename](../../../crates/isograph_lsp/src/rename.rs#L171-L184) would still descend twice through every pair. Each check should visit each node once per request. Substitution can reuse a result only under the same bindings. A structural comparison can reuse results for pairs of nodes.

[Completion](../../../crates/isograph_compiler/src/schema.rs#L703-L720), [hover](../../../crates/isograph_lsp/src/hover.rs#L293-L328) and diagnostics should stop formatting after a fixed amount of work and show an ellipsis. The [overlap check](../../../crates/iso_types/src/matching.rs#L58-L69) already limits the displayed example while preserving the exact answer.

### Generate aliases before building the TypeScript tree

[`selected_type`](../../../crates/typescript_artifacts/src/param_type.rs#L143-L153) passes instantiated arguments to [`typescript_entity_type`](../../../crates/typescript_artifacts/src/iso_type.rs#L37-L59), which recursively builds both children. For repeated applications, the generator could name the first pair once and write `Pair<Type0__Pair, Type0__Pair>` for the next level. It would reuse [the file's identifier allocator](../../../crates/typescript_artifacts/src/imports.rs#L169-L200) and preserve free type parameters. Caching and cloning a complete TypeScript subtree would still copy both children. The [SWC pass](../../../crates/typescript_artifacts/src/swc/type_aliases.rs#L22-L69) still handles repeated object shapes introduced by generation.

[compiler-architecture.md](../compiler-architecture.md) replaces `instantiate`, `resolve_selection` and `concrete_entity`. The bindings in its `SelectedField` hold complete types, so it does not fix the growth.

## Who owns the types?

[`ParentKeyId`](../../../crates/iso_types/src/matching.rs#L203-L214) demonstrates interning, but [its table](../../../relay-crates/intern/src/intern.rs#L661-L665) lives for the process. A daemon could retain every distinct type from past edits.

[Pico's `intern_value`](../../../crates/pico/src/database.rs#L346-L376) owns a value in the project database. [`intern_ref`](../../../crates/pico/src/database.rs#L468-L493) borrows an existing value and cannot own a temporary substitution result. Database ownership would require a lookup context in [`iso_types`](../../../crates/iso_types/Cargo.toml#L7-L16), which currently has no Pico dependency. The daemon runs Pico’s garbage collection after 30 seconds without activity, so a type that is interned for the process would outlive the memos that use it. If we choose Pico storage, we need to verify that cached parents keep their children alive across [garbage collection](../../../docs-website/docs/design-docs/pico.md#garbage-collection).

## How to verify the fix

- Compiler tests should build the chain at depths 10, 20 and 22. At depth 22 a single `concrete_entity` call on the final target should inspect 23 nodes and follow 44 child references. Matching `Pair<T, T>` against `Pair<Query, String>` must still fail.
- The benchmark should measure validation and generation separately, including peak memory across repeated edits, output size and `tsc` time. Compact aliases alone do not bound TypeScript's work when it compares or instantiates types.
