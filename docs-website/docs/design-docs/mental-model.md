# Mental model

The schema is a graph. An entity is a node. A selectable is a named pointer from the records of a type to a value of a type.

There is one kind of selectable. A type is a named entity applied to type arguments, or a type parameter. `User`, `Root`, `String`, `Option<User>` and the result of `field User.Avatar` are entities.

The framework knows that an entity or a selectable exists. It does not know how it came to exist. An iso literal in the project is one way: a `SelectableDeclaration` (iso keyword `field`) adds a selectable, and an `EntityDeclaration` (iso keyword `entity`, `struct` or `enum`) adds a named entity. A `struct` with braces also adds one selectable for each of its members. The layer below, or a compiler plugin that reads a schema such as GraphQL or SQL, can provide them instead. "Layers" and "Where entities and selectables come from" below state the model.

The building blocks are `Entity`, `EntityDeclaration`, `Selectable`, `SelectableDeclaration`, `Selection`, `SelectionSet`, and `Loadable`.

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

- An iso literal in the project declares it (`entity`, `struct`, `enum`, `field`). A `struct` with braces declares an entity and a selectable for each of its members.
- `__isograph/sources/built_ins.iso`, whose text is part of the compiler, declares it: the built-in entities `String`, `Number`, `Boolean`, `Array`, `Cell`, `InfalliblePromise`, `Root`, `Unit`, `Option`, `Result`, `Async`, `Never` and `SourcePosition`.
- The layer below provides it.
- A compiler plugin provides it from a schema that is not written in Isograph. A GraphQL plugin reads a schema file and provides an entity for each type and a selectable for each field. A SQL plugin would do the same for tables and columns.

Every way produces the same `Entity` and the same `Selectable`. Validation, hover, go-to-definition and execution plans treat them identically. An entity name, or a selectable name on a record type, is not defined, defined once, or defined more than once, and one that is defined more than once has a first definition. The core has no other fact about where a definition comes from.

### One lookup for every definition

One function finds the selectable with a given name on a record type. One function lists the selectables of a record type. The same holds for entities. Validation, the execution plan, the generated files and every feature of the editor use these functions, and nothing else looks for a definition.

A new way to define an entity or a selectable adds definitions to what these functions return. It adds nothing to their readers. For example, a member of a struct is a selectable:

```iso
struct Term { number: Number }
```

`Term.number` is a definition like the one of `field Term.number to Number`. These follow without any code for members:

- A selection of `number`, its completion, hover and go to definition work, because they work for every selectable.
- `struct Term { number: Number }` together with `field Term.number to Number` is an error, because `Term.number` is defined twice. The check for duplicates does not know that one of the two is a member.

A definition answers the questions about it: its name, parent, type, parameters, directives and description, and what its step in the plan calls. Only the code that answers these questions for a definition knows whether it is a `field` or a member.

These are signs that a change breaks this rule:

- A reader asks which kind of definition it has, as in "is this a member or a field?".
- A feature needs its own check for duplicates.
- The compiler accepts something new, and the editor needs another change to know it.

### Sources

The compiler holds a list of sources. A source is anything that defines entities and selectables. Every source implements one trait, and the core knows a source only through that trait.

- The built-in entities are one source.
- The iso literals in the project's file tree are another source.
- A GraphQL schema is another source.
- A lower layer is another source.

To find the entity with a given name, the core asks each source in the list for its definitions of the entity with that name. To find a selectable, it asks each source for its definitions of the selectable with that name whose parent matches the record type. A source answers with its definitions, in that source's order. The name is not defined when no source has a definition, defined once when the sources have one definition, and defined more than once when they have more. When it is defined more than once, the first definition is the definition of the name. Two selectables of one name whose parents no record type matches both are two definitions of different selectables: a record type finds at most one of them.

The core does not know what a source reads. A source is not assumed to be a file, a set of files, or a schema document. The iso literals are not privileged: they are one entry in the list, and the core reaches them the way it reaches any other source.

A reference to an entity or a selectable is written in a context, and the context determines the set of sources that the reference can name. The iso literals order their definitions of a name by the text of the path of the source file, then by the position in the file. The definitions with `@readonly`, such as the built-in entities, come before the others. The definitions of plugins come before all iso literals. Lookup asks each source in the set, and the rule above applies within the set: the first definition of a name is the definition of the name, and each later iso literal is an error at that literal. When more than one plugin defines a name, there is one error in the config, at the value of the plugin that is later there. Go to definition on a use of the name lists every definition. A plugin returns the place of its definition, such as the name of the type in a GraphQL schema, or no place.

The set differs between contexts. The set of the application does not contain the source that defines `users`, so the application cannot name `users`. The declaration of `validatedUser` is written in a context whose set does contain that source.

Validation of a reference uses the set of the context in which the reference is written. Go to definition leads from a reference to the definition it names, and that definition can be written in a different context with a different set. From the application, go to definition on `validatedUser` leads to the declaration of `validatedUser`. From inside that declaration, go to definition on `users` leads to the base layer, because the set of that declaration's context contains it. Go to definition therefore leaves the context it starts in, and each reference along the way is resolved against the set of its own context.

A reference to a name that exists only outside the set of its context is a validation error. At first, go to definition does not resolve such a reference. Resolving it is wanted later.

The compiler does not support names that differ only in case. Two entities cannot have such names, and neither can two selectables on one entity. For example, `Root.name` and `Root.Name` cannot exist together, because macOS and Windows treat the paths of their generated files as one path. The entity decides, and not its type arguments: `Page<Number>.sum` and `Page<String>.Sum` cannot exist together either, although their generated files have different paths. The later definition is an error at that definition. It keeps its own name, so every reference to it still resolves.

In this document, "source file" keeps its existing meaning: a file of the project that contains iso literals. A source is not a source file.

The list of sources and its trait are the intended design and are not implemented. The core reads the iso literals directly, and they are the only source. The built-in entities are the iso literals of `built_ins.iso`. The compiler has the text of this file and writes a copy into `__isograph/sources`, so that go to definition can open it. No pattern of `source_files` matches a file in this folder, also not in the artifact folder of an earlier config or of another project. The writer of the generated files reads the copy to compare it with the text, and replaces it if it differs. No declaration comes from the copy.

A function constructs a field's value. The function produces the value by any means: it reads its record, calls a REST endpoint, opens a subscription. The framework does not know which means the function uses, and it does not inspect the value.

Every selectable carries what the compiler needs in order to write a selection of that selectable into an execution plan. For a `field`, that is the function attached to the literal and the selection set that the function reads. For a member of a struct, that is a function of the runtime that reads the member, because its value is already in the record. A selectable that is provided carries the same kind of information, supplied by whatever provides it. The core writes the plan from that information.

There is no network protocol. Nothing in the model sends a request, merges the selections of a `fn` literal into one request, prints query text, or decides that an entity or a `fn` literal can or cannot be fetched. A selectable from a GraphQL schema and a selectable that an iso literal declares are the same thing to the core. Fetching is an implementation detail of certain fields. The function of such a field sends a request when its step constructs the field, and the cleanup that the function returns cancels or releases it. Its step is a step like any other: the plan has no step kind for a query, and the runtime does not know that a request was sent. A GraphQL plugin provides the selectables of a GraphQL schema and the functions that construct them. GraphQL is not a layer and not a boundary between layers.

A project in which every entity and selectable is declared in iso literals, and every value is constructed by a field's function or read from a member of a struct, is the complete case that the compiler supports first. It is not a special case next to a fetched one.

Not designed yet:

- The trait that a source implements, and how a project configures its list of sources.
- What delimits a context, and how the set of sources of a context is stated.
- How a layer states what it exposes, and what a re-exposed entity or selectable is.
- The form of the information that a provided selectable carries for the execution plan.
- How the step of a provided selectable that a literal selects receives a value that the compiler computes from the selections under that step. A step that a plugin [adds to a plan](#fn) receives such a value, for example query text, as an argument.

A plugin that is compiled into the compiler can provide entities and selectables.

## Errors

A declaration or a selection can be wrong in one part and right in the others. Each fact about it is a separate question: whether the name is defined, the type of one parameter, the target, the directives, what a selection resolves to. A question has an answer when the facts that it depends on are known. A mistake in another part does not change the answer and does not hide it.

```text
field User.Avatar(size: Missing, round: Boolean)
```

The type of `size` is not known. `User.Avatar` exists, it has two parameters, and `round` is a `Boolean`. Hover, go to definition, completion and the selections of `Avatar` use those facts.

Nothing in the model is "valid" or "invalid" as a whole, and no part of the compiler asks that. One pass goes over the whole project, asks every question and collects the errors. The compiler writes files only when that pass finds none. "Errors" in [Working with pico](./pico.md) says how functions and memos follow this.

## Execution, fetching and hoisting

This section records a direction. Only the first subsection, the steps that a plugin [adds to a plan](#fn) and the hoisted requests of the plugin `graphql` are implemented.

### The default: a field fetches for itself

Executing `fn() => HomePage` for `field Root.HomePage => { currentUser { name } otherField }`:

1. Tick 0: the runtime calls the function of `currentUser`. The function does whatever it wants; here it starts a request for the current user. It returns its `ConstructedField`.
2. Tick 0: the runtime calls `mergedSelectionSet(constructRecord)` on that `ConstructedField`. `constructRecord` constructs, on one user record, the selections that every reader of `currentUser` in this plan wrote under it; here that is `name`. The field keeps `constructRecord` until it has a record.
3. Tick 0: the runtime calls `readerSelectionSet` for the selection set of `HomePage`. With `promisedRecord` from [Fetching data](../external-data-sources.md#a-field-that-leads-to-a-record) it returns a `PromiseWrapper<{ name }>`. The runtime then calls the function of `HomePage` with the object `{ currentUser, otherField }` as `data`. `HomePage` returns a component that reads `currentUser` inside a Suspense boundary.
4. When the response arrives, `currentUser` calls `constructRecord(user)`, which constructs `name` during that call, and the wrapper resolves.

The runtime never waits. A field whose record exists already calls `constructRecord` during step 2, and its reader gets `{ name }` without a wrapper. The plan is the same in both cases.

A reader without a selection set, such as `field Root.Header => { currentUser }`, also gets its value from `readerSelectionSet`. That value has the same structure, with the user record itself in place of `{ name }`.

### Hoisting

A hoisted request starts in a step that runs before the steps of the fields whose data it fetches. Those fields send no requests of their own. No field reads the value of the hoisted step. The step writes to a store, and the fields read from the store.

GraphQL is one case. A GraphQL plugin adds, at compile time, a step before the step of `currentUser`. That step sends one query for the GraphQL-backed fields under the `fn` literal and writes the response into a store. `currentUser` reads its user from the store, and its value is not necessarily a `PromiseWrapper`. The rest of the execution above is unchanged.

- Hoisting does not depend on GraphQL. A REST layer could hoist several requests into one call to a batch endpoint.
- Hoisting is per field. Under one `fn` literal, `currentUser` can be hoisted while `otherField` still fetches for itself.
- The core still has no network protocol. A plugin can [add the hoisted step to the plan](#fn). The plugin reads the plan and computes what the step needs. The plugin `graphql` writes the query text into a generated file, and the step calls the function of this file.

### Subscriptions and refetching

The plan already holds what upstream calls the normalization AST: for each step under a field declared with `to`, its record plan is keyed by the merged selection sets read on its records, with every argument substituted (`RecordPlanKey`). A compile-time pass over the plan therefore needs no separate structure. A plugin can read the plan of a `fn` and [add steps to it](#fn). What is missing is a hook that gives a selected field of a plugin part of the plan. Three GraphQL features use the plan:

- A hoisted query receives the record plans under its step and emits query text and what the runtime needs to write the response into a store.
- A subscription receives the same record plans and emits a subscription document and the same write instructions for each payload. A subscription answers more than once, and a reader is constructed once, so a later payload reaches readers only through values they read during render: [cells](https://github.com/isographlabs/isograph/blob/i2/refactors/pending/runtime/runtime-stores.md) that the store writes. The step unsubscribes in its cleanup.
- A refetch field, upstream's `__refetch` (`../isograph/docs-website/docs/refetching.md`), refetches every field selected on its record in the merged plan, including fields that other readers selected. It needs the record plan that contains it, not the record plans under it, so the hook gives a provided field the record plan it is in as well as the ones under it.

Without GraphQL, refetching needs no hook. The field declared with `to` that leads to a record holds `constructRecord`, which constructs that record's whole merged record plan, so that field can put a refetch function on the record it constructs:

```ts
// a sketch, not code in the repository
const record = {
  ...json,
  refetch: () => fetchAgain().then((next) => swap(constructRecord(next))),
};
```

`swap` writes the newly constructed fields into the cell that readers hold and disposes the previous ones. The struct declares the member `refetch`, and a component on that record selects it.

### Executing a plan on a server

The same plan executed on a server is what GraphQL resolvers do: each field's function is a resolver, and the plan is the execution of the query. Not designed: which fields run on the server and which in the browser, how a constructed value crosses to the browser (a React component cannot be serialized), and when the cleanup of a server execution runs.

## Compiler type parameters

The compiler has one type parameter, `TProfile: CompilationProfile`. The profile names the host language.

```rust
trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
```

The trait `HostLanguage` (`crates/isograph_compiler/src/host_language.rs`) decides which files can contain iso literals, how the literals are extracted, what the generated files contain, and how the type of a selection is written in hover.

A second associated type, `RuntimeFramework`, is intended and not implemented. It encodes the runtime that the generated files target, for example that this is a React application.

## Entity

An entity is named or anonymous.

```rust
enum Entity {
    Named(NamedEntity),
    Anonymous(AnonymousEntity),
}

/// The entity that a name refers to. Its name is the key under which it is
/// found.
struct NamedEntity {
    type_parameters: Box<indexmap::set::Slice<TypeParameterName>>,
    shape: Shape,
}

enum Shape {
    /// `entity Clock`, and the built-in `String`: an opaque entity. The host
    /// language defines the type of a declared one.
    Opaque,
    /// `struct Cursor(String)` or `struct Range { from: Number, to: Number }`
    Struct(Payload),
    /// `enum Size { Compact, Custom(Number) }`: each variant by name, and the
    /// type of its payload, which is `Unit` for `Compact`.
    Enum(BTreeMap<VariantName, IsoType>),
}

enum Payload {
    Wrapper(IsoType),
    /// Each key by name.
    Record(BTreeMap<ValueKeyName, IsoType>),
}

struct AnonymousEntity {
    defined_by: Selectable,
}
```

The Rust types of the iso types in this document are those of `refactors/past/language/iso-types.md`: `NamedEntity`, `Shape`, `Payload` and `IsoType` in "Declarations" and "Types". A declaration as written is a node of the parser, `isograph_parser`: `EntityDeclaration` with its `EntityBody`, `SelectableDeclaration`, `TypeAnnotation` for a written type, `VariableDeclaration` for a parameter, and `NonConstantValue` for a value. A `TypeAnnotation` is what the literal writes, and an `IsoType` is the resolved type. The type after `to` of a field is written as a `TargetType` and resolved to a `FieldType`, because only this type can contain a `_`. An `EntityBody` is what a declaration writes, and a `Shape` is that body with each written type resolved. An entity declared with the keyword `entity` is an opaque entity, and its shape is `Shape::Opaque`. The iso call that declares it gives its type. If it has the directive `@provided`, the host language provides its type.

A named entity has a name such as `User`, `Root`, `Cursor`, `String` or `Option`. The project declares some, `built_ins.iso` declares the built-in ones, and a compiler plugin can provide others. The built-in named entities are the opaque entities `String`, `Number`, `Boolean`, `Array<T>`, `Cell<T>`, `InfalliblePromise<T>`, `Root` and `Unit`, the enums `Option<T>`, `Result<T>`, `Async<T>` and `Never`, and the struct `SourcePosition`. All of them have `@readonly`, so a declaration of one of their names without this directive is a later definition. If a file of the project declares such a name with `@readonly`, the order of the paths decides which definition is first. `Unit` has one value, and `Never` has none. The value checker assigns text to `String`, numbers to `Number`, booleans to `Boolean` and lists to `Array<T>` for the expected element type `T`. An application starts at `Root`: each `fn` literal loads a field of `Root`. The host determines how to represent the values of the built-in entities. In TypeScript the value of `Root` and the value of `Unit` are `null`.

A named entity may take type parameters. A type is a named entity applied to type arguments, such as `Option<Cursor>` or `Array<Number>`, or a type parameter in scope. There is no null and no non-null wrapper: a value that may be absent has the type `Option<T>`, and a list has the type `Array<T>`.

An anonymous entity is a `_` in the type of a selectable declaration, as in `field Foo.Bar to Async<Result<_>>`. A declaration with no `to` clause, for example `field Foo.Bar`, has the type `_`. Exactly one selectable defines the entity: the selectable of that declaration. It has no name, so no other declaration can point at it. Only the host language knows its type, which it takes from the function of the selectable.

`defined_by` is that selectable. The selectable itself belongs to the records whose type matches its parent.

A selectable declaration's parent is a type. The type may name an entity from an entity declaration or from a plugin (`field User.Avatar` where `User` is a type of a GraphQL schema).

## EntityDeclaration

An `EntityDeclaration` adds a named entity. The iso keyword decides its shape: `entity` declares an opaque entity, which has a type of the host language; `struct` declares a wrapper of one type or a record of keys; `enum` declares a list of variants, each with or without a payload of one type. A variant that declares no payload has a payload of type `Unit`. A declaration may write type parameters after its name. The type in parentheses of a wrapper comes next. The parser then accepts an optional directive list, before the braces of a record or an enum; validation accepts `@description`, `@readonly` and `@source` there, `@provided` on an `entity` and `@unwrappable` on an `enum`. The description appears on hover at the declaration and uses of the type. A variant and a key of a record can each end with directives, and their description appears on hover at the declaration and at the uses of the name. A named entity that a plugin provides is not an entity declaration. GraphQL `type User` and `scalar ID` are not this form.

```rust
struct EntityDeclaration {
    name: WithSpan<EntityNameWrapper>,
    type_parameters: Option<Result<WithSpan<TypeParameterList>, ()>>,
    directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    /// `None` for `entity`, which has no payload.
    body: Option<Result<WithSpan<EntityBody>, MissingBody>>,
}

enum EntityBody {
    /// `(String)` after `struct Cursor`
    Wrapper(WrappedType),
    /// `{ from: Number, to: Number }` after `struct Range`
    Record(RecordDeclaration),
    /// `{ Compact, Full }` after `enum Size`
    Enum(VariantList),
}
```

```iso
entity Friend
```

```iso
struct Cursor(String)
```

```iso
struct Page<T> { items: Array<T>, next: Option<Cursor> }
```

```iso
enum Size { Compact, Full }
```

```iso
struct Term {
  id: TermId @id
  president: President
}
```

Each literal defines a named entity. A selectable declaration can point at one with `to Friend` or `to Page<Number>`. Anonymous entities are not produced by an entity declaration. They are produced by a selectable declaration with no `to` or with a `_` after `to`.

The directive `@id` after the type of a key states that the key is the ID of the record. A struct has at most one key with `@id`. For an ID with several parts, the type of that key is a struct. The function of a field on the struct receives the ID as `self`. See “Arguments”.

### Comments

In a `.iso` file, `// text` to the end of the line and `/* text */` are comments, as in TypeScript. A block comment can span lines, and block comments do not nest.

```iso
// The people of the application.
struct User {
  name: String
}

/* A user has one address. */
struct Address(String) // A postal address.
```

A comment stands before, between or after the declarations. It belongs to none of them, and it has no meaning for the compiler. A comment inside a declaration is an error. In a literal of a TypeScript file, a comment can stand only in front of a top-level `fn`. A description documents a declaration or one of its parts, and the editor shows it.

## Selectable

A selectable is a named pointer from the records of a type to a value of a type. The project declares some. A compiler plugin can provide others.

```rust
struct Selectable {
    parent_type_parameters: Vec<TypeParameterName>,
    parent: IsoType,
    name: SelectableName,
    type_parameters: Vec<TypeParameterName>,
    parameters: Vec<Parameter>,
    target: FieldType,
}

/// The type after `to`.
enum FieldType {
    /// `Friend` or `Async<Result<_>>`
    Entity(EntityType<FieldType>),
    Parameter(TypeParameterName),
    /// `_`, and the type of a declaration with no `to`: the anonymous entity
    /// that the selectable defines.
    Opaque(AnonymousEntity),
}
```

The parent is a type in which each parent type parameter stands for any type. `field<T> Page<T>.contains` is on every `Page`, `field Page<Number>.sum` only on a `Page<Number>`, and `field<T> T.describe` on every type. The type parameters after `field` come from the record's type. The type parameters after the name come from each selection.

A selectable is identified by its parent and its name. Two selectables with one name are allowed when no record type can match both parents: `field Option<Cursor>.after` and `field Option<Range>.after` are two selectables. Two selectables whose parents one record type can match follow the first-definition rule of "Sources": `field<T> T.describe` and `field User.describe` both match `User`, so the later declaration is an error. Every selection resolves at compile time to exactly one selectable.

Nested selections under a selection of this selectable are selections on its target, with the type parameters replaced by the types that the selection resolved.

### Members of a struct

A member of a struct is a selectable. `struct Term { number: Number, president: President }` has the selectables `Term.number` and `Term.president`, without a `field` for either.

```ts
export const Card = iso(`
  field Term.Card => {
    number
    president { name }
  }
`)(({ data }) => …);
```

The parent of a member is the struct with its own type parameters: `node` of `struct Edge<T> { node: T }` is on `Edge<T>`, and on an `Edge<Term>` its value is a `Term`. A member has no type parameters of its own and no parameters. It has the same step in the plan as a `field` with `to`, and the runtime provides the function of this step. The target of a member is its type.

- Without a selection set, the reader receives the value of the member as it is in the record.
- With a selection set, the reader receives the object of the selected fields, constructed on the value of the member.
- When the value of the member is a list, each item is a record. With a selection set, the reader receives a `ReadonlyArray` with the object for each record, in the order of the items. For a list of lists, each item of the inner lists is a record. The type of `node` on an `Edge<Array<Term>>` is a list too. In a `field<T> Edge<T>`, the type of `node` is `T`, so braces after it are on the whole value, also when that value is a list. A field with `to` and the payload of a variant work in the same way.

The two definitions of a name can have different parents. With the struct above, `field<T> T.number` is a second definition of `Term.number`, because a `Term` also matches `T`.

The value of a struct without braces, such as `struct Name(String)`, has no members. The variants of an enum are selected with `when` and `match`.

## SelectableDeclaration

A `SelectableDeclaration` adds a selectable. The iso keyword is `field`. A selectable that a plugin provides is not a selectable declaration. A GraphQL field is not this form.

Every selectable declaration produces exactly one selectable. Not every selectable comes from a selectable declaration.

```rust
struct SelectableDeclaration {
    parent_type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    parent_type: WithSpan<TypeAnnotation>,
    name: WithSpan<SelectableNameWrapper>,
    type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    target_type: Option<Result<WithSpan<TargetType>, ()>>,
    directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    unwraps: Vec<WithSpan<Unwrap>>,
    selection_set: Option<WithSpan<SelectionSet>>,
}

struct VariableDeclaration {
    name: WithSpan<VariableNameWrapper>,
    type_: WithSpan<TypeAnnotation>,
    directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

A list of the parse holds a slot per item, and a slot that did not parse is an error of the parse; the readers of a declaration read the slots that parsed.

If `target_type` is `None`, the declaration creates an anonymous entity and a selectable whose target is that entity. If it is `Some(Ok(type))`, the declaration creates a selectable whose target is that type, and one anonymous entity for each `_` in it. It is `Some(Err(()))` if the text after `to` did not parse.

The selection set, when present, selects selectables of the parent. It is what the declaration reads. It does not declare selectables of the target. `unwraps` holds the unwraps of the selection set, such as the `Async*` in `field Pet.PetCard => Async* { name }`. The unwraps before a selection, such as the `Async*` in `Async* name`, are in the `SelectionItem::Unwrapped` of this selection. The validation, references and rename read both.

An iso selectable declaration with no `to`:

```ts
export const Avatar = iso(`
  field User.Avatar => {
    name
    avatarUrl
  }
`)(({ data }) => …);
```

This creates an anonymous entity and the selectable `User.Avatar` pointing at it. The selection set `{ name, avatarUrl }` selects `User.name` and `User.avatarUrl`. Those are inputs the declaration reads from `User`. The anonymous entity is the result of `Avatar`.

An iso selectable declaration with `to`:

```ts
export const bestFriend = iso(`
  field User.bestFriend to User => {
    friends {
      id
    }
  }
`)(({ data }) => …);
```

This creates the selectable `User.bestFriend` whose target is `User`. The selection set selects selectables of the parent `User`. It is how the declaration computes which `User` to point at.

## Arguments

A selectable has parameters. A selection passes arguments to a selectable. A directive also takes arguments.

```rust
struct Parameter {
    name: VariableName,
    type_: IsoType,
}

enum NonConstantValue {
    Variable(VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Number(NumberValue),
    Boolean(BooleanValue),
    /// `[1, 2]`
    List(ListLiteral),
    /// `Cursor("a")` or `Range { from: 1, to: 2 }`
    Entity(Box<EntityValue>),
    /// `Size.Compact` or `Option.Some(5)`
    Variant(Box<VariantValue>),
}

struct Directive {
    name: DirectiveName,
    arguments: Vec<NonConstantValue>,
}
```

A parameter is a name and a type. A selectable declaration writes it as `name: Type`: `field Root.HomePage(id: Id<User>)` defines `id` of type `Id<User>`. Directives can follow the type. The description of a parameter, given by `@description`, appears on hover at the parameter, at the uses of the variable, at the name of the field and at each argument that a selection passes for the parameter. A GraphQL field writes a parameter as `id: ID!`. [The design of the GraphQL plugin](https://github.com/isographlabs/isograph/blob/i2/refactors/pending/graphql-plugin.md) says how it maps a GraphQL type to an iso type. A selection passes an argument for each parameter without `@global`, in the order of the parameters.

An argument is a value. The first argument of a selection is passed to the first parameter of the selectable without `@global`, the second to the second, and so on. A value is a variable, a literal, a list, or a value of a struct or enum, built-in or declared. A variable names a parameter of the enclosing selectable declaration or `fn`. Isograph checks each argument against the parameter's type, with the parent's type parameters, bound by the record type, and the selection's type arguments substituted, before the host language runs. The host language receives the checked value as data with the shape of its type.

`user(id)` passes the variable `id` to the first parameter of `Root.user`. `paint(Size.Compact)` passes a variant of `enum Size`.

In TypeScript a record has just its declared keys. A record may declare `kind`. A wrapper declared with `String`, `Number` or `Boolean` uses the primitive directly. Other wrappers have one property, `value`. The declaration determines the representation, so `Box<Number>(1)` for `struct Box<T>(T)` gives the field `{ value: 1 }`. Every struct and every generic enum carries a nominal brand in its TypeScript type.

Each enum variant has a qualified `kind` and a `value`. The field receives `{ kind: 'Size.Compact', value: null }` for `Size.Compact`, which declares no payload, and `{ kind: 'Option.Some', value: 5 }` for `Option.Some(5)`. In iso the value of a variant that declares no payload is written without one, as `Size.Compact`. A variant that declares the payload `Unit`, as in `enum Size { Compact(Unit) }`, takes one value. An empty enum has type `{ readonly kind: 'E'; readonly value: never }` for an enum named `E`.

A field's function receives one object, `{ data, parameters, self }`. `parameters` is an object that holds each of the field's arguments under the name of its parameter, so the function of `field User.Avatar(size: Number)` can be written `({ data, parameters: { size } }) => ...`. A field without parameters receives an empty object.

The parent of the declaration decides what `self` is:

- The parent is a struct with an `@id` key. `self` is the value of that key. The function of `field Term.Card` receives a `TermId`. A function that needs another member of the struct selects it and reads it from `data`.
- The parent is a type without an ID, such as `String`, `Option<Term>`, a wrapper or a struct without `@id`. `self` is the record itself. The `self` of a field on `Root` or on `Unit` is `null`.
- The parent is a type parameter, as in `field<T> T.label`. `self` is the record itself, and its type is `unknown`, because `T` can be any type. For a record of the type `Root` or `Unit`, the value is `null`.

The step of a field in the plan names the key as `selfKey: 'id'`. `selfKey: null` passes the record.

`data` is the object of the declaration's selection set. It is `null` when the declaration has no selection set. The runtime puts no cell around the object of a selection set. A value in the object can be a cell, such as the value of a field whose function returns `createCell(…)`.

A directive takes arguments in the same way as a selection. `@name(true)` passes `true` to the first parameter of the directive. The compiler defines the parameters of each directive, and validation checks the arguments like the arguments of a selection. `@disposable`, `@global`, `@id`, `@provided`, `@readonly` and `@unwrappable` have no parameters. `@source(file, position)` says where a declaration comes from: `file` is a path relative to the config directory, and `position` is an `Option<SourcePosition>`. For example, `@source("schema.graphql", Option.None)` names only the file. Go to definition on a use of a name leads to its declaration in iso, and go to definition on the name in the declaration leads to the place that its own `@source` gives. The arguments are constants for now: a variable in a directive is an error. Directives may accept variables later. The iso parser records every directive list as written. Validation accepts `@disposable` on a `field` declaration and `@id` on a key of a record. It accepts `@description` on a `field`, `entity`, `struct` or `enum` declaration, on a key of a record, on a variant of an enum and on a parameter. It accepts `@global` on a parameter whose type contains no type parameter. Such a parameter is a global of each page that reaches it, and a page is a top-level `fn`. A field and a top-level `fn` reach their own parameters, those of each `fn` in their selection sets, and those of the fields that they select, at any depth. A field or a `fn` can reach only one type for each global, also if no page reaches the field. The app passes the value where it starts a page, and the functions of the fields receive it unchanged. A selection does not pass it, and the caller of a `fn` does not pass it as an argument. Validation accepts `@source` on a `field`, `entity`, `struct` or `enum` declaration and on a variant of an enum. It accepts `@unwrappable` on an `enum` declaration with one type parameter and two variants. The payload of one variant is the type parameter, and the payload of the other one does not contain it. The enum can then be an unwrap. It accepts `@readonly` on an `entity`, `struct` or `enum` declaration. A rename that would change a declaration with this directive is refused. Formatting still changes the declaration. The declarations in `built_ins.iso`, the generated file that declares the built-in entities, have the directive. Validation accepts `@provided` on an `entity` declaration. The directive says that the code that a `.iso` file cannot contain comes from somewhere else. For an `entity`, this code is its type, and the host language provides it. The host language provides a type for `String`, `Number`, `Boolean`, `Array`, `Cell`, `InfalliblePromise`, `Root` and `Unit`, and the directive is an error on any other `entity`. An `entity` in a `.iso` file without the directive is an error, because nothing gives its type. The directive is also an error in an iso call, which already gives the type. Validation accepts no directive on a `fn` declaration or on a selection. A directive can be in a list once, and the order of a list has no meaning.

`@description("The width in pixels.")` gives the description of the declaration, key, variant or parameter that it is on. Its parameter is `text: String`. A mistake in `@description` is an error in the project, and the item then has no description. Its type and its other directives do not depend on the description.

## Selection

A selection reads a selectable, selects on an enum variant or groups selections of the current record. A field selection writes one type argument for each of the selectable's own type parameters, and passes arguments to it.

```rust
struct Selection {
    selectable: Selectable,
    type_arguments: Vec<IsoType>,
    arguments: Vec<NonConstantValue>,
    selection_set: Option<SelectionSet>,
}
```

`name` in `{ name }` is a selection of `User.name` with no arguments. `friends { name }` is a selection of `User.friends` with a nested selection set on `User`. `user(id)` is a selection of `Root.user` with one argument, the variable `id`. `printId<User>(id)` is a selection of `Root.printId` whose own type parameter is `User`.

### Variant selections

For an `Option<User>` record, the reader can select a field on the option and fields on its payload together.

```ts
export const Profile = iso(`
  field Option<User>.Profile => {
    displayName
    when Some { name }
    missing: when None {}
  }
`)(({ data }) => …);
```

The reader always gets all three keys. With `Option.Some`, `Some` contains the selected fields of the user and `missing` is `null`. With `Option.None`, `Some` is `null` and `missing` is `{}`. Only the active variant constructs fields. The reader gets the selected object even when the selection set is empty.

The payload of a variant that declares none has type `Unit`, so its selection set selects fields of `Unit`:

```ts
export const EmptyState = iso(`
  field Unit.EmptyState
`)(() => …);
```

```ts
export const Card = iso(`
  field Option<User>.Card => {
    when Some { name }
    when None { EmptyState }
  }
`)(({ data }) => …);
```

The function of `Unit.EmptyState` receives `null` as `self`. A field on every type, such as `field<T> T.describe`, can be selected there too. An arm of a `match` follows the same rules, and its value is the object of its selection set: `{ kind: 'Option.None', value: {} }` for `None => {}`.

The parser recognizes `when` before a variant name in the same selection. A field can still be named `when`. The variant name supplies the default alias. A field and a variant can have the same name if the reader gives them different aliases.

## SelectionSet

A selection set is a namespace of aliases. Each selection in it has an alias, which is the name under which the reader reads the value of the selection. The alias is the one that the selection writes, as `friend` in `friend: bestFriend`, or else the name of the selectable or variant. No two selections of one selection set have the same alias, so a selection set is a map from alias to selection.

```rust
struct SelectionSet {
    selections: BTreeMap<SelectionName, SelectionItem>,
}
```

The order in which a literal writes its selections has no meaning. `{ b, a }` and `{ a, b }` are the same selection set, and everything that the compiler writes is a function of this map.

In the code, this type is `ReaderSelectionSet` in `isograph_compiler`, and the selection that it holds is `ReaderSelectionItem`. The parser also has a type named `SelectionSet`, in `isograph_parser`. The parser's type is the selection set as the literal writes it. It is a list in written order, and it can hold two selections under one alias and a selection that did not parse. The formatter, hover, semantic tokens and the spans of errors read the parser's type. Two selections under one alias are a validation error. The reader keeps the first selection of each alias, and validation reports each later one.

A selectable declaration may have a selection set on its parent type. A selection may have a nested selection set on the target of its selectable, with the type parameters replaced.

A selection can also be a selection set on the current record, under an alias: `details: { name }`. The alias is required, because there is no name to use in its place. Its selections belong to the current record, so a field selected inside and outside the braces with equal arguments is constructed once, and the rule about a field's own value applies inside the braces. The braces are a namespace of aliases of their own.

The selection set of a selectable declaration may select that selectable inside a nested selection set. `User.Card` may select `friend { Card }`. The nested selection set is on the type after `to` of `User.friend`, without the layers that an unwrap removes and with the type parameters replaced, so its selections are read on another record. A selectable declaration may not need its own value on the same record. `User.a` with the selection set `{ b }` and `User.b` with the selection set `{ a }` are an error, and so is any longer chain of selection sets that leads back to the selectable on the same record. A selection after `fn() =>` does not count as part of a chain, because it runs later, when the component calls the function.

In TypeScript, the function of a field that selects itself needs a return type annotation when the type of one of its return expressions depends on the field's own value. TypeScript infers the output type of a field from its function, so without the annotation `tsc` reports TS7024 on the function. When several fields select each other, an annotation on one of the functions is enough.

## `fn`

A literal that starts with `fn` is an anonymous field on `Root`: declared parameters and a selection. The parentheses are required when there are no parameters. It has no name and no function of its own. Its value is the value of its selection.

```rust
struct Loadable {
    type_parameters: Vec<TypeParameterName>,
    parameters: Vec<Parameter>,
    selection: SelectionItem,
}
```

```ts
const loadHomePage = iso(`fn() => HomePage`);
```

```ts
const loadUserPage = iso(`fn(id: UserId) => UserPage(id)`);
```

```ts
const loadPrintedId = iso(`fn(id: UserId) => printId<User>(id)`);
```

```ts
const loadUserAndSettings = iso(`
  fn(id: UserId) => {
    user(id) {
      name
    }
    settings
  }
`);
```

The value of the last one is an object with `user` and `settings`.

Comments can stand in front of the `fn`:

```ts
const loadGalleryPage = iso(`
  // The page of one term.
  fn(termId: TermId) => GalleryPage(termId)
`);
```

A comment is a part of the text of the literal, as spaces are. The overload of `iso` for the literal has the comment, and two literals that differ only in a comment have two generated files.

A `fn` can declare type parameters, as in `fn<T>(record: T) => at<T>(record) { describe }`. The caller of the function supplies them.

A `fn` literal gives the application a function. Its first argument is the object of globals, and one argument for each parameter without `@global` follows. The object has one property for each global of the page, with the name and the type of the parameter. It is `{}` for a page without a global. A call constructs the selection on the one value of `Root`, which the generated code supplies, and returns the value and a cleanup. Each call constructs everything. Every argument of the selection is written, and every parameter is used.

A record of another type is reached through a selectable on `Root`, such as `field Root.user(id: UserId) to User`. The function of that selectable supplies the record. An application that already holds a record passes it as an argument.

A `fn` literal is not a selectable, because no selection can name it.

`fn` also stands inside a field, in front of a selected field or a set:

```text
field Root.Page => {
  fn(id: UserId) => user(id)
}
```

The value of the selection is a function with one argument for each parameter without `@global`. It takes no globals, because its plan runs with those of the page. Each call constructs the selection on the record of the enclosing selection set and returns the value and a cleanup, which the caller owns. The function can be called until the values of the enclosing selection set are cleaned up. A later call, for example in a promise callback, throws an error. The cleanup of the enclosing selection set also cleans up the calls that are still open. It cleans up its values and these calls in reverse order of construction. If the caller then runs the cleanup of such a call, nothing happens. The function can declare type parameters of its own, as in `get: fn<U>(key: U) => get<U>(key)`, and its selection can use those of the field.

The function captures the variables of the field that the selection uses. It also captures the value of each field that it selects, if this value is already constructed on the record: the value of the same field, with equal arguments and an equal selection set. A call reads the captured values and constructs the others.

```ts
export const FunFact = iso(`
  field President.FunFact => {
    name
    loadFunFact: fn() => {
      name
      funFact
    }
  }
`)(({ data }) => …);
```

A call of `loadFunFact` constructs only `funFact`. The cleanup that the call returns does not clean up `name`, because `name` belongs to the enclosing selection set. The result of a call contains values of the enclosing selection set, so it can be used only until those values are cleaned up.

A call does not construct a field again that the `fn` selects itself and that is already constructed with equal arguments and an equal selection set, also if its request failed. A field whose request can be sent again therefore returns a function that sends it, next to a cell that holds the latest request.

A field that only another field in the `fn` selects is not captured, so each call constructs it. If the `fn` reads a field with another selection set than the enclosing one, each call constructs the field again. A field with an argument that uses a parameter of the `fn` is not captured. The fields under `when` are not captured. A value that only a `fn` inside the `fn` needs is not captured either, so each call of the inner `fn` constructs it. A field that reads the `fn` is not captured. In `field President.Card => { load: fn() => { Card } }`, each call of `load` constructs a new `Card`. If `A` selects a `fn` that selects `B` and `B` selects a `fn` that selects `A`, only the `fn` captures that is reached first when each selection set is read in the order of its aliases, not in the order of the source.

A plugin of the compiler can add steps to the plan of a `fn` and to every plan below it: the plans of the records of each selected field with `to`, of each selected member of a struct and of each variant. The compiler asks each plugin in the config once about each distinct plan of a `fn`. A `fn` in a selection set is not below the `fn` around it. The compiler asks about it separately. The plugin can read the plan and the plans below it. These plans do not contain the steps that plugins add. A plan can be below itself.

The compiler gives the plugin a list of these plans, which starts with the plan of the `fn`. For each step of a plan, the list has the index of the plan of the records of that step. The plugin returns each new step with two indexes: the index in the list of the plan that gets the step, and the index of a step in that plan, without the steps that plugins add. The new step runs before the step with this index, or last if there is no step with this index. New steps with the same index in the same plan run in the order of the plugins in the compiler. The cleanups run in the reverse order. If equal steps are in several plans below the `fn`, the plan of their records is in the list once and gets the added steps everywhere. An added step calls a function from a generated file of the plugin. It constructs no field, so the plugin does not define one for it. The plugin gives the function, the arguments, and the globals with their types. With the steps for the plan of a `fn`, it returns the generated files that they need. The function receives the record of the plan as `self`. The compile fails if an added step needs a global that has another type in the same `fn`. The compiler does not check the types of the arguments, and it does not check that the types of the globals exist. The globals of added steps are in the first argument of the `fn`. An added step does not change what the other steps read or the value of the `fn`, and no other step reads its value.

In a selection, `fn` is the keyword only if a `=>` follows it, directly or after type parameters and parentheses. Otherwise it is the name of a field.

## Example

The project declares every selectable, and every entity except the built-in `Root`:

```iso
entity User
```

```ts
export const viewer = iso(`
  field Root.viewer to User
`)(() => …);
```

```ts
export const name = iso(`
  field User.name
`)(({ self }) => …);
```

```ts
export const Avatar = iso(`
  field User.Avatar => {
    name
  }
`)(({ data }) => …);
```

```ts
export const HomePage = iso(`
  field Root.HomePage => {
    viewer {
      Avatar
    }
  }
`)(({ data }) => …);
```

```ts
const loadHomePage = iso(`fn() => HomePage`);
```

Named entities: `User`, and the built-in `Root`.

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

`fn` literal: no parameters, and the selection `HomePage` of `Root.HomePage`.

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
```

In-project iso:

```ts
export const Avatar = iso(`
  field User.Avatar => {
    name
  }
`)(({ data }) => …);
```

```ts
export const HomePage = iso(`
  field Root.HomePage(id: String) => {
    user(id) {
      when Some {
        Avatar
        friends {
          name
        }
      }
    }
  }
`)(({ data }) => …);
```

```ts
const loadHomePage = iso(`fn(id: String) => HomePage(id)`);
```

Named entities the plugin provides: `User`. `Option`, `String` and `Root` are built-in entities, and the scalar `ID` is `String`.

Anonymous entities from in-project selectable declarations: the result of `User.Avatar`, the result of `Root.HomePage`. Each has one incoming selectable.

Selectables the plugin provides:

```text
Root.user        ->  Option<User>
User.id          ->  String
User.name        ->  String
User.friends     ->  Array<User>
```

Each field of the query type is a selectable on `Root`. The query type is also an entity with the same fields. An object type with the field `id: ID!` is a struct, and another one is opaque. A GraphQL type that can be null is an `Option`. A list, such as `[User!]!`, is an `Array`, and a selection set on it applies to each item. [The design of the GraphQL plugin](https://github.com/isographlabs/isograph/blob/i2/refactors/pending/graphql-plugin.md) states the whole mapping.

Selectables from in-project declarations:

```text
User.Avatar      ->  Avatar anonymous entity
Root.HomePage    ->  HomePage anonymous entity
```

`Root.user` and `Root.HomePage` each have the parameter `id: String`.

Selections inside `User.Avatar`: `name`.

Selections inside `Root.HomePage`: `user(id) { when Some { Avatar, friends { name } } }`. `user(id)` is a selection of `Root.user` whose argument is the variable `id`, which names HomePage's parameter `id`. Its nested set is on `Option<User>`, and `when Some` selects on the `User` in it. `Avatar` is a selection of `User.Avatar` with no arguments and no nested set. `friends { name }` is a selection of `User.friends` with a nested set on each `User` in the list.

`fn` literal: the parameter `id: String`, and the selection `HomePage(id)` of `Root.HomePage`, whose argument is the variable `id`.
