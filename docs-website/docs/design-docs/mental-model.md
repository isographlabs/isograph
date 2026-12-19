# Mental model

The schema is a graph. An entity is a node. A selectable is a named pointer from an entity to an entity.

There is one kind of entity and one kind of selectable. `User`, `String`, `Root`, and the result of `field User.Avatar` are all entities.

The framework knows that an entity or a selectable exists. It does not know how it came to exist. An iso literal in the project is one way: a `SelectableDeclaration` (iso keyword `field`) adds a selectable, and an `EntityDeclaration` (iso keyword `entity`) adds a named entity. The layer below, or a compiler plugin that reads a schema such as GraphQL or SQL, can provide them instead. "Layers" and "Where entities and selectables come from" below state the model.

The building blocks are `Entity`, `EntityDeclaration`, `Selectable`, `SelectableDeclaration`, `Selection`, `SelectionSet`, and `Entrypoint`.

## Layers

Isograph programs form a stack of layers. A layer is a schema: entities and selectables. A layer is written against the layer directly below it. Its selectables are defined by selections on the lower layer's entities and by functions over what those selections return.

A layer decides what it exposes to the layer above. It can expose a selectable it defines, it can re-expose an entity or a selectable of the lower layer unchanged, and it can leave any of them out.

The lowest layer is not written in Isograph. It is a schema that exists outside the program, for example the tables of a SQL database.

The application is the top layer. It selects only what the layer directly below it exposes.

```text
layer 0   the users table                 a SQL schema
layer 1   validatedUser                   reads users and checks authorization; does not expose users
layer 2   the application                 selects validatedUser; cannot name users
```

Two properties follow. Every selection in the application can be traced down through the layers to what it reaches at the base: `validatedUser` reaches `users`. A layer boundary is a static guarantee: the application reaches `users` only through `validatedUser`, because layer 1 does not expose `users`.

## Where entities and selectables come from

An entity or a selectable exists. The compiler core and the runtime do not know how it came to exist, and nothing in either branches on that.

There is more than one way to produce one:

- An iso literal in the project declares it (`entity`, `field`).
- The layer below provides it.
- A compiler plugin provides it from a schema that is not written in Isograph. A GraphQL plugin reads a schema file and provides an entity for each type and a selectable for each field. A SQL plugin would do the same for tables and columns.

Every way produces the same `Entity` and the same `Selectable`. Validation, hover, go-to-definition and execution plans treat them identically. A name is not defined, defined once, or defined more than once, and a name defined more than once has a first definition. The core has no other fact about where a definition comes from.

### Sources

The compiler holds a list of sources. A source is anything that defines entities and selectables. Every source implements one trait, and the core knows a source only through that trait.

- The iso literals in the project's file tree are one source.
- A GraphQL schema is another source.
- A lower layer is another source.

To find the entity with a given name, the core asks each source in the list for its definitions of the entity with that name. To find a selectable, it asks each source for its definitions of the selectable with that name on that entity. A source answers with its definitions of the name, in that source's order. The name is not defined when no source has a definition, defined once when the sources have one definition, and defined more than once when they have more. When it is defined more than once, the first definition is the definition of the name.

The core does not know what a source reads. A source is not assumed to be a file, a set of files, or a schema document. The iso literals are not privileged: they are one entry in the list, and the core reaches them the way it reaches any other source.

A reference to an entity or a selectable is written in a context, and the context determines the set of sources that the reference can name. The iso literals order the definitions of a name by the text of the path of the source file, then by the position in the file. The iso literals are the only source today, and the order of the definitions of two sources is decided when another source exists. Lookup asks each source in the set, and the rule above applies within the set: the first definition of a name is the definition of the name, and each later definition is an error at that definition. Go to definition on a use of the name lists every definition.

The set differs between contexts. The set of the application does not contain the source that defines `users`, so the application cannot name `users`. The declaration of `validatedUser` is written in a context whose set does contain that source.

Validation of a reference uses the set of the context in which the reference is written. Go to definition leads from a reference to the definition it names, and that definition can be written in a different context with a different set. From the application, go to definition on `validatedUser` leads to the declaration of `validatedUser`. From inside that declaration, go to definition on `users` leads to the base layer, because the set of that declaration's context contains it. Go to definition therefore leaves the context it starts in, and each reference along the way is resolved against the set of its own context.

A reference to a name that exists only outside the set of its context is a validation error. At first, go to definition does not resolve such a reference. Resolving it is wanted later.

In this document, "source file" keeps its existing meaning: a file of the project that contains iso literals. A source is not a source file.

This is the intended design and is not implemented. Today the core reads iso literals directly, and iso literals are the only source.

A function constructs a field's value. The function produces the value by any means: it reads its record, calls a REST endpoint, opens a subscription. The framework does not know which means the function uses, and it does not inspect the value.

Every selectable carries what the compiler needs in order to write a selection of that selectable into an execution plan. For a selectable that an iso literal declares, that is the function attached to the literal and the selection set that the function reads. A selectable that is provided carries the same kind of information, supplied by whatever provides it. The core writes the plan from that information.

There is no network protocol. Nothing in the model sends a request, merges the selections under an entrypoint into one request, prints query text, or decides that an entity or an entrypoint can or cannot be fetched. A selectable from a GraphQL schema and a selectable that an iso literal declares are the same thing to the core. Fetching is an implementation detail of certain fields. The function of such a field sends a request when its step constructs the field, and the cleanup that the function returns cancels or releases it. Its step is a step like any other: the plan has no step kind for a query, and the runtime does not know that a request was sent. A GraphQL plugin provides the selectables of a GraphQL schema and the functions that construct them. GraphQL is not a layer and not a boundary between layers.

A project in which every entity and selectable is declared in iso literals, and every value is constructed by a field's function, is the complete case that the compiler supports first. It is not a special case next to a fetched one.

Not designed yet:

- The trait that a source implements, and how a project configures its list of sources.
- What delimits a context, and how the set of sources of a context is stated.
- How a layer states what it exposes, and what a re-exposed entity or selectable is.
- The form of the information that a provided selectable carries for the execution plan.
- How the step of a provided selectable receives a value that the compiler computes from the selections under that step, such as query text.

Until the plugin interface exists, no plugin provides an entity or a selectable, and iso literals are the only definitions.

## Execution, fetching and hoisting

This section records a direction. Nothing in it beyond the first subsection is implemented.

### The default: a field fetches for itself

Executing `entrypoint Root.HomePage` for `field Root.HomePage { currentUser { name } otherField }`:

1. Tick 0: the runtime calls the function of `currentUser`. The function does whatever it wants; here it starts a request for the current user. It returns its `ConstructedField`.
2. Tick 0: the runtime calls `mergedSelectionSet(constructRecord)` on that `ConstructedField`. `constructRecord` constructs, on one user record, the selections that every reader of `currentUser` in this plan wrote under it; here that is `name`. The field keeps `constructRecord` until it has a record.
3. Tick 0: the runtime calls `readerSelectionSet` for the selection set of `HomePage`. With the demo's data layer it returns a `PromiseWrapper<{ name } | null>`. The runtime then calls the function of `HomePage` with `{ currentUser, otherField }`. `HomePage` returns a component that reads `currentUser` inside a Suspense boundary.
4. When the response arrives, `currentUser` calls `constructRecord(user)`, which constructs `name` during that call, and the wrapper resolves.

The runtime never waits. A field whose record exists already calls `constructRecord` during step 2, and its reader gets `{ name }` without a wrapper. The plan is the same in both cases.

### Hoisting

A hoisted request starts in a step that runs before the steps of the fields whose data it fetches. Those fields read the value of the hoisted step instead of sending requests of their own.

GraphQL is one case. A GraphQL plugin adds, at compile time, a step before the step of `currentUser`. That step sends one query for the GraphQL-backed fields under the entrypoint and writes the response into a store or passes it down. `currentUser` reads its user from there, and its value is not necessarily a `PromiseWrapper`. The rest of the execution above is unchanged.

- Hoisting does not depend on GraphQL. A REST layer could hoist several requests into one call to a batch endpoint.
- Hoisting is per field. Under one entrypoint, `currentUser` can be hoisted while `otherField` still fetches for itself.
- The core still has no network protocol. The hoisted step is the step of a provided selectable, and how that step receives what the compiler computes from the selections under it, such as query text, is the last open item of "Not designed yet" above.

### Subscriptions and refetching

The plan already holds what upstream calls the normalization AST: for each step under a field declared with `to`, its record plan is keyed by the entity and the merged selection sets read on its records, with every argument substituted (`RecordPlanKey`). A compile-time pass over the plan therefore needs no separate structure. What is missing is a way for a plugin to receive part of the plan and emit something from it. One hook serves three GraphQL features:

- A hoisted query receives the record plans under its step and emits query text and what the runtime needs to write the response into a store.
- A subscription receives the same record plans and emits a subscription document and the same write instructions for each payload. A subscription answers more than once, and a reader is constructed once and closes over its `data`, so a later payload reaches readers only through values they read during render: cells that the store writes, as in `refactors/pending/runtime/mutable-state.md`. The step unsubscribes in its cleanup.
- A refetch field, upstream's `__refetch` (`../isograph/docs-website/docs/refetching.md`), refetches every field selected on its record in the merged plan, including fields that other readers selected. It needs the record plan that contains it, not the record plans under it, so the hook gives a provided field the record plan it is in as well as the ones under it.

Without GraphQL, refetching needs no hook. The field declared with `to` that leads to a record holds `constructRecord`, which constructs that record's whole merged record plan, and `self` is arbitrary, so that field can put a refetch function on the record it constructs:

```ts
// a sketch, not code in the repository
const self = {
  ...json,
  refetch: () => fetchAgain().then((next) => swap(constructRecord(next))),
};
```

`swap` writes the newly constructed fields into the cell that readers hold and disposes the previous ones. A field on the record that reads `self.refetch` gives any component on that record a refetch function. Pagination is the same pattern: the field calls `constructRecord` again for each new record and appends to a cell.

### Executing a plan on a server

The same plan executed on a server is what GraphQL resolvers do: each field's function is a resolver, and the plan is the execution of the query. Not designed: which fields run on the server and which in the browser, how a constructed value crosses to the browser (a React component cannot be serialized), and when the cleanup of a server execution runs.

## Type parameters

The compiler is parameterized by two types. Method sets are TBD.

```rust
trait HostLanguage {}

trait RuntimeFramework {}
```

`THostLanguage: HostLanguage` controls how iso literals are extracted and how artifacts are generated.

`TRuntimeFramework: RuntimeFramework` encodes the runtime the generated artifacts target, for example that this is a React application.

The code has one type parameter, `CompilationProfile`, whose only associated type is `HostLanguage`. The `NetworkProtocol` trait is deleted, and the list of sources is not implemented.

## Entity

An entity is named or anonymous.

```rust
enum Entity {
    Named(NamedEntity),
    Anonymous(AnonymousEntity),
}

struct NamedEntity {
    name: EntityName,
    selectables: BTreeMap<SelectableName, Selectable>,
}

struct AnonymousEntity {
    defined_by: Selectable,
    selectables: BTreeMap<SelectableName, Selectable>,
}
```

A named entity has a name such as `User`, `Root`, or `String`. The project declares some. A compiler plugin can provide others.

An anonymous entity is created by a selectable declaration with no `to` clause, for example `field Foo.Bar`. It has exactly one incoming selectable: the selectable that declaration defines. It has no name, so no other selectable can point at it.

`defined_by` is that unique incoming selectable. The selectable itself lives on the parent entity.

A selectable declaration's parent is a named entity. That entity may come from an entity declaration or from a plugin (`field User.Avatar` where `User` is a type of a GraphQL schema).

## EntityDeclaration

An `EntityDeclaration` adds a named entity. The iso keyword is `entity`. The parser accepts `entity`, the entity name, and an optional directive list; validation accepts no directive there. A description or a body is not part of the grammar yet. A named entity that a plugin provides is not an entity declaration. GraphQL `type User` and `scalar ID` are not this form.

```rust
struct EntityDeclaration {
    name: EntityName,
}
```

```text
entity Friend
```

This defines the named entity `Friend`. A selectable declaration can point at it with `to Friend`. Anonymous entities are not produced by an entity declaration; they are produced by a selectable declaration with no `to`.

## Selectable

A selectable is a named pointer from an entity to an entity. The project declares some. A compiler plugin can provide others.

```rust
struct Selectable {
    parent: Entity,
    name: SelectableName,
    target: Entity,
    arguments: Vec<ArgumentDefinition>,
}
```

It is identified by `(parent, name)`: `User.name`, `User.friends`, `User.Avatar`, `Root.HomePage`.

Nested selections under a selection of this selectable are selections on `target`.

## SelectableDeclaration

A `SelectableDeclaration` adds a selectable. The iso keyword is `field`. A selectable that a plugin provides is not a selectable declaration. A GraphQL field is not this form.

Every selectable declaration produces exactly one selectable. Not every selectable comes from a declaration.

```rust
struct SelectableDeclaration {
    parent: NamedEntity,
    name: SelectableName,
    to: Option<EntityName>,
    arguments: Vec<ArgumentDefinition>,
    selection_set: Option<SelectionSet>,
}
```

If `to` is `None`, the declaration creates an anonymous entity and a selectable whose `target` is that entity. If `to` is `Some(name)`, the declaration creates a selectable whose `target` is the named entity `name`. No new entity.

A type in iso, the type after `to` and the type of an argument definition, is an entity name. It has no list or non-null wrapper, and writing one is a parse error. Entities are opaque, and a wrapper would be the only place where the framework knew about null or arrays. A nullable or list type is an entity whose backing type the project declares, for example ``iso(`entity MaybeInt`)<number | null>()``.

The selection set, when present, selects selectables of `parent`. It is what the declaration reads. It does not declare selectables of the target.

An iso selectable declaration with no `to`:

```text
field User.Avatar {
  name
  avatarUrl
}
```

This creates an anonymous entity and the selectable `User.Avatar` pointing at it. The selection set `{ name, avatarUrl }` selects `User.name` and `User.avatarUrl`. Those are inputs the declaration reads from `User`. The anonymous entity is the result of `Avatar`.

An iso selectable declaration with `to`:

```text
field User.bestFriend to User {
  friends {
    id
  }
}
```

This creates the selectable `User.bestFriend` whose target is `User`. The selection set selects selectables of the parent `User`. It is how the declaration computes which `User` to point at.

## Arguments

A selectable has argument definitions. A selection passes arguments to a selectable. A directive also takes arguments.

```rust
struct ArgumentDefinition {
    name: ArgumentName,
    type_: EntityName,
}

enum ArgumentValue {
    Variable(VariableName),
    String(String),
    Integer(i64),
    Boolean(BooleanValue),
    Object(Vec<ObjectEntry>),
    List(Vec<ArgumentValue>),
}

struct ObjectEntry {
    name: ValueKeyName,
    value: ArgumentValue,
}

enum BooleanValue {
    True,
    False,
}

struct Directive {
    name: DirectiveName,
    arguments: Vec<ArgumentValue>,
}
```

An argument definition is a name and a type, and the type is an entity name. A selectable declaration writes it as `name: Type`: `field Root.HomePage(id: ID)` defines `id` of type `ID`. A GraphQL field writes it the same way, and a plugin that reads `user(id: ID!)` drops the non-null wrapper and defines `id` of type `ID`. TypeScript checks a literal argument against the backing type of the entity, so `42` fits an entity backed by `number` and does not fit one backed by `string`. `null` in value position is a variable name, and `true` and `false` are the only literal names. A selection passes every argument that the selectable defines, in the order of the definitions.

An argument is a value. The first argument of a selection is passed to the first argument definition of the selectable, the second to the second, and so on. A value is a variable or a literal. A variable names an argument definition of the enclosing selectable declaration.

`user(id)` passes the variable `id` to the first argument definition of `Root.user`. `user(4)` passes a different value to the same definition.

A field's function receives one object, `{ data, parameters, self }`. `parameters` is a tuple that holds the field's arguments in the order of its argument definitions, so the function of `field User.Avatar(size: Int)` can be written `({ data, parameters: [size] }) => ...`. A field without argument definitions receives an empty tuple.

A directive takes arguments in the same way. `@name(true)` passes `true` to the first parameter of the directive. The iso parser records every directive list as written. Validation accepts `@disposable` or nothing on a `field` declaration, and nothing on an `entity`, an `entrypoint` or a selection.

## Selection

A selection is a use of a selectable in a selection set. It may pass arguments to that selectable.

```rust
struct Selection {
    selectable: Selectable,
    arguments: Vec<ArgumentValue>,
    selection_set: Option<SelectionSet>,
}
```

`name` in `{ name }` is a selection of `User.name` with no arguments. `friends { name }` is a selection of `User.friends` with a nested selection set on `User`. `user(id)` is a selection of `Root.user` with one argument, the variable `id`. `user(4)` is a selection of the same selectable with a different argument value.

## SelectionSet

A selection set is a namespace of aliases. Each selection in it has an alias, which is the name under which the reader reads the value of the selection. The alias is the one that the selection writes, as `friend` in `friend: bestFriend`, or else the name of the selectable. No two selections of one selection set have the same alias, so a selection set is a map from alias to selection.

```rust
struct SelectionSet {
    selections: BTreeMap<SelectionName, Selection>,
}
```

The order in which a literal writes its selections has no meaning. `{ b, a }` and `{ a, b }` are the same selection set, and everything that the compiler writes is a function of this map.

In the code, this type is `ReaderSelectionSet` in `isograph_compiler`, and the selection that it holds is `ReaderSelection`. The parser also has a type named `SelectionSet`, in `isograph_parser`. The parser's type is the selection set as the literal writes it. It is a list in written order, and it can hold two selections under one alias and a selection that did not parse. The formatter, hover, semantic tokens and the spans of errors read the parser's type. Two selections under one alias are a validation error, and a literal that has them has no `ReaderSelectionSet`.

A selectable declaration may have a selection set on its parent entity. A selection may have a nested selection set on the inner entity of its selectable's target.

The selection set of a selectable declaration may select that selectable inside a nested selection set. `User.Card` may select `friend { Card }`. The nested selection set is on the inner entity of the target of `User.friend`, so its selections are read on another record. A selectable declaration may not need its own value on the same record. `User.a` with the selection set `{ b }` and `User.b` with the selection set `{ a }` are an error, and so is any longer chain of selection sets that leads back to the selectable on the same record.

In TypeScript, the function of a field that selects itself needs a return type annotation when the type of one of its return expressions depends on the field's own value. TypeScript infers the output type of a field from its function, so without the annotation `tsc` reports TS7024 on the function. When several fields select each other, an annotation on one of the functions is enough.

## Entrypoint

An entrypoint is an entity plus a selectable on that entity. It is the selectable that the application asks the runtime to construct on a record of that entity. Its value is the value of a selection of that selectable with no selection set.

```rust
struct Entrypoint {
    entity: Entity,
    selectable: Selectable,
}
```

`selectable` is a selectable of `entity`.

```text
entrypoint Root.HomePage
entrypoint User.Avatar
```

The entity does not have to be `Root`. `Root` is an ordinary named entity. Any entity that has the selectable can host an entrypoint.

An entrypoint does not create a selectable. It marks one that already exists.

## Example

Every entity and selectable is declared in the project:

```text
entity Root
entity User

field Root.viewer to User

field User.name

field User.Avatar {
  name
}

field Root.HomePage {
  viewer {
    Avatar
  }
}

entrypoint Root.HomePage
```

Named entities: `Root`, `User`.

Anonymous entities: the result of `User.name`, the result of `User.Avatar`, the result of `Root.HomePage`. Each has one incoming selectable.

Selectables:

```text
Root.viewer     ->  User
User.name        ->  name anonymous entity
User.Avatar      ->  Avatar anonymous entity
Root.HomePage   ->  HomePage anonymous entity
```

Selections inside `User.Avatar`: `name`.

Selections inside `Root.HomePage`: `viewer { Avatar }`. `viewer` is a selection of `Root.viewer` with a nested set on `User`. `Avatar` is a selection of `User.Avatar` with no nested set.

Entrypoint: entity `Root`, selectable `HomePage`.

## Example with a GraphQL plugin

GraphQL schema, which the plugin reads:

```graphql
type Query {
  user(id: ID!): User
}

type User {
  id: ID!
  name: String!
  friends: [User!]!
}

scalar ID
scalar String
```

In-project iso:

```text
field User.Avatar {
  name
}

field Query.HomePage(id: ID) {
  user(id) {
    Avatar
    friends {
      name
    }
  }
}

entrypoint Query.HomePage
```

Named entities the plugin provides: `Query`, `User`, `ID`, `String`.

Anonymous entities from in-project selectable declarations: the result of `User.Avatar`, the result of `Query.HomePage`. Each has one incoming selectable.

Selectables the plugin provides:

```text
Query.user       ->  User
User.id          ->  ID
User.name        ->  String
User.friends     ->  User
```

The plugin maps the type of a GraphQL field to the entity that the type names and drops the list and non-null wrappers: `[User!]!` maps to `User`.

Selectables from in-project declarations:

```text
User.Avatar      ->  Avatar anonymous entity
Query.HomePage   ->  HomePage anonymous entity
```

`Query.user` has argument definition `id: ID`. `Query.HomePage` has argument definition `id: ID`.

Selections inside `User.Avatar`: `name`.

Selections inside `Query.HomePage`: `user(id) { Avatar, friends { name } }`. `user(id)` is a selection of `Query.user` whose argument is the variable `id`, which names HomePage's argument definition `id`. `Avatar` is a selection of `User.Avatar` with no arguments and no nested set. `friends { name }` is a selection of `User.friends` with a nested set on `User`.

Entrypoint: entity `Query`, selectable `HomePage`.
