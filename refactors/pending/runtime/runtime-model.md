# The runtime model

This doc states the model. It says nothing about syntax and nothing about how a value is stored.

## The model

1. A record is an ID and members that are always present. The ID is the entity name with an id, or the id alone where the location implies the entity. Something without an ID of its own is identified by the path from its parent, which has an ID.

2. A member that relates to another record is the ID of that record, or the record itself, such as `PresidentId | President`. A record includes its ID. A response gives one or the other. With no store, the record from the response is the one that is used.

3. A nested selection set is constructed on a record, never on an ID alone, because the members that are always present have to be there. A field with a function is the constructor of the record below it. The function receives the member, which is the ID or the record, and it supplies the record.
   - If the function received the record, it supplies that record at once.
   - If the function received the ID, it fetches the record and supplies it when the response arrives.
   - A root record, and each record of a list, is supplied by a function in the same way.
   - The function does not know whether there is a store. The framework hands the record that the function supplied to the store, and the nested selection set is constructed on the record that the store answers with. Nothing under the field is constructed before that.
   - The field has one type in both cases: a promise wrapper of what the nested selection set gives. The wrapper is resolved from the start when the function received the record.

4. A member that need not be in every response is a `MaybeFetched<T>`: fetched with a value, or not fetched. The `MaybeFetched` can be avoided if and only if the member is in every response that has the record. An ID alone is enough to make a record if and only if every member of the entity is a `MaybeFetched`.

5. Every field is a cell of its results. A member is exposed as a field. A selection set cannot tell a member from a field with a function. A selection set combines its fields into one cell of one object. A component is stable: it takes in the cell and renders again inside React.

6. The store is chosen at run time, and it does not change the types. A store is handed each record that a function supplies, and it answers with the record that backs the ID of that record. The functions of fields are the same under every store.
   - No store. It answers with the record that it was handed.
   - The get-or-create store. It answers with the record that it has for the ID. If it has none, it keeps the record that it was handed and answers with it. Q1 is the case of a record that it has with a member that is not fetched. A field that is constructed for a record that the store has is not constructed again.
   - The normalized store. It does what the get-or-create store does. When it has a record and is handed another for the same ID, each member takes the new value, and what reads the member renders again.

## Example: REST

```text
entity President     ID: PresidentId
  members            name: String
  field              Portrait. Its selection set is { name }, and its function gives a component.

entity Term          ID: TermId
  members            start: Year, presidentOrId: PresidentId | President
  field              president. Its selection set is { presidentOrId }, and its function supplies a President.
```

Every response that has a term has `start`, and every response that has a president has `name`. No member needs `MaybeFetched`, so an ID alone is not enough to make a President (statement 4).

Selection set A starts at Term 27: `{ start, president { name, Portrait } }`.

### The response has only the ID

```json
{ "id": 27, "start": 1909, "president": 5 }
```

The function of `president` receives the ID of President 5 and fetches. The cell of A holds:

```text
{ start: 1909, president: <a pending promise wrapper> }
```

The response `{ "id": 5, "name": "Taft" }` arrives. The function supplies the record, the framework hands it to the store, `name` and `Portrait` are constructed on the record that the store answers with, and the wrapper resolves to `{ name: "Taft", Portrait: <a component> }`.

The function fetches also when a store has President 5 from an earlier response, because it does not know the store.

### The response includes the president

```json
{ "id": 27, "start": 1909, "president": { "id": 5, "name": "Taft" } }
```

The function of `president` receives the record and supplies it at once. It sends no request. The cell of A holds:

```text
{ start: 1909, president: <a resolved promise wrapper of { name: "Taft", Portrait: <a component> }> }
```

The type of `president` is the same in both cases.

### A second response renames the president

Selection set B starts at Term 28 and is `{ start, president { name, Portrait } }`. Its response:

```json
{ "id": 28, "start": 1913, "president": { "id": 5, "name": "W. H. Taft" } }
```

- No store. A is unchanged. B has the record from its own response, with the name `"W. H. Taft"` and its own `Portrait`.
- The get-or-create store. The function supplies the record from the response of B. The store has President 5 and answers with its own record. `name` is `"Taft"` for A and for B, and both have the same `Portrait`.
- The normalized store. `name` takes the new value. It is `"W. H. Taft"` for A and for B. Both have the same `Portrait`, and it renders again.

## GraphQL

The model is the same. Two facts differ.

- The request is made from the selection sets. The response nests every record that a selection set goes to, so the member is the record, and the function of such a field sends no request.
- A response has only the members that its request named. Two requests bring different members of one record, so the members are `MaybeFetched` (statement 4).

## What follows

- A function can return an ID that no response brought, such as a favorite president from local storage. The ID is a value, and nothing has to back it.
- With no store, one response that nests President 5 under two terms has two records and two `Portrait` components.
- With no store, a term and its president cannot both contain each other. One of the two holds the ID.
- Under the get-or-create store, a later response with another value for a member that has one changes nothing on the screen, also for the selection set that the later response came for.
- Under the record store, a field with a function has one value for a record, for every selection set that names it.
- A record does not change. Its ID and its set of members are fixed, and every change is inside the cell of a member.

## Open questions

- Q1. Under the get-or-create store, a GraphQL response brings `email` for a user that is in the store with `email` not fetched. Option A: the member gets the value, and a selection set that already read it gets a new object. This is one change, and the get-or-create store has no field store. Option B: only a selection set that reads the member afterwards gets the value. Option C: the response is dropped for that record, and the selection set that it came for reads `email` as not fetched.
- Q2. `self`. How does a function get the ID of its record, and what does a function on a value without members, such as `String.uppercase`, receive? Option A: the ID is named in the selection set like a member. Option B: the function receives the ID, and for a value without members the value itself. Option C: the function receives the whole record.
- Q3. Does the function of a field run once for a record, or again for each new object in its cell? `mental-model.md` says that a store delivers a changed object without a second call. Under "once", a function that returns a plain value computed from its data is stale after a change, and `yearsInOffice` in the demo is written that way. Under "again", a function that creates a zoom level and selects `name` creates a new zoom level when `name` changes.
- Q4. A function gives a cell for a zoom level, and a component has to set it. The selection set's object holds the number. Option A: the function puts a setter into its value. Option B: a field can be declared to give the cell itself.
- Q5. Who goes through an `Array`, an `Option` or a promise wrapper to apply a nested selection set to each record: the framework, or the field that supplies the records? Today the value of the field does it (`mergedSelectionSet` and `readerSelectionSet` in the demo's `promisedRecord.ts`).
- Q6. A list of things without IDs is fetched again with an item inserted at the front. If the path includes the position, what a field made for the first item stays with the new first item.
- Q7. What identifies something that has no ID and no parent, such as the GraphQL `Query`?
- Q8. Under a store, the function of `president` receives the member as the response of the term gave it. Case 1: the member is the ID, and the store has President 5. The function fetches. Case 2: under the normalized store, the member is a nested record from an old response, and the function runs after a rename. The store is handed the old name. Option A: accept case 1, and the normalized store keeps the ID in place of a nested record, which makes case 2 into case 1. Option B: the framework asks the store before it calls the function, and the function receives the store's record. The function is unchanged. Option C: the member always holds only the ID, each response has a set of its records, and the framework looks the ID up in that set or in the store. With no store, the set lives as long as its response.
- Q9. Ten terms of one list have the ID of the same president. Ten functions fetch. Is that the job of a fetch cache below the functions, as in the demo?
- Q10. One response changes two members that one selection set names. Does its cell get one new object, or can it hold an object with one new value and one old?

## Cells and Pico

- Sources and derived nodes are enough for members and for functions that only compute from their selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.

## Outside this model

When the value of a field ends and its cleanup runs, `fn`, members and fields with arguments, deletion, optimistic updates, how long the store keeps a record that nothing reads, errors of a request, a second payload of one request, and whether a request can be avoided when a function has only the ID and the store has the record.
