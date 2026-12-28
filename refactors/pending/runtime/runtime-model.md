# The runtime model

This doc states the model. It says nothing about syntax and nothing about how a value is stored.

## The model

1. A record is an ID and members that are always present. The ID is the entity name with an id, or the id alone where the location implies the entity. Something without an ID of its own is identified by the path from its parent, which has an ID.

2. Data is normalized. A member never contains another record. A member that relates to another record holds the ID of that record. A response can nest one record in another. The author's transform gives one record for each, with the ID in the member.

3. An ID is a value. A selection set cannot go from an ID to the record. A field with a function goes from one record to another. The function asks for the record that backs the ID.
   - If that record is there, the function supplies it at once.
   - If it is not there, the function fetches it and supplies it when the response arrives.
   - The nested selection set is constructed on the record when the function supplies it.
   - A field that can do either has one type: a promise wrapper of what the nested selection set gives. The wrapper is resolved from the start when the record was there.

4. A member that need not be in every response is a `MaybeFetched<T>`: fetched with a value, or not fetched. The `MaybeFetched` can be avoided if and only if the member is in every response that has the record.

5. Every field is a cell of its results. A member is exposed as a field. A selection set cannot tell a member from a field with a function. A selection set combines its fields into one cell of one object. A component is stable: it takes in the cell and renders again inside React.

6. The store is chosen at run time, and it does not change the types.
   - The record store: a record is found again by its ID, and a field that is constructed for a record is not constructed again.
   - The field store: a member that has a value can get a new value from a later response, and what reads the member renders again.
   - No store has neither. The record that backs an ID is the one in the same response, and no other.
   - The get-or-create store is the record store alone.
   - The normalized store is the record store and the field store.

## Example: REST

```text
entity President     ID: PresidentId
  members            name: String
  field              Portrait. Its selection set is { name }, and its function gives a component.

entity Term          ID: TermId
  members            start: Year, presidentId: PresidentId
  field              president. Its selection set is { presidentId }, and its function supplies a President.
```

Every response that has a term has `start` and the ID of the president, and every response that has a president has `name`. No member needs `MaybeFetched` (statement 4).

Selection set A starts at Term 27: `{ start, president { name, Portrait } }`.

### The response has only the ID

```json
{ "id": 27, "start": 1909, "president": 5 }
```

```text
Term 27         start = 1909    presidentId = President 5
```

No record backs President 5. The function of `president` fetches it (statement 3). The cell of A holds:

```text
{ start: 1909, president: <a pending promise wrapper> }
```

The response `{ "id": 5, "name": "Taft" }` arrives. The function supplies President 5, `name` and `Portrait` are constructed on it, and the wrapper resolves to `{ name: "Taft", Portrait: <a component> }`.

### The response includes the president

```json
{ "id": 27, "start": 1909, "president": { "id": 5, "name": "Taft" } }
```

```text
Term 27         start = 1909    presidentId = President 5
President 5     name = "Taft"
```

President 5 is there. The function of `president` supplies it at once, and sends no request. The cell of A holds:

```text
{ start: 1909, president: <a resolved promise wrapper of { name: "Taft", Portrait: <a component> }> }
```

The type of `president` is the same in both cases.

### A second response renames the president

Selection set B starts at Term 28 and is `{ start, president { name, Portrait } }`. Its response:

```json
{ "id": 28, "start": 1913, "president": { "id": 5, "name": "W. H. Taft" } }
```

- No store. A is unchanged. B has its own President 5, with the name `"W. H. Taft"` and its own `Portrait`.
- The get-or-create store. The store has President 5. The function of `president` on Term 28 gets that record. `name` is `"Taft"` for A and for B, and both have the same `Portrait`.
- The normalized store. `name` becomes `"W. H. Taft"` for A and for B. Both have the same `Portrait`, and it renders again.

## GraphQL

The model is the same. Two facts differ.

- The request is made from the selection sets. The response nests every record that a selection set goes to, so the function of such a field has the record at once.
- A response has only the members that its request named. Two requests bring different members of one record, so the members are `MaybeFetched` (statement 4).

## What follows

- A function can return an ID that no response brought, such as a favorite president from local storage. The ID is a value, and nothing has to back it.
- Under the get-or-create store, a later response with another value for a member that has one changes nothing on the screen, also for the selection set that the later response came for.
- Under the record store, a field with a function has one value for a record, for every selection set that names it.
- A record does not change. Its ID and its set of members are fixed, and every change is inside the cell of a member.

## Open questions

- Q1. Under the get-or-create store, a GraphQL response brings `email` for a user that is in the store with `email` not fetched. Option A: the member gets the value, and a selection set that already read it gets a new object. This is one change, and the get-or-create store has no field store. Option B: only a selection set that reads the member afterwards gets the value. Option C: the response is dropped for that record, and the selection set that it came for reads `email` as not fetched.
- Q2. With no store, one response nests President 5 under two terms, with two different names. Option A: one record for each place, and two `Portrait` components. Option B: one record for each ID within one response.
- Q3. `self`. How does a function get the ID of its record, and what does a function on a value without members, such as `String.uppercase`, receive? Option A: the ID is named in the selection set like a member. Option B: the function receives the ID, and for a value without members the value itself. Option C: the function receives the whole record.
- Q4. Does the function of a field run once for a record, or again for each new object in its cell? `mental-model.md` says that a store delivers a changed object without a second call. Under "once", a function that returns a plain value computed from its data is stale after a change, and `yearsInOffice` in the demo is written that way. Under "again", a function that creates a zoom level and selects `name` creates a new zoom level when `name` changes.
- Q5. A function gives a cell for a zoom level, and a component has to set it. The selection set's object holds the number. Option A: the function puts a setter into its value. Option B: a field can be declared to give the cell itself.
- Q6. Who goes through an `Array`, an `Option` or a promise wrapper to apply a nested selection set to each record: the framework, or the field that supplies the records? Today the value of the field does it (`mergedSelectionSet` and `readerSelectionSet` in the demo's `promisedRecord.ts`).
- Q7. A list of things without IDs is fetched again with an item inserted at the front. If the path includes the position, what a field made for the first item stays with the new first item.
- Q8. What identifies something that has no ID and no parent, such as the GraphQL `Query`?
- Q9. One response changes two members that one selection set names. Does its cell get one new object, or can it hold an object with one new value and one old?

## Cells and Pico

- Sources and derived nodes are enough for members and for functions that only compute from their selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.

## Outside this model

When the value of a field ends and its cleanup runs, `fn`, members and fields with arguments, deletion, optimistic updates, how long the store keeps a record that nothing reads, errors of a request, a second payload of one request, and whether a function fetches again when the store has the record.
