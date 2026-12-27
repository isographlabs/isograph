# The runtime model

This doc states how records, fields, selection sets, the functions of fields, identity and stores work together at runtime. It is a mental model. It says nothing about syntax, and nothing about how a value is stored. It is not approved, and [store.md](store.md) predates it.

## The model

- A record has fields.
- A field is a `T` or a `Cell<T>`. A `T` is a plain value. A `Cell<T>` has a value now, and its readers learn when it has another value.
- A field is a member or a computed field. A member is always present. A computed field has a function. A reader of a field cannot tell which of the two it reads. In the terms of Pico, a member that can change is a source, and a computed field is derived.
- A selection set on a record is one cell. It holds an object with the current value of each selected field, and it gets a new object when one of them gets a new value.
- A field can lead to a record. A selection set on such a field is a selection set on the record that the field leads to now.
- The function of a computed field receives the cell of its selection set, and returns the field, as a `T` or a `Cell<T>`. It runs once for a record and its arguments.
- A record is identified by its ID, or by the path from its parent if it has none. When a field leads to the same record as before, nothing runs again.
- A store decides whether an ID is global, and whether a record can be written again.

## Example

The example is written in the iso syntax of today. The model does not depend on that syntax.

```iso
field Root.Page {
  term(26) {
    number
    president {
      name
      initials
      Portrait
    }
  }
}
```

```iso
field President.initials {
  name
}
```

```iso
field President.Portrait {
  name
}
```

- `name` is a member of president 5 that can change, so it is a `Cell<String>`.
- The function of `initials` derives a cell from the cell of its selection set, so `initials` is a `Cell<String>`.
- The function of `Portrait` returns a component, so `Portrait` is a plain value. The component reads the cell of its selection set inside React.
- `president` is a member of term 26 that leads to president 5.

A rename of president 5 gives `name` and `initials` new values. The component of `Portrait` renders again, and `Portrait` itself does not change. The selection set of `Page` gets a new object, because it selects `name` and `initials`. If it selected only `president { Portrait }`, it would not.

If term 26 gets another president, `president` leads to another record. The functions of `initials` and `Portrait` run for president 6, and their values for president 5 are released.

## Stores

- The no-op store has neither property. Each call builds a graph of its own, and an ID is compared only with the record that was at the same path before.
- The record store has the first property. Every path to president 5 reaches one record.
- The Pico store has both properties.
- The fourth combination is coherent as well: a field fetches again and writes the same path again.

Sharing computed fields and sharing members are one property, because both are fields of one record.

## Open

- How a value is stored. A member that never changes can be a raw value. A member that changes can be a cell. A store can also keep a record as one value, and tell the readers of each member that changed when the record is written.
- Whether a member that cannot change is a `T`, or a `Cell<T>` that never gets another value. The reader of a selection set gets the same object in both cases.
- Whether a selection set whose fields are all of the type `T` is a plain object. A function could then read it without a subscription. A member that becomes able to change would then change the type that every function that selects it receives.
- A function reads its record only through its selection set, so it has no `self`.
- The value of an opaque record, such as a `String`, is a field of that record.
- A field of a GraphQL type is a computed field, because a response does not have every field. The core then knows only members that are always present.
