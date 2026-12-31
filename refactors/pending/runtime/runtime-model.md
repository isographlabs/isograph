# The runtime model

## The model

1. An entity is a type of value. A field is a function on an entity. Its definition can have a selection set, which is applied to the value. The function receives `self`, which is the value, its arguments, the object of that selection set and the values that its definition requires from the app.

2. Isograph compiles the selection sets of a page into a plan, with the selection sets in the definitions of the fields that are selected at any depth. The selection sets that apply at one place in a page are merged: the page's own, and those in the definitions of the fields that are selected there. Two selections of one field at one place are one selection exactly when their arguments are the same expressions, after the arguments of each definition are replaced by what its selection passed. An expression is a literal, an argument of the page, or a list or an object of expressions, and the order of the keys of an object does not count. Two `when` of one variant at one place are one selection. The selection sets under them are merged in the same way. The plan calls the function of a field once for each merged selection and each value that reaches it. Merging decides only how often a function is called: each selection set gets an object with what it selects and nothing more. The plan does not compare values: ten items of a list that hold the same id are ten values, and two arguments of the page with equal values are two arguments. Nothing is merged between two pages. A definition cannot select its own field at the same place, directly or through other definitions. It can select its own field at another place, under another field or under a `when`. The plan holds each merged selection set once. A field can be marked so that its function returns a cleanup with its result, and the plan calls the cleanup when the page is gone.

3. A field whose type is another entity supplies values of that entity. A reader that selects the field can write a selection set under it. That selection set is applied to each value that the field supplies: to one value at once, to each item of a list, or to a value that arrives later. The three combine, as in a list that arrives later. An error can arrive in place of a value that arrives later. The selection set under the field is then not applied, and the reader gets the error.

4. An enum is an entity whose value is one of a closed set of variants. A selection set on an enum selects on variants with `when`. The selection set under a `when` is applied to the payload of a value of that variant. For a value of another variant, the reader gets nothing for that `when`. `Option` is an enum with the variants `Some` and `None`.

5. For a field without a selection set under it, the reader gets the value that the function returned, and Isograph never replaces it. For a field with a selection set under it, the reader gets the object of that selection set for each value that the field supplies, later if the value arrives later. The type that the reader gets says whether a value arrives later or can change. A value that can change is a cell. A function can return a component, and a component that reads a cell renders again when the cell changes.

6. The definition of a field can require a value from the app, such as a cache of responses. The definition declares a parameter with `@global` for the value. Such a parameter is a global, and a selection of the field passes no argument for it. When the project is compiled, Isograph collects the globals that the fields of a page declare, at any depth. All fields of one page that declare a global of the same name declare the same type, or the project does not compile. The app provides an object with a value for each of those globals, under the name of the global, where it starts the page, and a missing value is an error when the app is compiled. A global has one value in a page. A function receives the values of the globals that its own definition declares, and Isograph reads none of them. A global does not affect `self`. Two pages share a value only if the app gives both the same one. The plan passes the value of one call to another as `self` and in the object of a selection set. Isograph passes nothing else between two calls. What two calls share otherwise is the value of a global.

7. A plugin declares entities and fields and provides their functions. When the project is compiled, it reads what the plan of each page selects. It can add a step to the plan of a page. A step calls a function in a file that the plugin generates for that page from what the plan selects. A step is not a selection. The plan calls this function once each time that the app starts the page, with the arguments that the plugin passes to the step and with the values of the globals of the step. The function receives the record of the plan as `self`, and no object of a selection set. The globals of the step are globals of the page. No function receives the value of the step, and the app does not receive it. What the step and the functions of the fields share, such as a store, is the value of a global.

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

## GraphQL with a normalized store

```graphql
type Query { user(id: ID!): User }
type User { id: ID!  name: String!  email: String!  bestFriend: User }
```

The plugin declares:

```iso
struct User { id: String }

field Root.user(id: String, graphqlStore: GraphQLStore @global) to Option<User> @provided
field User.name(graphqlStore: GraphQLStore @global) @provided                        // the name, which can arrive later
field User.email(graphqlStore: GraphQLStore @global) @provided                       // the email, which can arrive later
field User.bestFriend(graphqlStore: GraphQLStore @global) to Option<User> @provided
```

The plugin also declares the entities `GraphQLStore` and `GraphQLFetch`. Each field requires the store from the app, and its function reads the store. For each page, the plugin generates one function that sends the request of the page, and adds a step with this function to the plan of the page. The step requires the store and the fetch, which is a function of the app that sends a query to the server and gives the response later. The function of the step returns a cleanup.

- A struct has the members that each of its values has. A response has only what its query asked for, so the struct of a GraphQL type has only `id`, and every other field of the type is a field whose function the plugin provides.
- The value of a `User` is all of its struct and nothing more: `{ id: '5' }`. It only says which user it is.
- An interface or a union is a generated enum.
- The store has a value for each field of a record that a response had, under the record, the field and the arguments of the field. `Root` is a record of the store. The store never removes a value. A later response replaces the value in the store, and who has read the previous one keeps it.
- The store keeps what the server sent. A request that fails writes nothing.
- `name` has no declared type, so its type is that of its function. The function looks up the name of its user in the store. If the store does not have it, the function looks again after each response that has this user, until the store has the name. If the request of its page fails, the function keeps waiting. The reader gets a value that can arrive later and does not change after that.
- `user` looks up `user(5)` on `Root` in the same way. The value says which user it is. The reader gets a value that can arrive later: `Some` with the object of the selection set for `{ id: '5' }`, or `None`. `user` does not wait for `name`.
- The selection set under a field of the plugin, also under `bestFriend`, is applied once, to the user that the field gets. If a later response changes the ID, the page keeps the previous user.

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

The author writes no request. The plugin adds a step to the plan of each page. The function of the step is in a file that the plugin generates for the request. The file has one query and the fields that the query asks for, with their arguments. The plugin passes the arguments of the page to the step as one list, `variables`, which here holds `id`. The first value of the list is `$v0` in the query. The query asks for all fields of `Root` that the page selects, and for the fields that it selects below them. It also asks for `id` on each type that has one. A function of the author can also return a `User`, as for `field Root.favorite to User`. The query of the page cannot contain this user, because its ID is known only after the function has run. The plugin therefore adds another step, which runs when the function has returned the user. It sends a query with `node(id)` for the fields that the page selects on this user.

```graphql
# PageA
query ($v0: ID!) { user____id___v_v0: user(id: $v0) { id name } }         # { "user____id___v_v0": { "id": "5", "name": "A" } }
# PageB
query ($v0: ID!) { user____id___v_v0: user(id: $v0) { email id name } }   # { "user____id___v_v0": { "id": "5", "email": "a@x", "name": "A2" } }
```

- The step always sends the query with the fetch, and writes the response into the store when it arrives. The step does not read the store first.
- No field reads the value of the step. The fields read the store. The cleanup of the step drops a response that has not arrived.
- A response with `errors` is a failed request, and the step writes none of its data. Nothing in the plugin handles the error, so the browser reports it as an unhandled rejection. Each field of the page without a value keeps waiting. If `user` waits, the selection set under `user` is not applied.

The app starts each page with a `fn`. The first argument of the call is the object with the values of the globals of the page, and the argument of the page follows. `createGraphQLStore` is a function of the plugin that returns an empty store.

```ts
const graphqlFetch = ({ text, variables }) => …;
const graphqlStore = createGraphQLStore();
iso(`fn(id: String) => PageA(id)`)({ graphqlStore, graphqlFetch }, '5');
iso(`fn(id: String) => PageB(id)`)({ graphqlStore, graphqlFetch }, '5');
```

The app gives both pages the same store, so both pages read the same name of the user 5.

- PageA starts with an empty store. Its step sends the query of PageA. When the response arrives, PageA and its `Avatar` show `"A"`.
- PageB then starts with the same store. Its step sends the query of PageB. PageB shows `"A"` at once. When the response arrives, PageB shows `"a@x"`, and the store has the name `"A2"`. Both pages keep `"A"`.
- PageB then starts once more with the same store. It shows `"A2"` and `"a@x"` at once. Its step sends the query again.
- PageA and PageB both start with one empty store before a response arrives. The step of each page sends its query. When the response of PageA arrives first and that of PageB second, both pages and each `Avatar` show `"A"` after the first, because PageB also waits for `user(5)`. PageB shows `"a@x"` after the second, and the store has the name `"A2"`. Both pages keep `"A"`.
- PageA starts with an empty store, and its request fails. `user(5)` waits, so PageA stays suspended. PageA then starts once more with the same store. Its step sends the query again. When the response arrives, both show `"A"`.

If the app gives each page a store of its own, PageA shows `"A"`, and its `Avatar` shows `"A"`. PageB shows `"A2"` and `"a@x"`, and its own `Avatar` shows `"A2"`. The plugin, the types of the fields and the functions are the same as with one store.

An app that needs an empty store, as after a login, creates a new store and starts its pages with it, because the store never removes a value.

The type of `self` has only `id`, so a function of the author gets `name` by selecting it. A function of the author that computes from `name` returns a value that can arrive later.

A store for REST is the same case. The values say only which record they are, the functions of the fields read values in a store that they require from the app, and the functions that fetch write into it.

## Open

- A value that is replaced as a whole. Without a store, nothing calls a function again. A page that is opened again calls its functions again, and a cache of responses gives them the old response. This needs the selection set under a field applied to each value of a cell, and what was constructed for the old value cleaned up.
- A definition that selects its own field at another place. The GraphQL plugin reports an error if a query would have no end because of it. Over records that refer to each other, the calls do not end. With an argument that grows at each level, such as a list that contains the definition's own argument, the plan has no end.
- Two fields of two authors that declare a global of one name. With two types, they cannot be on one page. With one type, they get one value, which the authors may not mean to share. Neither author can change the name that the other declared.
- With the normalized store, a component on the screen keeps its values when a later response changes the store. PageB can therefore show an older name beside a newer email.
- With the normalized store, an older response that arrives late sets older values.
- A field of the plugin whose argument is a value that a function supplied. The step receives only the arguments of the page.
- A GraphQL mutation. Nothing sends one or writes its response into the store.
- Passing what the server fetched to the browser. Isograph reads no value that the app provides, so each such value has to do this itself.
- A value from the app that two calls share has to be cleaned up when the last of them is gone.
- A function that runs on an event of the user, after the page exists.
- A function gives a cell for a zoom level, and a component has to set it.
