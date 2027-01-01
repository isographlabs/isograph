# The PRs for a type in front of a selection set

This series builds the blocks of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md): `Cell`, `Async`, `Result` or `Option` stands in front of a selection set, with a star or with a name that an entry before a field uses, and the layers that it removes leave the generated types and the values that a reader gets. Each PR that is on `i2` says so in its line. The owner approves each doc before its PR is built.

## The minimum

The PRs land in this order. Each line says what its PR depends on, and each file has one PR.

1. The parser accepts `Type*` and `Type(*name)` in front of a selection set, `*name` and `*_` before a field, and a block after the `=>` of a `fn`, and nothing reads them yet. The doc is [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md). It is built.
2. `Cell<T>` is a built-in type with a TypeScript type. The doc is [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md). It is built.
3. Validation accepts in front of a selection set only a type that can stand there. The doc is [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md). A PR on top of it makes the introduced name `_` an error: [pr-no-type-introduces-underscore.md](../../past/async-enum/pr-no-type-introduces-underscore.md). Both are built.
4. Validation checks each entry before a field against the layers of the field. The doc is [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md). It is built.
5. The type after `to` of each field of the GraphQL plugin and of the presidents demo whose value changes over time starts with `Cell`, and no function changes. The doc is [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md). It is built.
6. The function of a field whose type starts with `Cell` returns the cell, and TypeScript checks it. The PR changes generated TypeScript and adds one function to `@isograph/runtime`. The doc is [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md). It depends on 5. The owner approves it.
7. Braces and a `match` inside a `Cell` are an error unless a `Cell` in front of a selection set removes that `Cell`. The doc is [pr-braces-inside-a-cell-need-cell-in-front.md](./pr-braces-inside-a-cell-need-cell-in-front.md). It depends on 4 and 5. The owner approves it.
8. The braces after a member of a struct whose type starts with `Cell` select from the value in the cell. The doc is [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). It depends on 6 and 7. The owner approves it.
9. `_` is the opaque type in the type after `to`, and a field without `to` has it. The doc is [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), and the section ["Types"](./enum-layers-in-selection-sets.md#types) of enum-layers-in-selection-sets.md has the rules. It is built.
10. `createCell` and `mapCell` are in `@isograph/runtime`. The doc is [pr-cell-functions-in-runtime.md](../../past/async-enum/pr-cell-functions-in-runtime.md). It is built.
11. The `data` of a field has no constant cell around it. The doc is [pr-data-without-a-constant-cell.md](../../past/async-enum/pr-data-without-a-constant-cell.md). It is built.
12. `removeLayers` is in `@isograph/runtime`, with `flatMapCell` and `collectCells`. The doc is [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md). It depends on no PR of this list, and it is written for the `data` of 11. The owner approves it.
13. The compiler writes the type of a block and calls `removeLayers` in the generated plan. The doc is [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md). It depends on 1 to 8 and on 11 and 12. The owner approves it.
14. Every reader of both demos uses a type in front of its selection set. The doc is [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md). It depends on 13. The owner approves it.

## The milestone

After PR 14, `Cell*` and the other types in front of a selection set are used everywhere in the demos.

## After the minimum

The owner decided that nothing of this list is built before the milestone works.

1. A warning for an introduced name that no entry uses: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md). The owner has postponed it.
2. Tests and a section of the guide for `*_` before a field: [pr-stays-entry.md](./pr-stays-entry.md). The parser accepts `*_` from PR 1 of the minimum on, and `PetDetails` of `demos/pets` has one.
3. Hover on a type in front of a selection set, on an introduced name and on an entry, in two PRs: [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md), and then [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md).
4. The declaration with which an enum of a project or of a plugin can stand in front of a selection set: [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md).
5. A pattern of a `match` that writes the layer, as in `Cell => { … }` and `Ready(Ok) => { … }`. It has no doc yet, and the section ["`match`"](./enum-layers-in-selection-sets.md#match) of enum-layers-in-selection-sets.md has one line about it.
6. The stores cache an error as a value: [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md). No PR of the minimum needs it.
7. Suspense for a `Pending` value: [suspend-on-pending.md](./suspend-on-pending.md).

## What the owner decides before a PR of the minimum is built

Each line has its question in the list "The owner decides" of the file that it gives as its source.

- When are two values of a cell the same, so that the selections below a field are not constructed again: if they are identical, or also if they are the same variants around the same record? It blocks PR 6. Source: [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md#decisions-needed-before-the-build).
- Can a field that is declared on `Cell<T>` still be selected in the braces of a member of the type `Cell<Pet>`? It blocks PR 8. Source: [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md#decisions-needed-before-the-build).
- What is the rule for a type with a `Cell` and an `Array`? It blocks the readers with a list in PR 5, PR 13 and PR 14. Sources: [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md#decisions-needed-before-the-build), [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build) and [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md#decisions-needed-before-the-build). Item 4 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) says that no rule for a list is decided.
- Does PR 12 land on its own, or are its changes part of PR 13? It blocks PR 12. Source: [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build).
- What does `valueOfBlock` do at a list for a `'Cell'` entry? It blocks PR 13. Source: [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build).

## Other open decisions

- "Not decided" of the design doc, [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided), and of [suspend-on-pending.md](./suspend-on-pending.md#not-decided).
- "The owner decides" of each PR file after the minimum: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md#decisions-needed-before-the-build), [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build), [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md#decisions-needed-before-the-build), [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md#decisions-needed-before-the-build), [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build) and [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md#decisions-needed-before-the-build).
- "Built as written" of each PR file: [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#decisions-needed-before-the-build), [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md#decisions-needed-before-the-build), [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md#decisions-needed-before-the-build), [pr-braces-inside-a-cell-need-cell-in-front.md](./pr-braces-inside-a-cell-need-cell-in-front.md#decisions-needed-before-the-build), [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md#decisions-needed-before-the-build), [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build), [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build), [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md#decisions-needed-before-the-build), [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md#decisions-needed-before-the-build), [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build), [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md#decisions-needed-before-the-build), [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md#decisions-needed-before-the-build), [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build) and [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md#decisions-needed-before-the-build).
