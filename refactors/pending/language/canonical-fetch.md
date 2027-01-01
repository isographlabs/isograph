# How do we fetch a `President` that we already have?

This document discusses a problem. Nothing in it is approved or implemented.

The goal is that a project can say which field is the canonical way to fetch a `President`, such as `Root.president`, and that a `fn` on a president then fetches through this field. The arguments of the field come from fields of the president that we already have. That can be any field, such as `slug`, and not only the ID. The selection around the `fn` therefore has to select these fields too. This document has no design for that yet, and its recommendation below does not reach the goal. Until then, the GraphQL plugin fetches with `node(id)`.

Every top-level `fn` starts at `Root`. Upstream has to do that, because a GraphQL query starts at the root. In i2 a field sends its own request, so a field on `President` can fetch a president without going through `Root`. So most cases work today or need one field from the author. A nested `fn() => bio` on a GraphQL `User` works too, because the GraphQL plugin sends a query that starts at the root. One case does not work: generated code cannot move a record that holds more than plain data from a server to a browser. When one president is on the page several times, the missing part is finding the copies, and a way to fetch him does not help with that.

The recommendation is to add nothing to the language. The way to fetch a president again is an ordinary field from `President` to `President`:

```ts
// from src/fields.ts, a file of the user's project
export const president = iso(`
  field Root.president(id: PresidentId) to Option<President> @disposable
`)(({ parameters: { id } }) => {
  const [response, cancel] = fetchPresident(id);
  return [promisedRecord(response), cancel];
});

export const refetched = iso(`
  field President.refetched to Option<President> @disposable
`)(({ self }) => president({ data: null, parameters: { id: self }, self: null }));
```

`self` is the ID of the president, because the key `id` has `@id` ([runtime-stores.md](../runtime/runtime-stores.md#the-model)).

- Code that has only an id selects `president(id) { ... }` on `Root`.
- Code that has a president selects `refetched { ... }` on it. `fn() => refetched { when Some { Card } }` sends a request at the call and constructs `Card` on the new record.

The last line of `refetched` says which field of `Root` is the canonical one and how the id is read from a president. I ran the form with `self.id`, when `self` was the record.

## Where is there a problem today?

- A `fn` inside a field: no problem. The function holds the record that it was read from, and `President.funFact` fetches by `self`. A call does not fetch the president again. `fn() => Card` on an old record shows the old name.
- A page opened from a URL that has only the id: works today. The page is a field of `Root` with the parameter `id`, and it selects `president(id)`. The demo does the same with a term number.
- A list with some of the data and a page that needs the rest: the author writes a field. The function of `President.biography` fetches by `self`. If the list returns less than a `President`, its rows need a type of their own, because a `struct` has all of its keys. `field PresidentSummary.full to Option<President>` then leads to the rest.
- A refetch of one president that is shown in several places: the author writes `refetched`, and that updates one place. The other places keep their copies. Updating them needs a map outside the fields, as [mutations-without-store.md](../runtime/mutations-without-store.md) describes.
- A mutation that changed one president: the same. The response of the `POST` can contain the new president, and then no fetch is needed at all. The copies still have to be found.
- A GraphQL plugin: a nested `fn() => bio` on a `User` works today if `User` implements `Node`. The first step of the nested `fn` requests `bio` with `node(id)` ([graphql-store.md](../../past/graphql-store.md#a-nested-fn-on-an-object)).
- A record that crosses from a server to a browser: a `struct` of plain values can be sent as JSON and used as a record on the other side. An `entity` can hold functions or cells, so only its id can be sent, and the browser starts at `Root.president(id)`. The author writes that today. Generated code cannot do it, and running a plan on a server is not designed.

## What is the smallest thing that says how to fetch a president?

Two facts are needed: which field fetches, and how the id is read. The directive `@id` on a key of the struct states the second. These are the ways to state the first.

### An ordinary field, as above

The author writes one short field for each type that can be fetched by itself. TypeScript checks the type of the id, and the author is responsible for calling the right field. The compiler learns nothing new and needs nothing new. The value has the right type without a rule: `refetched` gives a promise wrapper of an `Option`, because a request takes time and the president may be gone.

That type is also the reason against a `fn() => Card` that fetches first on its own. The value of `fn() => Card` is the value of `Card` in a pair with a cleanup. With a hidden request it would be a promise of an optional `Card`, and the core does not know what a promise is.

### A convention

The compiler could take the field of `Root` that has one parameter with the type of `President.id` and leads to `President`. The types do not decide it. This field has the same parameter and the same target, and it gives another president:

```ts
export const successorOf = iso(`
  field Root.successorOf(id: PresidentId) to Option<President> @disposable
`)(({ parameters: { id } }) => …);
```

The convention would therefore have to use the name: `Root.president` for `President`. A rename of the field would then change what the program does without an error. The compiler could write `refetched` for the author, and that is all it could do.

### A directive on the field

```text
field Root.president(id: PresidentId) to Option<President> @canonical
```

The compiler can report a second `@canonical` field for one type, and it can write `refetched`. It saves the short field above and adds a directive.

### A TypeScript function and no field

`fetchPresident(id)` is enough for a component that calls it by hand. The component then has a plain value and no way to select `Card` on it, except by passing it to a `fn` as an argument. The field is better, and it calls the same function.

## What would use it?

- A `fn` that fetches first: `fn() => refetched { ... }`. It needs `refetched` and [`fn`](../../past/language/fn.md) as it is.
- A refetch in one place: the same selection. The component keeps the result in its state in place of the old one. Its children mount again.
- Recognizing that two records are the same president: this needs only the id.
- The GraphQL plugin: it needs both, and the schema has both.

Whether two records are the same president is a separate question, and it comes first. The demo compares presidents without fetching one: `favorite(self)` gives both terms of Cleveland the same medal. A row of a list can have an id and no endpoint. In the other direction, a fetch by id is of little use to a page with three copies until something finds the copies.

Option 6 of mutations-without-store.md compares the ids of the old and the new rows. Only the function of the list field has the rows, because the runtime calls `mergedSelectionSet` and never receives a list. So that function is where the key is needed, and it can be an argument of the helper:

```ts
// a sketch, not code in the repository
refetchedRecords(response, (president) => president.id);
```

## GraphQL

This section was written when the plugin doc proposed `field Root.query to Query @disposable`, with one request for each selection of `query`. Today the fields of the query type are fields on `Root` ([graphql-plugin.md](../graphql-plugin.md#structs-and-fields)), and a step that the plugin adds to the plan of a `fn` sends the request ([graphql-store.md](../../past/graphql-store.md)). For a nested `fn` on an object that implements `Node`, this request is `node(id: $id)`.

Upstream [refetches from the root](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_schema/src/process_client_field_declaration.rs#L215-L247) if the type is itself the query, mutation or subscription type. Otherwise it uses `node(id: $id)` if the type [has a field `id`](https://github.com/isographlabs/isograph/blob/262ee53df/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs#L200-L207). It does not check that the type implements `Node` or that the query type has `node`. A type without `id` has no refetch.

An i2 plugin can check both in the schema, so the author has nothing to declare. For each type that implements `Node`, the plugin can provide the same ordinary field:

```text
// provided by the GraphQL plugin
field User.refetched to Option<User> @disposable
```

```text
field User.BioButton => {
  fn() => refetched { when Some { bio } }
}
```

`refetched` works like `Root.query`. The plugin receives the record plan under the step, prints `node(id: $id) { ... on User { bio id } }`, and reads the id from the record, which is the member `id` of the struct of a type that implements `Node` ([graphql-plugin.md](../graphql-plugin.md#structs-and-fields)). This needs the hook that `Root.query` needs, and no second one.

A type without `Node` has a way too, if the schema has `Query.user(id)`. The author declares `field<T> T.root to Root` once, for all types, and passes the id at the call:

```text
field User.BioButton => {
  id
  bioOf: fn(id: ID) => root { query { user(id) { bio } } }
}
```

The component reads `id` and `bioOf` from `data` and calls `bioOf(id)`. The id has to come from the caller, because an argument in a selection is a constant or a variable and never a value of the record. The same selection without `fn` and without GraphQL compiles and runs today.

## Other entities

- No id, such as `Death`: it has no `refetched`. The author refetches the `Term` that contains it.
- Two keys: a `Term` has a number, and also a president with a start year. The president alone is not a key, because Cleveland has two terms. Each key can have its field on `Root`, and `Term.refetched` uses either one. Code that compares terms has to use the same key everywhere.
- Reachable only through a parent: the record has to hold what the request needs, such as the id of the parent. The field that constructs the record can add it.
- The president does not exist: `refetched` gives `Option.None`, and the reader decides what to show. In a list, the row is missing from the next response.
- Generic entities: a function does not receive `T` at runtime. For `field Root.node<T>(id: Id<T>) to Option<T>` it receives only the id, so the id itself has to say which type it belongs to, as a global id in GraphQL does. `Page<T>.refetched` can work if the page holds its own URL.

## Does the core need to know any of this?

No. `Root.president` and `President.refetched` are two selectables, and their functions send requests like any others. Every use above is in the function of a field, in a helper that takes a function, or in a plugin that reads its own schema. A canonical fetch in the core would need a rule for promises and for missing records, and the [mental model](../../../docs-website/docs/design-docs/mental-model.md#where-entities-and-selectables-come-from) keeps fetching out of it.

One thing could change this: generated code that moves a constructed page from a server to a browser. For each `fn` on an `entity` it would have to send an id and fetch the record on the other side, and no author writes that code. The canonical field would then have a reader.

## What I tested

I used i2 before `fn` and before `data` was a cell, with TypeScript 5.6.3. A top-level function passed the president to `field Root.at<T>(record: T) to T`.

- After a rename on the server, `refetched` sends one request and gives a card with the new name. A term and a page that were loaded earlier keep the old name.
- An id that does not exist gives `None`.
- A `President` that went through JSON works as a record.
- `field<T> T.root to Root` leads from a president to `president(id)`.
- The function of `Root.node<T>` receives the same input for a `President` and for a `Term`.
- `@canonical` on a field is an error today.

The GraphQL section is not tested.

## Decisions for the owner

1. Does the language get a way to say how an entity is fetched? Default: no. The author writes a field such as `President.refetched`.
2. Does the GraphQL plugin provide `refetched` on each type that implements `Node`? Default: yes. A nested `fn() => bio` on such a type already sends a request without it. How the plugin avoids a schema field with the same name is part of the naming that is not designed.
3. Settled: the directive `@id` on a key of a struct states the ID. A store finds a record by it.
4. What is the field called, and where do users learn about it? Default: `refetched`, in the section "Subscriptions and refetching" of the mental model, and in the demo together with the first mutation.
