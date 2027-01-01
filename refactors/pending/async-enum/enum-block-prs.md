# The PRs for a type in front of a selection set

This series builds the blocks of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md): `Cell`, `Async`, `Result` or `Option` stands in front of a selection set, with a star or with a name that an entry before a field uses, and the layers that it removes leave the generated types and the values that a reader gets. Each PR that is on `i2` says so in its line. The owner approves each doc before its PR is built.

## The minimum

The PRs land in this order. Each line says what its PR depends on, and each file has one PR.

1. The parser accepts `Type*` and `Type(*name)` in front of a selection set, `*name` and `*_` before a field, and a block after the `=>` of a `fn`, and nothing reads them yet. The doc is [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md). It is built.
2. `Cell<T>` is a built-in type with a TypeScript type. The doc is [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md). It is built.
3. Validation accepts in front of a selection set only a type that can stand there. The doc is [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md). A PR on top of it makes the introduced name `_` an error: [pr-no-type-introduces-underscore.md](../../past/async-enum/pr-no-type-introduces-underscore.md). Both are built.
4. Validation checks each entry before a field against the layers of the field. The doc is [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md). It is built.
5. The type after `to` of each field of the GraphQL plugin and of the presidents demo whose value changes over time starts with `Cell`, and no function changes. The doc is [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md). It is built.
6. The function of a field whose type starts with `Cell` returns the cell, and TypeScript checks it. The PR changes generated TypeScript and adds one function to `@isograph/runtime`. The doc is [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md). It is built.
7. Braces and a `match` after a field are on its declared type without the layers that a type in front of a selection set removes, for a `Cell` and for an enum alike. The doc is [pr-braces-are-on-the-type-without-removed-layers.md](./pr-braces-are-on-the-type-without-removed-layers.md). It depends on 4 to 6, and on a change of `readMatch` that changes no generated plan and lands first: [pr-read-match-takes-the-arm-of-the-kind.md](../../past/async-enum/pr-read-match-takes-the-arm-of-the-kind.md). The owner approves it.
8. The braces after a member of a struct whose type starts with `Cell` select from the value in the cell. The doc is [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). It depends on 6 and 7. The owner approves it.
9. `_` is the opaque type in the type after `to`, and a field without `to` has it. The doc is [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), and the section ["Types"](./enum-layers-in-selection-sets.md#types) of enum-layers-in-selection-sets.md has the rules. It is built.
10. `createCell` and `mapCell` are in `@isograph/runtime`. The doc is [pr-cell-functions-in-runtime.md](../../past/async-enum/pr-cell-functions-in-runtime.md). It is built.
11. The `data` of a field has no constant cell around it. The doc is [pr-data-without-a-constant-cell.md](../../past/async-enum/pr-data-without-a-constant-cell.md). It is built.
12. `removeLayers` is in `@isograph/runtime`, with `flatMapCell` and `collectCells`. The doc is [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md). It is built.
13. The compiler writes the type of a block and calls `removeLayers` in the generated plan. The doc is [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md). It depends on 1 to 8 and on 11 and 12. The owner approves it.
14. Every reader of both demos uses a type in front of its selection set. The doc is [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md). It depends on 13. The owner approves it.

## The milestone

After PR 14, `Cell*` and the other types in front of a selection set are used everywhere in the demos.

## After the minimum

The owner decided that nothing of this list is built before the milestone works.

1. A warning for an introduced name that no entry uses: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md). The owner has postponed it.
2. Tests and a section of the guide for `*_` before a field: [pr-stays-entry.md](./pr-stays-entry.md). The parser accepts `*_` from PR 1 of the minimum on, and `PetDetails` of `demos/pets` has one.
3. Hover on a type in front of a selection set, on an introduced name and on an entry, in two PRs: [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md), and then [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md).
4. An enum of a project or of a plugin declares `@unwrap("Ok", "Err")` with its ok variant and its default variant, and can then stand in front of a selection set. `built_ins.iso` declares the same for `Async`, `Result` and `Option`: [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md).
5. A pattern of a `match` that writes the layer, as in `Cell => { … }` and `Ready(Ok) => { … }`. It has no doc yet, and the section ["`match`"](./enum-layers-in-selection-sets.md#match) of enum-layers-in-selection-sets.md has one line about it.
6. The stores cache an error as a value: [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md). No PR of the minimum needs it.
7. Suspense for a `Pending` value: [suspend-on-pending.md](./suspend-on-pending.md).
8. The function of a field whose type starts with `Cell` returns the cell itself, without `applyDirectly`, and the generated type of a reader has `ReadonlyCell<TRead>`: [pr-cell-fields-return-a-plain-cell.md](./pr-cell-fields-return-a-plain-cell.md). The owner asked for it.
9. Lists, in three PRs in this order. The braces after a value of the type `Array<X>` are on each `X`: [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md). A type in front of a selection set removes its layers inside a list: [pr-types-in-front-go-through-lists.md](./pr-types-in-front-go-through-lists.md). A field of the GraphQL plugin with a list of objects declares its list: [pr-graphql-list-fields-declare-their-list.md](./pr-graphql-list-fields-declare-their-list.md).

## What the owner decides before a PR of the minimum is built

Each line has its question in the list "The owner decides" of the file that it gives as its source.

- No PR of the minimum has a question for the owner. PR 8, 13 and 14 wait for the approval of their PRs.
- Lists: may a field that is declared on `Array<T>` be unreachable after a field for now? Source: [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md#the-owner-decides).

## Other open decisions

- "Not decided" of the design doc, [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided), and of [suspend-on-pending.md](./suspend-on-pending.md#not-decided).
- "The owner decides" of each PR file after the minimum: [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md#decisions-needed-before-the-build), [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build), [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md#decisions-needed-before-the-build), [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md#decisions-needed-before-the-build), [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build) and [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md#decisions-needed-before-the-build).
- "Built as written" of each PR file: [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#decisions-needed-before-the-build), [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md#decisions-needed-before-the-build), [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md#decisions-needed-before-the-build), [pr-read-match-takes-the-arm-of-the-kind.md](../../past/async-enum/pr-read-match-takes-the-arm-of-the-kind.md#decisions-needed-before-the-build), [pr-braces-are-on-the-type-without-removed-layers.md](./pr-braces-are-on-the-type-without-removed-layers.md#decisions-needed-before-the-build), [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md#decisions-needed-before-the-build), [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md#decisions-needed-before-the-build), [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build), [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md#decisions-needed-before-the-build), [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md#decisions-needed-before-the-build), [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build), [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md#decisions-needed-before-the-build), [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md#decisions-needed-before-the-build), [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build) and [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md#decisions-needed-before-the-build).
