# A generic reference to a record

This doc is speculative. Nothing in it is approved, and nothing waits for it.

[runtime-model.md](../runtime/runtime-model.md#a-reference-to-another-record-in-rest) declares one enum for each entity that a response can refer to:

```iso
enum PresidentRef {
  Id(PresidentId)
  Record(President)
}
```

The goal is one `Ref<T>` for every entity, where one variant holds the ID of a `T` and the other holds the `T`.

## What compiles today

The compiler accepts both forms below without a change.

### `Id<T>`

```iso
struct Id<T>(String)

enum Ref<T> {
  Id(Id<T>)
  Record(T)
}

struct President {
  id: Id<President> @id
  name: String
}

struct Term {
  id: Id<Term> @id
  start: Number
  president: Ref<President>
}
```

Each entity has its own field that fetches, and a reader selects on the variant:

```ts
export const fetchPresident = iso(`
  field Id<President>.fetch to President
`)(({ self }) => …);

export const Card = iso(`
  field Term.Card {
    president {
      record: when Record { name }
      id: when Id { fetch { name } }
    }
  }
`)(({ data }) => …);
```

An `Id<President>` does not fit where an `Id<Term>` is expected.

The limit is that every ID has the same representation, here a `String`. An API whose presidents have string IDs and whose terms have number IDs does not fit.

### Two type parameters

```iso
enum Ref<T, TId> {
  Id(TId)
  Record(T)
}

struct Term {
  id: TermId @id
  president: Ref<President, PresidentId>
}
```

Each entity keeps its own ID type. The author writes the ID type at every reference, and nothing checks that it is the ID type of `T`: `Ref<President, TermId>` is accepted.

## What needs traits

A type parameter has no bounds today, so a declaration knows nothing about `T`. Two things need more. [default-values.md](default-values.md#what-needs-traits) needs bounds too.

### The ID type of `T`

`Ref<T>` with a different ID representation for each entity needs a way to write "the ID type of `T`", and a guarantee that `T` has one:

```text
// a sketch, not syntax that exists
trait Entity {
  type Id
}

enum Ref<T: Entity> {
  Id(T.Id)
  Record(T)
}
```

The compiler already finds the `@id` member of a struct, so a struct with `@id` could implement `Entity` without a declaration by the author. `Ref<Number>` would be an error.

### A field on every `Ref<T>`

"One field for both cases" in runtime-model.md is written once for each entity. A generic version would be written once:

```text
// a sketch, not syntax that exists
trait Fetch: Entity {
  field T.Id.fetch to T
}

field<T: Fetch> Ref<T>.load to T {
  record: when Record
  id: when Id { fetch }
}
```

Without the bound, this is an error today: ``Field `Id<T>.fetch` is not defined.``

This part costs more than the ID type. A field declaration has one plan for all of its type arguments, and its function does not receive `T` at run time. The plan of `Ref<T>.load` therefore cannot name the function of `Id<President>.fetch`. Either the compiler generates one plan for each type argument, or the selection that supplies `T` passes the functions of the trait along.

## Open

- Are the ID representations of one project different often enough to need more than `struct Id<T>(String)`?
- Does the author declare that a type implements a trait, or does the compiler derive it from the declarations, as with `@id`?
- Which is better for a generic field: one plan for each type argument, or functions that the selection passes?
- Is `Ref` a built-in, or does each project declare it? As an ordinary enum it needs no support in the core.
