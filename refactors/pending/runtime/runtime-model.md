# The runtime model

## The model

1. An entity is a type of value. A field is a function on an entity. Its definition can have a selection set, which is applied to the value. The function receives `self`, which is the value, its arguments, the object of that selection set and the values that its definition requires from the app. On a page that a plugin added a step to, the functions of the plugin have one more input, which statement 7 gives.

2. Isograph compiles the selection sets of a page into a plan, with the selection sets in the definitions of the fields that are selected at any depth. The selection sets that apply at one place in a page are merged: the page's own, and those in the definitions of the fields that are selected there. Two selections of one field at one place are one selection exactly when their arguments are the same expressions, after the arguments of each definition are replaced by what its selection passed. An expression is a literal, an argument of the page, or a list or an object of expressions, and the order of the keys of an object does not count. Two `when` of one variant at one place are one selection. The selection sets under them are merged in the same way. The plan calls the function of a field once for each merged selection and each value that reaches it. Merging decides only how often a function is called: each selection set gets an object with what it selects and nothing more. The plan does not compare values: ten items of a list that hold the same id are ten values, and two arguments of the page with equal values are two arguments. Nothing is merged between two pages. A definition cannot select its own field at the same place, directly or through other definitions. It can select its own field at another place, under another field or under a `when`. The plan holds each merged selection set once. A field can be marked so that its function returns a cleanup with its result, and the plan calls the cleanup when the page is gone.

3. A field whose type is another entity supplies values of that entity. A reader that selects the field can write a selection set under it. That selection set is applied to each value that the field supplies: to one value at once, to each item of a list, or to a value that arrives later. The three combine, as in a list that arrives later.

4. An enum is an entity whose value is one of a closed set of variants. A selection set on an enum selects on variants with `when`. The selection set under a `when` is applied to the payload of a value of that variant. For a value of another variant, the reader gets nothing for that `when`. `Option` is an enum with the variants `Some` and `None`.

5. For a field without a selection set under it, the reader gets the value that the function returned, and Isograph never replaces it. For a field with a selection set under it, the reader gets the object of that selection set for each value that the field supplies, later if the value arrives later. The type that the reader gets says whether a value arrives later or can change. A value that can change is a cell. A function can return a component, and a component that reads a cell renders again when the cell changes.

6. The definition of a field can require a value from the app under a key, such as a cache of responses. When the project is compiled, Isograph collects the keys that the fields of a page require, at any depth. All fields and steps of one page that require the same key require the same type, or the project does not compile. The app provides an object with those keys where it starts the page, and a missing key is an error when the app is compiled. A key has one value in a page. A function receives the values that its own definition requires, and Isograph reads none of them. Two pages share a value only if the app gives both the same one. The plan passes the value of one call to another as `self` and in the object of a selection set, and it passes the result of a plugin's step to the plugin's functions. Isograph passes nothing else between two calls. What two calls share otherwise is a value that the app provides, and not a global.

7. A plugin declares entities and fields and provides their functions. When the project is compiled, it reads what the plan of each page selects. It can add a step to the plan of a page. The step receives the arguments of the page and the values that the plugin requires from the app, and it runs before the functions of the page. Isograph collects the keys that the step requires with the keys of the page. The plugin's functions on that page also receive the result of the step, which can arrive later. What a plugin's functions share beyond the result of the step, such as a store, is a value that the plugin requires from the app.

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
```

```ts
export const term = iso(`
  field Root.term(id: TermId) to Term
`)(({ parameters: { id } }) => …);

export const fetchPresident = iso(`
  field PresidentId.fetch to President
`)(({ self }) => …);

export const fetchTerm = iso(`
  field TermId.fetch to Term
`)(({ self }) => …);
```

The function of `fetch` receives the `PresidentId` as `self`, sends the request, and supplies the president later.

A reader selects on the variant:

```text
president {
  when Record { name }
  when Id { fetch { name } }
}
```

The reader gets `name` at once where the record was there, and later where it was not.

### One field for both cases

The author writes a field on `Term`. Its function reads `self.president`. It supplies the record that is there, or the record from a request. Its type is the same in both cases, a value that arrives later, so the reader always gets `name` as such a value.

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

Three requests are sent. If `term` and `fetch` require a cache of responses from the app and keep each request in it under its URL, one request is sent, and steps 3 and 5 get the request of step 1.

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

field Root.user(id: String) to Option<User> @provided
field User.name to String @provided
field User.email to String @provided
field User.bestFriend to Option<User> @provided
field User.address to Option<Address> @provided
field Address.city to String @provided
```

- A struct has the members that each of its values has. A response has only what its query asked for, so the struct of a GraphQL type has only `id`, and every other field of the type is a field whose function the plugin provides.
- The value of a `User` is the object in the response. It has more than the member of its struct. The function of `name` returns its property `name`, which is there because the query asked for it.
- A reference such as `bestFriend` is always the record, as deep as the selection sets go.
- An interface or a union is a generated enum.

The author writes:

```ts
export const Avatar = iso(`
  field User.Avatar { name }
`)(({ data }) => …);

export const PageA = iso(`
  field Root.PageA(id: String) { user(id) { when Some { name, Avatar } } }
`)(({ data }) => …);

export const PageB = iso(`
  field Root.PageB(id: String) { user(id) { when Some { name, email, Avatar } } }
`)(({ data }) => …);
```

The author writes no request. The plugin adds one step to the plan of each page. The step sends one query. It asks for the plugin's fields that the plan selects where every field that supplied a value, from the root of the page down, is a field of the plugin. It also asks for `id` on each type that has one, and for what tells the variants of a generated enum apart. `user` takes its value from the result of that step, so `user` supplies its value later, and everything below it is there when `user` is.

```graphql
# PageA
query ($id: ID!) { user(id: $id) { id name } }         # { "user": { "id": "5", "name": "A" } }
# PageB
query ($id: ID!) { user(id: $id) { id name email } }   # { "user": { "id": "5", "name": "A2", "email": "a@x" } }
```

PageA shows `"A"`, and its `Avatar` shows `"A"`. PageB shows `"A2"` and `"a@x"`, and its own `Avatar` shows `"A2"`. Where every field that supplied a value, from the root of the page down to a selection, is a field of the plugin, no function of the plugin reads a property that is missing, because the query of the page asked for it there. The type of `self` has only `id`, so a function of the author gets `name` by selecting it.

## GraphQL with a normalized store

Another plugin reads the same schema and declares:

```iso
struct User { id: String }
struct Address { key: String }

field Root.user(id: String) to Option<User> @provided
field User.name @provided                         // a cell of the name, or of "missing"
field User.email @provided                        // a cell of the email, or of "missing"
field User.bestFriend to Option<User> @provided
field User.address to Option<Address> @provided
field Address.city @provided                      // a cell of the city, or of "missing"
```

Its fields require a store from the app, and its functions read it. The app gives both pages the same store. A field whose value can change and that has a selection set under it, such as `bestFriend`, is the first open item.

- The step of a page sends the query and writes the response into the store when it arrives. A later response sets the cells that it has a value for.
- `user` supplies `{ id: '5' }` when the response of its page has arrived.
- The value of a `User` is all of its struct and nothing more: `{ id: '5' }`. It only says which user it is.
- A GraphQL `Address` has no `id`. The store makes its key from the record and the field that supplied it: the `address` of the user 5.
- `name` has no declared type, so its type is that of its function. It gives a cell that is in the store, one for each user. The value of the cell is the name, or it says that the store has no name for this user.
- Both pages get the same cell. When the response of PageA arrives first and that of PageB second, both pages and both `Avatar` components show `"A2"` after the second.
- A function of the author can write into the store. After a write to the server, it sets the new name. A field that gets a `User` from another source writes the user into the store and returns `{ id: '5' }`.

The types of the fields differ from those of the plugin without a store: a cell that can say "missing", where the other has a plain value. A function of the author that computes from `name` returns a cell that is derived from it.

A store for REST is the same case. The values say only which record they are, the functions of the fields read cells in a store that they require from the app, and the functions that fetch write into it.

## Open

- A value that is replaced as a whole. Without a store, nothing calls a function again. A page that is opened again calls its functions again, and a cache of responses gives them the old response. With the normalized store, `bestFriend` can become another user, and a field with a selection set under it has no way to say that the store has no value for it. Both need the selection set under a field applied to each value of a cell, and what was constructed for the old value cleaned up.
- Without a store, a field of the author that supplies a `User`, from the response of the page or from another source. A page selects `name` under it, at any depth, and the query did not ask for that `name` there.
- A field of the plugin that a page selects with two sets of arguments at one place. The query needs an alias for each selection, and a function has no input that says which selection it is called for.
- A definition that selects its own field at another place. The query of the GraphQL plugin for it has no finite depth. Over records that refer to each other, the calls do not end. With an argument that grows at each level, such as a list that contains the definition's own argument, the plan has no end.
- Two fields or steps of two authors that use one key. With two types, they cannot be on one page. With one type, they get one value, which the authors may not mean to share. Neither author can change the key of the other.
- With the normalized store, a response sets several cells, and a reader must not get some of them set and some not.
- With the normalized store, an older response that arrives late sets older values.
- A field of the plugin whose argument is a value that a function supplied. The step runs before the functions.
- Passing what the server fetched to the browser. Isograph reads no value that the app provides, so each such value has to do this itself.
- A value from the app that two calls share has to be cleaned up when the last of them is gone.
- A function that runs on an event of the user, after the page exists.
- A function gives a cell for a zoom level, and a component has to set it.
