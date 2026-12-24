# A new primitive: get a constructed field, or construct it

This is a discussion. Nothing here is decided, and nothing is built from it.

The goal: open president 26, go forward to 27, and go back to 26. Page 26 appears at once and sends no request. Page 27 uses the card that page 26 already constructed for it. The first version never changes or deletes what it holds.

Isograph cannot express this today. Each place that selects a field constructs it, and closing the page destroys it. The goal needs a second way to construct a field: look for the result of the same field, with the same arguments, on the same record, and call the function only when there is none.

## What the primitive changes

For a field that uses it, these properties of today do not hold any more:

- A field is constructed once for each place that selects it. It would be constructed once for each record. Two places that show the same card share one component and everything it holds.
- Closing a page destroys what the page constructed. Nothing would be destroyed. A `TabTitle` that sets the title of the tab when it is constructed does not set it again on the way back.
- A call of a `fn` constructs its selection. A second call with the same arguments would return the first result, so "Refresh" and "Retry" do nothing.
- The fields that `Card` selects are constructed in the same plan as `Card`, and other fields of that plan share them. `Card` would need a plan of its own, which runs only when there is no `Card` yet. Otherwise a hit saves nothing.
- `mergedSelectionSet` is called once. It would be called once for each place that reads the field.

It also needs to know when two records are the same. `Root` is one record. For a struct with `@id`, it is the name of the type and the ID.

## It belongs to TypeScript

The store is a part of the TypeScript runtime. Another host language can have a runtime without one. So:

- The parser, the checks and the planner do not know the store. `@id` stays a fact about the data.
- `typescript_artifacts` decides which steps use the primitive when it writes a plan.
- To write a plan of its own for `Card`, it needs one new fact from the planner: the plan of a field's own selection set. That says nothing about a store.
- A setting for the store belongs into a section of the config for TypeScript. i2 has no such section. `isograph.config.json` has `source_files` and `output_directory`, which apply to every host language. The section, and who reads it, have to be designed first.

## Question 1: who says that a field uses it?

### The field

```iso
field Term.Card @store {
  president { Portrait, name }
  number
}
```

- The declaration shows it, and its author knows whether the field can be shared.
- Every other field keeps the behavior of today.
- The demo needs it on `Root.GalleryPage` and on `Term.Card`. What `GalleryPage` selects is held together with it.
- It is a new directive, and it is an error on a record without an ID.
- The iso language would get a directive for something that only TypeScript has. The host language would have to provide the directive, and today the compiler has one fixed list of directives.

### The struct

Every component and every request on a struct with `@id` uses it.

- No new syntax.
- `@id` stops being a fact about the data and becomes a change of behavior. A project could not state its IDs without it.
- It does not answer the question for `Root`. If `Root` always uses it, then every project does.

### The project

A setting in the TypeScript section of the config turns it on for every component and every request.

- The iso language does not change.
- One line changes the behavior of every component, and no iso literal shows it.
- `TabTitle` and "Retry" break without a way to exclude them.

### The reader

The place that selects `Card` decides.

- Two readers of the same card can disagree, and then there are two cards.
- A page has to know whether a component that somebody else wrote can be shared.

I hold the first one, because the field is the only place where somebody knows whether sharing is correct. Its open problem is how a host language provides a directive.

## Question 2: how does a plan say it?

In every form, the plan of a project that does not use the primitive is the same as today, byte for byte. The compiler decides, so no step makes a call that does nothing.

### A step of its own

```ts
{
  kind: 'GetOrCreate',
  type: 'Term',
  id: ['number'],
  name: 'Card',
  field: Term__Card__resolver,
  args: [],
  plan: Term__record_plan__5d0c1f0e8b7a9d24,
}
```

- The plan says what happens.
- The code that runs plans gets one more case. The other steps do not reach it. A project that does not use it still ships that code, which is a few hundred bytes.

### A function in the place of the author's function

```ts
{
  kind: 'ConstructOpaqueField',
  field: getOrCreate(Term__Card__resolver, { ... }),
  args: [],
  data: null,
}
```

- The code that runs plans does not change, and a bundler leaves the store out of a project that does not import it.
- The plan says `ConstructOpaqueField`, and that is not what the step does. Everything that reads plans later, such as a tool or an optimization, would have to look inside the function.

### A generated runtime

The compiler writes the code that runs plans into `__isograph`, with only the kinds of steps that the project uses.

- An unused primitive costs nothing at all, and that also holds for the primitives of today, such as `Loadable`.
- It is a project of its own. It changes how the runtime is published, tested and debugged.

I hold the first one. A generated runtime can remove its few hundred bytes later, without a change to the plans.

## Question 3: is it the right primitive?

[store.md](store.md) describes a store whose data can change. There, a component also exists once for each record, and it is found by the same key. So the lookup and the key stay. Two parts do not:

- In store.md, every component and every request is shared, without a directive. If the field decides here, store.md has to keep that rule.
- In store.md, every step of every plan carries a name and an identity. A project that does not use the store would pay for that. store.md has to follow the rule of this doc.

## Enums and records without an ID

In `as Some { Card }`, `Card` is a field of `Term`, so it is found by the number of the term. The enum around the term does not matter.

A field that is declared on an enum itself can use the ID of the payload if the payload has one, and otherwise the path from its parent. The first version does not need this: a field on a record without an ID is held by the field that selects it.

## An ID that a function computes

This is left for later. The function has to stand next to the iso literal in TypeScript, so the struct has to move there.

## What was tested

Hand-written plans with a function in the place of the author's function ran on the runtime of today. Page 26 sent three requests, page 27 sent three, and page 26 again sent none and returned the same component. The card of 27 was constructed once. A step of its own, the compiler and the demo were not tried.
