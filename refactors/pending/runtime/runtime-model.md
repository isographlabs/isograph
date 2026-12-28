# The runtime model

## The model

1. A value is what a function returned. An entity is a type of value. A field is a function on an entity. It receives `self`, which is the value, its arguments, the object of its selection set and the environment.

2. Isograph compiles the selection sets of a page into a plan. The plan calls the function of a field once for each selection of the field and each value that the selection reaches. A field can be marked so that its function returns a cleanup with its result, and the plan calls the cleanup when the page is gone.

3. A field whose type is another entity supplies values of that entity. What its function returns says how the selection set under the field is applied: to one value at once, to each item of a list, or to a value that arrives later. A function that has its value only later returns a promise wrapper.

4. An enum is a closed union. A reader selects on a variant, and the selection set under a variant is applied only to a value of that variant.

5. Isograph never replaces the value that a field gave. A value that arrives later is a promise wrapper, and a value that can change is a cell. A reader of such a field gets a promise wrapper or a cell too: the one that the function returned, or, where a selection set is under the field, one with the object of that selection set. The type that the reader gets says so. A component reads a cell and renders again inside React.

6. The environment is one value that the app provides when it opens a page. Isograph passes it to every function and does not look into it. Isograph gives a call nothing from another call. What two calls share is in the environment: a cache of responses, a store.

7. A plugin declares entities and fields and provides their functions. When the project is compiled, it reads the selection sets of each page. It can add a step to the plan of a page. The step runs before the functions of the page, and the plugin's functions on that page receive its result. A plugin can require something of the environment, such as a store.

## REST

A struct declares the members that each of its values has. A plugin generates a field for each member, with the function `({ self }) => self.name`. Without the plugin, the author writes these fields.

An endpoint gives another record or only the value that names it, as it chooses. The author has three choices.

### The union

```iso
struct PresidentId(String)
struct TermId(Number)

enum PresidentRef { Id(PresidentId), Record(President) }
enum TermRef { Id(TermId), Record(Term) }

struct Term { start: Year, president: PresidentRef }
struct President { name: String, terms: Array<TermRef> }

field Root.term(id: TermId) to Term
field PresidentId.fetch to President
field TermId.fetch to Term
```

The functions return values in the shape of the declared types, so a reference is `{ kind: 'PresidentRef.Id', value: 'taft' }` or `{ kind: 'PresidentRef.Record', value: { ... } }`.

```ts
// the function of `field PresidentId.fetch to President`
({ self }) => promisedRecord(fetchPresident(self));
```

A reader selects on the variant:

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

The member has the type `President`, and the function always supplies the president. Two records that refer to each other point to the same objects. The function does not receive the selection sets of the page, so it supplies every record that a selection set could reach.

### Example

`GET /term/:id` gives the president as `Record`, with its terms as `Id`. `GET /president/:id` gives the terms as `Record`, with their president as `Id`. The selection set goes `term(27)`, `president`, `terms`, `president`, `terms`, `president`, and the president has one term.

1. `term(27)` sends `GET /term/27`.
2. `president` is `Record`. The selection set under `when Id` is not applied, so no request is sent.
3. `terms` has `Id(27)`. Its `fetch` sends `GET /term/27`.
4. `president` is `Record`.
5. `terms` has `Id(27)`. Its `fetch` sends `GET /term/27`.
6. `president` is `Record`.

Three requests are sent. If the functions keep each request in the environment under its URL, one request is sent, and steps 3 and 5 get the promise wrapper of step 1.

## GraphQL without a store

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

- A struct has the members that each of its values has. A response has only what its query asked for, so the struct of a GraphQL type has only `id`, and every other field of the type is a field whose function the plugin provides.
- The value of a `User` is the object in the response. It has more than the member of its struct. The function of `name` returns its property `name`, which is there because the query asked for it.
- A reference such as `bestFriend` is always the record, as deep as the selection sets go.
- An interface or a union is a generated enum.

The author writes:

```iso
field User.Avatar { name }
field Root.PageA(id: String) { user(id) { when Some { name, Avatar } } }
field Root.PageB(id: String) { user(id) { when Some { name, email, Avatar } } }
```

The author writes no request. The plugin adds one step to the plan of each page. The step sends one query for the plugin's fields that the plan selects, and for `id`. `user` takes its value from the result of that step, so `user` gives a promise wrapper, and nothing below it is in a promise wrapper.

```graphql
# PageA
query ($id: ID!) { user(id: $id) { id name } }         # { "user": { "id": "5", "name": "A" } }
# PageB
query ($id: ID!) { user(id: $id) { id name email } }   # { "user": { "id": "5", "name": "A2", "email": "a@x" } }
```

PageA shows `"A"`, and its `Avatar` shows `"A"`. PageB shows `"A2"` and `"a@x"`, and its own `Avatar` shows `"A2"`. No function of the plugin reads a property that is missing, because the query of its page asked for it. The type of `self` has only `id`, so a function of the author gets `name` by selecting it.

## GraphQL with a normalized store

Another plugin declares the same entities and fields for the same schema. It requires a store in the environment, and its functions read the store and return other types. This section has only fields without a selection set under them. A field such as `bestFriend` is the first open item.

- The step of a page sends the query and writes the response into the store when it arrives.
- The value of a `User` is only what says which user it is: `{ id: '5' }`. The value of an `Address` says which field supplied it: `address` on the user 5.
- `name` gives a cell that is in the store, one for each user. The value of the cell is the name, or it says that the store has no name for this user.
- Both pages get the same cell. After the response of PageB, both pages and both `Avatar` components show `"A2"`.
- A function of the author can write into the store. After a write to the server, it sets the new name. A field that gets a `User` from another source writes the user into the store and returns `{ id: '5' }`.

The types of the fields differ from those of the plugin without a store: a cell that can say "missing", where the other has a plain value. A function of the author that computes from `name` returns a cell that is derived from it.

A store for REST is the same case. The values say only which record they are, the functions of the fields read cells in a store in the environment, and the functions that fetch write into it.

## Open

- A value that is replaced as a whole. Without a store, nothing calls a function again, so a page shows new data only when it is opened again. With the normalized store, `bestFriend` can become another user. Both need the selection set under a field applied to each value of a cell, and what was constructed for the old value cleaned up.
- Without a store, a field of the author that supplies a `User` from another source than the query of the page. A page selects `name` under it, and no query asked for that `name`.
- With the normalized store, a response sets several cells, and a reader must not get some of them set and some not.
- With the normalized store, an older response that arrives late sets older values.
- A field of the plugin whose argument is a value that a function supplied. The step runs before the functions.
- Passing what the server fetched to the browser. Isograph does not look into the environment, so each thing in it has to do this itself.
- A thing in the environment that two calls share has to be cleaned up when the last of them is gone.
- A function gives a cell for a zoom level, and a component has to set it.
