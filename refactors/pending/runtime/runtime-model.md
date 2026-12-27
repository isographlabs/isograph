# The runtime model

This is the owner's description of the runtime model, written out in five statements. Under each statement are the owner's words that it comes from, with the owner's hedges. A phrase in square brackets has no source in the owner's words. Each bracket, and each place where the owner's words allow two readings, is in the section "Readings to confirm", with the alternative. Typos in the quotes are corrected. The model says nothing about syntax and nothing about how a value is stored.

In this text, a record is an ID with its members, and a selection set is the reader of fields.

## The model

1. A record is an ID and members that are always present. The ID is perhaps the entity name with an id, or the id alone where the location implies the entity. Something without an ID of its own is presumably identified by the path from its parent, which has an ID.
   - "a record is a tuple id + always present members we have never deviated from that"
   - "so perhaps the id is just (entity name, id) or just id if entity name is implied by location (e.g. terms)"
   - "The ID, identity, or something without an ID is presumably a path from the parent, which does have an ID, to the child. This is the relay and upstream way."

2. Data is normalized. No field contains anything else. A field that relates to another record holds the ID of that record. A REST response can be denormalized, [and a GraphQL response is]. The author can transform it, so that the field gets the ID where the response had the other record nested.
   - "we re probably just missing normalization. no field contains anything else"
   - "term can refer to president and president can refer to terms. terms cannot both be materialized"
   - "rest conceivably could return a term + president denormalized tho. a president could have array<termId>. user could transform that. term gets a president id"

3. A member that need not be in every response is a `MaybeFetched<T>`. [It is fetched, with a value, or not fetched.] A record can be fetched from several places and read without a fetch, [and a `MaybeFetched` member that no response gave a value is not fetched]. The `MaybeFetched` can be avoided if and only if we require that the member is fetched every time, or that it is left out only when it is already known.
   - "(maybe graphql fields are just MaybeFetched<T> universally)" and "'always present' could be MaybeFetched<T> tho?"
   - "Root.term(27) can be fetched from multiple places; we can read without fetching etc; MaybeFetched is the correct modeling there"
   - "iff we require that name is fetched every time, or not fetched iff we know the name already, then we may avoid it but otherwise seems correct in terms of modeling"

4. Every field is a cell of its results. A member is exposed as a field. A selection set cannot tell a mutable source from a derived field. [A member is a source, and a computed field is a derived field.] All that the selection set cares about is the return type, `T` or `Cell<T>`, and something unchanging is simply a cell that never updates. A selection set combines its fields into one cell of one object. [Under a field that relates to another record, a nested selection set gives one cell for each record. Those cells are inside an `Array` or an `Option`, and the framework has to know how to go through these to combine them.] [The function of a computed field reads its own selection set through that one cell.] A component is stable: it takes in the cell and renders again inside React.
   - "this is certain: each field should be thought of as a stream of results. components 'swallow' the stream, i.e. they're stable but move the re-rendering to react-land ... president.name is a stream<string> (here i am using stream but you should say cell)"
   - "if we have members (that are stored as cells?) and exposed as fields, then combining cells into a single one for a selection set makes sense"
   - "from a selection sets perspective, a mutable source (in pico parlance) is indistinguishable from a derived field, i.e. all we care about is the return type T or Cell<T>. perhaps an unchanging source can be directly T idk"
   - "i think that unchanging is not worth encoding, i.e. its simply a cell that never updates"
   - "Ideally, we get a stream of the combined selection set."
   - "Array<Cell<T>> and Option<Cell<T>> implies we need to know how to traverse into these"

5. The store is chosen at run time, and it does not change the types. One thing works under all three stores, presumably the cells. The owner's first message names a record store and a field store.
   - The record store: a field that is already constructed for a record is not constructed again.
   - The field store: the parts which are mutable are wrapped in cells, [so a member that has a value gets a new value from a later response, and what reads it renders again].
   - With no store, the record from the response is immediately the record that backs the ID. [Nothing is kept, and nothing changes.]
   - [The get-or-create store is only the record store. The record that backs an ID is the one that the store has, or the one from the response where the store has none. Without the field store, a member that has a value keeps it.]
   - The normalized store is the field store, [and it has the record store as well].
   - "the record store (i.e. not recreating a field when it already has been constructed)"
   - "the field store (i.e. data is a cell (aka stream), do we support changes to self/other fields and thus re-render)"
   - "does it make sense to think about no store + only record store + field store (aka normalized store)"
   - "in no store version, the president is immediately ready to be the backing record. in get or create store, likewise no problem. in normalized store, the parts which are mutable are wrapped in cells"
   - "obviously i dont want to change the types based on what store we use; that's a runtime decision! so one thing should work for all three (which is presumably the cells thing)"

## Example: REST

`PresidentId` and `TermId` are IDs. `String` and `Year` are plain data, which the framework does not look into. `Fetched(x)` and `NotFetched` are the two cases of `MaybeFetched`. "Term 27" stands for the ID of the term with the id 27.

```text
entity President     ID: PresidentId
  members            name: String, lastTerm: TermId
  computed field     Portrait. Its selection set is { name }, and its function gives a component.

entity Term          ID: TermId
  members            start: MaybeFetched<Year>, president: MaybeFetched<PresidentId>
```

We require that `name` and `lastTerm` are fetched every time, so they have no `MaybeFetched` (statement 3). A term appears as a bare id in `lastTerm`, so its members are not fetched every time.

A first response is denormalized:

```json
{ "id": 27, "start": 1909, "president": { "id": 5, "name": "Taft", "lastTerm": 28 } }
```

The author transforms it (statement 2). No response gave the members of Term 28 a value (statement 3).

```text
Term 27         start = Fetched(1909)    president = Fetched(President 5)
President 5     name = "Taft"            lastTerm = Term 28
Term 28         start = NotFetched       president = NotFetched
```

Selection set A starts at Term 27: `{ start, president { name, Portrait, lastTerm { start } } }`. Its cell holds this object (statement 4):

```text
{ start: Fetched(1909),
  president: Fetched({ name: "Taft", Portrait: <a component>, lastTerm: { start: NotFetched } }) }
```

A second response comes, for selection set B, which starts at Term 28 and is `{ start, president { name, Portrait } }`:

```json
{ "id": 28, "start": 1913, "president": { "id": 5, "name": "W. H. Taft", "lastTerm": 28 } }
```

What the cell of A holds afterwards (statement 5):

- No store. The same object. B has its own Term 28 and its own President 5, with the name `"W. H. Taft"` and its own `Portrait`.
- The get-or-create store. `name` had a value and keeps `"Taft"`, for A and for B. A and B have the same `Portrait` component for President 5. `start` of Term 28 had no value. By reading R1, it gets `Fetched(1913)`, and the cell of A holds a new object with `lastTerm: { start: Fetched(1913) }`.
- The normalized store. `name` becomes `"W. H. Taft"` and `start` of Term 28 becomes `Fetched(1913)`. The cell of A holds a new object with both. `Portrait` is the same component in the new object, and it renders again.

## Example: GraphQL

`PostId` and `UserId` are IDs.

```text
entity Post          ID: PostId
  members            title: MaybeFetched<String>, author: MaybeFetched<UserId>

entity User          ID: UserId
  members            name: MaybeFetched<String>, email: MaybeFetched<String>
  computed field     Avatar. Its selection set is { name }, and its function gives a component.
```

A GraphQL response has only the members that the request named, so no member is fetched every time (statement 3).

A first response is denormalized:

```json
{ "id": 3, "title": "Hi", "author": { "id": 5, "name": "A" } }
```

The author transforms it (statement 2):

```text
Post 3        title = Fetched("Hi")    author = Fetched(User 5)
User 5        name = Fetched("A")      email = NotFetched
```

Selection set A starts at Post 3: `{ title, author { name, email, Avatar } }`. Its cell holds this object (statement 4):

```text
{ title: Fetched("Hi"),
  author: Fetched({ name: Fetched("A"), email: NotFetched, Avatar: <a component> }) }
```

A second response comes, for selection set B, which starts at User 5 and is `{ name, email, Avatar }`:

```json
{ "id": 5, "name": "A2", "email": "a@x" }
```

What the cell of A holds afterwards (statement 5):

- No store. The same object. B has its own User 5, with the name `"A2"`, the email, and its own `Avatar`.
- The get-or-create store. `name` had a value and keeps `Fetched("A")`, for A and for B. A and B have the same `Avatar` component for User 5. `email` had no value. By reading R1, it gets `Fetched("a@x")`, and the cell of A holds a new object with it.
- The normalized store. `name` becomes `Fetched("A2")` and `email` becomes `Fetched("a@x")`. The cell of A holds a new object with both. `Avatar` is the same component in the new object, and it renders again.

## What follows

Each line names what it follows from.

- Under the get-or-create store, a later response with another value for a member that has one changes nothing on the screen, also for the selection set that the later response came for: a rename, a later payload of a subscription, a new item in a list. This follows from having the record store without the field store.
- With no store, a later response does not change what an earlier response gave. This follows from "immediately ready to be the backing record" and from having neither store.
- Under the record store, a computed field has one value for a record: one `Portrait` for President 5, for every selection set that names it. With no store, another response has another `Portrait`. This follows from the owner's definition of the record store. Whether the function runs again when its data changes is question Q4.
- "Left out only when it is already known" can only mean known from the same response. With no store, nothing is known from an earlier response, and the types are the same under all three stores. This follows from statements 3 and 5.
- An entity that appears as a bare id, without its members in the same response, has only `MaybeFetched` members. This follows from statement 3.
- A record does not change. Its ID and its set of members are fixed, and every change is inside the cell of a member. The owner asked this as a question: "each member is immutable, yeah? so interior mutability hides in cells?"
- Something without an ID has the path as its identity, so the field that relates to it needs to hold nothing. A nested selection set continues on it like on a record with an ID. This follows from statements 1, 2 and 4.
- The framework has to know `Cell`, `Array`, `Option`, `MaybeFetched` and which types are IDs. `MaybeFetched` is on the list because statements 2 and 3 together give members such as `MaybeFetched<PresidentId>`.

## The seven points of the first message

- "what is part of self? is it just the id? the whole struct?" The five statements do not say. It is question Q3.
- "what is the meaning of a field on a struct? is it 'always present on self'? is it 'an auto generated field'? etc does this work for graphql, where every field need not be fetched?" A member is always present on its record, and it is exposed as a field. With GraphQL it is, in the owner's word "maybe", a `MaybeFetched<T>` universally.
- "what is the storage for fields" With no store, a field has what the response gave. With the record store, what is constructed for a record is found again for that record.
- "the record store" and "the field store" are in statement 5.
- "does it make sense to think about no store + only record store + field store" Statement 5 reads the three stores as no store, the record store alone, and the field store with the record store. Reading R2 is that step.
- "overall architecture vs implementation decisions" The five statements are the architecture. The owner named these as implementation: whether the mutable members of a record are stored in one cell, and whether a member that is not fetched is a missing field.

## Readings to confirm

The text above depends on each of these. Each line has the reading that the text takes and the alternative.

- R1. Under the get-or-create store, a member that is not fetched gets its value from a later response, and a selection set that already read it gets a new object. The owner's words: every field is a cell, and "one thing should work for all three (which is presumably the cells thing)". This reading gives the get-or-create store one change for each member. The owner's definition of the field store, "do we support changes ... and thus re-render", would place every change in the field store. The alternatives: only a selection set that reads the member afterwards gets the value, or the member stays not fetched because its record is already in the store. Under the last one, a second GraphQL response with more members of a record that is in the store is dropped.
- R2. The three stores are no store, the get-or-create store as the record store alone, and the normalized store as the field store with the record store. The owner wrote "no store + only record store + field store (aka normalized store)" as a question. The alternative is a field store without the record store.
- R3. "user could transform that": "that" is the denormalized response. The alternative is the president's `array<termId>`.
- R4. An ID whose record no response brought identifies a record whose `MaybeFetched` members are not fetched. The owner's sentence is about a term that another place fetched.
- R5. A selection set gives one cell, and the function of a computed field is what reads it. The owner wrote "Ideally" and also "Maybe it doesn't. Maybe each individual thing is a stream."
- R6. A field that gives a `T` is a cell that never updates, and a field that gives a `Cell<T>` is a cell of `T`. The owner wrote "perhaps an unchanging source can be directly T idk" and "i think that unchanging is not worth encoding".
- R7. "Constructed" means that the field has its cell for that record. For a computed field, its function has run for that record. For a member, a new value in the cell is not a construction, so the record store does not conflict with the field store.
- R8. With no store, "nothing is kept, and nothing changes". The owner defined no store only by the record from the response.

## Questions for the owner

The owner's words give no answer for these. The evidence lines report what the tests found. They are not decisions.

- Q1. Fetching. The description does not say how a selection set comes to read a response, what its cell holds before the response is there, or what a second payload of one request is (`@defer`, a retry, a subscription). With no store this decides what is on the screen. With GraphQL, whoever sends the request needs the selection under its field. This is a gap, and not a choice between options.
- Q2. With no store, how far does "the record from the response" reach? Case: one response nests President `gc` under terms 22 and 24, once with the name `"Grover"` and once with `"S. G. Cleveland"`, and elsewhere it has only the bare id `gc`. Option A: the record at that place backs the ID, so the two places have two records and two `Portrait` components, and a bare id has a record with nothing fetched behind it unless the author's transform puts the members there. Option B: one record for each ID within one response.
- Q3. `self`. How does a function get the ID of its record, and what does a function on a value without members, such as `String.uppercase`, receive? Option A: the ID can be named in a selection set like a member. Option B: the function receives the ID, and for a value without members the value itself. Option C: the function receives the whole struct.
- Q4. Does the function of a computed field run once, or again for each new object? Case: `yearsInOffice` computes a string from `start` and `end`, and `end` changes. Option A: once, and a function that computes from its data gives a `Cell<T>` that it derives from the cell it reads. Option B: again for each object. Option C: again for each object, and the framework keeps a component the same. The owner's words on a function that returns something that never updates are "a silly foot gun". Evidence: under A, a function that returns a plain value is stale, and `yearsInOffice` in the demo is written that way today. Under B, a function that creates a zoom level and also selects `name` creates a new zoom level when `name` changes, and a component is built again.
- Q5. A function gives a `Cell<number>` for a zoom level, and something has to set it. The one cell of statement 4 holds the number. Option A: the function puts a function that sets the cell into its value. Option B: a field can be declared as a cell, and the selection set gets the cell itself. Option C: the object holds every cell that a function gives, and whoever reads the object subscribes to each.
- Q6. A function returns an ID that no response brought, such as a favorite president from local storage, and the entity has a member without `MaybeFetched`. Option A: this is not allowed. Option B: the entity can have only `MaybeFetched` members.
- Q7. A list of things without IDs is fetched again with an item inserted at the front. If the path includes the position, then under the normalized store what a computed field made for the first item stays with the new first item. Option A: accept it. Option B: the author can give such a thing a key. Option C: what was made for the items is dropped when the list changes. Related case: a photo without an ID becomes a video at the same path.
- Q8. Which containers does the framework go through, beyond `Array` and `Option`? The owner's lean: "i think most of the other types it does not... maybe?". The open case is an enum that a project declares, with a record in a variant.
- Q9. A bare id at a location that allows two entities, such as an `author` that is a `User` or a `Bot`. The response does not say which entity it is.
- Q10. What identifies something that has no ID and no parent, such as the GraphQL `Query`?
- Q11. One response changes two fields that one selection set names. Does its cell get one new object, or can it hold an object with one new field and one old?

## On whether cells are needed

The owner asked: "idk if we need the cells! what are the cells for that can't be handled by fields and pico sources/derived nodes?" The tests traced this in the demo and in `pico.md`.

- For members, and for functions that only compute from their selection set, sources and derived nodes are enough. A Pico memo is such a function: it runs again when its inputs change.
- Three cases need more. A component has to stay the same while its data changes, so it holds the cell and reads it inside React. A result arrives after a call returned, such as a fetch that a click started, and the caller is not a field. State that a function creates, such as a zoom level, has to survive a change of the function's inputs.
- Pico as it is does not cover the three: a source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.
- The demo's no-op store hands every function a constant cell today. Loading is a promise wrapper, zoom is a cell that the author wrote, and pagination is React state.

## Outside this description

When the value of a computed field ends and its cleanup runs, a selection set that is called later with arguments (`fn`), members and fields with arguments, deletion, optimistic updates, how long the store keeps a record that nothing reads, errors of a request, and whether a request is sent when its records are already in the store.
