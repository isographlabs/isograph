# Iso types

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid.

The cases are [iso-types-examples.md](iso-types-examples.md), and every example there is a test. The algorithms are [iso-types-algorithms.md](iso-types-algorithms.md). The iso syntax is parsed by `isograph_parser` (#1224), described in [iso-types-integration.md](iso-types-integration.md).

The checks run in `isograph_compiler` as memos and plain functions over the parse of each literal, as i2 already checks entities, fields and selections. Each memo is keyed by the name that answers its question, and each error is found by walking the literal that holds it. `iso_types` and `iso_types_typescript` hold what depends on neither the parser nor pico: resolved types, matching and unification of parents, parent keys, the number checks and the TypeScript conversion. "Where the checks run" gives the memos and the reasons, and "Changes to #1203 to #1207" lists every change to the pushed PRs, whose `iso_types` validates a whole project in `validate_declarations` and `validate_fields`. That whole-project API is replaced by this doc and is not described as current anywhere in it.

The code is #1203, which declares the types, the memos and the functions below with `todo!()` bodies and adds their tests, and #1205, #1206 and #1207, which implement the entities, the type resolution and the value check, then the fields, the selections and the argument check, then the TypeScript conversion. Each test of #1203 that reaches a `todo!()` body is marked `#[should_panic(expected = "not yet implemented")]`, and each implementing commit removes the mark from exactly the tests that its code makes pass, so every commit of the stack passes `cargo test --workspace` and CI.

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Crates

- `crates/iso_types` holds the interned names, the resolved type `IsoType`, the shape of an entity, the application of a type head to its arguments, substitution, the one-way matching of a parent against a record type, the unification of two parents, the parent key of a field, and the checks of a number's text against `Number`. Every function in it is a plain function over these values. It depends on `intern`, `string_key_newtype`, `serde`, `prelude`, `derive_more`, `nonempty` and `thiserror`. It depends on neither pico nor `isograph_parser`, and it has no spans, no source text and no TypeScript.
- `crates/iso_types_typescript` converts a type, an entity and a field's parameters to structured TypeScript, and holds the JavaScript value data that a plan carries. Each result has a `Display` that prints it, and `Display` is the only printer. It depends on `iso_types`, `derive_more`, `nonempty` and `prelude`.
- `crates/isograph_compiler` holds the memos and the functions that read the parse: the entity memos (`entity_declaration.rs`), the resolution of a type (`resolve_type.rs`), the field memos (`field_declaration.rs`), the value check and the lowering of a value to JavaScript data (`check_value.rs`), the resolution of selections and entrypoints and the argument check (`resolve_selection.rs`), and the errors of a file (`iso_type_errors.rs`).
- `crates/iso_types_tests` is removed. Its tests are tests of the compiler's memos through a test database, and of the two iso crates (see "Tests").

As upstream does, every name that can repeat is interned. `iso_types` defines its names with `string_key_newtype!` and depends on `intern`, `string_key_newtype` and `serde` for them. `common_lang_types` defines no second version of these names: it depends on `iso_types` and re-exports each under the name that the compiler uses (`FieldName` as `SelectableName`, `RecordKey` as `ValueKeyName`, `StringLiteral` as `StringLiteralValue`), so one concept has one type and no code converts between two. `crates/prelude/src/postfix_constructors.rs` lists both iso crates in `RUST_ROOTS`.

A type derives `Ord` or `Hash` in the PR whose code first orders or hashes it. A memo key derives `Hash` (`SelectableKey`, `EntityName`), and an `IsoType` gains `Hash` and `Ord` in the PR of PRs 1 to 9 that keys a memo or a map by it.

## Where the checks run

Upstream builds one map of every client field declaration from every literal, `client_selectable_declaration_map_from_iso_literals` (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:23-87`), which iterates `db.get_iso_literals().tracked()` and `parse_iso_literal_in_source` and keeps the first declaration of each `(EntityName, SelectableName)` with a diagnostic on each later one (`:158-176`). A per-key memo reads one entry of that map, `client_selectable_declaration` (`:89-99`), and the processing of one declaration is a memo keyed by its interned declaration, `add_client_scalar_selectable_to_entity(db, MemoRef<ClientFieldDeclaration>)` (`../isograph/crates/isograph_schema/src/process_client_field_declaration.rs:167-171`). Upstream's diagnostics carry an embedded location (`../isograph/crates/common_lang_types/src/location.rs:30-35`), and its whole-schema validation is the memo `validate_entire_schema` (`../isograph/crates/isograph_schema/src/validate.rs:31-37`).

i2 keys its schema memos by name and reads the parse through the per-literal memos. `source_entity_definitions(db, client, entity_name)` (`crates/isograph_compiler/src/schema.rs`) walks `source_iso_literal_items` and returns the location of every definition of the name, and `field_declaration(db, client, field)` (`crates/isograph_compiler/src/field_declaration.rs`) returns a copy of the parse of the first declaration of a field. A later memo reads one part of that copy: `field_argument_definitions` reads the parameter list. `iso_literal_validation_errors_in_file(db, client, path)` (`crates/isograph_compiler/src/validation.rs`) walks each literal of a file and calls those memos, so each error holds the span of its node in the literal, and `LiteralSpan::in_file` places it in the file.

Held: the iso type checks follow i2's pattern. They add no pico source and no type that copies the parse. The memos read the parser's AST through `entity_declaration` and `field_declaration`, which return the parse of the first declaration of a name or a key, and each memo is keyed by `EntityName`, `SelectableName` or `SelectableKey`. A memo returns an owned value, and a function whose result borrows a memo's result is a plain function (pico.md, "Memos return owned values; borrows are plain functions"). The deviation from upstream is the walk of every literal in each per-name memo in place of one map; open question 1 holds it and gives the cost.

```text
entity_declaration(name)                    the parse of the first declaration of the name
  -> source_iso_literal_items
named_type_head(name)                       a built-in head, or the arity of the first declaration
  -> entity_declaration(name)
entity_dependencies(name)                   an error of its own, or the declared entities that its types name
  -> entity_declaration(name)
  -> named_type_head(each name in its types)
entity_validity(name)                       whether an entity reachable from the name has an error of its own
  -> entity_dependencies(each reachable name)
entity_shape(name)                          the type parameters and the shape of a valid entity
  -> entity_declaration(name), entity_validity(name)
  -> named_type_head + entity_validity of each name in its types

fields_named(name)                          every field declaration of the name, its parent, its key and its overlaps
  -> source_iso_literal_items
  -> named_type_head + entity_validity of each name in each parent
field_declaration(key)                      the parse of the first declaration of the key
  -> fields_named(key.selectable), source_iso_literal_items
field_type_parameters(key), field_argument_definitions(key), selectable_kind(key)
  -> field_declaration(key), and for a type, named_type_head + entity_validity
field_validity(key), field_scope(key)
  -> the part memos of the key, fields_named(key.selectable)
field_selection_checks(key)                 the resolution of each selection of the field's selection set
  -> field_declaration(key), field_scope(key), fields_named of each selected name,
     the part memos of each selected key, entity_shape of each value's type

iso_type_errors_in_file(path)               every iso type error of the literals of the file, at its span
  -> parsed_iso_literals_in_file(path), and the memos above
```

A part of a literal that did not parse affects only the memos that read that part. `named_type_head` reads the type parameter list of a declaration and not its body, `fields_named` reads a field's parent and the type parameter list after `field`, and `field_argument_definitions` reads the parameter list. A field whose type after `to` did not parse keeps its key, its parent and its parameters: `fields_named` lists it with its key, its overlaps are checked, its parameter types are checked, its selection set is checked when its scope resolves, and go to definition finds it from a selection of its name. A memo that answers whether a whole declaration is valid (`entity_validity`, `field_validity`) reads every part, so a parse error anywhere in the declaration makes it invalid.

Locations. Two options:

- Option 1: an opaque location type `L` that the core carries in its input and hands back on each error. The core then has an input type per declaration that holds the parts and their `L`, which is a copy of the parse.
- Option 2: the functions that find errors walk the parse of the literal, so each error is `WithSpan<T>` with the span of its node in the literal, and a related location is a `DefinitionLocation`. The core never sees a location, because the functions that read spans are in the compiler.

Held: 2, which needs no `L`. `entity_declaration` and `field_declaration` return a parse, whose spans are relative to the literal, and `fields_named` holds the `DefinitionLocation` of each declaration, so an edit that moves a node changes them. The memos that read them (`named_type_head`, `entity_validity`, `entity_shape`, `field_validity`, `field_scope`, `field_type_parameters`, and `field_argument_definitions` and `selectable_kind` on success) hold no span, so they re-invoke, their results are `==`, and their readers do not re-invoke. An error value holds the spans of the literal that it is in. The related location of `Redeclared` and of `Overlap` is the `DefinitionLocation` of the earlier declaration's name, which `source_entity_definitions` and `fields_named` compute from `IsoLiteralStartIndex` and the name's span, as E1 does.

Recursion. A declaration may name itself and later declarations (`struct Path { parent: Option<Path> }`), so the validity of an entity cannot be a memo that reads the validity of each entity that it names: pico panics on a cycle. `entity_dependencies` reads only the arity of each name that its types name (`named_type_head`), which reads only the type parameter list, and `entity_validity` walks the graph of `entity_dependencies` with a set of visited names inside one body. No memo reads itself. An entity is invalid when an entity reachable from it through the names in its types, itself included, has an error of its own, which is the set that the fixpoint of the pushed `validate_declarations` computed by validating the declarations without an error again until none gained an error.

Cost. Each per-name memo walks every literal, as `source_entity_definitions` does, so an edit of any literal re-invokes each per-name memo that a reader has called, and each result that is `==` stops there. `entity_validity` reads one `entity_dependencies` per reachable name.

## Types

```text
// from crates/isograph_parser/src/types.rs, the grammar of a type
type = name , [ "<" , type , { separator , type } , [ separator ] , ">" ] ;
```

The built-in types are `String`, `Boolean`, `Number`, `Array<T>`, and the enums `Option<T>`, `Result<T, E>` and `Never`:

```text
// from crates/iso_types/src/shape.rs, the entities that built_in_enum returns
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
enum Never {}
```

- `Number` is an IEEE double. There is no other number type.
- `Never` is an enum without variants. It has no values, and it is a type like any other: it is not a subtype of anything, and only `Never` fits `Never`.
- There is no `null`, no tuple, no inline union, no inline object type and no literal type.
- A name in a type refers to a type parameter in scope, then to a built-in type, then to a declared entity. A type parameter takes no type arguments.

A type as written is the parser's `TypeAnnotation`, a name and its type arguments:

```rust
// from crates/isograph_parser/src/types.rs
pub struct TypeAnnotation {
    pub name: WithSpan<EntityNameWrapper>,
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}

pub struct TypeArgumentList {
    pub slots:
        NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}
```

A resolved type is an `IsoType`:

```rust
// from crates/iso_types/src/iso_type.rs
/// A type whose names all refer to the built-in types, to entities, each
/// with the number of type arguments that it takes, or to type parameters
/// in scope. Printed in the syntax of an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind;

    /// `head` applied to `arguments`, in order. `Err` when `head` takes
    /// another number of type arguments.
    pub fn apply(
        head: TypeHead,
        arguments: Vec<IsoType>,
    ) -> Result<IsoType, ArgumentCountMismatch>;

    /// `self` with each type parameter that `substitution` holds replaced
    /// by its type. A type parameter that it does not hold stays.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType;
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeKind {
    #[display("String")]
    String,
    #[display("Number")]
    Number,
    #[display("Boolean")]
    Boolean,
    #[display("Array<{_0}>")]
    Array(Box<IsoType>),
    /// A declared entity, `Option`, `Result` or `Never`.
    #[display("{_0}")]
    Entity(EntityType),
    #[display("{_0}")]
    Parameter(TypeParameterName),
}

/// An entity with its type arguments.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType {
    pub(crate) name: EntityName,
    pub(crate) arguments: Vec<IsoType>,
}

impl EntityType {
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}

/// What the outermost name of a type refers to, with the number of type
/// arguments that it takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeHead {
    /// A name that no type parameter in scope has.
    Named(NamedTypeHead),
    /// A type parameter in scope. It takes no type arguments.
    Parameter(TypeParameterName),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedTypeHead {
    String,
    Number,
    Boolean,
    /// Takes 1 type argument.
    Array,
    /// A declared entity, `Option`, `Result` or `Never`.
    Entity(EntityHead),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityHead {
    pub name: EntityName,
    /// The number of type parameters that its declaration writes.
    pub arity: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{name}` takes {}, and this type writes {written}.",
    counted(*expected, "type argument")
)]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}

/// `1 {noun}`, or `{count} {noun}s` for another count.
pub fn counted(count: usize, noun: &str) -> String;
```

`IsoType::apply` is the only constructor of an `IsoType`, so the arity of every name in a type was checked against the head that resolved it. Which head a name refers to is decided in the compiler, which reads the declarations (open question 3). The fields of `IsoType` and `EntityType` are `pub(crate)`, and the compiler and the TypeScript crate read them through `kind`, `name` and `arguments`. Two types are equal when they are the same built-in, the same entity with pairwise equal type arguments, or the same type parameter. Equality is the only relation between types: there is no subtyping, no promotion and no variance. `counted(1, "type argument")` is `1 type argument`, and `counted(2, "type argument")` is `2 type arguments`, so `Array` reports "`Array` takes 1 type argument, and this type writes 0."

The names:

```rust
// from crates/iso_types/src/names.rs
use string_key_newtype::string_key_newtype;

// The name of an entity or of a built-in type, which share one namespace:
// `Cursor` in `struct Cursor(String)`, and `String`.
string_key_newtype!(EntityName);

// A key of a record struct or of a record value: `from` in
// `struct Range { from: Number }` and in `Range { from: 1 }`.
string_key_newtype!(RecordKey);

// The name of a variable: `number` in
// `field Root.president(number: Number)` and in `president(number)`.
string_key_newtype!(VariableName);

// A type parameter of a declaration or of a field, `T` in
// `entity Pair<T, E>` and in `field<T> Page<T>.count`.
string_key_newtype!(TypeParameterName);

// The name of a variant of an enum, `Compact` in
// `enum Size { Compact, Full }`. Scoped to its enum.
string_key_newtype!(VariantName);

// The name of a field, `contains` in `field<T> Page<T>.contains(item: T)`.
string_key_newtype!(FieldName);

// The characters between the quotes of a string, as written, with each
// escape sequence: `say \"hi\"` in `"say \"hi\""`.
string_key_newtype!(StringLiteral);

// The text of a number as written, with its sign: `-0`, `1.5`, `1e10`.
string_key_newtype!(NumberLiteralText);
```

The resolution of a written type is in the compiler, because it walks the parse:

```rust
// new in crates/isograph_compiler/src/resolve_type.rs
/// Why a type or a selection has no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckFailure<TProblem> {
    /// A slot under it did not parse: an `Err` slot, a slot with `extra`, a
    /// wrapped group with `extra`, or a comma without an item. The parse
    /// error is its only error.
    Unparsed,
    Problems(NonEmpty<WithSpan<TProblem>>),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeProblem {
    #[error("{0}")]
    Name(NameProblem),
    #[error("{0}")]
    ArgumentCount(ArgumentCountMismatch),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NameProblem {
    #[error("No type is named `{0}`.")]
    UnknownName(EntityName),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

/// `annotation` with each name resolved to a type parameter of
/// `type_parameters`, then through `lookup`. A name problem is at the name,
/// and an argument count is at the whole annotation.
pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, CheckFailure<TypeProblem>>;

/// Each type of a type argument list, resolved as `resolve_type` resolves
/// one type.
pub(crate) fn resolve_type_arguments(
    lookup: &impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    arguments: &TypeArgumentList,
) -> Result<NonEmpty<IsoType>, CheckFailure<TypeProblem>>;

/// The lookup of every reader of a type outside the validation of a
/// declaration: `named_type_head`, and `InvalidDeclaration` for a declared
/// entity whose `entity_validity` is `Invalid`.
pub(crate) fn type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem> + '_;

/// `named_type_head` alone, which reads no validity.
pub(crate) fn declared_type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem> + '_;

/// `type_lookup`, where an entity is invalid only when an entity with an
/// error of its own is reachable from it without passing `declaration`.
pub(crate) fn type_lookup_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: EntityName,
) -> impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem> + '_;
```

`resolve_type` is the one function that resolves a written type, for every reader: a declaration, a field header, a value's type, a selection's type arguments and an entrypoint's record type. A type with a slot that did not parse is `CheckFailure::Unparsed` and reports nothing else, as decision W of iso-types-integration.md says for the earlier conversion: no check reads text that the user did not write. A type whose name has an error and whose arguments do not resolve reports each of those errors: `struct B(A<Missing>)`, where `A` has an error, reports `InvalidDeclaration` of `A` and `UnknownName` of `Missing`. A type whose name and arguments resolve and whose argument count is wrong reports the count.

## Declarations

```text
// from crates/isograph_parser/src/parse_iso_literal.rs, the grammar of a declaration
declaration     = opaque | struct | enum ;
opaque          = "entity" , name , [ type-parameters ] ;
struct          = "struct" , name , [ type-parameters ] , payload ;
enum            = "enum" , name , [ type-parameters ] , "{" , [ variant , { separator , variant } , [ separator ] ] , "}" ;
type-parameters = "<" , name , { separator , name } , [ separator ] , ">" ;
payload         = "(" , type , ")"                       (* wrapper *)
                | "{" , [ record-keys ] , "}" ;          (* record *)
variant         = name , [ "(" , type , ")" ] ;
record-keys     = name , ":" , type , { separator , name , ":" , type } , [ separator ] ;
```

- Every declaration declares an entity, in one namespace with the built-in types. `entity` is opaque: the host gives its self type. `struct` is a wrapper or a record. `enum` is a list of variants, each a unit or one wrapped type.
- An enum may have no variants. `enum Void {}` is a type with no values, and it is a different type from `Never`.
- A struct needs a payload, so `struct Clock` is a parse error. A variant is not a record, so `enum Shape { Rect { w: Number } }` is a parse error. An opaque entity has no payload, so `entity Clock(Number)` is a parse error.
- A variant is not a type. `struct A(Compact)` does not compile when `Compact` is only a variant.
- A record key is not named `kind`, because the TypeScript object of a record holds its `kind` next to its keys. `struct User { kind: String }` does not compile.
- A declaration may refer to any declaration, itself and later ones included. Recursion needs no rule.
- A type parameter that no payload uses is allowed. `Id<User>` and `Id<Post>` are different types.
- No name is reserved as a keyword: `entity entity` declares an opaque entity named `entity`. Declaring a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result`, `Never`) is an error.

A declaration does not compile when it declares a built-in name, a name declared earlier, a type parameter twice, a type parameter with the name of a type, a record key twice, a record key named `kind` or a variant twice, when one of its types does not resolve, or when a part of it did not parse. A type does not resolve when a name is unknown, when it names a declaration that does not compile, or when the number of type arguments is wrong.

The parse of a declaration is the parser's `EntityDeclaration` (#1224). Every literal whose item parsed is a definition of its name, whether or not a part under the name has a parse error, and the first definition in source order is the definition of the name (E1). The shape of an entity is resolved data in `iso_types`:

```rust
// from crates/iso_types/src/shape.rs
/// The type parameters and the shape of an entity whose declaration has no
/// error, or of a built-in enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) shape: Shape,
}

impl Entity {
    pub fn new(type_parameters: Vec<TypeParameterName>, shape: Shape) -> Entity;
    pub fn type_parameters(&self) -> &[TypeParameterName];
    pub fn shape(&self) -> &Shape;
    /// The shape of `self` with its type parameters replaced by
    /// `arguments`.
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Shape;
}

/// The types in a shape may be the entity's type parameters. Each variant
/// is named after the keyword that declares the shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `entity Clock`. The host gives the self type.
    Entity,
    Struct(Payload),
    /// Each variant, by name, and the type of its payload when it has one.
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key, by name.
    Record(BTreeMap<RecordKey, IsoType>),
}

/// `Option`, `Result` or `Never`, which no literal declares.
pub fn built_in_enum(name: EntityName) -> Option<Entity>;

/// The head of a built-in type: `String`, `Boolean`, `Number`, `Array`,
/// `Option`, `Result` or `Never`.
pub fn built_in_head(name: EntityName) -> Option<NamedTypeHead>;

/// Whether `name` is a built-in type.
pub fn is_built_in(name: EntityName) -> bool;
```

A shape holds its keys and its variants by name, because nothing that reads a shape depends on the order in which the source writes them, and no generated file follows declaration order (AGENTS.md, "Coding standards"). Reordering the keys of a struct or the variants of an enum in its literal gives an `==` shape, so no reader of `entity_shape` re-invokes. The order of a declaration's type parameters, of a field's parameters and of the items of a list is positional: a type argument binds the type parameter at its position, an argument fills the parameter at its position, and a list's items keep their order at run time, so these orders stay as written.

The memos of an entity, keyed by its name:

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs
/// The parse of the first `entity`, `struct` or `enum` declaration of
/// `entity_name`, in source order. `None` when no literal declares it.
#[memo]
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<EntityDeclaration>;

/// What `name` refers to in a type where no type parameter in scope has
/// the name: a built-in type, or the first declaration of the name with
/// the number of slots of its type parameter list. Reads no body and no
/// validity. `None` when no type has the name.
#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<NamedTypeHead>;

/// The entities whose validity the validity of `entity_name` reads.
#[memo]
pub(crate) fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityDependencies;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityDependencies {
    /// The first declaration of the name has an error of its own: a part
    /// did not parse, or `entity_declaration_check` with
    /// `declared_type_lookup` reports a problem.
    OwnError,
    /// Each declared entity that a type of the first declaration names,
    /// built-in names left out. Empty for a built-in name and for a name
    /// that no literal declares.
    Names(BTreeSet<EntityName>),
}

/// `Invalid` when an entity reachable from `entity_name` through
/// `entity_dependencies`, itself included, is `OwnError`.
#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityValidity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityValidity {
    Valid,
    Invalid,
}

/// The walk of `entity_dependencies` from `entity_name` in which each name
/// of `skipped`, `entity_name` included, counts as `Valid`.
/// `entity_validity` passes an empty set, and `type_lookup_without` passes
/// the declaration whose errors it reports.
pub(crate) fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    skipped: &BTreeSet<EntityName>,
) -> EntityValidity;

/// The entity `entity_name`: a built-in enum, or the first declaration of
/// the name with its types resolved through `type_lookup`.
/// `InvalidDeclaration` when its `entity_validity` is `Invalid`, and
/// `UnknownName` when no entity has the name, `String`, `Boolean`,
/// `Number` and `Array` included.
#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<Entity, NameProblem>;
```

`entity_declaration` reads `source_iso_literal_items` as `field_declaration` does, and its result is a copy of the parse, so a memo that reads it does not borrow a literal. `named_type_head` checks the built-in names first, so a literal that declares `Number` never defines what `Number` refers to. `entity_validity_without` is a plain function, because its argument `skipped` is a set that only the errors of one declaration need, and a memo keyed by it would add a derived node per pair of names.

The errors of a declaration come from one plain function, which `entity_dependencies` and the errors of a file both call:

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs
/// Each problem of `declaration`, at the span of its node, with its types
/// resolved through `lookup`, and whether a part of it did not parse. The
/// directive list is not read.
pub(crate) fn entity_declaration_check(
    lookup: &impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem>,
    declaration: &EntityDeclaration,
) -> DeclarationCheck;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclarationCheck {
    pub problems: Vec<WithSpan<DeclarationProblem>>,
    pub parse: PartsParse,
}

/// Whether every slot under a declaration or a field header parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartsParse {
    Parsed,
    Unparsed,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclarationProblem {
    #[error(
        "This name is a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or `Never`) and cannot be declared."
    )]
    ReservedName,
    /// The name of the first declaration of the name.
    #[error("An earlier declaration declares this name.")]
    Redeclared(DefinitionLocation),
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("This declaration declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
    #[error("This enum declares the variant `{0}` more than once.")]
    DuplicateVariant(VariantName),
    #[error("{0}")]
    Type(TypeProblem),
}
```

`ReservedName` and `Redeclared` are on the name, and a declaration that has either has no other error. The errors of a file call `entity_declaration_check` with `type_lookup_without(db, client, name)`, so a type in the declaration of `A` that names `B` has `InvalidDeclaration` when `B` is invalid without passing through `A`: `struct Path { parent: Option<Path>, x: Missing }` reports only `Missing`, and of `struct A { b: B }` and `struct B { a: A, c: C }` with `struct C(Int)`, `A` reports `InvalidDeclaration` of `B` and `B` reports `InvalidDeclaration` of `C`, not of `A`. The first item of a name in one list wins, and each later item of that name has its own error at its own span: `struct Triple<A, A, A>` has `DuplicateTypeParameter` on the second and on the third `A`. `ShadowingTypeParameter` is on the first occurrence of a distinct name and `KindKey` on the first key named `kind`, so `struct Box<String, String>(String)` has one `DuplicateTypeParameter`, on the second `String`, and one `ShadowingTypeParameter`, and `struct User { kind: String, kind: Number }` has one `DuplicateKey`, on the second `kind`, and one `KindKey`. A type parameter has the name of a type when `lookup` gives anything other than `UnknownName` for it.

## Values

```text
// from crates/isograph_parser/src/arguments.rs, the grammar of a value
value          = variable | string | integer | float | "true" | "false"
               | [ value-type ] , "[" , [ value , { separator , value } , [ separator ] ] , "]"   (* list *)
               | value-type , "(" , value , ")"                                  (* wrapper *)
               | value-type , "{" , [ record-entries ] , "}"                     (* record *)
               | value-type , "." , name , [ "(" , value , ")" ] ;               (* variant *)
value-type     = name , [ "<" , type , { separator , type } , [ separator ] , ">" ] ;
record-entries = name , ":" , value , { separator , name , ":" , value } , [ separator ] ;
```

- A list or a constructed value writes its type's name before its payload, with all of the type's arguments or none: `Option<Number>.Some(5)` or `Option.Some(5)`, `Array<Number>[1, 2]` or `Array[1, 2]`, `Id<User>("u1")` or `Id("u1")`. Some of the arguments is an error: `Result<Option<Number>>.Ok(...)` is an `ArgumentCount` of `Result`. `Foo<>` does not parse.
- Written with all of its arguments, the value's type is resolved like any other type and must equal the expected type.
- Written without arguments, the value's type name must be the expected type's name, and the value takes the expected type's arguments. Nothing is solved: the expected type passes down to the payload, so `Option.Some(Option.None)` where `Option<Option<Number>>` is expected checks `Option.None` against `Option<Number>`. A name that is not the expected type's name is an error that names both (`Option.None` where `Size` is expected, `Option.Some(item)` where `T` is expected). A type that takes no arguments is always written this way, so `Density.Compact` where `Size` is expected is that error too.
- The expected type is always known where a value appears: a parameter's type, a payload's declared type, a key's declared type, an array's item type. A selection has no expected type for its own type arguments, so `printId(user)` still writes `printId<User>`.
- A list without its type's name (`[1, 2]`) is an error: a list is written `Array[1, 2]`.
- The payload, items and keys are checked against the declared types with the type arguments substituted. There is no implicit `Option.Some` and no anonymous literal of a declared type: where `Cursor` is expected, `"abc"` is a `String` and does not fit.
- A literal's type is `String`, `Boolean` or `Number`.
- A variable fits only its exact type. A `Never` variable fits only `Never`.
- A number literal holds its text as written, `NumberLiteralText`. Where `Number` is expected, the check parses the text into the nearest `f64` with `expect`, because the lexer reads a number only as text that `f64::from_str` accepts. `-0` is negative zero. A literal with a fraction or an exponent must be finite (`1e309` does not fit). An integer literal must equal its `Number` exactly (`9007199254740993` does not fit, `9007199254740993.0` fits as `9007199254740992`).
- A bare name is a variable, except `true` and `false`. `null` is a variable name like any other.
- Variants are qualified by their enum's type: `Size.Compact`, `Option<Number>.None`. `Some(5)` is a wrapper value of an entity named `Some`.
- No literal is a value of an opaque entity or of a type parameter.

A value as written is the parser's `NonConstantValue`, and the type that a list or a constructed value writes is its `ValueType`, whose `arguments` is `None` when no `<...>` is written:

```rust
// from crates/isograph_parser/src/arguments.rs
pub enum NonConstantValue {
    Variable(VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Float(FloatValue),
    Boolean(BooleanValue),
    List(ListLiteral),
    Entity(Box<EntityValue>),
    Variant(Box<VariantValue>),
}

pub struct ValueType {
    pub name: WithSpan<EntityNameWrapper>,
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}
```

The number checks are plain functions of the text:

```rust
// new in crates/iso_types/src/number.rs
/// The `Number` that the integer `text` writes. `None` when the nearest
/// `Number` differs from the integer.
pub fn exact_number(text: NumberLiteralText) -> Option<f64>;

/// The `Number` nearest to the float `text`. `None` when it is not finite.
pub fn finite_number(text: NumberLiteralText) -> Option<f64>;
```

Each parses the text with `expect("the lexer reads a number as text that f64::from_str accepts")`, the message of the artifact printer (#1226). `exact_number` compares the integer that the nearest `f64` writes with the text, so it needs no integer type that holds every integer.

The value check walks the parse:

```rust
// new in crates/isograph_compiler/src/check_value.rs
/// The type parameters and the variables that the values and the types in
/// a field's selection set can name: the field's type parameters, and its
/// parameters with their types. `Scope::default()` names nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}

/// Each problem of `value` against `expected`, at the span of the node
/// that has it, passed to `push`. A slot that did not parse is skipped.
pub(crate) fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    push: &mut impl FnMut(WithSpan<ValueProblem>),
);
```

`check_value` resolves a value's written type with `resolve_type_arguments` and `type_lookup`, and reads the shape of an entity from `entity_shape` of the value's type name, then `Entity::applied_shape`, so it looks no name up twice. A record value with an entry that did not parse reports no `MissingKey`, because that entry may write the key.

```rust
// new in crates/isograph_compiler/src/check_value.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueProblem {
    #[error("{0}")]
    LiteralMismatch(LiteralMismatch),
    #[error("{0}")]
    NameMismatch(NameMismatch),
    #[error("{0}")]
    VariableMismatch(VariableMismatch),
    #[error("No variable `{0}` is in scope.")]
    UnknownVariable(VariableName),
    #[error("`{}` declares no variant `{}`.", .0.entity, .0.variant)]
    UnknownVariant(QualifiedVariant),
    #[error("{0}")]
    ConstructorShape(ConstructorShapeMismatch),
    #[error("This record does not write the key `{0}`.")]
    MissingKey(RecordKey),
    #[error("The constructor of this record declares no key `{0}`.")]
    UnknownKey(RecordKey),
    #[error("This record writes the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
    /// The type that a list or a constructed value writes does not resolve.
    #[error("{0}")]
    Type(TypeProblem),
    #[error("A list is written after its type's name, as in `Array[1, 2]`.")]
    ListWithoutType,
    #[error("This integer has no exact value as a `Number`.")]
    InexactInteger,
    #[error("This number has no finite value as a `Number`.")]
    NotFinite,
}

/// A literal, a list or a constructed value whose type is not the expected
/// type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    pub found: IsoType,
    pub expected: IsoType,
}

/// A list or a constructed value that leaves its type arguments out, and
/// whose type's name is not the expected type's.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A variable of type `{variable_type}` does not fit `{expected}`.")]
pub struct VariableMismatch {
    pub variable_type: IsoType,
    pub expected: IsoType,
}

/// The type that a list or a constructed value writes, with its resolved
/// type arguments when it writes them: `Option<Number>` in
/// `Option<Number>.Some(5)`, and `Option` in `Option.Some(5)`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments.iter().flat_map(NonEmpty::iter)))]
pub struct WrittenValueType {
    pub name: EntityName,
    pub arguments: Option<NonEmpty<IsoType>>,
}

/// `Size.Compact`, `Option<Number>.Some` or `Option.Some`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}

/// The entity or the variant that a constructed value names.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum Constructor {
    #[display("{_0}")]
    Entity(WrittenValueType),
    #[display("{_0}")]
    Variant(QualifiedVariant),
}

/// A constructed value whose payload does not have the form that its
/// constructor takes.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}`.")]
    Unit(QualifiedVariant),
    #[error("`{0}` takes one value, so it is written `{0}(<value>)`.")]
    Wrapper(Constructor),
    #[error("`{0}` is a record, so its value is written `{0} {{ <key>: <value> }}`.")]
    Record(WrittenValueType),
    #[error("`{0}` is an enum, so its value is one of its variants, `{0}.<Variant>`.")]
    Enum(WrittenValueType),
    #[error("`{0}` is a list, so its value is written `{0}[<items>]`.")]
    List(WrittenValueType),
    #[error(
        "`{0}` is declared without a shape, so no literal is a value of it. Pass a variable of type `{0}`."
    )]
    Opaque(WrittenValueType),
    #[error("No constructed value is a `{0}`.")]
    Unconstructed(WrittenValueType),
}
```

A shape error is found only after the value's written type resolved, so `WrittenValueType::arguments` holds resolved types, which print as the value writes them.

How each error arises, and where it is:

- `UnknownVariable` and `VariableMismatch` for a variable, at the variable.
- `LiteralMismatch` for a literal whose type is not the expected type, and for a list or a constructed value that writes all of its type arguments and whose type resolves and is not the expected type (`Id<Post>("u1")` where `Id<User>` is expected), at the value.
- `NameMismatch` for a list or a constructed value that leaves its type arguments out and whose type name is a type other than the expected type's name (`Density.Compact` or `Option.None` where `Size` is expected), at the value's type name.
- `Type` for a list or a constructed value whose written type does not resolve: an unknown name (`Some(5)`), a declaration with an error (`A(1)` where `struct A(Int)` is declared), or some but not all of the type arguments (`Result<Option<Number>>.Ok(...)`), at the span that `resolve_type` gives. The name of a value that leaves its type arguments out resolves through `type_lookup` as the name of a written type does.
- `ListWithoutType` for a list without its type's name (`[1, 2]`), at the list.
- `InexactInteger` and `NotFinite` for a number literal where `Number` is expected, at the number.
- `UnknownVariant` for a variant that the enum does not declare, or a variant value of a struct (`Cursor.Foo`), of `String`, `Number`, `Boolean` or `Array` (`String.Foo`, `Array.Foo`) or of a type parameter (`T.Foo`), at the variant's name. A variant value of an opaque entity is `ConstructorShape`.
- `ConstructorShape` for a payload that does not have the form of the resolved type, at the value: a unit variant with a payload, a payload variant or a wrapper without one, a wrapper written as a record and the reverse, an enum written as a wrapper or a record, a list of a type that is not `Array`, an `Array` written as a wrapper or a record (`List`, `Array(1)`), any constructed value of an opaque entity, and a wrapper or a record of `String`, `Number`, `Boolean` or a type parameter (`Unconstructed`, `String("a")`).
- `MissingKey` at the record, and `UnknownKey` and `DuplicateKey` at the key of the entry. The first entry of a key wins, and each later entry of that key has its own `DuplicateKey`. A later entry's value and an unknown key's value are not checked.

## Field declarations

A field declaration's type parameters are split in two lists. The list after `field` holds the parent's type parameters, which the record's type supplies. The list after the name holds the field's own type parameters, which a selection supplies. The type after `to` is a full type.

```text
// from crates/isograph_parser/src/parse_iso_literal.rs, the grammar of a field header
field-declaration = "field" , [ type-parameters ] , type , "." , name , [ type-parameters ] , [ parameters ] , [ "to" , type ] ;
parameters        = "(" , [ parameter , { separator , parameter } , [ separator ] ] , ")" ;
parameter         = name , ":" , type ;
```

```text
// from iso-types-examples.md, seven of the field declarations that fit
field Root.president(number: Number) to President
field<T> Page<T>.contains(item: T)                        // on every Page
field Page<Number>.sum                                    // only on Page<Number>
field<T> Result<T, T>.either                              // only on a Result whose two type arguments are equal
field<T> T.describe                                       // on every type
field Root.printId<T>(id: Id<T>)                          // T is the field's own: the selection supplies it
field<T> T.asOk<E> to Result<T, E>                        // T comes from the parent, E from the selection
```

- The parent is any type: an applied entity, a built-in type such as `String` in `field String.uppercase to String`, or one of the parent's type parameters alone (`field<T> T.describe`), which puts the field on every type. A built-in type is a parent like any other, with no special case. Isograph ships no fields on the built-in types; a project declares them. The parent resolves with the parent's type parameters in scope. Each of them must appear in the parent.
- The parameter types and the type after `to` resolve with both lists in scope. Each of the field's own type parameters must appear in a parameter type or after `to`.
- A name in both lists, a name twice in one list, or a type parameter with the name of a type is an error. A parameter declared twice is an error that leaves the field valid: the field has the first parameter of each name, and a later parameter of the name is left out and its type is not checked.
- A field with no `to` leads to an anonymous entity, as today. `to Never` is allowed.
- Two fields of one name are an error on the later one when one record type could match both parents. The first wins whether or not it has another error. The check is first-order unification of the two parents, with each field's type parameters renamed apart, a repeated type parameter bound to equal types, and the occurs check. `field Option<Cursor>.after` and `field Option<Range>.after` are both valid. `field<T> Option<T>.after` overlaps `field Option<Cursor>.after` on `Option<Cursor>`, `field<T> Result<T, String>.w` overlaps `field<U> Result<Number, U>.w` on `Result<Number, String>`, and `field<T> T.describe` overlaps `field User.describe` on `User`. `field<T> Result<T, T>.z` and `field Result<String, Foo>.z` do not overlap, and neither do `field<T> Result<T, Option<T>>.v` and `field<U> Result<Option<U>, U>.v`, which only an infinite type would match. Fields of one name on different entities never overlap.
- A record key is not a field. `struct User { name: String }` and `field User.name` do not conflict.
- `Size.Compact` is a value, so `field Root.paint(size: Size.Compact)` and `field User.x to Size.Compact` do not parse.

The parse of a field declaration is the parser's `SelectableDeclaration`. The parts that `iso_types` computes from resolved parents:

```rust
// new in crates/iso_types/src/matching.rs
/// The binding of each type parameter of `parent` when a record of type
/// `record` matches it, one way: a type parameter of `parent` binds to the
/// part of `record` at its position, a repeated one binds to equal types,
/// and everything else must be equal. `None` when `record` does not match.
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>>;

/// The most general record type that both parents match, each with its type
/// parameters. The type parameters of `earlier` keep their names, and each
/// type parameter of `later` that remains keeps its name unless the record
/// names a type parameter of `earlier` with that name, which gives it the
/// suffix `'`. `None` when no record type matches both.
pub fn common_record(
    earlier_type_parameters: &[TypeParameterName],
    earlier: &IsoType,
    later_type_parameters: &[TypeParameterName],
    later: &IsoType,
) -> Option<IsoType>;

/// `parent` with each type parameter replaced by its position in the order
/// in which `parent` first names it. `Result<B, A>` and `Result<A, B>` have
/// the key `Result` applied to positions 0 and 1, and `Result<T, T>` the
/// key `Result` applied to position 0 twice.
pub fn parent_key(parent: &IsoType) -> ParentKey;

/// The parent of a field with each parent type parameter replaced by its
/// position in the order in which the parent first names the parent type
/// parameters. Two fields of one name whose parents do not overlap have
/// different parent keys, and two parents that differ only in the names of
/// their parent type parameters have one parent key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParentKey {
    String,
    Number,
    Boolean,
    Array(Box<ParentKey>),
    Entity(ParentKeyEntity),
    /// The parent type parameter at this position in the order of first
    /// occurrence.
    Position(usize),
}

/// An entity with the key of each of its type arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParentKeyEntity {
    pub name: EntityName,
    pub arguments: Vec<ParentKey>,
}

/// What a parent key says about the fields of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKeyKind<'a> {
    /// A position alone, as for `field<T> T.describe`: the field is on every
    /// type.
    EveryType,
    /// A name applied to distinct positions, as for `field User.name`,
    /// `field String.uppercase` and `field<T, E> Result<T, E>.isOk`. No other
    /// field of the name is on a record of this name.
    General(EntityName),
    /// Any other name and its arguments, as for `field Page<Number>.sum` and
    /// `field<T> Result<T, T>.either`.
    Specific(SpecificParent<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecificParent<'a> {
    pub name: EntityName,
    pub arguments: &'a [ParentKey],
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_>;
}

/// A parameter of a field with its resolved type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
```

The parent key is the part of a field's identity that tells apart two fields of one name on one entity (question 6 of iso-types-integration.md). A parent key is its own type and not an `IsoType`, so a parent type parameter is a `Position` and no name stands for it: the encoding writes `$` followed by the position, and reads no text of a type parameter.

The memos of fields. The fields of one name are one memo, because `field<T> T.describe` overlaps a field of its name on any entity:

```rust
// new in crates/isograph_compiler/src/field_declaration.rs
/// Every field declaration named `name`, in source order, with its parent,
/// its key and the earlier fields that its parent overlaps.
#[memo]
pub fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldOfName>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldOfName {
    pub site: LiteralSite,
    pub definition: DefinitionLocation,
    /// `Err` when the parent does not resolve. The parent resolves with the
    /// type parameters after `field` in scope, and is `Unparsed` when that
    /// list or the parent did not parse.
    pub parent: Result<KeyedField, CheckFailure<TypeProblem>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedField {
    pub key: SelectableKey,
    /// The type parameters after `field`.
    pub parent_type_parameters: Vec<TypeParameterName>,
    pub parent: IsoType,
    /// Each earlier field of the name whose parent resolves and that has no
    /// overlap itself, when a record type matches both parents.
    pub overlaps: Vec<FieldOverlap>,
}

/// Two fields of one name whose parents both match one record type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "A field of this name declared earlier is on a parent that a record of type `{record}` also matches."
)]
pub struct FieldOverlap {
    /// The name of the earlier field declaration.
    pub earlier: DefinitionLocation,
    /// The most general record type that matches both parents.
    pub record: IsoType,
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after #1206
/// The literal that holds an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralSite {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
}
```

The key of a field is `field_key(name, &parent_key(&parent))`, whose owner and pattern are question 6 of iso-types-integration.md. Two declarations with one key have equal parents up to the names of their type parameters, so the later one always overlaps the earlier, and a key names its first declaration. Each memo below reads that declaration:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after #1206
/// The first declaration whose key is `key`, which `fields_named` of its
/// name lists.
#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>>;

/// The type parameters of the first declaration of `key` whose slots
/// parsed.
#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<FieldTypeParameters>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    /// After `field`.
    pub parent: Vec<TypeParameterName>,
    /// After the name.
    pub own: Vec<TypeParameterName>,
}

/// The first parameter of each name of the first declaration of `key`, in
/// the order of the declaration, each with its type resolved with both
/// type parameter lists in scope. `Err` when the field is not declared or
/// when a slot of the parameter list did not parse.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>>;

/// One parameter of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, CheckFailure<TypeProblem>>,
}

/// Whether a selection can select the first declaration of `key`: every
/// part of its header parsed, `field_header_check` reports no problem
/// other than `DuplicateParameter`, and it overlaps no earlier field.
/// `Invalid` for a key that no declaration has.
#[memo]
pub fn field_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> FieldValidity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldValidity {
    Valid,
    Invalid,
}

/// The scope of the selection set of the first declaration of `key`.
/// `None` when no declaration has the key, or when its type parameter
/// lists did not parse or a parameter type does not resolve.
#[memo]
pub fn field_scope<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<Scope>;
```

The type after `to` is `selectable_kind(db, client, key)`, whose `SelectableKind` is `Opaque`, `To(IsoType)`, or `UnresolvedTo` when the type after `to` does not resolve (PR 1 of iso-types-integration.md).

The errors of a field header come from one plain function, which `field_validity` and the errors of a file both call on the parse of one declaration:

```rust
// new in crates/isograph_compiler/src/field_declaration.rs
/// Each problem of the header of `declaration` other than an overlap, at
/// the span of its node, and whether a part of the header did not parse.
/// The directives, the description and the selection set are not read.
pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> HeaderCheck;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeaderCheck {
    pub problems: Vec<WithSpan<FieldProblem>>,
    pub parse: PartsParse,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FieldProblem {
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("This field declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    /// The field has the first parameter of the name and is valid when it
    /// has no other error.
    #[error("This field declares the parameter `{0}` more than once.")]
    DuplicateParameter(VariableName),
    #[error("{0}")]
    Overlap(FieldOverlap),
    #[error("{0}")]
    Type(TypeProblem),
}
```

Whether a type parameter appears in the parent, in a parameter type or after `to` is read from the names in the parse, so a type that does not resolve still counts its names. Each later type parameter or parameter that repeats the name of an earlier one has its own error at its own span; the type parameters after `field` and after the name form one list for this check.

`fields_named` takes every field declaration whose parent resolves, whether or not it has another error, in source order. It compares each with every earlier declaration of its name that has no overlap itself. A field that overlaps one of them has a `FieldOverlap` for each, and it does not exclude a later field. An earlier field with another error still wins. So `field Root.x(a: Int)` then `field Root.x` gives the second an overlap, and a selection of `x` on a `Root` has `InvalidField`. Of `field Option<Cursor>.x`, `field<T> Option<T>.x` and `field Option<Range>.x`, only the second has an error. A field whose parent does not resolve takes no part: `field Gone.x` and `field<T> T.x` do not overlap.

An overlap is on the later field, names the earlier one, and holds `common_record` of the two parents. The later field's type parameters are renamed apart with a suffix of `'`, one `'` longer than the longest run of `'` that ends a type parameter of the earlier field, and unification binds a type parameter of the later field to a type parameter of the earlier field. The record keeps the earlier field's type parameter names. A type parameter of the later field that remains in the record gets its own name back, unless the record already names a type parameter of the earlier field with that name, in which case it keeps the suffix. `field<T> Option<T>.x` declared twice overlaps on `Option<T>`, `field<T> Box<T>.x` then `field<U> Box<Option<U>>.x` on `Box<Option<U>>`, and `field<T, U> Result<T, U>.x` then `field<T, V> Result<V, Option<T>>.x` on `Result<T, Option<T'>>`.

## Selections

A selection writes only the field's own type arguments, the list after its name. The parent's type parameters come from matching the field's parent against the record's type, which is written where the record comes from: the parent of the enclosing field, or the type after `to` of the enclosing selection. Nothing else gives a record type, and a parameter is never selected into.

```text
// from iso-types-examples.md, two of the fields with to and four of the selections of field Root.Gallery
field Root.ints to Page<Number>
field Root.names to Page<String>

field Root.Gallery(user: Id<User>, post: Id<Post>) {
  ints {                                                  // the record is a Page<Number>
    contains(5)                                           // T = Number from the record's type Page<Number>
    asOk<String> {                                        // the record is a Result<Page<Number>, String>
      isOk                                                // T = Page<Number>, E = String
    }
  }
  names {
    sum                                                   // error: sum is on Page<Number>, and this record's type is Page<String>
  }
}
```

- The candidates are the fields of the selected name that `fields_named` lists with a key, without an overlap and with `field_validity` `Valid`. Each candidate's parent is matched one way against the record type with `match_parent`. A type parameter of the enclosing field in the record type matches only a parent type parameter or itself. The overlap check leaves at most one match.
- The selection's type arguments must be as many as the field's own type parameters. Each resolves in the enclosing scope.
- The resolution returns each parameter type with both lists of type parameters replaced, and does not read the arguments. A separate check takes those parameters and the arguments: arguments are positional, each is checked against its parameter type, and a missing argument and an extra argument are errors. A wrong argument leaves the record type available.
- The record under the selection has the type after `to` with both lists replaced. A field without `to` gives no record type.

```rust
// new in crates/isograph_compiler/src/resolve_selection.rs
/// The field that `selection` selects on a record of type `record`, with
/// its type arguments, its parameters and the type of the record under
/// it. `scope` is the scope of the field whose selection set holds
/// `selection`. The arguments of `selection` are not read.
pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    record: &IsoType,
    selection: &Selection,
) -> Result<ResolvedSelection, UnresolvedSelection>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSelection {
    pub field: SelectableKey,
    /// The type of each parent type parameter of the field, then of each of
    /// its own type parameters.
    pub type_arguments: Vec<IsoType>,
    /// Each parameter of the field, with both lists of type parameters
    /// replaced in its type.
    pub parameters: Vec<Parameter>,
    /// The type after the field's `to`, with its type parameters replaced.
    pub record: Option<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnresolvedSelection {
    pub failure: CheckFailure<SelectionError>,
    /// The key of the first declaration of the selection's name whose
    /// parent the record matches, which has an error. Go to definition,
    /// hover, references and semantic tokens read it.
    pub declaration: Option<SelectableKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SelectionError {
    #[error("No field is named `{0}`.")]
    UnknownField(FieldName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    TypeArgumentCount(TypeArgumentCountMismatch),
    /// An error of a type argument of the selection.
    #[error("{0}")]
    TypeArgument(TypeProblem),
    /// No field without an error of the name matches the record, and a
    /// field of the name has an error.
    #[error("A field named `{0}` has an error in its declaration.")]
    InvalidField(FieldName),
}

/// A record whose type matches the parent of no field of the selected name.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` is on {}, and this record's type is `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: FieldName,
    /// The parent of each candidate, in source order.
    pub parents: NonEmpty<IsoType>,
    pub record: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` takes {}, and this selection writes {written}.",
    counted(*expected, "type argument")
)]
pub struct TypeArgumentCountMismatch {
    pub field: FieldName,
    pub expected: usize,
    pub written: usize,
}

/// Each error of the arguments of `selection` against `parameters`: a
/// value problem at its node, each parameter without an argument, and the
/// arguments beyond the parameters. An argument slot that did not parse
/// keeps its position and is not checked.
pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    parameters: &[Parameter],
    selection: &Selection,
) -> Vec<WithSpan<ArgumentListError>>;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentListError {
    #[error("This selection does not pass `{0}`.")]
    MissingArgument(VariableName),
    #[error("{0}")]
    ArgumentCount(SelectionArgumentCountMismatch),
    #[error("{0}")]
    Argument(ValueProblem),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "The field takes {}, and this selection passes {written}.",
    counted(*expected, "argument")
)]
pub struct SelectionArgumentCountMismatch {
    pub expected: usize,
    pub written: usize,
}
```

`resolve_selection` returns at once on an unknown name, a name whose only matching fields have errors, a parent mismatch, a wrong number of type arguments or a type argument that did not parse, and otherwise returns every type argument error. `UnknownField`, `InvalidField`, `ParentMismatch` and `TypeArgumentCount` are at the selection's name, and `TypeArgument` at the span that `resolve_type` gives. `ParentMismatch` names at least one parent, because a name without a candidate is `UnknownField` or `InvalidField`; its message joins the parents with `, ` and ` and `, as in "`after` is on `Option<Cursor>` and `Option<Range>`, and this record's type is `Option<A>`." `check_arguments` returns every value problem, each missing argument and an extra-argument error, in that order. A `MissingArgument` is at the argument list, or at the selection's name when no list is written, and an `ArgumentCount` at the first extra argument. An empty result means every argument that parsed fits.

The checks of a selection set are a memo keyed by the field, and a memo keyed by a literal's text for the editor, which may show a literal that no source file holds:

```rust
// new in crates/isograph_compiler/src/resolve_selection.rs
/// The checks of the selection set of the first declaration of `key`.
/// `None` when it has no selection set or `field_scope` is `None`.
#[memo]
pub fn field_selection_checks<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<SelectionChecks>;

/// The key and the selection set checks of the field that the literal of
/// `iso_literal_text` declares, from its own parse. `None` for a literal
/// that does not parse to a field declaration.
#[memo]
pub(crate) fn literal_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Option<LiteralField>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteralField {
    /// `Err` when the parent does not resolve.
    pub key: Result<SelectableKey, CheckFailure<TypeProblem>>,
    /// `None` when the field has no selection set or its scope does not
    /// resolve.
    pub selection_checks: Option<SelectionChecks>,
}

/// The checks of the selection set of `declaration`, with the scope and
/// the record type that its own header gives.
pub(crate) fn selection_checks_of<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> Option<SelectionChecks>;

/// The record type of a selection set, and the check of each of its
/// selections, at the index of the selection's slot. A slot that did not
/// parse has no check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionChecks {
    pub record: IsoType,
    pub selections: Vec<Option<Result<SelectionResolution, UnresolvedSelection>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionResolution {
    pub resolved: ResolvedSelection,
    pub argument_errors: Vec<WithSpan<ArgumentListError>>,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}
```

`selection_checks_of` resolves the parent with `type_lookup` and the type parameters after `field`, builds the scope from the header, and calls `resolve_selection`, then `check_arguments` with the returned parameters, for each selection, and descends into a nested selection set with the returned record. `field_selection_checks` calls it on `field_declaration(key)`, and `literal_field` on the parse of its text. Each selection, a later selection of a repeated alias included, has its own entry.

An entrypoint resolves like a selection without arguments on a record of its record type:

```rust
// new in crates/isograph_compiler/src/resolve_selection.rs
pub(crate) fn entrypoint_resolution<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Result<EntrypointKey, EntrypointError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntrypointError {
    /// The record type does not resolve.
    Record(CheckFailure<TypeProblem>),
    /// The field does not resolve on the record type.
    Selection(UnresolvedSelection),
}
```

`EntrypointKey` is PR 8 of iso-types-integration.md. The record type resolves with `Scope::default()`, which names nothing, because an entrypoint has no type parameters.

## The errors of a file

```rust
// new in crates/isograph_compiler/src/iso_type_errors.rs
/// The iso type errors of the literals of `path`, each at the span of its
/// node.
#[memo]
pub fn iso_type_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<IsoTypeError>>>;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IsoTypeError {
    #[error("{0}")]
    Declaration(DeclarationProblem),
    #[error("{0}")]
    Field(FieldProblem),
    #[error("{0}")]
    Selection(SelectionError),
    #[error("{0}")]
    Argument(ArgumentListError),
    /// An error of the record type of an entrypoint.
    #[error("{0}")]
    Type(TypeProblem),
}

impl IsoTypeError {
    /// The name of the earlier declaration that the error refers to: the
    /// first declaration of a redeclared name, and the earlier field of an
    /// overlap.
    pub fn related_definition(&self) -> Option<DefinitionLocation>;
}
```

`iso_type_errors_in_file` walks each literal of `parsed_iso_literals_in_file(path)`, as `iso_literal_validation_errors_in_file` does, and places each error with `LiteralSpan::in_file`:

- An entity declaration: `ReservedName` when its name is built in, `Redeclared` when `entity_definitions` lists it among the later definitions, and otherwise the problems of `entity_declaration_check` with `type_lookup_without`.
- A field declaration: the problems of `field_header_check`, the overlaps of its entry in `fields_named` (found by its `DefinitionLocation`), and the errors of `literal_field` of its text, which hold every selection error and argument error of its selection set.
- An entrypoint: the errors of `entrypoint_resolution`.

`CheckFailure::Unparsed` adds no error, because the parse errors of the literal report it.

## TypeScript

```text
// from iso-types-examples.md, ten of the conversions of declarations
struct Cursor(String)           -> type Cursor = string & { readonly [nominal]: readonly ['Cursor'] }
struct Id<T>(String)            -> type Id<T> = string & { readonly [nominal]: readonly ['Id', (value: T) => T] }
struct Box<T>(T)                -> type Box<T> = { readonly kind: 'Box'; readonly value: T } & { readonly [nominal]: readonly ['Box', (value: T) => T] }
struct Range { from: Number, to: Number }
                                -> type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: readonly ['Range'] }
enum Size { Compact, Full }     -> type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' }
enum Option<T> { Some(T), None }
                                -> type Option<T> = ({ readonly kind: 'Option.None' } | { readonly kind: 'Option.Some'; readonly value: T }) & { readonly [nominal]: readonly ['Option', (value: T) => T] }
enum Never {}                   -> type Never = { readonly kind: 'Never'; readonly value: never }
enum NoValue<T> {}              -> type NoValue<T> = { readonly kind: 'NoValue'; readonly value: never } & { readonly [nominal]: readonly ['NoValue', (value: T) => T] }
entity Clock                    -> type Clock = typeof Clock__entity
entity Handle<T>                -> type Handle<T> = ReturnType<typeof Handle__entity<T>>
```

- A type converts by its structure. `String`, `Boolean` and `Number` are `string`, `boolean` and `number`, and `Array<T>` is `ReadonlyArray<T>`. A struct, an enum or an opaque entity is its alias applied to the converted type arguments (`Result<T, E>`, `Clock`, `Handle<number>`), so the conversion of a type reads no entity. The alias of an opaque entity is the type of its export (`type Clock = typeof Clock__entity`). A type parameter is its name. A type parameter whose name is a name that the generated TypeScript declares or imports, such as `ReturnType`, collides with that name; this is a known gap, which a later allocator of generated names closes.
- Every struct and every generic enum, one without variants included, carries a required type-only brand, `{ readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn] }`: its name, then each of its type arguments as the parameter and the result of a function type. A type argument in both positions makes the brand invariant in it, so TypeScript accepts an `Option<Cursor>` where an `Option<Cursor>` is expected and rejects it where an `Option<string>` is expected, and the reverse (tsc 5.6.3). A brand that held the type argument alone would be covariant and would accept an `Option<Cursor>` as an `Option<string>`. The brand is intersected with the declared type. `nominal` is a type-only `unique symbol` that the runtime package exports. Two structs or two generic enums with different names or different type arguments are neither assignable nor comparable, as type equality says.
- A wrapper whose payload type is written `String`, `Number` or `Boolean` is that primitive with the brand. Every other wrapper, a payload of a struct, an enum, an `Array`, an opaque entity or a type parameter, is `{ kind; value }` with the brand. A record is `{ kind; ...keys }` with the brand, with `kind` first and then the keys by name, and `{ kind }` without keys.
- An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, one per variant by name, and an enum without variants is `{ kind: 'E'; value: never }`, so that `Never` and `Void` are different types and neither is assignable to `string`. A generic enum intersects the parenthesized union, or `{ kind: 'E'; value: never }` when it has no variants, with its brand. An enum that is not generic has no brand, because its kinds already tell it apart.
- A value converts to plain JavaScript data in the shape of its type (question 10 of iso-types-integration.md). `javascript_value` reads `entity_shape` of the struct that a wrapper value names, to learn whether it is a branded primitive. The brand exists only in the type, so no value calls `brand`. A branded primitive wrapper is its payload, `'abc'`. Any other wrapper is `{ kind: 'Box', value: 1 }`, a record is `{ kind: 'User', name: 'x' }` with `kind` first and then its keys by name, whatever order the value writes them in, and a variant is `{ kind: 'Option.None' }` or `{ kind: 'Option.Some', value: 5 }`. A nested value converts the same way inside its parent. A list is an array, and a literal is its text: a number keeps its written text, so `-0` stays negative zero, and a string is single-quoted. A variable stays in place, so that a plan replaces it with the entrypoint's value. TypeScript that a user writes builds a branded value with the runtime's `brand`, the identity at run time: `brand<Cursor>('abc')`.
- A field's parameters convert to a labeled readonly tuple, `readonly [number: number]`. A field with type parameters is generic over the parent's type parameters, then its own, in that order: `ResolvedSelection::type_arguments` follows the same order, so the reader of `contains(5)` on a `Page<Number>` writes `Page__contains<number>`.

```rust
// from crates/iso_types_typescript/src/typescript.rs
/// A TypeScript type. Each `Display` prints the type as TypeScript.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptType {
    /// `string`, `number`, `boolean`, `never`
    #[display("{_0}")]
    Keyword(TypeScriptKeyword),
    /// `ReadonlyArray<T>`
    #[display("ReadonlyArray<{_0}>")]
    ReadonlyArray(Box<TypeScriptType>),
    /// `Option<number>`, `Clock`: an alias that `typescript_declaration`
    /// declares.
    #[display("{_0}")]
    Alias(TypeScriptAlias),
    /// `typeof Clock__entity`, `ReturnType<typeof Handle__entity<number>>`
    #[display("{}", export_type_text(_0))]
    EntityExport(TypeScriptAlias),
    /// `T`
    #[display("{_0}")]
    Parameter(TypeParameterName),
    /// `'Range'`, `'Size.Compact'`
    #[display("{_0}")]
    Kind(Kind),
    /// `{ readonly kind: 'Range'; readonly from: number }`
    #[display("{}", object_text(_0))]
    Object(Vec<TypeScriptMember>),
    /// `{ readonly [nominal]: readonly ['Option', (value: T) => T] }`
    #[display("{_0}")]
    Brand(TypeScriptBrand),
    /// `A | B`
    #[display("{}", joined(_0.iter(), " | "))]
    Union(Box<NonEmpty<TypeScriptType>>),
    /// `A & B`, with each union of more than one type in parentheses.
    #[display("{}", intersection_text(_0))]
    Intersection(Box<NonEmpty<TypeScriptType>>),
}

/// A name with its type arguments: `Option<number>`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", angle_brackets(arguments))]
pub struct TypeScriptAlias {
    pub name: EntityName,
    pub arguments: Vec<TypeScriptType>,
}

/// The `kind` of a struct, `'Range'`, or of a variant, `'Size.Compact'`, as
/// a string literal.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("'{entity}{}'", variant_text(variant))]
pub struct Kind {
    pub entity: EntityName,
    pub variant: Option<VariantName>,
}

/// The type-only object that makes a struct or a generic enum nominal: its
/// name, then each type argument as the parameter and the result of a
/// function type, which makes the brand invariant in it.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display(
    "{{ readonly [nominal]: readonly [{}] }}",
    brand_text(name, type_arguments)
)]
pub struct TypeScriptBrand {
    pub name: EntityName,
    pub type_arguments: Vec<TypeScriptType>,
}

/// `readonly from: number`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("readonly {key}: {type_}")]
pub struct TypeScriptMember {
    pub key: TypeScriptMemberKey,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptMemberKey {
    #[display("{_0}")]
    Named(RecordKey),
    /// `kind`
    #[display("kind")]
    Kind,
    /// `value`
    #[display("value")]
    Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptKeyword {
    #[display("string")]
    String,
    #[display("number")]
    Number,
    #[display("boolean")]
    Boolean,
    #[display("never")]
    Never,
}

/// `type Option<T> = ...`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("type {name}{} = {aliased}", angle_brackets(type_parameters))]
pub struct TypeScriptDeclaration {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub aliased: TypeScriptType,
}

/// `readonly [number: number]`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("readonly [{}]", joined(_0.iter().map(|(name, type_)| format!("{name}: {type_}")), ", "))]
pub struct TypeScriptTuple(pub Vec<(VariableName, TypeScriptType)>);

/// The TypeScript type of a value of `type_`. An entity, `Option`,
/// `Result` and `Never` included, is the name of its alias with its type
/// arguments.
pub fn typescript_type(type_: &IsoType) -> TypeScriptType;

/// The TypeScript alias of `entity`, which is named `name`,
/// `type Cursor = ...`.
pub fn typescript_declaration(name: EntityName, entity: &Entity) -> TypeScriptDeclaration;

/// The TypeScript tuple of a field's parameters, `readonly [number: number]`.
pub fn typescript_parameters(parameters: &[Parameter]) -> TypeScriptTuple;

/// The form of a wrapper of the declared payload type `payload`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapperForm {
    /// The payload type is `String`, `Number` or `Boolean`: the primitive
    /// with the brand.
    BrandedPrimitive,
    /// `{ kind, value }` with the brand.
    KindAndValue,
}

pub fn wrapper_form(payload: &IsoType) -> WrapperForm;

/// Each item printed, with `separator` between two items.
pub(crate) fn joined<T: Display>(items: impl IntoIterator<Item = T>, separator: &str) -> String;
```

```rust
// from crates/iso_types_typescript/src/javascript.rs
/// A JavaScript value as data, with each variable left in place. Its
/// `Display` prints the value as JavaScript.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum JavaScriptValue<V: Display> {
    #[display("{_0}")]
    Variable(V),
    /// The characters between the quotes of an iso string, printed in single
    /// quotes.
    #[display("'{}'", single_quoted(_0.lookup()))]
    String(StringLiteral),
    /// A number's text, as written.
    #[display("{_0}")]
    Number(NumberLiteralText),
    #[display("{}", boolean_text(*_0))]
    Boolean(BooleanLiteral),
    /// `'Range'`, `'Size.Compact'`
    #[display("{_0}")]
    Kind(Kind),
    /// `{ kind: 'Range', from: 1 }`, with `kind` first and then each key by
    /// name.
    #[display("{}", object_text(_0))]
    Object(Vec<(TypeScriptMemberKey, JavaScriptValue<V>)>),
    #[display("[{}]", joined(_0, ", "))]
    Array(Vec<JavaScriptValue<V>>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanLiteral {
    True,
    False,
}
```

```rust
// new in crates/isograph_compiler/src/check_value.rs
/// The JavaScript value of `value`. A wrapper of a primitive is its
/// payload, another wrapper is an object of its `kind` and its payload's
/// `value`, a record is an object of its `kind` and its keys by name, a
/// variant is an object of its `kind` and its payload's `value`, and a list
/// is an array.
pub(crate) fn javascript_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    value: &NonConstantValue,
) -> Result<JavaScriptValue<VariableName>, UnloweredValue>;

/// Why a value has no JavaScript value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum UnloweredValue {
    /// A slot under it did not parse.
    Unparsed,
    /// The struct that a wrapper value names has no shape.
    Declaration(NameProblem),
}
```

`typescript_declaration` and `javascript_value` read `wrapper_form`, and every `Display` of `iso_types_typescript` joins its parts with `joined`. The plan lowers an argument with `javascript_value` only when its selection's `argument_errors` is empty, so `UnloweredValue` is reached only by a reader that lowers an unchecked value, and that reader reports it as the unchecked arguments of PR 4 of iso-types-integration.md. The order of every generated member is canonical: the aliases of `types.ts` by name, the members of a record type and of a record value with `kind` first and then the keys by name, and the members of an enum's union by variant name. The order that stays as written is positional: the type parameters of an alias and the type arguments of its brand, and the labeled tuple of a field's parameters, which a plan fills by position. Isograph's artifact generation calls `typescript_declaration` with `entity_shape` of each name of `declared_entity_names` and of `Option`, `Result` and `Never`, `typescript_type` for each type it writes (a record type, a type argument of a reader), and `typescript_parameters` for each valid field's parameters, and maps each result to its own TypeScript AST with an exhaustive match (question 9 of iso-types-integration.md).

## Parsing

`isograph_parser` parses the iso syntax: tokenize, match brackets, chunk, and grammar consume. It records each node with its span and rejects only malformed text: it resolves no name. Its AST, its errors and its recovery are #1224 in [iso-types-integration.md](iso-types-integration.md).

- Each iso literal holds exactly one declaration.
- A separator is a comma, line breaks, or a comma together with line breaks. Every list allows a trailing separator and rejects a leading comma. A type argument list or a type parameter list has at least one item.
- `<` and `>` are brackets, so `>>` closes two type argument lists.
- A number is signed and has no leading zero. A float has a fraction, an exponent or both. A number followed directly by a letter, `_` or `.` is an error, and so is `.5`. The minus sign belongs to the number, so `- 1` is an error.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A value may start with a type name, with all of its type arguments or none: `Option<Number>.Some(5)`, `Option.Some(5)`. An empty list `Option<>` is an error. After a type with type arguments, the value continues with `(`, `{`, `[` or `.`. A variant's payload is in parentheses, so `Option<Number>.Some { value: 5 }` is an error. Parentheses do not group values.
- A malformed item of a list is an error at that item, and the other items of the list parse.

## Fields that the framework provides

The framework will ship fields that no literal declares: `asX` for each variant `X` of every enum, built-in and declared, and `each` on `Array`. They are not in this stack. mental-model.md, "Where entities and selectables come from", governs them: the core does not know how a field came to exist, and nothing in it branches on that.

The memos leave room for them. `fields_named` is the one memo that lists the field declarations of a name, and every reader of a field reads the memos of its key (`fields_named`, `field_type_parameters`, `field_argument_definitions`, `selectable_kind`, `field_validity`, `field_scope`) and never the parse. Only those memos read `field_declaration`. A provided field enters as an entry of `fields_named` and answers the same memos from its provider, and its selections resolve, check their arguments and plan as a declared field's do. `FieldOfName::definition` is a `DefinitionLocation` today, because every field is in a literal; the source trait of mental-model.md, "Sources", decides what a provided field holds there, and that trait is not designed here.

## Behaviors that the per-name memos change

Every example of iso-types-examples.md keeps its result, with the TypeScript of `Option` and `Result` in the order of behavior 10: first-wins for every definition, each later duplicate at its own position, the overlap check over every field whose parent resolves whatever its other errors, the first parameter of a repeated name, `InvalidDeclaration` and `InvalidField`, numbers as text parsed with `expect` where a number is needed, the readonly brand, and structured TypeScript and plain-data JavaScript values. These behaviors change:

1. A declaration or a field header with a parse error in one part is checked in its other parts. Before, a declaration or a header that did not convert reported no iso type error, and only its name took part (decision V). After, each type annotation that parsed is resolved and reports its problems, and each check of a list that parsed runs.
2. Decision W applies to one type annotation and to one value slot in place of a whole declaration: a type with a slot that did not parse is `Unparsed` and reports nothing else, and an unparsed value slot is skipped while its siblings are checked. A record value with an unparsed entry reports no `MissingKey`.
3. A field whose header has a parse error keeps its key when its parent and the type parameter list after `field` parsed. Its overlaps are checked, and a later declaration of its key has an overlap with it. `IsoTypeError::RedeclaredField`, which a later declaration had when the earlier one did not convert, is removed.
4. A selection whose arguments have a parse error still resolves: its field, hover, go to definition and nested selection set work, and each argument that parsed is checked. Before, a selection with any parse error in its name, type arguments or arguments did not convert and had no check.
5. The selection set of a field is checked when the field's scope resolves (the parent, the type parameter lists and every parameter type), whether or not its type after `to` resolves or it overlaps an earlier field. Before, a field with any error had no selection checks.
6. `InvalidDeclaration` in a declaration follows one order-independent rule: a type in the declaration of `A` that names `B` has it when an entity with an error of its own is reachable from `B` without passing `A`. Before, a declaration reported `InvalidDeclaration` only for the names that had failed in an earlier round of the fixpoint, and a declaration with an error of its own reported none. `struct A { x: Missing, b: B }` with `struct B(Int)` now reports `InvalidDeclaration` of `B` in `A` next to `UnknownName` of `Missing`.
7. Every error holds the span of its node: `Duplicate::index`, `TypeError::path`, `ValueError::path`, `TypePosition`, `FieldTypePosition`, `DeclarationError::declaration`, `FieldError::field` and `FieldOverlap::other` are removed, and the functions that mapped them to spans (`type_error_span`, `declaration_error_span`, `field_error_span`, `value_at_step`, `record_entry`) are not needed. The node of each error is the node that the earlier mapping found, and an error never falls back to the name of its declaration, because an unparsed node has no error.
8. `IsoTypeError::related_definition` takes no database: `Redeclared` and `FieldOverlap` hold the location of the earlier declaration.
9. The plan lowers a checked value with `javascript_value` in the compiler, which reads `entity_shape`, in place of `javascript_value(&Declarations, &Value)` in `iso_types_typescript`.
10. No generated file follows declaration order. A record type and a record value hold `kind` and then their keys by name, and an enum's union holds its variants by name, so `Option<T>` is `({ readonly kind: 'Option.None' } | { readonly kind: 'Option.Some'; readonly value: T }) & ...` and `Result<T, E>` lists `Result.Err` before `Result.Ok`. Before, both followed the declaration.

## Tests

The tests of #1203 keep their names and their assertions, and each becomes a test of the memos and functions above. A test builds a database with `db_with` (`crates/isograph_compiler/src/test_profile.rs`), as the compiler's tests do: one source file holds the declarations of the examples, one literal per line, and the test's fixture is a second literal in that file or another file. The test calls the memo (`entity_validity`, `entity_shape`, `fields_named`, `field_validity`, `literal_field`) or `iso_type_errors_in_file`, and asserts each error with the text at its span:

```rust
// new in crates/isograph_compiler/src/iso_type_tests/mod.rs
/// The declarations of iso-types-examples.md that compile, with the
/// entities that its fields and selections name, each in its own literal.
const DECLARATIONS: &str = "...";

/// A database whose file `src/declarations.ts` holds `DECLARATIONS` and whose
/// file `src/fixture.ts` holds `fixture`.
fn db_with_fixture(fixture: &str) -> IsographDb<TestProfile>;

/// Each iso type error of `src/fixture.ts`, with the text at its span.
fn fixture_errors(db: &IsographDb<TestProfile>) -> Vec<(String, IsoTypeError)>;

/// The type of the parameter of `field Root.t(x: {type_})` in the fixture,
/// which resolves.
fn resolved(db: &IsographDb<TestProfile>, type_: &str) -> IsoType;
```

The tests live in `crates/isograph_compiler/src/iso_type_tests/`, in `declarations.rs`, `values.rs`, `fields.rs`, `selections.rs` and `print.rs`, behind `#[cfg(test)]`. The tests of the TypeScript conversion stay in `iso_types_typescript` and build their `IsoType` and `Entity` with `IsoType::apply` and `Entity::new`, and the tests of `match_parent`, `common_record`, `parent_key`, `exact_number` and `finite_number` are unit tests of `iso_types` with the same constructors, because those functions read nothing but their arguments. A test asserts `Eq` of the values that the memos return (AGENTS.md, "Tests"). Every test is an example of iso-types-examples.md.

## Changes to #1203 to #1207

#1224 to #1228 are pushed and stay. The items of #1224 that this design removes are removed in #1203: `isograph_parser`'s `written` module (`written_entity_declaration`, `written_field_declaration`, `written_selection`, `written_entrypoint`) and `iso_types`' `written.rs` and `value.rs` (`WrittenType`, `WrittenValueType`, `EntityDeclaration`, `DeclarationBody`, `PayloadDeclaration`, `VariantDeclaration`, `RecordEntry`, `FieldDeclaration`, `ParameterDeclaration`, `Selection`, `Value`, `ListValue`, `EntityValue`, `VariantValue`, `QualifiedVariant`, `ConstructorPayload`, `ValueEntry`, `BooleanLiteral`). Nothing outside tests reads them once the compiler reads the parse. The tests of #1224 in `iso_syntax_tests.rs` that assert a written form keep their assertions: the written forms and the conversion move under `#[cfg(test)]` into `iso_syntax_tests.rs` as the helpers of those tests (open question 5), with the variants named after the keywords:

```rust
// from crates/iso_types/src/written.rs, at #1224
pub enum DeclarationBody {
    Opaque,
    Payload(PayloadDeclaration),
    Enum(Vec<VariantDeclaration>),
}
pub enum PayloadDeclaration {
    Wrapper(WrittenType),
    Record(Vec<RecordEntry>),
}
```

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs, after #1203
enum DeclarationBody {
    Entity,
    Struct(StructDeclaration),
    Enum(Vec<VariantDeclaration>),
}
enum StructDeclaration {
    Wrapper(WrittenType),
    Record(Vec<RecordEntry>),
}
```

#1203 declares every item of this doc with a `todo!()` body and adds the tests of "Tests", each marked `#[should_panic(expected = "not yet implemented")]` while it reaches a `todo!()`. The compiler's new `pub(crate)` items carry `#[cfg_attr(not(test), expect(dead_code))]` until PR 1 reads them. #1205 implements `iso_type.rs`, `shape.rs`, `number.rs`, `entity_declaration.rs`, `resolve_type.rs` and `check_value` (open question 8 orders the PRs). #1206 implements `matching.rs`, the field memos, `resolve_selection.rs` and `check_arguments`. #1207 implements `iso_types_typescript` and `javascript_value`.

`iso_types`, whole-project validation of declarations:

```rust
// from crates/iso_types/src/declarations.rs, in #1205
pub struct Declarations {
    pub(crate) valid: BTreeMap<EntityName, Entity>,
    pub(crate) invalid: BTreeSet<EntityName>,
}
pub struct ValidatedDeclarations {
    pub declarations: Declarations,
    pub errors: Vec<DeclarationError>,
}
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
    invalid_names: &[EntityName],
) -> ValidatedDeclarations;
impl Declarations {
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>>;
    pub fn entity(&self, name: &EntityName) -> Option<&Entity>;
    pub fn entities(&self) -> impl Iterator<Item = (&EntityName, &Entity)>;
}
pub fn is_built_in(name: &EntityName) -> bool;
```

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs and resolve_type.rs, after
#[memo]
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<EntityDeclaration>;
#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<NamedTypeHead>;
#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityValidity;
#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<Entity, NameProblem>;
pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<NamedTypeHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, CheckFailure<TypeProblem>>;

// new in crates/iso_types/src/shape.rs, after
pub fn is_built_in(name: EntityName) -> bool;
pub fn built_in_head(name: EntityName) -> Option<NamedTypeHead>;
pub fn built_in_enum(name: EntityName) -> Option<Entity>;
```

```rust
// from crates/iso_types/src/declarations.rs, in #1205
pub enum Shape {
    Opaque,
    Payload(Payload),
    Enum(IndexMap<VariantName, Option<IsoType>>),
}
pub enum Payload {
    Wrapper(IsoType),
    Record(IndexMap<RecordKey, IsoType>),
}
```

```rust
// from crates/iso_types/src/shape.rs, after
pub enum Shape {
    Entity,
    Struct(Payload),
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}
pub enum Payload {
    Wrapper(IsoType),
    Record(BTreeMap<RecordKey, IsoType>),
}
```

`Shape` names its variants after the keywords, and holds keys and variants by name, so `iso_types` no longer depends on `indexmap`. `Declarations` and `ValidatedDeclarations` are removed. `Declarations::entity` is `entity_shape`, `Declarations::entities` is `declared_entity_names` with `entity_shape` of each, and `Declarations::resolve_type` is `resolve_type` with `type_lookup`. `is_built_in` takes the interned name by value, because it is `Copy`. `Entity::applied_shape` becomes `pub`, because the compiler's value check reads it, and `Entity::new` is new, because the compiler builds an entity.

`iso_types`, the errors of declarations and types:

```rust
// from crates/iso_types/src/declarations.rs, in #1205
pub struct DeclarationError {
    pub declaration: usize,
    pub problem: DeclarationProblem,
}
pub enum DeclarationProblem {
    ReservedName,
    Redeclared,
    ShadowingTypeParameter(TypeParameterName),
    DuplicateTypeParameter(Duplicate<TypeParameterName>),
    DuplicateKey(Duplicate<RecordKey>),
    KindKey,
    DuplicateVariant(Duplicate<VariantName>),
    Type(Box<DeclaredTypeError>),
}
pub struct Duplicate<T> {
    pub name: T,
    pub index: usize,
}
pub struct DeclaredTypeError {
    pub position: TypePosition,
    pub error: TypeError,
}
pub enum TypePosition {
    Wrapped(PayloadPosition),
    Key(RecordKey),
}
pub enum PayloadPosition {
    Entity,
    Variant(VariantName),
}
pub struct TypeError {
    pub path: Vec<usize>,
    pub problem: TypeProblem,
}
pub enum TypeProblem {
    UnknownName(EntityName),
    ArgumentCount(ArgumentCountMismatch),
    InvalidDeclaration(EntityName),
}
```

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs and resolve_type.rs, after
pub enum DeclarationProblem {
    ReservedName,
    Redeclared(DefinitionLocation),
    ShadowingTypeParameter(TypeParameterName),
    DuplicateTypeParameter(TypeParameterName),
    DuplicateKey(RecordKey),
    KindKey,
    DuplicateVariant(VariantName),
    Type(TypeProblem),
}
pub enum TypeProblem {
    Name(NameProblem),
    ArgumentCount(ArgumentCountMismatch),
}
pub enum NameProblem {
    UnknownName(EntityName),
    InvalidDeclaration(EntityName),
}
pub enum CheckFailure<TProblem> {
    Unparsed,
    Problems(NonEmpty<WithSpan<TProblem>>),
}
```

`DeclarationError`, `Duplicate`, `DeclaredTypeError`, `TypePosition`, `PayloadPosition` and `TypeError` are removed, because each error is `WithSpan` at its node. `TypeProblem` nests the two name problems in `NameProblem`, because the lookup of a name returns only those two. `ArgumentCountMismatch` stays in `iso_types`, because `IsoType::apply` returns it, and `counted` becomes `pub`, because the compiler's messages read it.

`iso_types`, `IsoType`:

```rust
// from crates/iso_types/src/iso_type.rs, in #1205
impl IsoType {
    pub fn kind(&self) -> &TypeKind;
    pub(crate) fn parameter(name: TypeParameterName) -> IsoType;
    pub(crate) fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType;
}
impl EntityType {
    pub fn name(&self) -> &EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

```rust
// from crates/iso_types/src/iso_type.rs, after
impl IsoType {
    pub fn kind(&self) -> &TypeKind;
    pub fn apply(head: TypeHead, arguments: Vec<IsoType>) -> Result<IsoType, ArgumentCountMismatch>;
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType;
}
impl EntityType {
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

`TypeHead`, `NamedTypeHead` and `EntityHead` are new, and `IsoType::apply` replaces the private `Head`, `Applied`, `AppliedEntity`, `apply`, `head` and `primitive` of `declarations.rs`. `IsoType::parameter` is `IsoType::apply(TypeHead::Parameter(name), Vec::new())`.

`iso_types`, values:

```rust
// from crates/iso_types/src/check.rs, in #1205
pub struct Scope {
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}
impl Declarations {
    pub fn check_value(&self, scope: &Scope, value: &Value, expected: &IsoType) -> Vec<ValueError>;
}
pub struct ValueError {
    pub path: Vec<ValueStep>,
    pub problem: ValueProblem,
}
pub enum ValueStep {
    Item(usize),
    Key(RecordKey),
    Payload,
}
pub enum ValueProblem {
    // ...
    DuplicateKey(Duplicate<RecordKey>),
    Type(TypeError),
    // ...
}
```

```rust
// new in crates/isograph_compiler/src/check_value.rs, after
pub struct Scope {
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}
pub(crate) fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    push: &mut impl FnMut(WithSpan<ValueProblem>),
);
pub enum ValueProblem {
    // ...
    DuplicateKey(RecordKey),
    Type(TypeProblem),
    // ...
}

// new in crates/iso_types/src/number.rs, after
pub fn exact_number(text: NumberLiteralText) -> Option<f64>;
pub fn finite_number(text: NumberLiteralText) -> Option<f64>;
```

`Scope` moves to the compiler unchanged. `ValueError` and `ValueStep` are removed. `LiteralMismatch`, `NameMismatch`, `VariableMismatch`, `QualifiedVariant`, `Constructor` and `ConstructorShapeMismatch` move to the compiler; `QualifiedVariant`, `Constructor` and the shape errors hold the compiler's `WrittenValueType`, whose arguments are resolved `IsoType`s in place of `WrittenType`s. The other variants of `ValueProblem` are unchanged.

`iso_types`, fields and selections:

```rust
// from crates/iso_types/src/fields.rs, in #1206
pub struct Fields {
    pub(crate) all: Vec<Option<Field>>,
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
    pub(crate) invalid: BTreeSet<FieldName>,
}
pub struct ValidatedFields {
    pub fields: Fields,
    pub errors: Vec<FieldError>,
}
pub struct Field {
    pub(crate) parent_type_parameters: Vec<TypeParameterName>,
    pub(crate) parent: IsoType,
    pub(crate) name: FieldName,
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) to: Option<IsoType>,
}
impl Declarations {
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
        invalid_names: &[FieldName],
    ) -> ValidatedFields;
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError>;
}
impl Fields {
    pub fn field(&self, index: usize) -> Option<&Field>;
    pub fn resolve_selection(
        &self,
        declarations: &Declarations,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection<'_>, NonEmpty<SelectionError>>;
}
impl Field {
    pub fn parent_key(&self) -> ParentKey;
    pub fn scope(&self) -> Scope;
}
pub struct ResolvedSelection<'a> {
    pub field: &'a Field,
    pub type_arguments: Vec<IsoType>,
    pub parameters: Vec<Parameter>,
    pub record: Option<IsoType>,
}
pub struct FieldError {
    pub field: usize,
    pub problem: FieldProblem,
}
pub struct FieldOverlap {
    pub other: usize,
    pub record: IsoType,
}
pub struct FieldTypeError {
    pub position: FieldTypePosition,
    pub error: TypeError,
}
pub enum FieldTypePosition {
    Parent,
    Parameter(VariableName),
    To,
}
pub struct TypeArgumentError {
    pub type_argument: usize,
    pub error: TypeError,
}
pub struct ArgumentError {
    pub argument: usize,
    pub error: ValueError,
}
```

```rust
// new in crates/isograph_compiler/src/field_declaration.rs and resolve_selection.rs, after
#[memo]
pub fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldOfName>;
#[memo]
pub fn field_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> FieldValidity;
#[memo]
pub fn field_scope<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<Scope>;
pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    record: &IsoType,
    selection: &Selection,
) -> Result<ResolvedSelection, UnresolvedSelection>;
pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    parameters: &[Parameter],
    selection: &Selection,
) -> Vec<WithSpan<ArgumentListError>>;
pub struct ResolvedSelection {
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
    pub parameters: Vec<Parameter>,
    pub record: Option<IsoType>,
}
pub struct FieldOverlap {
    pub earlier: DefinitionLocation,
    pub record: IsoType,
}

// new in crates/iso_types/src/matching.rs, after
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>>;
pub fn common_record(
    earlier_type_parameters: &[TypeParameterName],
    earlier: &IsoType,
    later_type_parameters: &[TypeParameterName],
    later: &IsoType,
) -> Option<IsoType>;
pub fn parent_key(parent: &IsoType) -> ParentKey;
```

`Fields`, `ValidatedFields`, `Field`, `FieldError`, `FieldTypeError`, `FieldTypePosition`, `TypeArgumentError` and `ArgumentError` are removed. The parts of `Field` are the memos of its key: the parent and the parent type parameters are in `fields_named`, the type parameters are `field_type_parameters`, the parameters are `field_argument_definitions`, the type after `to` is `selectable_kind`, and `Field::scope` is `field_scope`. `Field::parent_key` is `parent_key` of the parent. `ResolvedSelection` holds the key of its field in place of a borrow of it, so a memo can return it. `FieldProblem`, `SelectionError`, `ParentMismatch`, `TypeArgumentCountMismatch`, `ArgumentListError` and `SelectionArgumentCountMismatch` move to the compiler: `DuplicateTypeParameter` and `DuplicateParameter` hold the name alone, `Type` holds a `TypeProblem`, `SelectionError::TypeArgument` holds a `TypeProblem`, and `ArgumentListError::Argument` holds a `ValueProblem`. `Parameter`, `ParentKey`, `ParentKeyEntity`, `ParentKeyKind` and `SpecificParent` stay in `iso_types`; `ParentKeyKind::General` and `SpecificParent::name` hold an `EntityName` in place of a `&str`, because the name is interned.

`iso_types_typescript`:

```rust
// from crates/iso_types_typescript/src/typescript.rs and javascript.rs, in #1207
pub fn typescript_declaration(name: &EntityName, entity: &Entity) -> TypeScriptDeclaration;
pub fn typescript_parameters(field: &Field) -> TypeScriptTuple;
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
) -> JavaScriptValue<VariableName>;
pub enum JavaScriptValue<V: Display> {
    // ...
    Number(String),
    Boolean(BooleanLiteral),
    // ...
}
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}
pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm;
```

```rust
// from crates/iso_types_typescript/src/typescript.rs and javascript.rs, after
pub fn typescript_declaration(name: EntityName, entity: &Entity) -> TypeScriptDeclaration;
pub fn typescript_parameters(parameters: &[Parameter]) -> TypeScriptTuple;
pub enum JavaScriptValue<V: Display> {
    // ...
    Number(NumberLiteralText),
    Boolean(BooleanLiteral),
    // ...
}
pub enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}
pub fn wrapper_form(payload: &IsoType) -> WrapperForm;
```

`javascript_value` moves to the compiler, because it walks the parse and reads `entity_shape`, and it orders the keys of a record value by name in place of the declaration order of its struct. `BooleanLiteral` moves from `iso_types` into `javascript.rs`, which is its only reader. `WrapperForm` and `wrapper_form` become `pub`, because `javascript_value` reads them from the compiler. `typescript_parameters` takes the parameters of a valid field, which the compiler collects from `field_argument_definitions`.

`isograph_compiler`, the memos that change:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, at #1224
#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>>;
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<ArgumentDefinition>>;
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: EntityName,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>>;
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>>;
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, CheckFailure<TypeProblem>>,
}
```

`SelectableKey` is the key of PR 6 of iso-types-integration.md. Below PR 6 it is `SelectableKey { entity, selectable }`, the name that the parent is written with and the field's name, as `field_declaration` keys today.

## Open questions

1. One map memo or a walk per name. Upstream walks every literal once in `client_selectable_declaration_map_from_iso_literals` and reads one key per lookup (`client_declaration_access.rs:23-99`). i2 walks every literal in each per-name memo (`source_entity_definitions`, `field_declaration`), and this design adds `entity_declaration` and `fields_named` in the same shape. Option A, i2's walk per name: an edit of any literal re-invokes every per-name memo that a reader called, each a walk of every literal, so one edit costs the number of names read times the number of literals. Option B, upstream's map: one memo per kind (`entity_declarations_by_name`, `field_declarations_by_name`) walks every literal and returns a `BTreeMap` from the name to its declarations in source order, and each per-name memo reads one entry; one edit costs one walk and one lookup per name, and every per-name memo then backdates. B is cheaper and is upstream's pattern, and it changes the existing `source_entity_definitions`, `source_selectable_definitions` and `field_declaration` too, so it is a prefactor of its own. Held: A in this design, so that the new memos have the shape that the owner asked for, and B as a separate prefactor below #1203 if the owner wants the cost of A gone. The owner decides.
2. The rule for `InvalidDeclaration` inside a declaration (behavior 6). Option A, the held rule: report `B` when it is invalid without passing the declaration itself; order-independent, and it costs one walk of `entity_dependencies` per name in a type of the declaration. Option B: report every invalid name other than the declaration's own name; one memo read per name, and it reports `InvalidDeclaration` of `B` in `A` when `B` is invalid only through `A` (`struct A { x: Missing, b: B }` with `struct B { a: A }`), so a cycle reports itself. Option C: the fixpoint's rounds, which reproduce the earlier output exactly, and which no memo keyed by one name can compute without walking the whole project. Held: A.
3. Who may build an `IsoType`. `IsoType::apply` checks the arity of a head, but which head a name refers to, and whether its declaration is valid, is decided in the compiler, so nothing in `iso_types` stops a caller from applying a head of an entity that does not exist. Option A, held: `apply` is `pub`, and `resolve_type` is its only caller outside `iso_types` and its tests. Option B: `IsoType` moves into the compiler, and `match_parent`, `common_record`, `parent_key` and `iso_types_typescript` move with it or take the compiler as a dependency, which undoes the separation of what does not read the parse. Option C: `iso_types` resolves through a lookup closure over its own tree of names, which is a copy of the parse. The invariant that a type names only valid entities is then held by the one caller in A.
4. The granularity of decision W. Option A, held: one type annotation is resolved or `Unparsed`, and one value slot is checked or skipped. Option B: report the problems of the parts of a type that parsed too, `UnknownName` of `Missing` in `Result<Missing, >`; more diagnostics on half-typed text, which the editor shows while the user types. Option C: one declaration, as before, which is behavior 1 reverted. The owner decides between A and B.
5. The parser tests that assert written forms. Option A, held: the written forms and their conversion move under `#[cfg(test)]` into `iso_syntax_tests.rs`, and the tests keep their assertions; a test-only copy of the shape of the parse exists to compare structure without spans. Option B: each test asserts the parse through the existing helpers `item_of`, `entity_of`, `selectable_of`, `selection_of` and `node_of`, and the copy is gone; every one of those tests changes in #1203. The owner decides.
6. The selection set of a field with an error (behavior 5). Option A, held: checked whenever the scope resolves, so a typo in `to` does not hide the errors of the selections below it. Option B: checked only for a valid field, as before; fewer diagnostics, and a later declaration of a key and an earlier one behave alike. A later declaration with the key of an earlier one has its selection set checked through `literal_field` either way under A, and under B it has none.
7. `entity_shape` of `String`, `Boolean`, `Number` or `Array` is `UnknownName`, because no entity has the name; its readers handle those four names first, through `built_in_head`. Option A, held: that contract, written on the memo. Option B: a memo keyed by `EntityHead`, which a caller still constructs, so it proves nothing more. Option C: one lookup that returns the head and the shape together, which `resolve_type` cannot read without a cycle through the shape of a recursive entity.
8. The order of #1205 to #1207 and PRs 1 to 9. The memos of #1203 to #1207 have no reader outside their tests until PR 1, as the iso type crates had none before. Option A, held: keep the order, with `#[cfg_attr(not(test), expect(dead_code))]` on the `pub(crate)` items until PR 1. Option B: fold #1205 into PR 1, #1206 into PRs 2, 6 and 8, and #1207 into PR 1 and PR 4, so that each memo arrives with its reader; the PRs get larger and the tests of the examples arrive in pieces.
9. Where `kind` goes in a generated record. Option A, held: `kind` first, then the keys by name, as the examples print `{ kind: 'Range', from: 1, to: 16 }`; the order is canonical, because the source cannot move `kind`. Option B: `kind` sorted among the keys by name, `{ from: 1, kind: 'Range', to: 16 }`, which is the letter of "ordered by name" and moves the tag of a record away from a fixed place. The owner decides.
10. A value with a duplicate key parses, and the check reports the duplicate. Held, as #1203.
11. Block strings are not values. Held, as #1203.
12. A number converts to TypeScript as its written text, which JavaScript reads as the same `Number`. Held, as #1203.
13. A field's parent resolves with only the type parameters after `field` in scope, so a type parameter after the name is an unknown name in the parent. Held, as #1203.
