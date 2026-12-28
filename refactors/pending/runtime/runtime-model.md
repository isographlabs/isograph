# The runtime model

This doc states the model. It says nothing about syntax.

## The model

1. An entity is a type of value that the author or a plugin chooses. Isograph does not look into a value.

2. A field is a function. It receives `self`, its arguments and the cell of its selection set. `self` is the whole value. A property that a reader can select is a field whose function returns that property.

3. A field whose type is another entity supplies values of that entity. What its function returns says how the selection set under the field is applied: to one value at once, to each item of a list, or to a value that arrives later. Isograph does not know the container. A function that waits for a request returns a promise wrapper.

4. Every field is a cell of its results. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React.

5. An entity can have an identity, which is a function from a value to an ID. Only a store uses it. Two values without an identity are the same only if they are the same value.

6. The store is chosen at run time. It does not change the types or the functions.
   - No store. Every selection calls its function. Nothing is shared, and nothing changes.
   - The get-or-create store. It keeps fields, and it does not keep records. A field is found again by the identity of `self`, its name and its arguments, and its first value is kept. The selection set under a field is applied to the value that the function supplied, and each field on that value is looked up before its function is called. Nothing that was read changes.
   - The normalized store. A later value replaces an earlier one, and what reads it renders again. See "Not solved".

## Where entities and fields come from

The runtime cannot tell these apart.

- The author writes the type of the value and each field.
- A struct is shorthand. It generates the type, one field for each member, and the identity from `@id`.
- The GraphQL plugin generates the entities and the fields from the schema.

## REST

A response is used as it came, with no transform. At each reference to another record, the endpoint gives the record or only its ID, as it chooses. That choice is in the author's type.

```ts
type Term = { id: TermId; start: Year; president: PresidentId | President };
type President = { id: PresidentId; name: string; terms: ReadonlyArray<TermId | Term> };
```

`GET /term/:id` gives the president with the IDs of its terms. `GET /president/:id` gives the terms with the ID of their president.

```ts
// the function of Term.president
({ self }) =>
  promisedRecord(
    typeof self.president === 'object'
      ? wrapResolvedValue(self.president)
      : fetchPresident(self.president),
  );
```

`President.terms` does the same for each item. `Term.start` and `President.name` return the property. Each field that can fetch gives its reader a promise wrapper. The other fields give plain values.

The selection set is `term(27) { president { terms { president { terms { president } } } } }`, and President 5 has one term.

With no store:

1. `term(27)` sends request 1, `GET /term/27`.
2. `president` finds the record in `self`. No request.
3. `terms` finds only the ID of Term 27. Request 2 is `GET /term/27`.
4. `president` finds the record.
5. `terms` finds only the ID. Request 3 is `GET /term/27`.
6. `president` finds the record.

With the get-or-create store, two requests are sent. At step 4, `president` on Term 27 is found again, so step 5 is `terms` on the same president, which is found again too. Request 2 is still sent, because the function of `terms` fetches for itself and the store does not know what it fetches. A fetch cache below the functions, as in the demo, makes it one request.

A second response, for another selection set, gives President 5 the name `"W. H. Taft"`:

- No store. The first selection set is unchanged. The other one has its own value and its own `Portrait`.
- The get-or-create store. `name` on President 5 is found again, so it is `"Taft"` for both, and both have the same `Portrait`.

## GraphQL

The model is the same. These are the differences in how it is used.

- The fields are generated. Each one returns a property of `self`, and `self` is the object at that place in the response.
- No field fetches. A query is made from the selection sets at compile time, and one step sends it before the fields run. The root value is the response. One promise wrapper is at the root of each query, and none is below it.
- A field of the author on a GraphQL entity reads through its selection set, and not from `self`. `self` has only the properties that the query asked for, and the query asks for what the selection sets name. With REST, the endpoint decides what `self` has, so a function can read it.
- A reader never gets "not fetched". Every selection set belongs to a query that asked for what it names, so the property is in the `self` that the selection set is applied to.
- The identity of a value is its type name and its `id`. A value of a type without an `id` has no identity. Its fields are shared only between readers that reached the same value through a field that was found again.
- A union or an interface needs to know which type a value is. The plugin generates that from `__typename`.

Two queries, sent one after the other, by two selection sets:

```graphql
query A { user(id: 5) { name } }                  # { "id": 5, "name": "A" }
query B { user(id: 5) { name email Avatar } }     # { "id": 5, "name": "A2", "email": "a@x" }
```

`Avatar` is a field of the author with the selection set `{ name }`.

- No store. A reads `"A"`. B reads `"A2"` and `"a@x"`, and its `Avatar` shows `"A2"`.
- The get-or-create store. `name` on User 5 is found again, so B reads `"A"`. `email` is not found, so its function runs on the `self` of B and gives `"a@x"`. The object of B is `{ name: "A", email: "a@x" }`, which no response contained. `Avatar` shows `"A"`.

## What this changes in the runtime today

- A function on a struct with `@id` receives the ID as `self`. In this model it receives the whole value, and the ID comes from the identity.
- A struct cannot declare a member that is "the ID or the record". An entity with such a property has a type and fields that the author writes.

## Not solved

- The normalized store. A record inside another value is part of that value, and the store cannot find it. A rename that arrives in another response does not reach it. Something that knows the shape has to hand the store each record of a response when it arrives. The GraphQL plugin knows the shape from the schema. For REST, only the author knows it, and that is the transform that this model does not require.
- `self` is the whole value, and under a store that replaces values it changes. A function that reads `self` has to run again. That is right for a function that returns a property and wrong for one that creates a component or state.
- A selection set that is applied without a request of its own, such as a read from the store only. Then a property can be missing, and "not fetched" comes back.
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.

## Cells and Pico

- Sources and derived nodes are enough for a function that returns a property and for one that only computes from its selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.

## Outside this model

When the value of a field ends and its cleanup runs, `fn`, fields with arguments, deletion, mutations, optimistic updates, how long a store keeps what nothing reads, a second payload of one request, and whether a request is sent when a store already has its result.
