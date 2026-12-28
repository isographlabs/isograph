# The runtime model

This doc states the model. It says nothing about syntax.

The core case: the data is a graph of records that refer to each other. A REST endpoint returns a tree. At each reference it gives the other record or only its ID, as it chooses. A response is used as it came, with no transform.

## The model

1. A record is a value of a type that the author chooses. Isograph does not look into it.

2. A field is a function of `self`, and `self` is the whole value. A property that a reader can select is a field whose function returns that property.

3. A field whose type is another entity supplies a value of that entity. Its function inspects `self`. If `self` has the other record, the function returns it. If `self` has only the ID, the function fetches. A function that can fetch returns a promise wrapper, which is resolved from the start when the record was there. This is code of the author.

4. The selection set under such a field is constructed on the value that the function supplies, when the function supplies it.

5. Every field is a cell of its results. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React.

6. A record can have an identity, which is a function from the value to an ID. Only a store uses it.

7. The store is chosen at run time. It does not change the types or the functions.
   - No store. Every selection calls its function. Nothing is shared, and nothing changes.
   - The get-or-create store. A field is found again by the identity of `self`, its name and its arguments, and the first value is kept. Nothing that was read changes.
   - The normalized store. See "Not solved".

## Example: REST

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

`President.terms` does the same for each item. `Term.start` and `President.name` return the property.

The selection set is `term(27) { president { terms { president { terms { president } } } } }`, and President 5 has one term.

With no store:

1. `term(27)` sends request 1, `GET /term/27`.
2. `president` finds the record in `self`. No request.
3. `terms` finds only the ID of Term 27. Request 2 is `GET /term/27`.
4. `president` finds the record.
5. `terms` finds only the ID. Request 3 is `GET /term/27`.
6. `president` finds the record.

With the get-or-create store, two requests are sent. At step 4, `president` on Term 27 is found again, so step 5 is `terms` on the same president, which is found again too. Request 2 is still sent, because the function of `terms` fetches for itself and the store does not know what it fetches. A fetch cache below the functions, as in the demo, makes it one request.

## GraphQL

The plugin generates the fields from the schema. `self` is the object in the response, and the response has every record that the selection sets go to, so no function fetches.

## Not solved

- The normalized store. A president inside the value of a term is part of that value. The store cannot find it, so a rename that arrives in another response does not reach it. The store learns about that president only when the function of `president` returns it, and a function that runs late on an old term returns an old president. Either the author splits a response into records when it arrives, which this model does not require, or a nested record is not kept in sync.
- `self` is the whole value, and under a store that replaces values it changes. A function that reads `self` has to run again. That is right for a function that returns a property and wrong for one that creates a component or state.
- Today a function on a struct with `@id` receives the ID as `self`, and a struct cannot declare a member that is "the ID or the record". Either the type of the value is the author's own, or there is a type for "the ID or the record" that Isograph knows.
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.

## Outside this model

When the value of a field ends and its cleanup runs, `fn`, fields with arguments, variants, deletion, optimistic updates, how long a store keeps what nothing reads, and a second payload of one request.
