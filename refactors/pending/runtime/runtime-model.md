# The runtime model

## The model

1. A struct is a record whose members are always present. Each member is a field that Isograph generates, and its function returns the member. An enum is a closed union: its variants are fixed when the project is compiled, and a value is always one of them. A reader selects on a variant.

2. A field of the author is a function. It receives `self`, its arguments and the cell of its selection set.

3. A field whose type is another entity supplies records of that entity. What its function returns says how the selection set under the field is applied: to one record at once, to each item of a list, or to a record that arrives later. A function that waits for a request returns a promise wrapper.

4. Every field is a cell of its results. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React.

5. A struct can mark one member as its ID. Nothing above needs an ID. The ID says that two records with the same ID are the same record, and only a store uses that. On a struct with an ID, the function of an author's field receives the ID as `self`, so that what it constructs does not depend on one response. On a struct without an ID, `self` is the record.

6. The store is chosen at run time. It does not change the types or the functions.
   - No store. Every selection calls its function. Nothing is shared, and nothing changes.
   - The get-or-create store. It keeps what the functions of the author constructed. Such a field is found again by `self`, the name of the field with its parent, and its arguments. A member or another generated field is not kept: a reader reads it from the record that it reached, which is the one from its own response.
   - The normalized store. It does what the get-or-create store does. It also keeps each record that has an ID, by its entity and ID. A later response replaces each property that it has, and what reads the property renders again. The store finds the records inside a response through the declared types. A record without an ID belongs to the field of the record that holds it.

## REST

No struct in this section has an ID.

An endpoint gives another record or only its ID, as it chooses. The author has three choices.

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

The author writes a field that selects `president` without a selection set, which gives its function the value of the enum. The function returns the record in a resolved promise wrapper, or the promise wrapper of the request. The reader always gets a promise wrapper.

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

With the get-or-create store, two requests are sent. At step 5, `TermId.fetch` on the value 27 is found again. No ID is involved: `self` is the value 27.

### What an ID adds

Two selection sets name `name` and the component `Portrait` on a president. Their responses have the names `"Taft"` and `"W. H. Taft"`.

Without an ID on `President`:

- No store and the get-or-create store. Each reads its own `name` and has its own `Portrait`. The two president records are two values, so nothing is found again.
- The normalized store has nothing to keep a president by. It behaves like the get-or-create store.

With `id: PresidentId @id` on `President`:

- No store. The same as without.
- The get-or-create store. Each reads `name` from its own response. `Portrait` is found again by the ID, so the second selection set shows the `Portrait` that was constructed with `"Taft"`, next to the name `"W. H. Taft"`.
- The normalized store. Both read `"W. H. Taft"`, and the one `Portrait` renders again.

## GraphQL

```graphql
interface Node { id: ID! }
type Query { user(id: ID!): User }
type User implements Node { id: ID!  name: String!  email: String!  bestFriend: User  address: Address }
type Address { city: String! }
```

The plugin declares this, as [graphql-plugin.md](../graphql-plugin.md) says:

```iso
struct Query {}
struct User { id: String @id }
struct Address {}
enum Node { User(User) }

field Node.id to String
field Root.query to Query                   // sends the request
field Query.user(id: String) to Option<User>
field User.name to String
field User.email to String
field User.bestFriend to Option<User>
field User.address to Option<Address>
field Address.city to String
```

- A struct says that its members are always there. A response has only what its query asked for, so the struct of a GraphQL type has no member except `id`, and each other field of the type is a generated field that returns a property of the object in the response.
- `id` is a member only where the schema says that it identifies the record, which is a type that implements `Node`. `Address` has no ID. With no store, nothing uses the ID of `User`.
- A reference such as `bestFriend` is always the record, as deep as the selection sets go.
- An interface or a union is a generated enum with one variant for each object type. `Node` is one of them. A field whose type is `Node` gives the value of the enum, and a reader selects on the variant, as with the union in REST. The enum is closed, so its variants are the object types of the schema that the plugin read. A response with a type that the server added later is not a value of the enum.

The author writes:

```iso
field User.Avatar { name }

field Root.PageA(id: String) { query { user(id) { when Some { name, Avatar } } } }
field Root.PageB(id: String) { query { user(id) { when Some { name, email, Avatar } } } }
```

`Avatar` is not a GraphQL field. The plugin makes the query of a page from the generated fields that the page's selection sets name, with those of `Avatar`:

```graphql
# PageA                                          # the response
query ($id: ID!) { user(id: $id) { id name } }         # { "user": { "id": "5", "name": "A" } }
# PageB
query ($id: ID!) { user(id: $id) { id name email } }   # { "user": { "id": "5", "name": "A2", "email": "a@x" } }
```

`Root.query` sends the request and gives one promise wrapper. Everything below it is a plain value. A field of the author can still fetch for itself, and then it gives a promise wrapper of its own.

What each page shows:

- No store. PageA shows `"A"`, and its `Avatar` shows `"A"`. PageB shows `"A2"` and `"a@x"`, and its own `Avatar` shows `"A2"`.
- The get-or-create store. `Root.query` is found again only for the same query text and variables, so both requests are sent. Each page reads `name` and `email` from its own response. `Avatar` on the user with the ID 5 is found again, so PageB shows the `Avatar` that was constructed with `"A"`, next to the name `"A2"`.
- The normalized store. The store's user 5 has `name: "A2"` and `email: "a@x"`. Both pages read from it, and the one `Avatar` renders again. The `address` of user 5 has no ID, so it belongs to the field `address` of user 5.

With no store and with the get-or-create store, a reader never reads a property that is missing: it reads from its own response, and its own query asked for what it names.

## Open

- Under the normalized store, a reader can reach a record that lacks a property that it names. PageA selects `bestFriend { name, email }` and gets user 6. Another page's query selects `bestFriend { name }` and gets user 7. The store's user 5 now refers to user 7, which has no `email`. This is where `MaybeFetched` is needed. A selection set that reads from the store without a request of its own is the same case.
- Under the normalized store, a reference that a REST response gave as `Id` stays `Id` when the store has the record, so its reader shows a pending wrapper.
- Under the normalized store, an older response that arrives late replaces newer values.
- Under the get-or-create store, a field that is found again keeps its first result. A component shows the data that it was constructed with, a `fetch` that failed cannot be sent again, and a `fetch` that is found again gives the old record next to a newer one from a later response.
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.

## Cells and Pico

- Sources and derived nodes are enough for a member and for a function that only computes from its selection set.
- Three cases need more: a component that stays the same while its data changes, a result that arrives after a call returned, and state that a function creates.
- Pico as it is covers none of the three. A source cannot be set while a memo runs, a memo has no cleanup, and a source is never collected.
