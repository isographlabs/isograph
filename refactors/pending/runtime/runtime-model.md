# The runtime model

## The model

1. A struct is a value. Its members are always present and never change. Two values with equal members are the same record, and a struct has no other identity. Each member is a field that Isograph generates, and its function returns the member. An enum is a closed union: its variants are fixed when the project is compiled, and a value is always one of them. A reader selects on a variant.

2. Whatever can change, or is not always there, is a field and not a member. A field is a function. It receives `self`, its arguments and the cell of its selection set. `self` is the struct.

3. A field whose type is another entity supplies records of that entity. What its function returns says how the selection set under the field is applied: to one record at once, to each item of a list, or to a record that arrives later. A function that waits for a request returns a promise wrapper.

4. Every field is a cell of its results. A struct never changes, and the cell of a field does. A selection set combines its fields into one cell of one object. A component takes in the cell and renders again inside React.

5. The store is chosen at run time. It does not change the types or the functions. A store finds the value of a field again by `self`, the name of the field with its parent, and its arguments. It compares `self` by its members.
   - No store. Every selection calls its function. Nothing is shared.
   - The get-or-create store. It keeps the result of each field of the author. A member is part of the struct, so there is nothing to keep. A field that a plugin provides takes its value from the request of its own page, and the store does not keep it.
   - The normalized store. It does what the get-or-create store does. It also keeps the value of each field that a plugin provides, by the same key. A later response replaces the value, and what reads it renders again.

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

The author writes a field on `Term`. Its function reads `self.president`. It returns the record in a resolved promise wrapper, or the promise wrapper of the request. The reader always gets a promise wrapper.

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

### What changes

Two responses give a president with the names `"Taft"` and `"W. H. Taft"`. These are two values of `President`, under every store. A selection set that reached the first reads `"Taft"` and has its own `Portrait`. A selection set that reached the second reads `"W. H. Taft"` and has another `Portrait`.

`PresidentId` is the struct that says which president it is, and it never changes. `fetch` is the field on it whose value changes: first the one value of `President`, later the other.

## GraphQL

```graphql
type Query { user(id: ID!): User }
type User { id: ID!  name: String!  email: String!  bestFriend: User  address: Address }
type Address { city: String! }
```

The plugin declares:

```iso
struct User { id: String }
struct Address {}

field Root.user(id: String) to Option<User>
field User.name to String
field User.email to String
field User.bestFriend to Option<User>
field User.address to Option<Address>
field Address.city to String
```

- The struct of a GraphQL type has what is always there and never changes, which is its `id`. Every other field of the type is a field that the plugin provides, because a response has only what its query asked for, and a later response can have another value.
- `User` is in GraphQL what `PresidentId` is in REST: a struct that only says which record it is. `name` and `email` are what `fetch` is: fields on it whose values can change. REST has one such field, because the endpoint decides what a response has. GraphQL has one for each property, because the query decides it.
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
- The get-or-create store. The step of the request is found again only for the same query text and variables, so both requests are sent. Each page takes `name` and `email` from its own request. Both pages reach the same value of `User`, so `Avatar` on it is found again, and PageB shows the `Avatar` that was constructed with `"A"`, next to the name `"A2"`.
- The normalized store. The store has one value for `name` on the user 5 and one for `email`. The response of PageB replaces `name` with `"A2"`. Both pages read it, and the one `Avatar` renders again.

With no store and with the get-or-create store, a reader never reads a value that is missing: a field of the plugin takes its value from the request of its own page, and that request asked for it.

## Open

- `Address` has no members, so all its values are equal, while the addresses of two users are two records. Only the field that supplied an address says which one it is: `address` on the user 5. Either such a value is compared by the object and not by its members, and then nothing for it is shared between two responses, or its struct has a member for the field that supplied it.
- What a field of the plugin receives, so that it finds its value in the result of the request. `self` alone does not have it.
- Comparing `self` by its members takes time in proportion to the size of the struct. A value in which two records point to each other needs a comparison that ends.
- Under the normalized store, a reader can reach a record for which the store has no value of a field that the reader names. PageA selects `bestFriend { name, email }` and gets the user 6. Another page's query selects `bestFriend { name }` and gets the user 7. The store's `bestFriend` on the user 5 is now the user 7, and the store has no `email` for it. This is where `MaybeFetched` is needed. A selection set that reads from the store without a request of its own is the same case.
- Under the normalized store, an older response that arrives late replaces newer values.
- Under the get-or-create store, a field that is found again keeps its first result. A component shows the data that it was constructed with, a `fetch` that failed cannot be sent again, and a `fetch` that is found again gives the old value next to a newer one from a later response.
- Does the function of a field run once for a record, or again for each new object in its cell?
- A function gives a cell for a zoom level, and a component has to set it.
