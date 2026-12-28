# The runtime model

This doc states the model. It says nothing about syntax and nothing about how a value is stored.

The core case: the data is a graph of records that link to each other. A REST endpoint returns a tree. At each link it materializes the linked record or gives only the ID, as it chooses. The author does not handle that difference.

## The model

1. A record is an ID and members that are always present. A member is a plain value. A struct without an ID inside a member is part of that value.

2. A link is an ID. Every field whose type is an entity with an ID gives an ID, whether the field is a member (`Term.president`) or has a function (`Root.term(27)`). A member is never "the record or its ID".

3. Each entity that is the target of a link has one fetch by ID, such as `GET /term/:id`. The author writes it. Its response is a tree that materializes some links and gives only the ID for others. The author writes no function for a link.

4. The selection set under a link is constructed on the record of the ID.
   - If the record is available, the selection set is constructed at once.
   - If the record is not available, the framework calls the fetch by ID of the entity, and the selection set is constructed when the response arrives.
   - A selection through a link has one type: a promise wrapper of what the selection set under it gives. The wrapper is resolved from the start when the record was available. It holds the error when the fetch fails.
   - The wrapper belongs to one link. A member `Option<Term>` gives an optional wrapper, and a member `Array<Term>` gives a list of wrappers.

5. A member that need not be in every response that has the record is a `MaybeFetched<T>`: fetched with a value, or not fetched.

6. Every field is a cell of its results. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React. `self` is the ID, and a function reads members by selecting them. The `self` of a struct without an ID is the value, and the path from its parent identifies it.

7. The store is chosen at run time. It does not change the types or the functions. It decides which records are available, what is shared, and what changes.
   - No store. A record is available only at a link where the response materialized it. Each materialized record is a record of its own, also when two have the same ID. Nothing is shared, and nothing changes.
   - The get-or-create store. A record is available once any response brought it. The records of a response reach the store in the order of the tree, and the store keeps the first value of each member, where "not fetched" is not a value. A field with a function is constructed once for its record, its name and its arguments. This includes the fetch by ID, so one ID is fetched once. Nothing that was read changes.
   - The normalized store. It does what the get-or-create store does, except that a later value of a member replaces the earlier one, and what reads the member renders again. When a link gets another ID, the cell holds a new wrapper for the other record.

## Example: REST

```text
entity Term          ID: TermId
  members            start: Year, president: President

entity President     ID: PresidentId
  members            name: String, terms: Array<Term>
  field              Portrait. Its selection set is { name }, and its function gives a component.

fetch by ID          GET /term/:id        materializes the president, whose terms are IDs
                     GET /president/:id   materializes the terms, whose presidents are IDs
```

The selection set is `term(27) { president { terms { president { terms { president } } } } }`, and President 5 has one term.

With no store:

1. `term(27)` sends request 1, `GET /term/27`.
2. `president` is materialized. No request.
3. `terms` has the ID of Term 27 only. Request 2 is `GET /term/27`.
4. `president` is materialized.
5. `terms` has the ID only. Request 3 is `GET /term/27`.
6. `president` is materialized.

Three requests are sent, one after the other. Each wrapper is pending until its response arrives.

With the get-or-create store or the normalized store, one request is sent. At step 3 the store has Term 27, and the fetch by ID of Term 27 is already constructed.

### A second response renames the president

Selection set A reads `president { name, Portrait }` on Term 27. A response for selection set B, elsewhere on the page, has President 5 with the name `"W. H. Taft"`.

- No store. A is unchanged. B has its own record and its own `Portrait`.
- The get-or-create store. `name` is `"Taft"` for A and for B, and both have the same `Portrait`.
- The normalized store. `name` is `"W. H. Taft"` for A and for B. Both have the same `Portrait`, and it renders again.

## GraphQL

The model is the same. The fetch is a query that is made from the selection sets, so its response materializes every link that those selection sets go through, and their wrappers are resolved from the start. A response has only the members that its query named, so the members are `MaybeFetched`.

## What follows

- With no store, the number of requests is the number of links that a selection set goes through without a materialized record. Ten list items with the ID of one president send ten requests and have ten `Portrait` components.
- With no store, a response that materializes one president twice with two names shows both, each at its link.
- Under the get-or-create store, a later response with another value for a member changes nothing on the screen, also for the selection set that the later response came for.
- Under the get-or-create store, a member that was not fetched gets its value from a later response. A selection set that already read it keeps "not fetched". A selection set that is constructed afterwards reads the value. Only the normalized store updates the first one.
- Two selection sets that fetch one ID at the same time send two requests with no store, and one with a store.
- A pending wrapper resolves when its own fetch arrives, also when another response brought the record in between.
- A function can return an ID that no response brought, such as a favorite president from local storage. The record is fetched by ID.

## Open questions

- Q1. A record is materialized without a member that the selection set names. This happens with a REST endpoint that embeds a partial record, and with GraphQL when a selection set is constructed on a record that another query brought. Option A: the reader gets "not fetched" and deals with it. Option B: the record counts as not available for that selection set and is fetched by ID, so a reader never gets "not fetched". Under B, a GraphQL link needs the wrapper as well.
- Q2. Does the function of a field run once for a record, or again for each new object in its cell? `mental-model.md` says that a store delivers a changed object without a second call. Under "once", a function that returns a plain value computed from its data is stale after a change, and `yearsInOffice` in the demo is written that way. Under "again", a function that creates a zoom level and selects `name` creates a new zoom level when `name` changes.
- Q3. A function gives a cell for a zoom level, and a component has to set it. Option A: the function puts a setter into its value. Option B: a field can be declared to give the cell itself.
- Q4. A list of structs without IDs is fetched again with an item inserted at the front. If the path includes the position, what a field made for the first item stays with the new first item.
- Q5. One response changes two members that one selection set names. Does its cell get one new object, or can it hold an object with one new value and one old?

## Cells and Pico

- Sources and derived nodes are enough for members and for functions that only compute from their selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.

## Outside this model

When the value of a field ends and its cleanup runs, `fn`, members and fields with arguments, variants, deletion, optimistic updates, how long the store keeps a record that nothing reads, a second payload of one request, and a batch endpoint that fetches several IDs in one request.
