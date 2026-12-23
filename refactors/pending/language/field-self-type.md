# The self type of a field declared with `to`

This document discusses a problem. It is not a plan, and nothing in it is approved.

`field Term.predecessor to Option<Term>` looks as if it says that the value of `predecessor` is an `Option<Term>`. It does not say that. The type after `to` is the type of the records that the field hands to the fields selected under it. Each of those fields receives such a record as `self`. What a reader gets for `predecessor` alone is a separate value, and TypeScript infers its type from the field's function. The two can be unrelated.

The questions are whether the two should be related, whether one can be computed from the other, and when `Option` belongs after `to`.

## Today

A field declared with `to` returns three functions ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L148-L157)). `R` is the type after `to`.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
export type ConstructedField<R, TConstructed = never> = {
  readonly noSelectionSet: () => unknown;
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<unknown>;
  readonly readerSelectionSet: <C, T extends object>(
    constructed: TConstructed,
    read: (constructedRecord: C) => T,
  ) => unknown;
};
```

- `mergedSelectionSet` calls `constructRecord` on each record. TypeScript checks that each record has type `R`.
- `readerSelectionSet` puts each reader's object where the record was. The field decides what surrounds the objects: nothing, a promise wrapper, an array, or a `Cell` of pages.
- `noSelectionSet` supplies the value of a selection without a selection set. Its return type is `unknown`, so TypeScript compares it with nothing.

So one field involves four types. Only the first two are written in iso.

1. The parent, `Term` in `field Term.predecessor`. The field's own function receives it as `self`.
2. The type after `to`, `Option<Term>`. The fields selected under `predecessor` receive it as `self`.
3. The type of `predecessor` without a selection set.
4. The type of `predecessor { ... }` for a given selection set.

### A field to a struct

[`field Term.president to President`](../../../demos/presidents/src/data-layer/fields.ts#L61-L67) returns `applyDirectly(self.president, self.president)`. The first argument is the value without a selection set, and the second is the record.

```text
president            President
president { name }   { name: Name }
```

`self` in `field President.name` is the `President`. The two arguments of `applyDirectly` can have different types.

### A field to an enum

[`field Term.termEnd to TermEnd`](../../../demos/presidents/src/data-layer/fields.ts#L78-L84) is written the same way.

```text
termEnd                                  TermEnd
termEnd { as Resigned { letterUrl } }    { Resigned: { letterUrl: string } | null }
match termEnd {                          { kind: 'TermEnd.Resigned', value: { letterUrl: string } }
  Resigned => { letterUrl }                | { kind: 'TermEnd.Completed', value: null } | ...
  Completed => {}
  ...
}
```

A field declared on `TermEnd` receives the enum as `self`. A field selected inside `as Resigned` or `Resigned =>` receives the payload, a `Resignation`, because [`selectVariant`](../../../libs/isograph-runtime/src/executionPlan.ts#L191-L198) passes `self.value` as the record.

### A field to an `Option` that arrives later

[`field Term.predecessor to Option<Term>`](../../../demos/presidents/src/data-layer/fields.ts#L262-L281) returns [`promisedRecord(wrapper)`](../../../demos/presidents/src/data-layer/promisedRecord.ts#L9-L17).

```text
predecessor                         PromiseWrapper<Option<Term>>
predecessor { as Some { number } }  PromiseWrapper<{ Some: { number: TermNumber } | null }>
match predecessor {                 PromiseWrapper<
  Some => { number }                  | { kind: 'Option.Some', value: { number: TermNumber } }
  None => {}                          | { kind: 'Option.None', value: null }>
}
```

A field declared on `Option<Term>` receives the option as `self`, never the wrapper.

### A field to many records

[`field Root.terms(...) to Term`](../../../demos/presidents/src/data-layer/fields.ts#L207-L223) returns [`promisedRecords(...)`](../../../demos/presidents/src/data-layer/promisedRecord.ts#L19-L33). Nothing in the declaration says that there are many terms or that they arrive later.

```text
terms(ids)              PromiseWrapper<ReadonlyArray<Term>>
terms(ids) { number }   PromiseWrapper<Array<{ number: TermNumber }>>
```

`self` in `field Term.number` is one `Term`.

### A field whose value without a selection set is something else

`field Root.allTerms(pageSize: PageSize) to Term` in [#1194](https://github.com/isographlabs/isograph/pull/1194) returns [`paginated(...)`](https://github.com/isographlabs/isograph/blob/16c470afa/libs/isograph-react/src/paginated.ts#L16-L72).

```text
allTerms(pageSize)              null
allTerms(pageSize) { number }   ReadonlyCell<Requests<Page<{ number: TermNumber }, PageInfo>, ...>>
```

The runtime's tests return [whether a record exists](../../../libs/isograph-runtime/test/executionPlan.test.ts#L98), [the text `'bare'`](../../../libs/isograph-runtime/test/executionPlan.test.ts#L119) and [the number of records](../../../libs/isograph-runtime/test/executionPlan.test.ts#L174). All of these compile.

## What is wrong with it

- The declaration misleads. A reader of `to Option<Term>` expects an `Option<Term>` and gets a promise wrapper. A reader of `to Term` can get a term, a list, `null` or a `Cell`. Hover adds to this: it prints the type after `to` behind a colon, as in `field Term.predecessor: Option<Term>`, which reads as the type of the value.
- Adding braces can change the value into something unrelated. `allTerms` is `null`, and `allTerms { number }` is a paginated list.
- A mistake in `noSelectionSet` is found only where a reader uses the value, or never. In a field `to Year` that returns `applyDirectly(self.start, self.end)`, a reader without a selection set gets one year, and the fields selected under it receive the other. TypeScript accepts any pair of arguments there.
- `Option` is stated in iso, while a list and a promise wrapper are not. The next section is about that difference.

Today's freedom allows a field to return something cheaper than its records, such as a count, or to keep its records from readers. No field in the demo on i2 uses it. In every one, the value without a selection set is what `{ }` gives, with the record in place of the reader's object. `allTerms` is the only field that differs, and it returns `null` because nothing better was designed.

Keeping records from readers does not work anyway. Any project file can declare `field Term.raw` with the function `({ self }) => self` and select it.

## `Option` after `to`, or `null` from the field

A lookup that may find nothing can be declared in two ways, and both work today.

```text
field Root.term(n: TermNumber) to Option<Term>
  self of a field selected under it:  Option<Term>
  term(n) { as Some { number } }      PromiseWrapper<{ Some: { number } | null }>

field Root.term(n: TermNumber) to Term
  self of a field selected under it:  Term
  term(n) { number }                  PromiseWrapper<{ number } | null>
```

In the first, the field always has one record, and that record is an option. In the second, the field has a record or none, it calls `constructRecord` once or not at all, and its own `readerSelectionSet` returns `null`.

The first form lets a reader use `match`, lets a project declare fields on `Option<Term>`, and shows on hover that the term can be missing. It costs a level: a reader writes `as Some { ... }` and reads `.Some`. The second form is shorter and hides from iso that the term can be missing.

A list has only the second form in practice. `to Array<Term>` is legal, but `self` is then the whole array, and iso has no syntax that selects on each element. A promise wrapper and a `Cell` have no iso type, so the field always handles them. `Option` is the one case with a choice because iso can open an enum, with `as` and `match`.

## Upstream

Upstream avoids the question by not letting a reader select an object without a selection set.

- A selection without a selection set is an error for a server field whose target is an object (`../isograph/crates/isograph_schema/src/validate_selection_sets.rs:140`), and for a client pointer (`:156`).
- A client pointer is declared with its full type, list and nullability included: `pointer Pet.checkinsPointer to [ ICheckin ! ] !` (`../isograph/demos/pet-demo/src/components/SmartestPet.tsx:98`) and `pointer Query.smartestPet to Pet` (`:110`).
- Its function returns a link in that shape, and the generated overload enforces it: `Pet____link__output_type | null` (`../isograph/demos/pet-demo/src/components/__isograph/iso.ts:259`, printed by `../isograph/crates/artifact_content/src/iso_overload_file.rs:115-126`). The function has one result, so there is no second value to disagree with it.
- The runtime calls the function, then maps over an array, stops at `null`, and reads the selections at each link (`../isograph/libs/isograph-react/src/core/read.ts:690` and `:706-849`).
- A reader that wants the record itself selects `__link` under the field. That gives a reference to the record, not its data.

i2 cannot copy the first rule directly. Upstream separates scalars from objects. In i2 `String`, `Name` and `Term` are all entities, and `name` without braces has to work.

## Options

`loadable` wraps whatever its selection gives in a function that returns the value and a cleanup, so an option changes `loadable` only by changing that value. An entrypoint's value is the value of its field [without a selection set](../../../docs-website/docs/design-docs/mental-model.md#entrypoint), so every option that changes that value changes entrypoints of fields declared with `to`. The demo has none.

### 1. Leave it as it is

Nothing changes. The documentation would say that `to` gives the type of `self` for the fields selected under a field, and nothing about its value. Pagination keeps `null`.

### 2. Require the value to have the type after `to`

`noSelectionSet` would return `R`. `president`, `termEnd` and every field to a `String` already do. `predecessor`, `term`, `neighbor`, `terms` and `allTerms` cannot, because they have no record yet or have many. Allowing "`R` inside a wrapper" needs a list of allowed wrappers, and the core should not know about promise wrappers, arrays and cells. Option 6 reaches the same guarantee without a list.

### 3. Make a selection without a selection set an error

This is upstream's rule. `noSelectionSet` disappears, `allTerms` without braces is an error, and there is one value left to explain. An entrypoint on such a field and `loadable term(n)` become errors, unless entrypoints get selection sets.

It breaks ordinary leaf fields. `Nameplate` alone selects ten fields declared with `to` and no braces, such as [`number`, `yearsInOffice` and `letterUrl`](../../../demos/presidents/src/application/components/Nameplate.tsx#L18-L36). They would lose `to`, and then `uppercase` could not be selected under them, or each reader would select a field like `raw`. An exception for some types brings back the split between scalars and objects.

### 4. Declare both types

For example, `field Root.terms(...): Loading<Array<Term>> to Term`. Iso would show the reader's value, and TypeScript would check `noSelectionSet` against it.

Iso has no promise wrapper, `Cell` or page type, so a project would declare an `entity` for each one. The value with a selection set is a third type that is still not declared. Two written types can also disagree, for example `Option<Term>` and `to Year`, and the compiler would need a rule that connects them. Entrypoints, `loadable` and the runtime do not change.

### 5. Take the type after `to` from the function

TypeScript can infer `R` from the parameter of `constructRecord`. I checked this against `promisedRecord`, and it gives `Option<Term>`.

It cannot replace `to`. The compiler must know the type before it can resolve `{ number }`, choose between `field Option<Term>.x` and `field Term.x`, or check the arms of a `match`, and the compiler does not run TypeScript. It would work only for a field that nobody selects on, and such a field needs no `to`.

### 6. Compute the value from the type after `to`

This goes in the other direction. The field already defines what surrounds its records, in `mergedSelectionSet` and `readerSelectionSet`. The value without a selection set would be that same structure around the records themselves. The author stops writing `noSelectionSet`.

```ts
// before: from demos/presidents/src/data-layer/promisedRecord.ts
export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  noSelectionSet: () => wrapper,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T extends object>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});
```

```ts
// after: from demos/presidents/src/data-layer/promisedRecord.ts
export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});
```

- Syntax: none. `to` keeps its meaning.
- Types: the generated type of the value becomes the return type of `readerSelectionSet` with `R` as `T`. I checked this in TypeScript. `predecessor` keeps the type `PromiseWrapper<Option<Term>>`, `terms` changes only from a read-only to a mutable array, and `allTerms` becomes `ReadonlyCell<Requests<Page<Term, PageInfo>, ...>>`.
- Runtime: the reader of a selection without a selection set is one more reader whose `read` returns the record. `mergedSelectionSet` still runs at most once, so what `constructRecord` returns must hold the record as well as the constructed fields. `T extends object` goes, because a record can be a string. `applyDirectly(value, record)` takes one argument.
- Pagination: `allTerms(pageSize)` starts the first request and gives a paginated list of raw terms, which the pagination hooks accept. Today it gives `null` and starts nothing.
- Promise wrappers: `term(n)` passes through `transpose` and two maps. A wrapper that has already resolved stays readable at once. A pending one resolves a few microtasks later than today.
- Entrypoints and `loadable`: `entrypoint Root.term` and `loadable term(n)` give the same values as today for every field on i2.

It gives up the count, the existence check and the `null`. A field that wants to expose one of those declares it as its own field without `to`, such as `field Root.termCount`.

## Recommendation, not accepted by the owner

I would hold option 6. After it, one sentence describes a field declared with `to`: it gives a structure around records of the type after `to`, and a selection set replaces each record in that structure with the selected fields. Braces could no longer change the value into something unrelated, and the author could no longer return the wrong one.

`to` stays, because the compiler needs it. The declaration would still not show that `terms` is a list or that `term` arrives later. Option 6 makes that structure consistent and leaves it out of iso.

For a value that may be missing, I would write `Option` after `to`, as the demo does. The absence is then visible in iso, and a reader can `match` on it. Returning `null` from the field stays possible and suits a field whose readers never need to tell why there is nothing.

## Questions for the owner

1. Should the value without a selection set always be the field's own structure around its records (option 6), or do you want fields to be free to return something else there?
2. Should a value that may be missing always be `to Option<T>`, or may a field declared `to T` give its readers `null`?
3. Should iso show the structure, so that `terms` reads as a list and `term` as something that arrives later? Option 6 leaves this to TypeScript. Showing it needs types for promise wrappers and cells in iso.
4. May a selection without a selection set hand readers the raw value of an `entity`, whose TypeScript type is otherwise only seen by the fields on it? Upstream hands out a link instead. Option 6 hands out the value, as every field in the demo does today.
