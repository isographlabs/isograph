# The runtime model

This doc states how records, fields, selection sets, the functions of fields, identity and stores work together at runtime. It is a mental model. It says nothing about syntax, and nothing about how a value is stored. It is not approved, and [store.md](store.md) predates it.

## Records and fields

- A record has fields. A field is a member or a computed field.
- A member is always present. A value of a struct type has every member of the struct, so a record of that type has all of them for as long as it exists.
- A record of an opaque type, such as a `String`, has no members. It has its value, which is always present in the same way.
- A computed field has a function. It exists on a record, for a list of arguments, when something selects it there.
- A struct can name one member as its ID. The ID identifies the record, and being the ID says nothing else about that member. A function reads the ID as it reads any other member.

## Every field is a cell

- A cell is the value of something over time. It has a value now, and its readers learn when it has another value.
- Each field on each record is a cell.
- The word says nothing about how the value is stored. "What the model leaves open" lists the choices.
- A cell that never gets another value is the same as a plain value. The model does not know which members can change, and it has no rule for a member that cannot.
- A member whose type has no ID is a record inside its parent. `name` on president 5 is a cell of president 5, and it is also the `String` record that a field on `String` reads.
- A member whose type has an ID holds a reference to a record of its own.

## Selection sets

- A selection set on a record is one cell. Its value is an object with the current value of each selected field. It gets a new object when one of the selected fields gets a new value.
- A selected field that leads to a record can have a selection set of its own. Its value in the object is then the object of that selection set, on the record that the field leads to now. A field that leads to several records, or to none, has one object for each record.
- A member, a computed field and a field that leads to records are selected in the same way. A selection does not depend on where a cell comes from.

## Computed fields

The function of a computed field receives the cell of its selection set, as `data`, and returns the cell of the field. It runs once for a record and its arguments.

- A function reads its record only through its selection set. This includes the ID.
- A function that returns a plain value has a cell that never changes. A component is this case. It reads `data` inside React, so a new object renders the component again and does not change the cell of the field.
- A function that derives a cell from `data` has a cell that gets a new value when `data` does.
- A function can return values of a record type, for example from a response. The store writes them as records, and the field leads to them.

The rules refer to each other. The cell of a computed field comes from its function, the function reads the cell of its selection set, and that cell comes from the cells of other fields. The recursion ends at members.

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

- `name` is a member of president 5.
- The function of `initials` derives a cell from `data`, so `initials` gets a new value when `name` does.
- The function of `Portrait` returns a component, so `Portrait` never changes.
- `{ name, initials, Portrait }` on president 5 is one cell that holds an object.
- `president` is a member of term 26 and leads to president 5, so `president { ... }` is that object.

A rename of president 5 does this:

- `name` and `initials` get new values.
- The `data` of `Portrait` gets a new object, and the component renders again. `Portrait` itself does not change.
- The object of president 5 has a new `name` and new `initials`, so the `data` of `Page` gets a new object.

If `Page` selected only `president { Portrait }`, the rename would change nothing above `Portrait`.

If term 26 gets another president, `president` leads to another record. The selection set on president 6 is constructed, the object is replaced, and the selection set on president 5 is released.

## Identity

- A record with an ID is identified by its ID.
- A record without an ID is identified by its path: the identity of its parent, and the field that leads to it.
- Identity answers one question, which is whether a field leads to the same record as before. If it does, nothing is constructed, and every computed field on the record keeps its cell. If it does not, the selection set on the new record is constructed, and the one on the old record is released.
- A new value of a member is never another record. After a rename, `name` on president 5 is the same `String` record with another value.
- Two equal values at two paths are two records.

## Stores

A write puts a value of a record type into the graph. The value has every member, so no record is partly present. A value with an ID inside another value becomes a record of its own, and the outer record holds a reference to it.

A store has or lacks each of two properties, and the two are independent.

- An ID is global. Every path to president 5 then reaches one record. Without this property, each call of a top-level `fn` builds a graph of its own, and an ID is compared only with the record that was at the same path before.
- A record can be written again, so a member can get a second value.

The no-op store has neither property. The record store has the first. The Pico store has both. The fourth combination is coherent as well: a field fetches again and writes the same path again.

Sharing computed fields and sharing members are one property, because both are fields of one record. A store cannot share the one and not the other.

## REST and GraphQL

- A `struct` describes what a REST endpoint returns. The function of a field fetches and returns values of the struct, and every member is present.
- A GraphQL response has only the fields that the query selected, so a field of a GraphQL type is not a member. It is a computed field that the plugin provides, and its function reads what the plugin fetched.
- The core knows members and computed fields. It has no notion of a field that is not fetched yet.

## What the model leaves open

- How a value is stored. A member that never changes can be stored as a raw value. A member that changes can be stored as a cell. A store can also keep a record as one value, and tell the readers of each member that changed when the record is written.
- Whether a function can receive a selected value that never changes as a plain value, outside `data`. This is syntax.
- How long a store keeps a record that nothing uses.

## Not agreed yet

- A function has no `self`. It reads the ID by selecting it.
- The value of an opaque record is a cell of that record. A field on a `String` is not constructed again when the value changes. How its function reads the value is syntax.
- A field of a GraphQL type is a computed field and not a member.
- A cell that a function returns is the cell of the field, so a reader gets its current value in `data`.
