# `from` selects on a record that a variable identifies

```text
// from src/application/pages/FactsPage.tsx
field Root.FactsPage(id: PresidentId) => {
  from President(id) { facts }
}
```

`from Type(value) { … }` selects on the record of `Type` whose `self` is `value`. For `struct President { id: PresidentId @id … }` this is the ID. The component reads `data.President.facts`. Nothing in this doc is approved.

## What it solves

A page often has only an ID, for example from the favorites in `localStorage`. `President.facts` needs no more, because its function receives the ID as `self`. Today the page has to load the president first:

```text
// from src/application/pages/FactsPage.tsx, today
field Root.FactsPage(ids: Array<PresidentId>) => {
  presidents(ids) { facts }
}
```

This sends `/presidents`, waits, and then sends `/facts`. With `from`, the page sends only `/facts`, at once. A component that has an ID needs no field on `Root`: `fn(id: PresidentId) => from President(id) { facts }`.

In two cases something that works today is as good or better:

- The caller has the whole record. The project declares `field<P> P.at<T>(record: T) to T` once, with the function `applyDirectly(record)`, and selects `at<Term>(term) { Card }`. For a type without an ID, `from` does the same as `at`.
- A field deep in a page needs `Root`. `field<T> T.root to Root` gives it with `root { … }`. With `from Root(rootObj)`, each field on the way has to pass `rootObj`.

So `from` adds something new only for a type with an ID.

## Part 1: the value is a variable

The value is a parameter of the field or of a `fn` around the selection. A literal, a constructor or a list is an error. The type of the variable must be the type of `self`:

- A struct with `@id`: the type of that key, with the type arguments replaced. A variable of the type `President` is an error in `from President(…)`, and so is an `Array<PresidentId>` or an `Option<PresidentId>`.
- A type without an ID, such as `Name`, `Option<Term>` or a struct without `@id`: the type itself. The value is the whole record.
- A type parameter `T`: `T`. Only fields such as `field<T> T.luckyNumber` can be selected.
- `Root`: `Root`. The value of `rootObj: Root` is always `null` today. The application passes it to the top-level `fn`, because iso has no literal for it.

### What can be selected with only an ID

- `id` itself, and each field whose function needs only `self`, its parameters and other such fields.
- No other member, because nobody has loaded it. This is an error also when a selected field needs the member: "`President.Portrait` selects `President.name`, but `from President(id)` has only the ID."
- No field of a type parameter, such as `luckyNumber`, because its function receives the record.

In the demo, 7 of the 11 fields on `President` can be selected. `Portrait`, `ZoomablePortrait`, `tabTitle` and `RevealFunFact` need `name`. The cost of this rule is that adding `name` to `NameplateControls` causes an error at each `from` that selects it, possibly in another file.

When the page needs members, `field Root.president(id: PresidentId) to Option<President>` is the right choice. Its function sends a request, its value is a promise wrapper, and it can say that the president does not exist. `from` does none of this.

### Where it is allowed

There is one rule: `from` can stand wherever a selection can stand.

- In each selection set, also below another field, in `details: { … }`, in `when Some { … }` and in the braces of a `match` arm. Without an alias its name is the name of the type, as `when Some` gives `Some`. Two `from President(…)` in one set need aliases.
- After `fn() =>`, at the top level and in a field. The value is then the object of the braces.
- Not directly after `match`, and not as an arm without braces, unless [loadable-positions.md](loadable-positions.md) is built. Today only a field can stand after `match`. The author writes `from Option<Term>(term) { when Some { … } }`.
- Not as an argument. An argument is a value of an iso type, and a selection set gives an object for a component.
- Not in place of the braces of a declaration, which select on the parent of the field.

`from` is the keyword only if a name follows it in the same selection, as for `when` and `match`. A field, a parameter, an alias or a key can still be called `from`.

### When a page waits twice

```text
field Root.GalleryPage(termNumber: TermNumber, id: PresidentId) => {
  from President(id) { facts }
  term(termNumber) { when Some { again: from President(id) { facts } } }
}
```

The first `from` is constructed at once, together with `term`. The one named `again` is constructed when the term arrives, so its request starts only then. This is a waterfall. It follows from the plan, which constructs everything below a field when its record arrives. The ID is known when the page starts, so the author can avoid the wait by moving the `from` up. A `from` in a `fn` is constructed at the call.

### The plan, the type and the stores

The step has an existing kind. Its function is new and returns its argument as the record:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
export const selectFrom = <R>({ parameters: { record } }: { readonly parameters: { readonly record: R } }) => applyDirectly(record);
// generated by crates/typescript_artifacts/src/generated_plan.rs, for `from President(id)`
{ kind: 'ConstructField', field: selectFrom, selfKey: null, args: [{ name: 'record' as ArgumentName, value: { kind: 'Object', value: [{ name: 'id' as ArgumentName, value: { kind: 'Variable', index: 0 as VariableIndex } }] } }], data: null, nested: getRecordPlan1 },
```

- The argument is a record with only its ID, so the steps below it stay as they are, with `selfKey: 'id'`. For a type without an ID, the argument is the variable.
- In the compiler, `PlanStep` gets the variant `From`, next to `Variant` and `SelectionSet`, which also use existing kinds. Two `from` with the same type and variable in one plan are one step.
- The component gets a plain object without a promise wrapper. Each field in it has its usual type.
- In the design of [runtime-stores.md](../runtime/runtime-stores.md), which is not built, the step has `identity: null`, and the fields below it are found by the ID. With its get-or-create store, both `facts` above are one value and one request. Today the runtime has no store, and they are two.
- A cycle through `from` never ends, because no missing record stops it. `field Root.A(r: Root) => { from Root(r) { A(r) } }` is an error: the check for a field that selects itself on the same record also follows `from`. The same cycle through `at<Root>(r)` compiles today and overflows the stack.

### GraphQL

- In [graphql-plugin.md](../graphql-plugin.md) the struct `Pet` has only `id`, and `Pet.name` is a field. `from Pet(id) { name }` therefore has no error, but no response contains the name. The plugin has to provide the function of this step, as it does for `Query.pet`. The function sends a query of its own, `node(id: $id) { ... on Pet { name } }`, and `data.Pet` is a promise wrapper. For a type that does not implement `Node`, `from` is an error. The query of the page does not contain these selections, so below a field that waits this is a second round trip.
- [Client pointers of upstream](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L858) work this way: a function returns an ID, and the selections on it have their own query. So does [`@refetchable`](https://relay.dev/docs/api-reference/use-refetchable-fragment/) of Relay. [`useFragment({ from })`](https://www.apollographql.com/docs/react/data/fragments) of Apollo never sends a request, and reports missing fields at run time.

### What becomes unnecessary

- `on User(self) { … }` in [super-and-root.md](super-and-root.md) is the same idea. That doc left open who constructs and releases the fields. Here the step does, as for each field with `to`.
- No field of the demo, because `presidents`, `term`, `neighbor` and `presidentsConnection` load members. Nothing of `fn` either, which decides when something is constructed.

## Part 2, a direction: the value of a sibling

```text
field Term.Lineage(rootObj: Root) => {
  Card
  let current = number
  from Root(rootObj) {
    neighbor(current, Neighbor.Predecessor) { when Some { Lineage(rootObj) } }
  }
}
```

`let` gives the value of a sibling a name for a `from` or an argument in the same braces or below. `data` does not contain it. Here it replaces `Term.predecessor`, whose function repeats the request of `Root.neighbor`.

- The planner puts `number` before each step that uses `current`. `let a = f(b)` with `let b = g(a)` is an error. A nested plan receives only variables today, so the value is added to them.
- The core does not know which values are promise wrappers. At first `let` accepts only members of a struct, which are there with the record. For an ID in a response, the `let` stands in the braces of the field that loads it, and these are constructed when the record arrives. This waterfall cannot be avoided, because the ID is not known earlier.
- A function still runs once for its record and arguments. If the Pico store changes `number`, the runtime constructs `neighbor` for the new number, switches, and cleans up the old one. This is step 7 of `runtime-stores.md`, so both need one design.
- Part 1 does not depend on this, because a `let` is one more variable. `%number` in [field-arguments.md](field-arguments.md) has the same purpose, so only one of the two should be built.

## Open questions

1. Is a member such as `name` an error in `from President(id)`? Recommendation: yes. Otherwise `from` has to load the president. Each type then has to say how, which [canonical-fetch.md](canonical-fetch.md) advises against, and the value becomes a promise wrapper.
2. Does the GraphQL plugin provide the function of `from`? Recommendation: yes. Otherwise `from` is an error on GraphQL types, and the author writes `pet(id) { … }`.
3. Does `from Root` need a value, although it is always `null`? Recommendation: yes, so that all types have one rule. `from Root { … }` saves a parameter in each field on the way, and is a special case in the grammar.
4. Does `from President(president)` also accept a whole record? Recommendation: no, because `at` does this. Otherwise the type of the variable decides whether `name` is an error.
5. Is the name without an alias the name of the type? Recommendation: yes. A required alias, as for `details: { … }`, avoids `data.President` and makes each short `from` longer.
6. Does a `from` below a field that waits stay there? Recommendation: yes. If the compiler moves it up, the page also sends the request when there is no term, and the plan of a term has to read a value of the plan around it, which only a `fn` can do today.

## What was tested

`from` does not exist. In a copy of the demo, a field `presidentOfId(id: PresidentId) to President` returned `{ id }` with a cast in its place. The compiler of i2, `tsc` and the no-op store gave the order of the requests above, two requests for `facts` on the page with both places, and a `Portrait` whose `name` is `undefined`. `at`, `root`, a parameter of the type `Root` and the cycle behave as described. A field, a parameter, an alias and a key called `from` compile. A plan with `selectFrom`, written by hand, ran on the unchanged runtime. Not tested: the parser, the checks, `let`, the get-or-create store and GraphQL.
