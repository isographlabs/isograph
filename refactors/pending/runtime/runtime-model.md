# The runtime model

## The model

### The core

1. An entity is a type of value. A field is a function on an entity. It receives `self`, which is the value, its arguments and the object of its selection set.

2. A field whose type is another entity supplies values of that entity. What its function returns says how the selection set under the field is applied: to one value at once, to each item of a list, or to a value that arrives later. A function that waits for a request returns a promise wrapper.

3. An enum is a closed union: its variants are fixed when the project is compiled, and a value is always one of them. A reader selects on a variant.

4. Most values never change: what a function computed, what a response contained, a promise wrapper. A value changes in two places. The normalized store replaces a value that it keeps with that of a later response. A function creates state, and something sets it. A field whose selection set names such a value gets another object when the value changes. The object of a selection set therefore comes in a cell, and a component takes in the cell and renders again inside React. With no store and no such state, no cell ever changes.

### Members

A struct is an entity whose members are always present. Isograph generates a field for each member, and its function returns the member. The core does not need this. On a struct without an ID, the author could write the same field: `({ self }) => self.name`.

What is not always there is a field and not a member.

### The ID

A struct can mark one member as its ID. The ID says which record a value is. Two values with the same ID are the same record, also when their other members differ. The other members are the data of the record.

- A struct without an ID is only data. Two of its values are the same only if they are the same object, or the same string or number.
- A struct that has only its ID has its data in fields.
- On a struct with an ID, `self` is the ID. A field of the author is shared for a record, so its function receives only what says which record it is.
- On such a struct, no function of the author can read a member. The generated field of a member, and a field that a plugin provides, read from the value that the reader reached. They are the only way from the ID to the data.

### The store

The store is chosen at run time. It does not change the types or the functions.

- No store. Every selection calls its function. Nothing is shared, and nothing uses an ID.
- The get-or-create store. It keeps the result of each field of the author, and finds it again by `self`, the name of the field with its parent, and its arguments. A member, and a field that a plugin provides, are not kept: a reader reads them from the value that it reached, which is the one from its own response.
- The normalized store. It does what the get-or-create store does. It also keeps each record that has an ID: its members, and the values of the fields that a plugin provides. A later response replaces them, and what reads them renders again. A value without an ID belongs to the field that supplied it.

## REST

An endpoint gives another record or only the value that names it, as it chooses. The author has three choices.

### The union

```iso
struct PresidentId(String)
struct TermId(Number)

enum PresidentRef { Id(PresidentId), Record(President) }
enum TermRef { Id(TermId), Record(Term) }

struct Term { start: Year, president: PresidentRef }
struct President { name: String, terms: Array<TermRef> }

field PresidentId.fetch to President
field TermId.fetch to Term
```

The fetch function returns values in the shape of the declared types, so a reference is `{ kind: 'PresidentRef.Id', value: 'taft' }` or `{ kind: 'PresidentRef.Record', value: { ... } }`.

```ts
// the function of `field PresidentId.fetch to President`
({ self }) => promisedRecord(fetchPresident(self));
```

`president` is a generated field. A reader selects on the variant:

```iso
president {
  when Record { name }
  when Id { fetch { name } }
}
```

The reader gets `name` as a plain value where the record was there, and a promise wrapper where it was not.

### One field for both cases

The author writes a field on `Term` that selects `president` without a selection set, which gives its function the value of the enum. The function returns the record in a resolved promise wrapper, or the promise wrapper of the request. The reader always gets a promise wrapper.

### Always the record

The member has the type `President`, and the fetch function always supplies the president. Two records that refer to each other point to the same objects.

### Example

`GET /term/:id` gives the president as `Record`, with its terms as `Id`. `GET /president/:id` gives the terms as `Record`, with their president as `Id`. The selection set goes `term(27)`, `president`, `terms`, `president`, `terms`, `president`, and the president has one term.

With no store:

1. `term(27)` sends request 1.
2. `president` is `Record`. No request.
3. `terms` has `Id(27)`. Its `fetch` sends request 2.
4. `president` is `Record`.
5. `terms` has `Id(27)`. Its `fetch` sends request 3.
6. `president` is `Record`.

With the get-or-create store, two requests are sent. At step 5, `fetch` on the `TermId` 27 is found again.

### What an ID adds

No struct above has an ID, and every example above works. Each generated field is one that the author could write.

Three pairs of responses give one record with different members:

- `GET /term/27` gives the term 27 with `president: Record(...)`, and `GET /president/taft` gives the term 27 with `president: Id('taft')`.
- Two responses give one president with the names `"Taft"` and `"W. H. Taft"`.
- A later response gives the president one more term.

Without an ID, nothing says that the two values of a pair are the same record:

- The get-or-create store constructs `Card` on the term and `Portrait` on the president once for each value. A response that differs in one member constructs them again, and their state is lost.
- The normalized store has nothing to keep the term or the president by.

With `id: TermId @id` on `Term` and `id: PresidentId @id` on `President`:

- No store. Nothing differs.
- The get-or-create store. `Card` and `Portrait` are found again by the ID. Each reader reads `name` from its own response, so the second one shows the `Portrait` that was constructed with `"Taft"`, next to the name `"W. H. Taft"`.
- The normalized store. It keeps the president by the ID. Both readers read `"W. H. Taft"`, and the one `Portrait` renders again.

## GraphQL

```graphql
type Query { user(id: ID!): User }
type User { id: ID!  name: String!  email: String!  bestFriend: User  address: Address }
type Address { city: String! }
```

The plugin declares:

```iso
struct User { id: String @id }
struct Address {}

field Root.user(id: String) to Option<User>
field User.name to String
field User.email to String
field User.bestFriend to Option<User>
field User.address to Option<Address>
field Address.city to String
```

- The struct of a GraphQL type has only what is always there, which is its `id`. Every other field of the type is a field that the plugin provides, because a response has only what its query asked for.
- `User` has only its ID. It is in GraphQL what `PresidentId` is in REST: a value that only says which record it is. `name` and `email` are what `fetch` is: fields on it that give the data. REST has one such field, because the endpoint decides what a response has. GraphQL has one for each property, because the query decides it.
- `Address` has no ID. An address belongs to the field that supplied it: `address` on the user 5.
- A reference such as `bestFriend` is always the record, as deep as the selection sets go.
- An interface or a union is a generated enum.

The author writes:

```iso
field User.Avatar { name }
field Root.PageA(id: String) { user(id) { when Some { name, Avatar } } }
field Root.PageB(id: String) { user(id) { when Some { name, email, Avatar } } }
```

The author writes no request. The plugin adds one step to the execution plan of each page. The step sends one query for the plugin's fields that the plan selects. It is not a field, it is not in a selection set, and it is not a parent of the other steps. `user` takes its record from the result of that step, so `user` gives a promise wrapper, and everything below it is a plain value. `name` on the user 5 takes its value from the same result.

```graphql
# PageA
query ($id: ID!) { user(id: $id) { id name } }         # { "user": { "id": "5", "name": "A" } }
# PageB
query ($id: ID!) { user(id: $id) { id name email } }   # { "user": { "id": "5", "name": "A2", "email": "a@x" } }
```

What each page shows:

- No store. PageA shows `"A"`, and its `Avatar` shows `"A"`. PageB shows `"A2"` and `"a@x"`, and its own `Avatar` shows `"A2"`.
- The get-or-create store. The step of the request is found again only for the same query text and variables, so both requests are sent. Each page takes `name` and `email` from its own request. `Avatar` on the user with the ID 5 is found again, so PageB shows the `Avatar` that was constructed with `"A"`, next to the name `"A2"`.
- The normalized store. The store keeps the user 5, with one value for `name` and one for `email`. The response of PageB replaces `name` with `"A2"`. Both pages read it, and the one `Avatar` renders again.

With no store and with the get-or-create store, a reader never reads a value that is missing: a field of the plugin takes its value from the request of its own page, and that request asked for it.

## Open

- What a field of the plugin receives, so that it finds its value in the result of the request. `self` is only the ID.
- Under the normalized store, a reader can reach a record for which the store has no value of a field that the reader names. PageA selects `bestFriend { name, email }` and gets the user 6. Another page's query selects `bestFriend { name }` and gets the user 7. The store's `bestFriend` on the user 5 is now the user 7, and the store has no `email` for it. This is where `MaybeFetched` is needed. A selection set that reads from the store without a request of its own is the same case.
- Under the normalized store, the last response decides the variant of a REST reference. A reference that it gave as `Id` stays `Id` when the store has the record, so its reader shows a pending wrapper.
- Under the normalized store, an older response that arrives late replaces newer values.
- Under the get-or-create store, a field that is found again keeps its first result. A component shows the data that it was constructed with, a `fetch` that failed cannot be sent again, and a `fetch` that is found again gives the old value next to a newer one from a later response.
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.
