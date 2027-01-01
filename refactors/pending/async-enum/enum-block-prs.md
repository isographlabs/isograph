# The PRs for an enum in front of a selection set

This page lists the PRs that build [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), in the order in which they are built, with the doc of each PR, what it depends on, who approves it and which decisions are open. The minimum is the explicit form, in which an enum introduces a name and an entry before a field removes one layer: `Async(*await) Result(*catch) { *catch *await name }`. Everything else follows the minimum. No PR of this page is built.

## The minimum

The two tracks are built at the same time. A PR of track B depends on the PRs before it in its track, unless its line says otherwise. Each line of track A says what its PR depends on.

### Track A: the cells

1. `_` is a type, and a field without `to` has it. The doc is [opaque-type-underscore.md](./opaque-type-underscore.md). It depends on no other PR. It changes the iso syntax, so the owner approves it.
2. `Cell` can be written in the type after `to`. The doc is [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md), and [declared-type-of-a-field.md](./declared-type-of-a-field.md) has the rules. It depends on PR 1. It changes the iso syntax, so the owner approves it.
3. `createCell`, `mapCell` and `flatMapCell` are in `@isograph/runtime`. The doc is [data-as-one-cell.md](./data-as-one-cell.md). It depends on no other PR. A subagent reviews it, and the owner approves it.
4. The stores cache an error as a value. The doc is [data-as-one-cell.md](./data-as-one-cell.md). It depends on PR 4 of [async-enum-prs.md](./async-enum-prs.md). A subagent reviews it, and the owner approves it.

[cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) says what else the two tracks need, so that `Cell*` and `Cell(*live)` in front of a selection set collect the cells of its fields.

### Track B: the explicit form

1. The parser accepts an enum that introduces a name in front of a selection set, and the name before a field. The doc is [enum-block-syntax.md](./enum-block-syntax.md). It depends on no other PR. It changes the iso syntax, so the owner approves it.
2. An entry before a field is validated against the type of the field. The doc is [enum-name-usage-validation.md](./enum-name-usage-validation.md). A subagent reviews it, and the owner approves it.
3. The braces of a field are on its named type. The doc is PR 1 of [enum-block-transformation.md](./enum-block-transformation.md). It changes what an author writes, so the owner approves it.
4. `removeLayers` is in `@isograph/runtime`. The doc is PR 2 of [enum-block-transformation.md](./enum-block-transformation.md). It is the first PR of track B that depends on track A: it calls `mapCell` of PR 3 of track A. It depends on no other PR of track B. It adds a function that the execution plan calls, so the owner approves it.
5. The compiler writes the type of a block and calls `removeLayers` in the generated plan. The doc is PR 3 of [enum-block-transformation.md](./enum-block-transformation.md). It depends on PRs 1 to 4 of track B. It needs a `data` with a plain value at each field, so it also depends on the PRs of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md), because a field of the GraphQL plugin returns a cell. It changes the execution plan and the API for plugins, so the owner approves it.

## After the minimum

1. The starred enum `Async*` and the entry `*_`: two PRs of [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md).
2. The warning for an introduced name that no entry uses: [unused-enum-name-warning.md](./unused-enum-name-warning.md).
3. Hover on an enum of a block, on an introduced name and on an entry: two PRs of [enum-block-hover.md](./enum-block-hover.md).
4. The declaration syntax for an enum of a project or of a plugin that can stand in front of a selection set: [enum-block-declaration.md](./enum-block-declaration.md). Until it lands, only `Async`, `Result` and `Option` can stand there.
5. A component suspends while a block is `Pending`: [suspend-on-pending.md](./suspend-on-pending.md).

## Decisions that block a PR of the minimum

- PR 1 of track B: whether a block can stand after the `=>` of a `fn` ([item 1](./enum-block-syntax.md#not-decided)).
- PR 3 of track B: what the braces of an arm of a `match` are on if the payload of the variant has layers ([item 2](./enum-block-transformation.md#not-decided)), and how a step says that its nested plan runs on a variant or on each item of a list ([item 3](./enum-block-transformation.md#not-decided)).
- PR 5 of track B: what the step of an aliased selection set appends ([item 1](./enum-block-transformation.md#not-decided)), and the rules of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md).
- PR 2 of track A: how the plan says at which positions of a field's type a `Cell` is written ([declared-type-of-a-field.md](./declared-type-of-a-field.md#not-decided)).

PR 2 of track B has no open decision that blocks it, and PR 4 of track B has none either.

## Other open decisions

- [enum-block-syntax.md](./enum-block-syntax.md#not-decided), items 2 to 6
- [enum-name-usage-validation.md](./enum-name-usage-validation.md#not-decided)
- [enum-block-transformation.md](./enum-block-transformation.md#not-decided), items 4 to 6
- [opaque-type-underscore.md](./opaque-type-underscore.md#not-decided)
- [data-as-one-cell.md](./data-as-one-cell.md#not-decided)
- [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md#not-decided)
- [unused-enum-name-warning.md](./unused-enum-name-warning.md#not-decided)
- [enum-block-hover.md](./enum-block-hover.md#not-decided)
- [enum-block-declaration.md](./enum-block-declaration.md#not-decided)
- [suspend-on-pending.md](./suspend-on-pending.md#not-decided)
- [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided)
