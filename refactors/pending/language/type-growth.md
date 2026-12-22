# Why a 300-byte query used 1.89 GB

The December 22 audit measured peak resident memory during validation at `2187c006e`. Twenty nested selections of `dup` took 476 MB. Adding two more brought the process to 1.89 GB.

[Upstream type annotations](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs#L25-L30) have no generic parameters. In i2, `field<T> T.dup to Pair<T, T>` returns a pair whose two elements have the current record’s type. Starting on `User`, two selections give these successive types.

```text
// from refactors/pending/language/type-growth.md
User
Pair<User, User>
Pair<Pair<User, User>, Pair<User, User>>
```

[Substitution](../../../crates/iso_types/src/iso_type.rs#L97-L111) copies the entire previous type twice. At level 22 the expanded type contains 4,194,304 copies of `User` but only 23 distinct types. A parser depth limit misses this much duplication at shallow depths. [TypeScript alias extraction](../../../crates/typescript_artifacts/src/swc.rs#L37-L44) runs after validation has already paid the cost.

## What should change?

The compiler could intern each distinct type once and store two references to the same child in each pair. In this example, each selection would add one node. A traversal that follows both references independently still does exponential work.

The first regression test should count distinct nodes and visits as nesting increases. [Completion](../../../crates/isograph_compiler/src/schema.rs#L703-L720) also prints the target type. Editor messages need a limit on how much they expand, as [overlap diagnostics](../../../crates/iso_types/src/matching.rs#L63-L69) already have. Type checking must still use the exact type.
