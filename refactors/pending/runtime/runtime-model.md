# The runtime model

This doc states how records, cells, selections, selection sets, the functions of fields, identity and stores work together at runtime. It is a mental model, and it names no mechanism. It is not approved, and [store.md](store.md) predates it.

## The graph

- The state of the runtime is a graph. A record is a node of it.
- A selectable with its arguments, on one record, is a cell. A cell has a current value and can get another value later. `name` on president 5 is a cell that holds a `String`.
- A value is immutable host data of an iso type, such as an argument, a literal or a response.
- A cell that leads to records holds references to them. The records are nodes of their own.

## How a selection set becomes one cell

Four rules build every cell that a function reads.

- A selection without braces, such as `name`, is the cell of that selectable on the current record. This is the same for a member, a field without `to` and a field with `to`.
- A selection with braces, such as `president { name }`, starts from a cell that holds references to records. For each record that the cell holds now, the braces are a selection set on that record. The selection is a cell that holds the same container, with the object of each record in place of its reference. The container is one record, an optional record, a list or a promise.
- A selection set on a record is one cell. Its value is an object that has the current value of each selection under its alias. It gets a new object exactly when one of its selections gets a new value.
- The function of a field receives the cell of its selection set as `data`, and it returns the cell of the field.

The rules refer to each other. The cell of a field comes from its function, the function reads the cell of its selection set, and that cell comes from the cells of other fields. The recursion ends at stored cells and at fields without a selection set. In libraries for reactive programming, the rule for a selection set is `combineLatest`, and the rule for a selection with braces is `switchMap`.

- Each field is a cell, and the selection set is the one cell that combines them.
- A function receives only the combined cell. A reader that should depend on less moves those selections into a field of its own, so the unit of dependency is a field with its selection set.
- `when`, a list and a promise are the selection with braces. The cell holds no record, one record, several records, or one that arrives later.
- A `fn` is a selection whose value is a function, and that value never changes. A call of the function builds the cell of a selection set on the same record at a later time.

## What a function returns

The function of a field runs once for a record and its arguments. What it returns is the cell of the field.

- A plain value is a cell that never changes. A component is this case. It subscribes to `data` inside React, so a change of `data` renders the component again and does not change the cell of the field.
- A cell that the function derives from `data` gets a new value when `data` does.
- A cell of the app holds state of the app, such as whether a president is a favorite.
- The function of a field with `to` returns values of the target type or references that it read. The store writes each value into the graph, and the cell of the field holds the references.

These cases are the same with and without `to`. A function that reads `data` once and returns a plain value keeps the old value. JavaScript cannot prevent that.

## Example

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

The cells are these:

- `name` on president 5 is a stored cell that holds a `String`.
- The function of `initials` returns a cell that it derives from `data`, so the cell of `initials` gets a new value when `name` does.
- The function of `Portrait` returns a component, so the cell of `Portrait` never changes.
- `{ name, initials, Portrait }` on president 5 is one cell that holds an object.
- `president` on term 26 is a stored cell that holds a reference to president 5. `president { ... }` is a cell that holds the object of president 5.
- `term(26) { ... }` is built in the same way, and the selection set of `Page` is the `data` of `Page`.

A rename of president 5 does this:

- The cell of `name` gets the new name, and the cell of `initials` gets new initials.
- The `data` of `Portrait` gets a new object, and the component renders again. The cell of `Portrait` does not change.
- The object of president 5 has a new `name` and new `initials`, so the `data` of `Page` gets a new object.

If `Page` selected only `president { Portrait }`, the rename would change nothing above `Portrait`.

If term 26 gets another president, the cell of `president` holds a reference to another record. The selection set on president 6 is constructed, the object is replaced, and the selection set on president 5 is released.

- A change starts at a stored cell or at a cell of the app.
- It passes through selection sets, and through functions that return a cell derived from `data`.
- It stops at a function that returned a plain value.
- The subscribers at the end are a component, a field with `@disposable` and the caller of a top-level `fn`.

## Identity and `self`

`self` is the part of a record that cannot change while it is still that record.

- For a record of a type with an `@id` key, `self` is the ID.
- For an opaque value, such as a `String`, `self` is the value.
- For a struct or an enum without `@id`, and for `Root`, `self` is `null`.

The identity of a record is its ID where IDs are global. Otherwise it is its path: the identity of its parent, the selectable, the arguments, the position in a list, and its `self`. Another `self` at the same path is another record. Every other change is a new value in a cell of the same record. `Root` has no parent. Where IDs are global, an environment has one `Root`. Otherwise each call of a top-level `fn` has its own `Root`.

Identity is used in one place, the selection with braces. When the cell holds a record with the same identity as before, nothing is constructed. When it holds a record with another identity, the selection set on the new record is constructed, and the one on the old record is released.

- The fields selected on an opaque value are constructed again when the value changes. A component with state therefore belongs on the parent, with the value in its `data`.
- The identity of a record without an ID is not its value. Two equal structs at two paths are not one record, and they do not share a component.

## Stored and computed cells

A cell is stored or computed. The store writes a stored cell when it writes a value into the graph, under the ID of the value if IDs are global, and otherwise at the path of the field that returned it. This is normalization. The function of a field writes a computed cell. No selection depends on which of the two it reads.

- A member of a struct is a stored cell. "Always present" is a property of a value of the struct type, which has every member by its type. It is not a property of `self`.
- A field of a GraphQL type is a stored cell too. A response is a partial value, which has the fields that the query selected.
- No reader is constructed on a record before the stored cells that it selects have a value. A struct satisfies this by its type. A GraphQL plugin satisfies it with the hoisted query, or with a fetch by ID for a record that a field returned by reference. The core therefore has no `MaybeFetched<T>`.
- A selection of a record without braces gives a reference. The author can return a reference from a field with `to`, and cannot read members from it. A selection of an opaque value without braces gives the value.

## Stores

A store has or lacks each of two properties, and the two are independent.

- An ID is global. Every path to president 5 then reaches one record.
- A cell can get a second value.

The no-op store has neither property. The record store has the first. The Pico store has both. The fourth combination is coherent as well: a field fetches again and writes its own path again, and no ID is compared across paths.

Sharing computed fields and sharing stored values are one property, because both are cells of one record. A store cannot share the one and not the other.

How long a store keeps a record that nothing uses is a policy of that store. It is not part of the model.

## Not agreed yet

- An opaque value is its own `self`. In the alternative, the value is state of the path. A field on a `String` then needs a way to read a changing value that is neither `self` nor a selection.
- A cell that a function returns is the cell of the field. The reader then gets the current value in `data`, and a writer selects a second field that returns the setter.
- A selection of a record without braces gives a reference.
- The function of a field on a struct without `@id` gets `self: null` and reads everything from `data`.
- An environment has one `Root` where IDs are global. Otherwise each call of a top-level `fn` has its own `Root`.
- The function of a field with `to` returns values of the target type or references. The store writes each value into the graph, and the cell of the field holds the references.
