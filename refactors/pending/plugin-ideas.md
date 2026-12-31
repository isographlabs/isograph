# Ideas for plugins

This doc is a list of plugins that might be useful. Nothing in it is approved, and nothing is built from it. The order is an estimate that is based on two things: how many apps have the problem, and how much of the solution needs facts that only the compiler has.

Two plugins are described elsewhere. [graphql-plugin.md](graphql-plugin.md) and [graphql-store.md](graphql-store.md) have the plugin `graphql`. [#2363](https://github.com/isographlabs/isograph/pull/2363) has the plugin `json`, which defines `field<T> T.json` with the result of `JSON.stringify`. That PR is closed and was written for an older plugin API. Today's API has everything that this plugin needs.

The statements about the API are checked against [`plugin.rs`](../../crates/isograph_compiler/src/plugin.rs).

## What the ideas have in common

- The compiler knows the plan of each `fn`. The plan contains every field that the `fn` uses, also those that a component deep in the page selects. A plugin reads it in `additions` with `reached_plans`.
- Several ideas work like the plugin `graphql`. The plugin adds a first step to the plan of a `fn`. This step loads what the `fn` uses and writes it into a store, and the fields read from the store. A nested `fn` has a plan of its own, so it gets a first step of its own.
- A `json` block with a key such as `openapi` is the section `plugins` of the config.
- A `text` block shows the types and fields that a plugin would define. They are written as iso only for the reader.
- "Small" is about the size of the test plugin, which has about 350 lines. "Large" is at least the size of the plugin `graphql`, which has about 1,500 lines of Rust with its tests and 400 lines of TypeScript. "Medium" is between the two.

## 1. REST endpoints from an OpenAPI file

The author writes each type of a REST API twice, once on the server and once in iso, and writes a field with a request for each endpoint. In the presidents demo, this code is in `entities.iso` and `fields.ts`.

```yaml
# openapi.yaml, shortened
paths:
  /pets/{petId}:
    get: { operationId: getPet } # returns a Pet, or the status 404
    patch: { operationId: updatePet } # receives a PetUpdate
components:
  schemas:
    Pet:
      required: [id, name]
      properties: { id: { type: string }, name: { type: string }, tagline: { type: string } }
    PetUpdate:
      properties: { tagline: { type: string } }
```

```json
{ "openapi": { "file": "openapi.yaml", "ids": { "Pet": "id" } } }
```

The plugin defines these types and fields:

```text
struct Pet { id: String @id, name: String, tagline: Option<String> }
struct PetUpdate { tagline: Option<String> }
field Root.getPet(petId: String, restFetch: RestFetch @global) to Option<Pet> @disposable
field Root.updatePet(petId: String, body: PetUpdate, restFetch: RestFetch @global)
```

The author writes only the page:

```tsx
export const PetPage = iso(`
  field Root.PetPage(petId: String) {
    getPet(petId) {
      when Some {
        name
        tagline
      }
    }
    save: fn(text: Option<String>) => updatePet(petId, PetUpdate { tagline: text })
  }
`)(({ data }) => …);
```

`getPet` sends `GET /pets/p1` when the page is constructed. Its function converts the JSON, so a missing `tagline` is `Option.None`, and the status 404 is `Option.None` for the pet. A call of `save` sends the `PATCH` request.

- It uses `files`, `entity`, `field` and `errors`. The app passes `restFetch` as a global, for example to add a header. The plugin adds no step.
- The API cannot define a wrapper such as `struct PetId(String)`, so every ID is a `String`. It has no description for a type, a member or a parameter, so the editor shows only the descriptions of the endpoints. The plugin has to convert each name that is not valid in iso, such as the operation `get-pet`, with code of its own.
- The size is medium. The endpoints and the simple schemas are little work. `oneOf` without a discriminator, schemas without a name and files that refer to other files are most of the work.

## 2. Translations that contain only the messages of a page

An app with many languages sends all its messages to the browser, or the author keeps a list of the messages of each page by hand.

```json
{ "translations": { "languages": { "en": "messages/en.json", "de": "messages/de.json" } } }
```

```json
{ "petCount": "{count, plural, one {# pet} other {# pets}}", "save": "Save", "help": "…" }
```

The plugin defines one field for each message:

```text
struct Messages {}
field<T> T.messages to Messages
field Messages.petCount(messageStore: MessageStore @global)
field Messages.save(messageStore: MessageStore @global)
field Messages.help(messageStore: MessageStore @global)
```

```tsx
export const PetCount = iso(`
  field Root.PetCount {
    messages {
      petCount
    }
  }
`)(({ data }) => …);

const loadPetCount = iso(`fn() => PetCount`);
```

The plugin generates one file for each page and language, with the messages that the page uses. For `loadPetCount`, the file contains `petCount` and neither `save` nor `help`. The first step of the `fn` imports the file of the current language. The value of `petCount` is a `PromiseWrapper` of a function with the type `(values: { readonly count: number }) => string`.

- It uses `files`, `entity`, `field` on every type, `additions` with a global, and `hashed` files. `errors` reports a message that is missing in one language, or that has other placeholders there.
- `T.messages` is on every type, so no type of the project can have a member or a field `messages` of its own. The same holds for `T.flags` in idea 4.
- `files` cannot have a pattern such as `messages/*.json`, so the config lists each language. `errors` can find the messages that no literal selects with `selected_plugin_fields`, but it can only report them as errors, and an error stops the generation of files.
- The size is medium. The parser for the message format and the types of the placeholders are most of the work.

## 3. SQL with one query for each page

A page that reads tables needs one query with exactly its columns and joins. The author writes this query by hand for each page, and changes it when a component needs another column. [The mental model](../../docs-website/docs/design-docs/mental-model.md#layers) has tables as the lowest layer, and mentions a SQL plugin.

```sql
-- schema.sql
CREATE TABLE people (id TEXT PRIMARY KEY, name TEXT NOT NULL, phone TEXT);
CREATE TABLE pets (id TEXT PRIMARY KEY, name TEXT NOT NULL, owner_id TEXT REFERENCES people (id));
```

```json
{ "sql": { "schema": "schema.sql", "types": { "pets": "Pet", "people": "Person" } } }
```

The plugin defines these types and fields. Each field also has the global `sqlStore`, which is left out here:

```text
struct Pet { id: String @id }
struct Person { id: String @id }
field Root.pet(id: String) to Option<Pet>
field Pet.name
field Pet.owner to Option<Person>
field Person.name
field Person.phone
```

```tsx
export const PetCard = iso(`
  field Pet.PetCard {
    name
    owner {
      when Some {
        name
      }
    }
  }
`)(({ data }) => …);

export const PetPage = iso(`
  field Root.PetPage(id: String) {
    pet(id) {
      when Some {
        PetCard
      }
    }
  }
`)(({ data }) => …);

const loadPetPage = iso(`fn(id: String) => PetPage(id)`);
```

The query does not contain `phone`, because no component of the page selects it:

```sql
SELECT pets.id, pets.name, people.id, people.name
FROM pets LEFT JOIN people ON people.id = pets.owner_id
WHERE pets.id = $1
```

The first step of the `fn` passes the query and its values to the global `sqlQuery`. This works directly for a database in the browser, and for an app that runs on a server. For a browser with a database on a server, the plugin can also generate a file with all queries of the project. The browser then sends the hash of a query and its values, and the server runs only a query that is in the file.

- It uses `files`, `entity`, `field`, `errors`, and `additions` with globals, as the plugin `graphql` does.
- The API has no file for the whole project. The plugin can compute all queries in each call of `additions` with `loadable_literals` and return the same `named` file each time. The file is always a `.ts` file, so a server in another language cannot read it directly. The plugin also cannot report an error at a selection for which it cannot make a query.
- The size is large. A list below a list needs aggregation or a second query, each database has its own SQL, and the plugin needs a store like the one of `graphql`.

## 4. Feature flags in one request for each page

Each component that uses a flag asks the flag service for it, or the app loads all flags at the start.

```json
{ "newCheckout": { "type": "Boolean", "description": "The checkout on one page." }, "searchLimit": { "type": "Number" } }
```

```json
{ "flags": { "file": "flags.json" } }
```

```text
struct Flags {}
field<T> T.flags to Flags
field Flags.newCheckout(flagStore: FlagStore @global)
field Flags.searchLimit(flagStore: FlagStore @global)
```

```tsx
export const CheckoutButton = iso(`
  field Cart.CheckoutButton {
    total
    flags {
      newCheckout
    }
  }
`)(({ data }) => …);
```

The first step of the `fn` calls `flagClient.evaluate(['newCheckout'])` once, with the flags of all components of the page. `flagClient` is a global that the app connects to its flag service. The value of `newCheckout` is a `PromiseWrapper<boolean>`. A flag that is not in the file is an error at the selection.

- It uses `files`, `entity`, `field` on every type, `additions` with two globals, and the description of a field.
- `errors` can find the flags that no literal selects, as in idea 2, but the API has no warnings.
- The size is small. The plugin has one list of flags, and the store has one value for each flag.

## 5. Protobuf services with a field mask

A gRPC service returns the whole message, also if the page shows two fields of it. A service can accept a field mask that says which fields it should return, but the author has to keep the mask equal to what the components read.

```proto
// pets.proto, shortened
service PetService { rpc GetPet(GetPetRequest) returns (Pet); }
message GetPetRequest { string id = 1; google.protobuf.FieldMask read_mask = 2; }
message Pet { string id = 1; string name = 2; string tagline = 3; bytes photo = 4; }
```

```json
{ "protobuf": { "files": ["pets.proto"], "ids": { "Pet": "id" } } }
```

The plugin defines these fields. `read_mask` is not a parameter, because the plugin computes it:

```text
struct Pet { id: String @id }
field Root.getPet(id: String) to Pet
field Pet.name
field Pet.tagline
field Pet.photo
```

```tsx
export const PetPage = iso(`
  field Root.PetPage(id: String) {
    getPet(id) {
      name
      tagline
    }
  }
`)(({ data }) => …);
```

The request is `{ "id": "p1", "readMask": "id,name,tagline" }`, and the server does not send the photo.

- It uses `files`, `entity`, `field`, `errors`, and `additions` with globals for the transport and the store.
- The function of `getPet` cannot receive the mask, because a field of a plugin receives nothing about the selections under it. The request therefore has to be in an added step, and the values have to go through a store. If the field could receive the mask, it could send the request itself. Without `@id` on `Pet`, the fields of the pet would then receive the response as `self`, and the plugin would need no store. The plugin also has no wrappers and no descriptions, as in idea 1.
- The size is large with a store, and medium if the field can receive the mask. The parser for `.proto` files can be an existing crate. The JSON form of Protobuf over HTTP avoids the binary format.

## 6. Decoders for the types of the project

[The page about fetching data](../../docs-website/docs/external-data-sources.md#a-request) casts each response with `as T`, and says that nothing checks it. The server also has to answer in the TypeScript form of the type, for example with `{ "kind": "Option.None", "value": null }`, or the author converts the response by hand.

```iso
struct PetId(String)

struct Pet {
  id: PetId @id
  name: String
  owner: Option<Owner>
}

struct Owner {
  name: String
}
```

The config is `{ "decoders": {} }`. The plugin generates `decoders.ts` with one function for each struct and enum:

```ts
export const decodePet: (json: unknown) => Pet;
export const decodeOwner: (json: unknown) => Owner;
```

The author passes the decoder to a `request` that calls it instead of the cast:

```ts
export const pet = iso(`
  field Root.pet(id: PetId) to Pet @disposable
`)(({ parameters: { id } }) => {
  const [wrapper, cancel] = request(`/api/pets/${id}`, decodePet);
  return [promisedRecord(wrapper), cancel];
});
```

The response `{ "id": "p1", "name": "Henry", "owner": null }` becomes a `Pet` whose owner is `Option.None`. A response without `name` rejects the promise with an error that contains the path `Pet.name`.

- It uses `entity_names` and `entity_host_shape`, which return the types of the project with the type of each member, wrapper and variant. It defines no type and no field.
- The API has no file for the whole project. The plugin can return `decoders.ts` with an empty list of steps from each call of `additions`, so the file does not exist in a project without a top-level `fn`. An opaque type such as `Date` has no shape, so the author has to supply its decoder.
- The size is small. It is one function that writes a decoder for each kind of type.

## 7. Test data and stories

A test or a story of one component needs a complete record with brands. The author writes every member by hand, also those that the test does not care about.

The input is the types of the project, as in idea 6, and the config is `{ "testData": {} }`. The plugin generates `testData.ts` with one function for each struct. It fills the members that the author leaves out:

```ts
export const testPet: (members?: Partial<Unbranded<Pet>>) => Pet;
```

It also defines a field that turns a record into the start of a selection:

```text
field Root.given<T>(record: T) to T
```

```tsx
const loadPetCard = iso(`fn(pet: Pet) => given<Pet>(pet) { PetCard }`);

export function LongName() {
  const [[{ PetCard }]] = useState(() =>
    loadPetCard({}, testPet({ name: 'A very long name' })),
  );
  return <PetCard />;
}
```

The story renders the real `PetCard` with all fields that it selects, and sends no request if these fields send none.

- It uses `entity_names`, `entity_host_shape`, a field with a type parameter of its own, and `additions` for the file.
- The API has no file for the whole project, as in idea 6. The struct of a GraphQL type has only the ID, so this plugin does not make data for the fields of the plugin `graphql`.
- The size is small. Most of the code is the same as in idea 6, with a value in place of a check. A type that contains itself needs an end, such as `Option.None` or an empty list.

## 8. Live updates for the records of a page

An app that shows changes of other users has to subscribe to each record that is on the page, and unsubscribe when the record leaves it. [The page about fetching data](../../docs-website/docs/external-data-sources.md#updates-from-the-server) does this by hand for one field.

```json
{ "liveUpdates": { "types": ["Pet"] } }
```

The components do not change. The app passes one more global:

```ts
const liveUpdates: LiveUpdates = {
  subscribe: (type, id, fields) => {
    const source = new EventSource(`/live/${type}/${id}?fields=${fields.join()}`);
    source.onmessage = ({ data }) => writeToStore(type, id, JSON.parse(data));
    return () => source.close();
  },
};

const [PetPage, cleanup] = iso(`fn(id: String) => PetPage(id)`)(
  { graphqlStore, graphqlFetch, liveUpdates },
  'pet-1',
);
```

The plugin adds a step to each plan whose records are pets. For each pet, the step calls `subscribe('Pet', 'pet-1', ['name', 'tagline'])` with the fields that the page selects on it. The cleanup of the step ends the subscription. [on-normalize.md](runtime/on-normalize.md) describes a function that the runtime would call for each record. This plugin gets the calls from added steps, and it also knows the selected fields.

- It uses `additions`, with a disposable step in the plan of each record and one global, and `entity` for the type of this global. The test plugin already adds steps to the plan of the records of one field.
- `ReachedPlan` does not contain the type of its records. The plugin gets it from the step that leads to the plan, for a field with `field_target`. For the plan of a nested `fn` it has to look at the fields, as `record_entity` of the plugin `graphql` does.
- A new value reaches a component only through a cell. The fields of the plugin `graphql` are cells, and `writeToStore` can write to `graphqlStore`. A member of a struct is not a cell, so it does not change.
- The size is small. The plugin reads no files and defines no fields, and its only type is the one of the global.

## 9. The permissions that a page needs

A link to a page should be hidden if the user is not allowed to see what is on that page. The author keeps a list for each page by hand, and it becomes wrong when a component deep in the page selects another field.

```json
{ "permissions": { "file": "permissions.json" } }
```

```json
{ "Pet.history": "vet", "Root.invoices": "billing" }
```

```tsx
export const HistoryPanel = iso(`
  field Pet.HistoryPanel {
    name
    loadHistory: fn() => history
  }
`)(({ data }) => …);
```

The plugin generates `permissions.ts` with the permissions of each top-level `fn`, with those of its nested `fn`s apart:

```ts
export const permissions = {
  'fn(id: PetId) => PetPage(id)': { page: [], nested: ['vet'] },
} as const;
```

The app reads the file before it shows a link. The plugin can also add a first step that calls the global `requirePermissions(['vet'])`, for example to load a login dialog before a request fails. The server still has to check each request.

- It uses `loadable_literals`, `loadable_record_plan_key` and `reached_plans` to find the fields of each top-level `fn`, and `additions` for the file and the step. `errors` reports an entry for a field that does not exist.
- The app has only the text of the `fn` as the key, because the function that ``iso(`fn …`)`` returns has no other properties. The API has no file for the whole project.
- The size is small. The plugin reads each plan once and collects the permissions of its fields.

## 10. Typed fields in local storage

`createLocalStorage` keeps only strings. The author builds the key, converts the value to a string and back, and calls the function once in a file of its own. The presidents demo does this in `storage.ts`.

```json
{ "storage": { "prefix": "pets:", "fields": { "Pet.isFavorite": { "type": "Boolean", "default": false } } } }
```

```text
field Pet.isFavorite
```

```tsx
export const FavoriteButton = iso(`
  field Pet.FavoriteButton {
    isFavorite
  }
`)(({ data }) => {
  return function FavoriteButtonComponent() {
    const { isFavorite } = useCell(data);
    const favorite = useCell(isFavorite);
    return (
      <button type="button" onClick={() => isFavorite.set(!favorite)}>
        {favorite ? 'Remove from favorites' : 'Add to favorites'}
      </button>
    );
  };
});
```

The value of `isFavorite` is a `Cell<boolean>`. Its key in the storage is `pets:Pet.isFavorite:p1`, because the function of the field receives the ID of the pet as `self`.

- It uses `field` on a type that the project or another plugin defines, and one `named` file that calls `createLocalStorage`.
- The API has everything that this plugin needs.
- The size is small. Each field is one line of generated code.

## 11. Markdown and JSON files as typed data

A help page or a list of products is in files of the repository. The author imports the files, writes their types and sends whole files to the browser, also if the page shows only titles.

```md
---
title: Adopting a pet
---

Bring a blanket.
```

```json
{ "content": { "types": { "Article": ["content/adoption.md", "content/feeding.md"] } } }
```

```text
struct Article { slug: String @id }
field Root.articles to Article
field Root.article(slug: String) to Option<Article>
field Article.title
field Article.html
```

```tsx
export const ArticleList = iso(`
  field Root.ArticleList {
    articles {
      slug
      title
    }
  }
`)(({ data }) => …);
```

The plugin generates one file of data for each page. The file of this page contains the title of each article and no HTML. A step puts the data into a variable of another generated file before the fields read it. The data is there at once, so the value of `title` is a `string`, and the app passes no global. The file of a page that selects `article(slug)` with a variable contains the selected fields of all articles. For a list in a JSON file, the plugin finds the fields and their types in the values.

- It uses `files`, `entity`, `field`, `errors` for a file with a mistake, and `additions` with a file for each page.
- `files` cannot have a pattern such as `content/*.md`, so the author adds each new file to the config. A config in TypeScript can compute the list, but the compiler does not run it again when a file is added.
- The size is medium. Markdown needs an existing crate, and the types of a JSON file need rules for members that are missing or have several types.

## 12. Typed URLs

The author writes one function that parses a URL, one that builds it, and a union of all pages, and keeps the three equal by hand. In `App.tsx` of the presidents demo these are `routeOf`, `pathOf` and `Route`.

```json
{ "router": { "file": "routes.json" } }
```

```json
{ "HomePage": "/", "PetPage": "/pets/:id" }
```

The plugin reads the types of the parameters from the field `Root.PetPage(id: PetId)` of the project and generates `routes.ts`:

```ts
export type Route =
  | { readonly page: 'HomePage' }
  | { readonly page: 'PetPage'; readonly id: PetId };
export const routeOf: (path: string) => Route | null;
export const pathOf: (route: Route) => string;
```

The author connects each route with a top-level `fn`:

```ts
function load(route: Route) {
  switch (route.page) {
    case 'HomePage':
      return iso(`fn() => HomePage`)({});
    case 'PetPage':
      return iso(`fn(id: PetId) => PetPage(id)`)({}, route.id);
  }
}
```

A path with a parameter that `Root.PetPage` does not have, or a page that does not exist, is an error in `routes.json`.

- It uses `files`, `field_argument_definitions` for the parameters, `errors`, and `additions` for the file.
- The API cannot define a top-level `fn`, so the author writes `load`. It has no file for the whole project.
- The size is small without `load`. It is medium with query parameters and nested routes.

## What is missing in the plugin API

- A field cannot receive a value that the compiler computes from the selections under it. `Field` has only a `function`, which receives the arguments and the globals. Only an added step can receive such a value, so the result has to go through a store. The mental model has this in its list of what is [not designed yet](../../docs-website/docs/design-docs/mental-model.md#sources). Ideas 3 and 5 need it.
- A plugin cannot return a file for the whole project. Files come only from an entity, a selected field or a call of `additions`. `entity` must not look up entities or fields. So each call of `additions` has to return the same file, and the file does not exist without a top-level `fn`. Ideas 3, 6, 7, 9 and 12 need it.
- `additions` does not receive the top-level `fn`s that have the plan, and the app cannot ask a `fn` for facts about it. A plugin can compare the plan with those of all `loadable_literals`, and the app can use the text of the `fn` as a key. Idea 9 needs it.
- An error cannot be at a literal of the project. `errors` is called only for the files of the plugin. An error of `additions` appears only in `isograph compile`, not in `isograph errors` or at a literal in the editor, and its location is not used. Ideas 3 and 5 need it for a selection that no request can contain.
- `Diagnostic` has no severity, so there is no warning. Ideas 2 and 4 need it for a message or a flag that nothing uses. Idea 1 needs it for an endpoint that is deprecated.
- `files` returns only paths and receives only the config, so a plugin cannot read all files that match a pattern, or a file that another file refers to. Ideas 2 and 11 need patterns. Ideas 1 and 5 need the files that a file refers to.
- `Entity` has no wrapper such as `struct PetId(String)`. Ideas 1, 3 and 5 need it for IDs.
- Only `Field` has a description. `Entity`, the members of `Struct`, the variants and `FieldParameter` have none. Ideas 1, 3 and 5 need it.
- `ReachedPlan` does not contain the type of its records. The plugin `graphql` finds it from the fields of the plan, and finds nothing if all of them are on every type. Ideas 3, 5 and 8 need it.
- A plugin cannot supply the value of a global, so the app has to create each store and pass it to each `fn`. Ideas 2, 3, 4 and 5 would need less code in the app.
- A plugin cannot define a top-level `fn`. Idea 12 needs it to load the page of a route.
- A generated file is always a `.ts` file in the folder of the plugin. Idea 3 needs another format for a server that is not written in TypeScript.
- The API does not convert a name of a schema into a name that is valid in iso. The plugin `graphql` has a [design for this](graphql-plugin.md#names) in its own crate. Ideas 1, 2, 3, 4 and 5 need the same.
