# The PRs for a type in front of a selection set

This series builds the blocks of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md): `Cell`, `Async`, `Result` or `Option` stands in front of a selection set, with a star or with a name that an entry before a field uses, and the layers that it removes leave the generated types and the values that a reader gets. Of this series, only PR 7 of the minimum is on `i2`. The owner approves each doc before its PR is built.

## The minimum

The PRs land in this order. Each line says what its PR depends on, and each file has one PR.

1. The parser accepts `Type*` and `Type(*name)` in front of a selection set, `*name` and `*_` before a field, and a block after the `=>` of a `fn`, and nothing reads them yet. The doc is [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md). It depends on no other PR and knows nothing about types. The owner approves it.
2. `Cell<T>` is a built-in type with a TypeScript type. The doc is [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md). It depends on no PR of this list, and 1 and 2 do not depend on each other. Its built commit is on top of the PR of line 6 and reads nothing that PR adds. The owner approves it.
3. Validation accepts in front of a selection set only a type that can stand there. The doc is [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md). It depends on 1 and 2. The owner approves it.
4. Validation checks each entry before a field against the layers of the field. The doc is [pr-entry-validation.md](./pr-entry-validation.md). It depends on 1, 2 and 3. The owner approves it.
5. The fields of the GraphQL plugin and of the presidents demo declare `Cell`, and their readers get `Cell*`. The doc is [pr-fields-declare-cell.md](./pr-fields-declare-cell.md). It depends on 1 to 4. The owner approves it.
6. `_` is the opaque type in the type after `to`, and a field without `to` has it. The doc is [opaque-type-underscore.md](./opaque-type-underscore.md), and [declared-type-of-a-field.md](./declared-type-of-a-field.md) has the rules. It depends on no PR of this list. The owner approves it.
7. `createCell` and `mapCell` are in `@isograph/runtime`. The doc is [pr-cell-functions-in-runtime.md](../../past/async-enum/pr-cell-functions-in-runtime.md). It is built.
8. The `data` of a field has no constant cell around it. The doc is [pr-data-without-a-constant-cell.md](./pr-data-without-a-constant-cell.md). It depends on no PR of this list, and 6, 7 and 8 do not depend on each other. The owner approves it.
9. The braces of a field are on its named type. The doc is [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md). It depends on 4. The owner approves it.
10. `removeLayers` is in `@isograph/runtime`, with `flatMapCell` and `collectCells`. The doc is [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md). It depends on no PR of this list, and it is written for the `data` of 8. The owner approves it.
11. The compiler writes the type of a block and calls `removeLayers` in the generated plan. The doc is [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md). It depends on 1 to 5 and on 8, 9 and 10. The owner approves it.
12. Every reader of both demos uses a type in front of its selection set. The doc is [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md). It depends on 11. The owner approves it.

## The milestone

After PR 12, `Cell*` and the other types in front of a selection set are used everywhere in the demos.

## After the minimum

The owner decided that nothing of this list is built before the milestone works.

1. A warning for an introduced name that no entry uses: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md). The owner has postponed it.
2. What the entry `*_` means: [pr-stays-entry.md](./pr-stays-entry.md). The parser accepts `*_` from PR 1 of the minimum on.
3. Hover on a type in front of a selection set, on an introduced name and on an entry, in two PRs: [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md), and then [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md).
4. The declaration with which an enum of a project or of a plugin can stand in front of a selection set: [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md).
5. A pattern of a `match` that writes the layer, as in `Cell => { … }` and `Ready(Ok) => { … }`. It has no doc yet, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#after-the-minimum) has two lines about it.
6. The stores cache an error as a value: [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md). No PR of the minimum needs it.
7. Suspense for a `Pending` value: [suspend-on-pending.md](./suspend-on-pending.md).

## What the owner decides before a PR of the minimum is built

Each line has its question in the list "The owner decides" of the file that it gives as its source.

- What does the function of a field that declares `Cell` return? `iso` demands a `ConstructedField<ReadonlyCell<…>>` from it, so `latestRecord(…)` is a type error there. It blocks PR 5. Source: [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build).
- What is the rule for a type with a `Cell` and an `Array`? It blocks the readers with a list in PR 5 and PR 11. Sources: [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build) and [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build). Item 1 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided) is the same question.
- Which form does each reader of the demos get? It blocks the demo change of PR 11. Source: [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build).
- What are the braces of an arm of a `match` on if the payload of the variant has layers? It blocks PR 9. Source: [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md#decisions-needed-before-the-build).
- How does a step say that its nested plan runs on a variant? It blocks PR 9. Source: [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md#decisions-needed-before-the-build).
- What do braces do at an `Array` inside an enum layer? It blocks PR 9. Source: [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md#decisions-needed-before-the-build).
- What does an arm get whose payload contains the type parameter without being it? It blocks PR 9. Source: [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md#decisions-needed-before-the-build).
- Does PR 10 land on its own, or are its changes part of PR 11? It blocks PR 10. Source: [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build).
- What does `valueOfBlock` do at a list for a `'Cell'` entry? It blocks PR 11. Source: [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build).

## Other open decisions

- "Not decided" of each design doc: [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided), [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided), [declared-type-of-a-field.md](./declared-type-of-a-field.md#not-decided), [data-as-one-cell.md](./data-as-one-cell.md#not-decided), [opaque-type-underscore.md](./opaque-type-underscore.md#not-decided) and [suspend-on-pending.md](./suspend-on-pending.md#not-decided).
- "The owner decides" of each PR file after the minimum: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md#decisions-needed-before-the-build), [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build), [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md#decisions-needed-before-the-build), [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md#decisions-needed-before-the-build) and [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build).
- "Built as written" of each PR file: [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md#decisions-needed-before-the-build), [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md#decisions-needed-before-the-build), [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md#decisions-needed-before-the-build), [pr-entry-validation.md](./pr-entry-validation.md#decisions-needed-before-the-build), [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build), [pr-data-without-a-constant-cell.md](./pr-data-without-a-constant-cell.md#decisions-needed-before-the-build), [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md#decisions-needed-before-the-build), [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build), [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build) and [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md#decisions-needed-before-the-build).
