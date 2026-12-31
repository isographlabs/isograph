# The GraphQL plugin

A plugin provides entities and fields, and a project can use several plugins at once. This plugin reads a GraphQL schema. For the name of a type or of a field, it returns the entity or the field as a Rust value. It also returns the TypeScript file with the functions of the fields.

This doc says which types and fields the plugin defines. [graphql-store.md](graphql-store.md) has the functions of the fields, the requests and the store.

## 1. The model

```graphql
# demos/pets/schema.graphql, shortened
interface Node { id: ID! }
type Query {
  viewer: Person!  pet(id: ID!): Pet  pets(filter: PetFilter): [Pet!]!
  search(text: String!, limit: Int = 10): [SearchResult!]!
}
type Person implements Node { id: ID!  pets: [Pet!]! }
type Pet implements Node {
  id: ID!  name: String!  nicknames: [String!]!  species: Species!
  stats: PetStats  weightHistory: [Float]
}
type PetStats { cuteness: Int! }
type Clinic implements Node { id: ID!  name: String! }
enum Species { CAT DOG }
union SearchResult = Pet | Clinic
input PetFilter { species: [Species!]  minimumAge: Int! = 0 }
```

The plugin defines these types and fields. They are written as iso here only for the reader. [The reference of the plugin](../../docs-website/docs/plugins/graphql-reference.md#what-does-not-work-yet) says which of them the plugin does not define yet. A field of a scalar or an enum has no `to`. The comment has the function of `store.ts` that the field uses, and for a scalar the type of its value.

```iso
entity Query
struct Person { id: String @id }
struct Pet { id: String @id }
entity PetStats
struct Clinic { id: String @id }
enum Species { CAT, DOG }
enum SearchResult { Pet(Pet), Clinic(Clinic) }
struct PetFilter { species: Option<Array<Species>>, minimumAge: Number }
field Root.viewer to Person                                              // readLink
field Root.pet(id: String) to Option<Pet>                                // readLink
field Root.pets(filter: Option<PetFilter>) to Pet                        // readLinks
field Root.search(text: String, limit: Option<Number>) to SearchResult   // readLinks
field Person.pets to Pet                                                 // readLinks
field Pet.name                                                           // readScalar, string
field Pet.nicknames                                                      // readScalar, ReadonlyArray<string>
field Pet.species                                                        // readScalar, Species
field Pet.stats to Option<PetStats>                                      // readLink
field Pet.weightHistory                                                  // readScalar, Option<ReadonlyArray<Option<number>>>
field PetStats.cuteness                                                  // readScalar, number
field Clinic.name                                                        // readScalar, string
```

### Structs and fields

- A struct says that each of its members is there. A GraphQL response has only what the request selected. The struct of a GraphQL type therefore has only `id`, and each other field of the type is a `field`, also a scalar and an enum.
- `id: String @id` is a member if the type has the field `id: ID!`. The ID has to be unique among the objects of the type, because the store has the type and the ID as the key.
- Any other object type is an opaque type, because a struct needs an ID that each object has. Its value is the ID that the store generates for the object ([graphql-store.md](graphql-store.md#objects-without-an-id)). If the type has a field `id` of another type, it is a `field` like the others.
- An input object is a struct with all its members, because the author writes the whole value.
- Each field of the query type is a `field` on `Root`, so the author writes no field for the request. The query type is also an opaque type with the same fields and the same functions, because a field of another type can have the query type as its type.
- An author's field on `Root` cannot have the name of a field of the query type. Core reports "Field `Root.viewer` is defined more than once." at the declaration that is later in its order of the files. For a name that differs only in case, such as a page `Root.Viewer`, it reports "The names of the fields `Root.Viewer` and `Root.viewer` differ only in case." The author renames their field.

### Types

- `T!` is `T`, and `T` is `Option<T>`. `Int` and `Float` are `Number`, and `ID` is `String`.
- The type after `to` leaves out the list, because a selection set applies to each item. `field Root.terms to Term` in the Presidents demo follows the same rule. The value of a scalar or an enum is the whole value with its lists, and each part that can be null is an `Option`: `[String!]!` is `ReadonlyArray<string>`, and `[String]` is `Option<ReadonlyArray<Option<string>>>`.
- An argument and a member of an input object write each list: `[Species!]` is `Option<Array<Species>>`.
- A selection passes every argument, because iso has no default values. `limit: Int = 10` is `limit: Option<Number>`. `Option.None` leaves the argument out, so the default of the schema applies. An explicit `null` cannot be sent yet. The same holds for a member of an input object. A type with `!` is not an `Option`, so for `first: Int! = 10` the author writes the value.
- A GraphQL enum is an enum without payloads. A union is an enum with one variant for each type.
- An interface is an enum too, with one variant for each object type that names it after `implements`. GraphQL requires that an object type names each of its interfaces itself, also those that another interface implements. `interface Actor { login: String! }` with the types `User` and `Bot` is `enum Actor { Bot(Bot), User(User) }`. An interface is never a variant. An interface that no type implements is an enum without variants.
- A field of an interface is a `field` on the enum, such as `field Actor.login`. A selection can use it beside a variant: `actor { login, when User { name } }`. The function of such a field, and the function of an author's field on an interface, receive the value of the enum as `self`, such as `{ kind: 'Actor.User', value: … }`, and not an ID. This also holds for `Node`, whose `id` is a `field`.
- The author declares the type of a custom scalar: ``export const DateTime = iso(`entity DateTime`)<string>();``. Without the declaration, each field with this type has the error "Entity `DateTime` is not defined.", also if nothing selects the field (open question 1).
- `Mutation` and `Subscription` are types with fields like every other object type. At first, `Root` has no field for them, so a page cannot select them.

### Names

The plugin gives each name of the schema a name that is valid in iso, and it turns that name back into the name of the schema when it talks to the server. No name causes an error, and nothing is left out because of its name.

- A name that is valid in iso and free does not change. This includes names of fields and members that start with `_`, such as `_service`, `_meta` and `_and`.
- A type and an enum value need an uppercase first letter. `query_root` is `Query_root`, `created_asc` is `Created_asc`, and `ASC` stays as it is. A name that starts with `_` gets the prefix `V`: `_text` is `V_text`, and `_1536X1536` is `V_1536X1536`.
- An argument cannot be called `true` or `false` in iso. `true` is `true_`.
- A name that is taken gets `_` at its end, repeated until it is free. `scalar date` beside `scalar Date` is `Date_`.
- Core refuses two entities, or two fields or members of one type, whose names differ only in case. Such a name is therefore taken too: the field `a` beside `A` is `a_`. Two enum values or two arguments can differ only in case, such as `CREATED_ASC` and `Created_asc`.
- A name that is valid in the schema keeps its form, and the renamed one gives way. Several renamed names get their names in alphabetical order, so the order of the declarations in the schema changes nothing. If two valid names differ only in case, such as `URL` and `Url`, only one can keep its form. It is the first in alphabetical order, so `Url` is `Url_`.
- The names of the types depend on all types of the schema, also on those that do not parse. A syntax error in one type therefore does not rename another.
- The names of the built-in entities are taken, in any case. `type Root` is `Root_`, `type option` is `Option_`, and `scalar Number` and `scalar string` are `Number_` and `String_`, which the author declares. The standard scalars `Int`, `Float`, `String`, `Boolean` and `ID` stay the built-in types.

```rust
// from crates/graphql_plugin/src/names.rs
/// The name in iso for each of `names`, which are all names of one group in the schema: its types, or the fields, the enum values or the members of one type, or the arguments of one field.
/// `taken` are the names of the built-in entities for the types, and empty for every other group.
pub(crate) fn iso_names<TName: Copy + Ord + Lookup, TIsoName: Copy + From<StringKey> + Lookup>(names: impl IntoIterator<Item = TName>, kind: NameKind, taken: &BTreeSet<TIsoName>) -> BTreeMap<TName, TIsoName>;
pub(crate) enum NameKind { Entity, Selectable, Variant, Argument }
```

The way back uses the same map, read from its values to its keys. It depends only on the schema and the names of the built-in entities, and no two names of a group have the same name in iso, so each name in the map leads back to exactly one. The standard scalars have no way back: `Int` and `Float` are both `Number`, and `ID` and `String` are both `String`. The type of a variable in a request therefore comes from the argument in the schema, and not from the iso type. The text of a request also needs the names of fields, arguments and types in the schema, for example in `... on query_root`. The keys of an input object go back in the variables. Two kinds of names are values at runtime: an enum value goes back in the variables and gets its iso name in a response, and `__typename` in a response is a type of the schema, which gives the variant of a union or of an interface. A field gets its iso name when the library reads a response.

### Errors of the schema

- A schema without a query type has the error "The schema has no query type." at the start of the file.
- A type, a field, an argument, a member or an enum value that is defined twice, and a type that is not defined, are errors at their place. GraphQL does not allow such a schema.
- An extension of a type that does not exist or that is of another kind is an error at the name of the type, because the declarations lack what the extension adds.
- A definition that does not parse is one error, and the plugin does not define its type.
- The plugin reports no other mistake in a schema, because the declarations do not depend on it. For example, an interface as the type of an argument is `Option<Node>`, as for every other type.

### What the author writes

```tsx
// from demos/pets/src/pages.tsx
export const PetCard = iso(`
  field Pet.PetCard { name, nicknames, species, stats { when Some { cuteness } } }
`)(({ data }) => () => { /* … */ });
export const HomePage = iso(`
  field Root.HomePage(id: String) {
    viewer { pets { id, PetCard } }
    pet(id) { when Some { PetCard, weightHistory } }
    pets(Option.None)
  }
`)(({ data }) => () => {
  const { viewer, pet } = useCell(data);
  const pets = readPromise(readPromise(viewer).pets);
  const found = readPromise(pet).Some;
  return <main>{pets.map(({ id, PetCard }) => <PetCard key={id} />)}{found != null && <found.PetCard />}</main>;
});
```

- The value of each field is a promise wrapper, for a link and for a scalar, because each can wait for the response. It does not change after that (see [graphql-store.md](graphql-store.md)).
- `pets` has no selection set, so its promise wrapper contains a `ReadonlyArray<Pet>`, and the type `Pet` has only `id`.
- The function of an author's field receives the ID as `self`. It selects what it needs, as `PetCard` does.

## 2. The architecture

- Core is the crates `isograph_compiler`, `isograph_lsp` and `isograph_cli`. It knows entities, fields, selections and the plan. It knows a plugin as a name and a few functions that take and return data. It does not know GraphQL or TypeScript.
- The plugin is the crate `graphql_plugin`. It implements the trait `Plugin` of `isograph_compiler` for TypeScript. It knows the GraphQL schema, the types and the names of iso, and the plan of a `fn`, from which it makes the request.
- The generator of the host language is `typescript_artifacts`. It knows the plan and TypeScript. It imports the function of a field from the file of the plugin.
- A binary passes its plugins to `isograph_cli::run`. The binary `isograph`, from the crate `ts_graphql_react_isograph_cli`, passes the plugin `graphql`. Its `main.rs` names the plugin, the generator and the package together.
- A function of the plugin receives the database, the config of the plugin and one name, and returns what belongs to that name.
- The files `store.ts` and `fetch.ts` are part of the plugin. The compiler copies them to `__isograph/plugins/graphql`, beside one file for each object type and one for each request. The file of a type, such as `Pet$fields.ts`, has the functions of all its fields. A bundler removes those that nothing uses. The runtime `@isograph/runtime` does not know plugins.

```text
schema.graphql --> graphql_plugin --types, fields, steps--> core
src/*.tsx --iso literals--------------------------------> core
core --plan, types--> typescript_artifacts --> src/__isograph
graphql_plugin --functions of fields and requests-----> src/__isograph/plugins/graphql
```

## 3. Pull requests

1. The plugin defines enums, unions, input objects and interfaces, in one PR each.
2. The plugin changes the names that are not valid or not free in iso, and reports the errors of the schema that are not syntax errors.
3. `demos/pets` has its pages. CI compiles them with the binary `isograph`, compares the generated files with the checked-in ones, and checks the types.
4. The VS Code extension sends the unsaved text of a schema.

## Open questions

The PRs build the recommendation.

1. Does a project have to declare a custom scalar that it does not use? The GitHub schema has 12 custom scalars, in about 1,200 places. Only mutations use one of them.
   - Yes. Core has no special case, and each type in `types.ts` is defined. This is the recommendation.
   - No. Core reports only the errors of the fields that the project uses. `types.ts` then needs the same filter, and a mistake of the plugin stays hidden.

## Requests

[graphql-store.md](graphql-store.md) has the design of the requests and the store.
