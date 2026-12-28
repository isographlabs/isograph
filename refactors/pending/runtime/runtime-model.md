# The runtime model

## The model

1. A struct is a record: an ID and members that are always present. Each member is a field that Isograph generates, and its function returns the member. An enum is a union of variants, and a reader selects on a variant.

2. A field of the author is a function. It receives `self`, its arguments and the cell of its selection set. For a record with an ID, `self` is the ID, and the function reads members by selecting them.

3. A field whose type is another entity supplies records of that entity. What its function returns says how the selection set under the field is applied: to one record at once, to each item of a list, or to a record that arrives later. A function that waits for a request returns a promise wrapper.

4. Every field is a cell of its results. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React.

5. The store is chosen at run time. It does not change the types or the functions.
   - No store. Every selection calls its function. Nothing is shared, and nothing changes.
   - The get-or-create store. It keeps what the functions of the author constructed. Such a field is found again by `self`, its name and its arguments. A member is not kept: a reader reads it from the record that it reached, which is the one from its own response.
   - The normalized store. It keeps records by ID. A later response replaces the members of its records, and what reads them renders again. It finds the records inside a response through the declared types.

## A reference to another record in REST

An endpoint gives the other record or only its ID, as it chooses. The author has three choices.

### The union

```iso
enum PresidentRef {
  Id(PresidentId)
  Record(President)
}

struct Term {
  id: TermId @id
  start: Year
  president: PresidentRef
}
```

The fetch function returns values in the shape of the declared types, so a reference is `{ kind: 'PresidentRef.Id', value: 5 }` or `{ kind: 'PresidentRef.Record', value: { ... } }`.

`president` is a generated field. `PresidentId` has a field of the author that fetches:

```ts
// the function of `field PresidentId.fetch to President`
({ self }) => promisedRecord(fetchPresident(self));
```

A reader selects on the variant:

```iso
president {
  when Record { name }
  when Id { fetch { name } }
}
```

The reader gets `name` as a plain value where the record was there, and a promise wrapper where it was not.

### One field for both cases

The author writes a field that selects `president` and supplies the president in both cases. Its function returns the record in a resolved promise wrapper, or the wrapper of the request. The reader always gets a promise wrapper.

### Always the record

The member has the type `President`, and the fetch function always supplies the president. Two records that refer to each other point to the same objects, so the value is finite.

### Example

`GET /term/:id` gives the president as a record, with its terms as IDs. `GET /president/:id` gives the terms as records, with their president as an ID. The selection set goes `term(27)`, `president`, `terms`, `president`, `terms`, `president`, and President 5 has one term.

With no store:

1. `term(27)` sends request 1.
2. `president` is `Record`. No request.
3. `terms` has `Id(27)`. Its `fetch` sends request 2.
4. `president` is `Record`.
5. `terms` has `Id(27)`. Its `fetch` sends request 3.
6. `president` is `Record`.

With the get-or-create store, two requests are sent. At step 5, `fetch` on the ID 27 is found again.

A second response, for another selection set, gives President 5 the name `"W. H. Taft"`, and both selection sets name `name` and the component `Portrait`:

- No store. The first reads `"Taft"` and has its own `Portrait`. The second reads `"W. H. Taft"` and has its own `Portrait`.
- The get-or-create store. Each reads `name` from its own response. `Portrait` on President 5 is found again, so the second selection set shows the `Portrait` that was constructed with `"Taft"`, next to the name `"W. H. Taft"`.
- The normalized store. Both read `"W. H. Taft"`, and the one `Portrait` renders again.

## GraphQL

- The plugin generates the entities and the fields from the schema. A field returns a property of the object in the response.
- A GraphQL type is not a struct. Its properties are not always present: an object in a response has the properties that the query asked for. A query is made from the selection sets, and the plugin adds `id`, so a property is present wherever a selection set names it. A reader never gets "not fetched".
- `self` of a field of the author is the ID, so the function reads through its selection set, and the query asks for what that selection set names.
- A reference is always the record, as deep as the selection sets go. The query bounds the depth.
- No generated field fetches. The plugin provides one field that sends the query before the others run, and the root value is the response. That field gives the one promise wrapper of the query. A field of the author on a GraphQL entity can still fetch for itself, and then it gives a promise wrapper of its own.
- A union or an interface is an enum. The plugin generates the variants from `__typename`.

Two queries, sent one after the other, by two selection sets:

```graphql
query A { user(id: 5) { name Avatar } }          # { "id": 5, "name": "A" }
query B { user(id: 5) { name email Avatar } }    # { "id": 5, "name": "A2", "email": "a@x" }
```

`Avatar` is a field of the author with the selection set `{ name }`.

- No store. A reads `"A"`. B reads `"A2"` and `"a@x"`. Each has its own `Avatar`.
- The get-or-create store. Each reads its members from its own response. `Avatar` on User 5 is found again, so B shows the `Avatar` that was constructed with `"A"`, next to the name `"A2"`.
- The normalized store. The plugin hands the store each record of a response, by type name and `id`. The store's User 5 has `name` and `email`, where `name` is `"A2"`. Both selection sets read from it, and the one `Avatar` renders again. A reader's query wrote every member that the reader names, so the member is there.

## Open

- What the plugin declares for a GraphQL type. It has an ID and generated fields, and it is not a struct with members that are always present.
- A selection set that is applied without a request of its own, such as a read from the store only. The store's record can lack a member that the selection set names, and that is where `MaybeFetched` belongs.
- Under the get-or-create store, a field of the author that is found again shows the data of the selection set that constructed it. Is that acceptable for a component?
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.

## Cells and Pico

- Sources and derived nodes are enough for a member and for a function that only computes from its selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.
