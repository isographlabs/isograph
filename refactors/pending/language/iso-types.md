# Iso types

[Declaration validity](declaration-validity.md) specifies how a lookup distinguishes missing and malformed definitions. [Generic declaration readers](iso-types-interim-readers.md) specifies how steps 16, 18 and 20 retain arity, parameter positions and fields with invalid targets. These amendments supersede the corresponding signatures and staging below.

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid. A host language may reject a declaration that it cannot convert, as a host error of its own (`TypeScriptHostError::KindKey`, "TypeScript").

The cases are [iso-types-examples.md](iso-types-examples.md), and every example there is a test. The algorithms are [iso-types-algorithms.md](iso-types-algorithms.md). The iso syntax is parsed by `isograph_parser`, whose grammar, nodes and errors are in [iso-types-integration.md](iso-types-integration.md), "The parser of the iso syntax".

The checks run in `isograph_compiler` as memos and plain functions over the parse of each literal, as i2 already checks entities, fields and selections. Each memo is keyed by the name that answers its question, and each error is a `ValidationError` that i2's per-item validation finds by walking the literal that holds it. `iso_types` holds what depends on neither the parser nor pico: resolved types, the built-in entities, matching and unification of parents, and parent keys. `typescript_artifacts` converts iso types to its own TypeScript AST. "Where the checks run" gives the memos and the reasons, and "The PRs" says which PR adds each item and lists every change from the code of the earlier stack (#1203 to #1207), whose `iso_types` validates a whole project in `validate_declarations` and `validate_fields`. That whole-project API is replaced by this doc and is not described as current anywhere in it.

The code lands as the PRs of [iso-types-integration.md](iso-types-integration.md), "The PRs": the prefactors, then the core PRs, which add `iso_types` and the iso type conversion of `typescript_artifacts` one concern at a time with their unit tests, then for each feature a parser PR and the PR that adds the compiler memos, the generated output and the LSP behavior of this doc for that feature. No body is `todo!()`, and every PR passes `cargo test --workspace` and CI.

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Crates

- `crates/iso_types` holds the interned names, the resolved type `IsoType`, the named entity `NamedEntity` and its shape, the built-in entities `BUILT_INS`, the application of a type head to its arguments, substitution, the one-way matching of a parent against a record type, the unification of two parents, and the parent key of a field. Every function in it is a plain function over these values. It depends on `intern`, `string_key_newtype`, `serde`, `prelude`, `derive_more` and `thiserror`. It depends on neither pico nor `isograph_parser`, and it has no spans and no source text. The core crate contains no host-language representation. `typescript_artifacts` receives a `BuiltIn` and owns its total TypeScript transformation, as specified in [the complete boundary change](core-host-boundary.md).
- `crates/isograph_compiler` holds the memos and the functions that read the parse: the definitions of an entity name (`schema.rs`), the entity memos (`entity_declaration.rs`), the resolution of a type (`resolve_type.rs`), the field memos (`field_declaration.rs`), the value check, which also lowers a checked value to the plan's `ArgumentValue` (`check_value.rs`), the resolution of selections and entrypoints and the argument check (`resolve_selection.rs`), and the error variants of `ValidationError`, which `iso_literal_validation_errors_in_file` reports (`validation.rs`).
- `crates/typescript_artifacts` converts an `IsoType`, a `NamedEntity` and a field's parameters to the nodes of its `module.rs` (`iso_type.rs`), and prints a plan's `ArgumentValue` as the plan's data (`execution_plan.rs`). It depends on `iso_types`.
- No `iso_types_tests` crate and no `iso_types_typescript` crate exist. The tests of the examples are tests of the compiler's memos through a test database, of `iso_types`, and of `typescript_artifacts` (see "Tests").

As upstream does, every name that can repeat is interned. `iso_types` defines its names with `string_key_newtype!` and depends on `intern`, `string_key_newtype` and `serde` for them. Each name keeps the name that i2 gives it today (`EntityName`, `SelectableName`, `ValueKeyName`, `StringLiteralValue`, `VariableName`, `NumberLiteralText`), and `TypeParameterName` and `VariantName` are new. `common_lang_types` defines no second version of these names: it depends on `iso_types` and re-exports each unchanged, with no `as`, so one concept has one name and one type and no code converts between two. `crates/prelude/src/postfix_constructors.rs` lists `iso_types` in `RUST_ROOTS`.

A type derives `Ord` or `Hash` in the PR whose code first orders or hashes it. A memo key derives `Hash` (`SelectableKey`, `EntityName`), and an `IsoType` gains `Hash` and `Ord` in PR 8, whose `WrapperArgumentValue` holds a type inside `ArgumentValue`, which derives both.

## Where the checks run

Upstream builds one map of every client field declaration from every literal, `client_selectable_declaration_map_from_iso_literals` (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:23-87`), which iterates `db.get_iso_literals().tracked()` and `parse_iso_literal_in_source` and keeps the first declaration of each `(EntityName, SelectableName)` with a diagnostic on each later one (`:158-176`). A per-key memo reads one entry of that map, `client_selectable_declaration` (`:89-99`), and the processing of one declaration is a memo keyed by its interned declaration, `add_client_scalar_selectable_to_entity(db, MemoRef<ClientFieldDeclaration>)` (`../isograph/crates/isograph_schema/src/process_client_field_declaration.rs:167-171`). Upstream's entities are one map too, built with the built-in scalars first and the parsed items after them through one insertion function (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-47`, `../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`). Upstream's diagnostics carry an embedded location (`../isograph/crates/common_lang_types/src/location.rs:30-35`), and its whole-schema validation is the memo `validate_entire_schema` (`../isograph/crates/isograph_schema/src/validate.rs:31-37`).

i2 keys its schema memos by name and reads the parse through the per-literal memos. `source_entity_definitions(db, client, entity_name)` (`crates/isograph_compiler/src/schema.rs:333-354`) walks `source_iso_literal_items` and returns every definition of the name, `entity_definitions` and `entity_named` read it (`schema.rs:102-136`), and `field_declaration(db, client, field)` (`crates/isograph_compiler/src/field_declaration.rs`) returns a copy of the parse of the first declaration of a field. A later memo reads one part of that copy: `field_argument_definitions` reads the parameter list. `iso_literal_validation_errors_in_file(db, client, path)` (`crates/isograph_compiler/src/validation.rs:147-173`) walks each literal of a file and calls `item_validation_errors` (`:184-223`) on its item, which calls those memos, so each error holds the span of its node in the literal, and `LiteralSpan::in_file` places it in the file.

`source_entity_definitions` makes one pass over the literals for one name, as on i2. Its result owns the definitions, with the `BUILT_INS` entry first. Each declaration keeps its parse, literal site and host context together, as `field_declaration` does (`crates/isograph_compiler/src/field_declaration.rs:22-54`). `entity_definitions` borrows the list and `entity_declaration` borrows the first definition's parse. A memo returns an owned value and a function that borrows a memo's result is a plain function (pico.md, "Memos return owned values"). The field memos read the parser's AST through `field_declaration`. Each memo is keyed by `EntityName`, `SelectableName` or `SelectableKey`.

The problems that the checks find are `ValidationError` variants, which `item_validation_errors` reports item by item, as it reports `UnknownEntity` and `DuplicateDefinition` today. Upstream has one diagnostic per condition (`entity_not_defined_diagnostic`, `../isograph/crates/isograph_schema/src/memoized/client_selectable_access.rs:261-266`), so a condition that i2 already reports keeps its `ValidationError` variant and its message ("Errors").

```text
source_entity_definitions(name)             the entry of BUILT_INS of the name, then each declaration, in source order
  -> BUILT_INS, source_iso_literal_items
entity_definitions(name)                    the borrowed definitions
  -> source_entity_definitions(name)
entity_named(name), entity_literal_context(name)
  -> entity_definitions(name)
entity_declaration(name)                    the parse of the first definition, when it is a declaration
  -> entity_definitions(name)
named_type_head(name)                       the head of the first definition of the name
  -> entity_definitions(name)
entity_dependencies(name)                   an error of its own, or the declared entities that its types name
  -> entity_declaration(name)
  -> named_type_head(each name in its types)
entity_validity(name)                       whether an entity reachable from the name has an error of its own
  -> entity_dependencies(each reachable name)
entity_shape(name)                          the type parameters and the shape of a valid entity
  -> entity_definitions(name), entity_validity(name)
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

iso_literal_validation_errors_in_file(path) every validation error of the literals of the file, at its span
  -> parsed_iso_literals_in_file(path), and the memos above
```

A part of a literal that did not parse affects only the memos that read that part. `named_type_head` reads the type parameter list of a declaration and not its body, `fields_named` reads a field's parent and the type parameter list after `field`, and `field_argument_definitions` reads the parameter list. A field whose type after `to` did not parse keeps its key, its parent and its parameters: `fields_named` lists it with its key, its overlaps are checked, its parameter types are checked, its selection set is checked when its scope resolves, and go to definition finds it from a selection of its name. A memo that answers whether a whole declaration is valid (`entity_validity`, `field_validity`) reads every part, so a parse error anywhere in the declaration makes it invalid.

Locations follow `iso_literal_validation_errors_in_file`: the functions that find errors walk the parse of the literal, so each error is `WithSpan<T>` with the span of its node in the literal, and a related location is a `DefinitionLocation`, as E1 reports a later definition. `iso_types` never sees a location. `source_entity_definitions` and `field_declaration` return a parse, whose spans are relative to the literal, and `fields_named` holds the `DefinitionLocation` of each declaration, so an edit that moves a node changes them. The memos that read them (`named_type_head`, `entity_validity`, `entity_shape`, `field_validity`, `field_scope`, `field_type_parameters`, and `field_argument_definitions` and `selectable_kind` on success) hold no span, so they re-invoke, their results are `==`, and their readers do not re-invoke. An error value holds the spans of the literal that it is in. The related location of `DuplicateDefinition` is the `DefinitionLocation` of the first definition's name, which `entity_definitions` and `fields_named` compute from `IsoLiteralStartIndex` and the name's span, as E1 does.

Recursion. A declaration may name itself and later declarations (`struct Path { parent: Option<Path> }`), so the validity of an entity cannot be a memo that reads the validity of each entity that it names: pico panics on a cycle. `entity_dependencies` reads only the arity of each name that its types name (`named_type_head`), which reads only the type parameter list, and `entity_validity` walks the graph of `entity_dependencies` with a set of visited names inside one body. No memo reads itself. An entity is invalid when an entity reachable from it through the names in its types, itself included, has an error of its own, which is the set that the fixpoint of the pushed `validate_declarations` computed by validating the declarations without an error again until none gained an error.

Cost. Each per-name memo walks every literal, as `source_entity_definitions` does, so an edit of any literal re-invokes each per-name memo that a reader has called, and each result that is `==` stops there. `entity_validity` reads one `entity_dependencies` per reachable name. `source_entity_definitions` holds the parse of each declaration of its name, so an edit inside a declaration's body re-invokes `entity_named`, whose result holds no parse and is `==` when the name, the location, the keyword and the description are unchanged.
## Types

```text
// from crates/isograph_parser/src/types.rs, the grammar of a type
type = name , [ "<" , type , { separator , type } , [ separator ] , ">" ] ;
```

A type is a named entity applied to type arguments, or a type parameter in scope. The built-in named entities are `String`, `Number`, `Boolean`, `Array<T>`, and the enums `Option<T>`, `Result<T, E>` and `Never`:

```text
// from crates/iso_types/src/built_in.rs, the shapes of BUILT_INS
entity String
entity Number
entity Boolean
entity Array<T>
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
enum Never {}
```

- `String`, `Number`, `Boolean` and `Array<T>` are opaque entities. What sets them apart from a declared opaque entity is data of their entries of `BUILT_INS`: the literal that has each as its type. Core checks use that data; the TypeScript backend owns its rendering choices.
- `Number` is an IEEE double. There is no other number type.
- `Never` is an enum without variants. It has no values, and it is a type like any other: it is not a subtype of anything, and only `Never` fits `Never`.
- There is no `null`, no tuple, no inline union, no inline object type and no literal type.
- A name in a type refers to a type parameter in scope, then to the first definition of the name. The definitions of a name are its entry of `BUILT_INS`, then its declarations in source order. A type parameter takes no type arguments.

A type as written is the parser's `TypeAnnotation`, a name and its type arguments:

```rust
// from crates/isograph_parser/src/types.rs
pub struct TypeAnnotation {
    pub name: WithSpan<EntityNameWrapper>,
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}

pub struct TypeArgumentList(
    pub NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
);
```

A resolved type is an `IsoType`:

```rust
// from crates/iso_types/src/iso_type.rs
/// A type whose names all refer to entities, each with the number of type
/// arguments that it takes, or to type parameters in scope. Printed in the
/// syntax of an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind;

    /// The entity of `head` applied to `arguments`, in order. `Err` when
    /// `head` takes another number of type arguments.
    pub fn apply(
        head: EntityHead,
        arguments: Vec<IsoType>,
    ) -> Result<IsoType, TypeArgumentCountError>;

    /// The type parameter `name`, which takes no type arguments.
    pub fn parameter(name: TypeParameterName) -> IsoType;

    /// `self` with each type parameter that `substitution` holds replaced
    /// by its type. A type parameter that it does not hold stays.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType;
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum TypeKind {
    /// A named entity, built-in or declared, with its type arguments.
    #[display("{_0}")]
    Entity(EntityType),
    #[display("{_0}")]
    Parameter(TypeParameterName),
}

/// An entity with its type arguments.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType {
    pub(crate) name: EntityName,
    pub(crate) arguments: Vec<IsoType>,
}

impl EntityType {
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}

/// What a name that no type parameter in scope has refers to: the entity
/// of its first definition, with the number of type arguments that it
/// takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityHead {
    pub name: EntityName,
    /// The number of type parameters of its first definition.
    pub arity: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Wrong number of type arguments: `{entity}` takes {declared}, and this type passes {passed}."
)]
pub struct TypeArgumentCountError {
    pub entity: EntityName,
    pub declared: usize,
    pub passed: usize,
}
```

`IsoType::apply` and `IsoType::parameter` are the only constructors of an `IsoType` outside `iso_types`, so the arity of every entity in a type was checked against the head that resolved it, and a type parameter, which has no arity, is built by the function that cannot fail. Which head a name refers to is decided in the compiler, which reads the definitions, and `resolve_type` is the only caller of `IsoType::apply` and `IsoType::parameter` outside `iso_types` and the tests. The fields of `IsoType` and `EntityType` are `pub(crate)`, and the compiler and `typescript_artifacts` read them through `kind`, `name` and `arguments`. Two types are equal when they are the same entity with pairwise equal type arguments, or the same type parameter. Equality is the only relation between types: there is no subtyping, no promotion and no variance. `struct A(Array)` reports "Wrong number of type arguments: `Array` takes 1, and this type passes 0."

`TypeKind` has no variant per built-in entity, because a built-in entity differs from a declared one only in data that its entry of `BUILT_INS` holds. Upstream's `String`, `Int`, `Float`, `Boolean` and `ID` are entities in the one map, each with its JavaScript type as data (`target_platform: STRING_JAVASCRIPT_TYPE`, `../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50-135`), and its literal check compares entity names (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:22-52`, `:173-223`). `IsoType::apply` takes an `EntityHead`, because only an entity has an arity to check, and a type parameter written with type arguments, `T<Number>`, is the resolve problem `TypeParameterArguments`, which holds the `TypeParameterName`, so no type parameter name is converted to an `EntityName`. `TypeArgumentCountError` is named for what it counts, and its fields and its message follow i2's count errors, `TooManyFieldArguments` and `ArgumentCountError` (`crates/isograph_compiler/src/validation.rs:91-105`): "`{field}` takes {declared}, and this selection passes {passed}."

The names:

```rust
// from crates/iso_types/src/names.rs
use string_key_newtype::string_key_newtype;

// The name of a named entity, built-in or declared: `Cursor` in
// `struct Cursor(String)`, and `String`.
string_key_newtype!(EntityName);

// A key of a record struct or of a record value: `from` in
// `struct Range { from: Number }` and in `Range { from: 1 }`.
string_key_newtype!(ValueKeyName);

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
string_key_newtype!(SelectableName);

// The characters between the quotes of a string, as written, with each
// escape sequence: `say \"hi\"` in `"say \"hi\""`.
string_key_newtype!(StringLiteralValue);

// The text of a number as written, with its sign: `-0`, `1.5`, `1e10`.
string_key_newtype!(NumberLiteralText);
```

The built-in entities are one list, `BUILT_INS`, and each language-level fact about a built-in entity is a field of its entry:

```rust
// from crates/iso_types/src/built_in.rs
/// A named entity that no literal declares.
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltIn {
    pub name: EntityName,
    /// A sentence that describes the entity.
    pub description: &'static str,
    pub type_parameters: Vec<TypeParameterName>,
    pub shape: BuiltInShape,
    pub literal_kinds: &'static [LiteralKind],
}

#[derive(Debug, PartialEq, Eq)]
pub enum BuiltInShape {
    Opaque,
    /// Each variant, with the type parameter that its payload is.
    Enum(Vec<(VariantName, Option<TypeParameterName>)>),
}

/// The kind of a literal value, whose type is a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralKind {
    String,
    Integer,
    Float,
    Boolean,
    /// A list, `[1, 2]`. Its items have the expected array type's element type.
    List,
}

impl LiteralKind {
    /// The entry whose entity is the type of a literal of this kind.
    pub fn built_in(self) -> &'static BuiltIn;
}

pub static BUILT_INS: std::sync::LazyLock<[BuiltIn; 7]>;

/// The entry named `name`.
pub fn built_in(name: EntityName) -> Option<&'static BuiltIn>;

impl BuiltIn {
    pub fn head(&self) -> EntityHead;
    pub fn named_entity(&self) -> NamedEntity;
}

```

`BUILT_INS` holds `String`, `Number`, `Boolean` and `Array`, each with `BuiltInShape::Opaque`, then `Option`, `Result` and `Never` with the type parameters and the variants above. The [host boundary](core-host-boundary.md#typed-built-in-names) defines the initializer and TypeScript conversion. `built_in` compares interned entity names. `head` takes the arity from the length of `type_parameters`. `named_entity` copies the parameters in order and converts each enum payload parameter to an `IsoType`.

Upstream checks each literal against an entity name in [the upstream argument check](https://github.com/isographlabs/isograph/blob/00f71267c/crates/isograph_schema/src/validate_argument_types.rs#L173). The iso type checker gets that name from the same entry that defines the entity. Each entry lists its `literal_kinds`. The entry for `Number` lists both `Integer` and `Float`. The entries for `String`, `Boolean` and `Array` list `String`, `Boolean` and `List` respectively. The enums have empty lists.

`LiteralKind::built_in` finds the entry whose list contains the given kind. The lookup uses `expect("every literal kind belongs to a built-in entity")` because the type of a slice cannot express coverage of an enum. The test checks that each kind occurs exactly once and belongs to the expected entity.

The TypeScript backend transforms each canonical built-in through `typescript_form(&BuiltIn)`. Its resulting `TypeScriptForm` determines both type conversion and wrapper representation. Declared entities take the backend alias branch; core built-in entries contain no host-language form. A later declaration of a built-in name is not its first definition.

The resolution of a written type is in the compiler, because it walks the parse:

```rust
// new in crates/isograph_compiler/src/resolve_type.rs
/// Why a type or a selection has no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckFailure<TProblem> {
    /// A slot under it did not parse: an `Err` slot or a slot with
    /// `extra`. The parse error is its only error.
    Unparsed,
    Problems(NonEmpty<WithSpan<TProblem>>),
}

/// A problem of a type, which `ValidationError` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeProblem {
    Name(NameProblem),
    TypeArgumentCount(TypeArgumentCountError),
    /// A type parameter written with type arguments, `T<Number>`.
    TypeParameterArguments(TypeParameterName),
}

/// Why a name in a type has no head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(UnknownEntityError),
    InvalidDeclaration(EntityName),
}

/// `annotation` with each name resolved to a type parameter of
/// `type_parameters`, then through `lookup`. A name problem is at the name,
/// and an argument count is at the whole annotation.
pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, CheckFailure<TypeProblem>>;

/// Each type of a type argument list, resolved as `resolve_type` resolves
/// one type.
pub(crate) fn resolve_type_arguments(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    arguments: &TypeArgumentList,
) -> Result<NonEmpty<IsoType>, CheckFailure<TypeProblem>>;

/// The lookup of every reader of a type outside the validation of a
/// declaration: `named_type_head`, and `InvalidDeclaration` for a declared
/// entity whose `entity_validity` is `Invalid`.
pub(crate) fn type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_;

/// The declared head, independent of the validity of its definition.
pub(crate) fn declared_type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, UnknownEntityError> + '_;

/// `type_lookup`, where an entity is invalid only when an entity with an
/// error of its own is reachable from it without passing `declaration`.
pub(crate) fn type_lookup_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: EntityName,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_;
```

PR 10 resolves the name of `TypeAnnotation` (`crates/isograph_parser/src/types.rs:15-22`) against an empty type parameter scope and calls `IsoType::apply` with no arguments. A declaration takes zero arguments at this step. `BuiltIn::head` already gives each entry its arity, so `struct A(Array)` reports `TypeArgumentCount` with `declared: 1` and `passed: 0`. PR 16 adds `TypeArgumentList` to the parser. PR 17 adds `resolve_type_arguments`, `TypeProblem::TypeParameterArguments` and its `ValidationError` variant, and resolves each argument in the declaration's scope.

`resolve_type` is the one function that resolves a written type, for every reader: a declaration, a field header, a value's type, a selection's type arguments and an entrypoint's record type. A type with a slot that did not parse is `CheckFailure::Unparsed` and reports nothing else, as decision W of iso-types-integration.md says for the earlier conversion: no check reads text that the user did not write. A type whose name has an error and whose arguments do not resolve reports each of those errors: `struct B(A<Missing>)`, where `A` has an error, reports `InvalidDeclaration` of `A` and `UnknownEntity` of `Missing`. A type whose name and arguments resolve and whose argument count is wrong reports the count, and a type parameter written with type arguments reports `TypeParameterArguments` at the whole annotation. An unknown name is i2's `UnknownEntityError`, "Entity `Missing` is not defined." (`crates/isograph_compiler/src/validation.rs:107-109`), which validation reports today for an unknown parent or target. `TypeProblem` and `NameProblem` are the narrow types of what a lookup and a resolution can return; "Errors" maps each variant onto the `ValidationError` variant of its condition.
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

- Every declaration declares a named entity, in one namespace with the built-in entities. `entity` declares an opaque entity: the host gives its self type. `struct` is a wrapper or a record. `enum` is a list of variants, each a unit or one wrapped type.
- An enum may have no variants. `enum Void {}` is a type with no values, and it is a different type from `Never`.
- A payload in parentheses holds exactly one type. The parser reads it as a list, so `struct Pair(Number, String)`, `struct Cursor()` and `enum Shape { Pair(Number, String) }` parse, and each does not compile, with `WrappedTypeCount`.
- A struct needs a payload, so `struct Clock` is a parse error. A variant is not a record, so `enum Shape { Rect { w: Number } }` is a parse error. An opaque entity has no payload, so `entity Clock(Number)` is a parse error.
- A variant is not a type. `struct A(Compact)` does not compile when `Compact` is only a variant.
- A declaration may refer to any declaration, itself and later ones included. Recursion needs no rule.
- A type parameter that no payload uses is allowed. `Id<User>` and `Id<Post>` are different types.
- No name is reserved as a keyword: `entity entity` declares an opaque entity named `entity`. A built-in entity (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result`, `Never`) is the first definition of its name, so a declaration of a built-in name is a later definition of that name and has the error of every later definition, "Entity `Number` is defined more than once." No other check of built-in names exists.
- The TypeScript host rejects a record key named `kind`, because the TypeScript object of a record holds its `kind` next to its keys ("TypeScript"). The declaration compiles in the iso type system.

A declaration does not compile when it is a later definition of its name, when it declares a type parameter twice, a type parameter with the name of a type, a record key twice or a variant twice, when a payload in parentheses does not hold exactly one type, when one of its types does not resolve, or when a part of it did not parse. A type does not resolve when a name is unknown, when it names a declaration that does not compile, or when the number of type arguments is wrong.

The parse of a declaration is the parser's `EntityDeclaration`. Every literal whose item parsed is a definition of its name, whether or not a part under the name has a parse error, and the first definition in source order is the definition of the name (E1). The shape of an entity is resolved data in `iso_types`:

```rust
// from crates/iso_types/src/shape.rs
/// The type parameters and the shape of a named entity: a built-in entity,
/// or a declaration that has no error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedEntity {
    pub type_parameters: Vec<TypeParameterName>,
    pub shape: Shape,
}

impl NamedEntity {
    /// The shape of `self` with its type parameters replaced by
    /// `arguments`. Panics when `arguments` does not have one type per type
    /// parameter.
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Shape;
}

/// The types in a shape may be the entity's type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `entity Clock`, and `String`, `Number`, `Boolean` and `Array`. The
    /// host gives the self type of a declared opaque entity.
    Opaque,
    /// `struct Cursor(String)` or `struct Range { from: Number, to: Number }`
    Struct(Payload),
    /// Each variant, by name, and the type of its payload when it has one.
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key, by name.
    Record(BTreeMap<ValueKeyName, IsoType>),
}
```

`NamedEntity` has `pub` fields and no constructor, as `schema::Entity` does (`crates/isograph_compiler/src/schema.rs:18-22`), because no constructor of it would check anything. `applied_shape` asserts with `assert_eq!` that `arguments` has one type per type parameter, and the owner ruled that this impossible state panics: every `arguments` that a reader passes is the type arguments of an `EntityType`, which `IsoType::apply` counted against the arity of `named_type_head`, and `named_type_head` and `entity_shape` both read the one first definition of `entity_definitions`, so the arity and the number of type parameters agree. The type system cannot tie an `EntityType` to the `NamedEntity` of its name, because the two come from two memos. `NamedEntity` is the name of mental-model.md, "Entity", and it does not collide with the compiler's `schema::Entity`, which is a definition of an entity name. `Shape::Opaque` is the shape of every entity that the `entity` keyword declares, and in Rust an entity declared with `entity` is an opaque entity, so "entity" keeps one meaning: any node of the schema. `Struct` and `Enum` are named after their keywords.

A shape holds its keys and its variants by name, because nothing that reads a shape depends on the order in which the source writes them, and no generated file follows declaration order (AGENTS.md, "Coding standards"). Reordering the keys of a struct or the variants of an enum in its literal gives an `==` shape, so no reader of `entity_shape` re-invokes. The order of a declaration's type parameters, of a field's parameters and of the items of a list is positional: a type argument binds the type parameter at its position, an argument fills the parameter at its position, and a list's items keep their order at run time, so these orders stay as written.

### Substitution borrows type arguments

Upstream builds a name index with references to entities (`../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:31-48`). Upstream has no equivalent for applying type arguments. Here the index lives only during `applied_shape`, so it can borrow from the argument slice.

`NamedEntity::applied_shape` checks arity even for an opaque shape. An opaque shape needs no entries and allocates no index. A struct or enum indexes borrowed arguments by parameter name once per application. Both the public `IsoType::substitute` and `applied_shape` call the crate-private `IsoType::substitute_with`. The standard `std::borrow::Borrow` trait lets the same lookup read an owned or borrowed argument. Each parameter occurrence clones its replacement once for the owned output. A replacement keeps its own type parameters. An unused parameter contributes no clone.

Before

```rust
// from crates/iso_types/src/shape.rs
impl NamedEntity {
    /// The shape of `self` with its type parameters replaced by
    /// `arguments`.
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Shape {
        assert_eq!(
            arguments.len(),
            self.type_parameters.len(),
            "the type and shape must come from the same entity definition"
        );
        let substitution = self
            .type_parameters
            .iter()
            .copied()
            .zip(arguments.iter().cloned())
            .collect::<BTreeMap<_, _>>();
        let substitute = |type_: &IsoType| type_.substitute(substitution.reference());
        match self.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Struct(Payload::Wrapper(payload)) => {
                Shape::Struct(Payload::Wrapper(substitute(payload)))
            }
            Shape::Struct(Payload::Record(keys)) => Shape::Struct(Payload::Record(
                keys.iter()
                    .map(|(key, type_)| (key.dereference(), substitute(type_)))
                    .collect(),
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(variant, payload)| {
                        (variant.dereference(), payload.as_ref().map(substitute))
                    })
                    .collect(),
            ),
        }
    }
}
```

After

```rust
// from crates/iso_types/src/shape.rs
impl NamedEntity {
    /// The shape of `self` with its type parameters replaced by
    /// `arguments`.
    pub fn applied_shape(&self, arguments: &[IsoType]) -> Shape {
        assert_eq!(
            arguments.len(),
            self.type_parameters.len(),
            "the type and shape must come from the same entity definition"
        );
        let substitution = match self.shape {
            Shape::Opaque => BTreeMap::new(),
            Shape::Struct(_) | Shape::Enum(_) => self
                .type_parameters
                .iter()
                .copied()
                .zip(arguments)
                .collect(),
        };
        let substitute = |type_: &IsoType| type_.substitute_with(substitution.reference());
        match self.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Struct(Payload::Wrapper(payload)) => {
                Shape::Struct(Payload::Wrapper(substitute(payload)))
            }
            Shape::Struct(Payload::Record(keys)) => Shape::Struct(Payload::Record(
                keys.iter()
                    .map(|(key, type_)| (key.dereference(), substitute(type_)))
                    .collect(),
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(variant, payload)| {
                        (variant.dereference(), payload.as_ref().map(substitute))
                    })
                    .collect(),
            ),
        }
    }
}
```

Before

```rust
// from crates/iso_types/src/iso_type.rs
impl IsoType {
    /// Each replacement keeps its own type parameters.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType {
        match self.kind() {
            TypeKind::Entity(entity) => IsoType(TypeKind::Entity(EntityType {
                name: entity.name,
                arguments: entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute(substitution))
                    .collect(),
            })),
            TypeKind::Parameter(name) => substitution
                .get(name)
                .cloned()
                .unwrap_or_else(|| self.clone()),
        }
    }
}
```

After

```rust
// from crates/iso_types/src/iso_type.rs
use std::borrow::Borrow;

impl IsoType {
    /// Each replacement keeps its own type parameters.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType {
        self.substitute_with(substitution)
    }

    pub(crate) fn substitute_with(
        &self,
        substitution: &BTreeMap<TypeParameterName, impl Borrow<IsoType>>,
    ) -> IsoType {
        match self.kind() {
            TypeKind::Entity(entity) => IsoType(TypeKind::Entity(EntityType {
                name: entity.name,
                arguments: entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute_with(substitution))
                    .collect(),
            })),
            TypeKind::Parameter(name) => substitution
                .get(name)
                .map(Borrow::borrow)
                .unwrap_or(self)
                .clone(),
        }
    }
}
```

### The definitions of an entity name

Upstream inserts the built-in scalars before the parsed items. It represents both as schema entities. A built-in scalar has a missing location and carries its JavaScript type as data (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-66`). The occupied entry keeps its first definition and insertion emits a nonfatal diagnostic with that definition's location when present (`../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`, `:63-71`).

i2 keeps the first definition and retains the later definitions for diagnostics and navigation. A reader of an `Entity` gets the same metadata for every definition (mental-model.md, "Where entities and selectables come from"). `EntityContent` is private to the compiler because constructing a head and a shape needs either the entry's data or the declaration's parse.

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 10
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    /// The name of the declaration in its literal. `None` for a built-in
    /// entity.
    pub definition: Option<DefinitionLocation>,
    pub keyword: EntityKeyword,
    /// The description of a built-in entity's entry. `None` for a
    /// declaration, which has no description.
    pub description: Option<DescriptionValue>,
}

/// The kind of a named entity, which the keyword of its declaration writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum EntityKeyword {
    #[strum(to_string = "entity")]
    Opaque,
    #[strum(to_string = "struct")]
    Struct,
    #[strum(to_string = "enum")]
    Enum,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityDefinition<TLiteralContext> {
    pub entity: Entity,
    pub(crate) content: EntityContent<TLiteralContext>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityContent<TLiteralContext> {
    Declaration(EntityLiteral<TLiteralContext>),
    BuiltIn(&'static BuiltIn),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityLiteral<TLiteralContext> {
    pub site: LiteralSite,
    pub context: TLiteralContext,
    pub declaration: EntityDeclaration,
}

/// The entry of `BUILT_INS` named `entity_name`, then each declaration of
/// it, in source order.
#[memo]
pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<Definitions<EntityDefinition<LiteralContextOf<TProfile>>>>;

pub fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&Definitions<EntityDefinition<LiteralContextOf<TProfile>>>>;

/// The file and host context of the first definition's literal.
/// An undefined name is an error. A definition without a literal gives
/// `None`.
pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)>>;

/// The first definition of `entity_name`.
#[memo]
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Entity>;

/// The name of each entry of `BUILT_INS`, and each name that a literal
/// declares.
#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName>;
```

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 10
/// The literal that holds an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LiteralSite {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
}
```

PR 10 makes `LiteralSite` and its fields `pub(crate)` and derives `Debug, PartialEq, Eq` (`crates/isograph_compiler/src/validation.rs:177-182`). `DefinitionLocation::of_name` combines the site's path and literal start with the span of the entity name. PRs 30 and 32 use the same site with a key or variant span, including for a later definition. A member span is relative to the start of the literal. The file span of the entity name alone cannot locate that start. PR 38 reuses `LiteralSite` in `FieldOfName`.

`source_entity_definitions` calls `Definitions::of` once on `built_in(entity_name)` chained with the matching declarations of `source_iso_literal_items`. The entry gives `definition: None`, the description and the keyword `Opaque` or `Enum` from its shape. A literal gives the location of the name and no description. Its keyword is `Opaque` for an absent body, `Struct` for a wrapper or a record and `Enum` for a variant list. `entity_definitions` borrows the result with `as_ref()` and `entity_named` copies `first.entity`. `entity_names` collects the names of `BUILT_INS` and `declared_entity_names` (`schema.rs:227-238`) in a `BTreeSet` for `types.ts` in PR 15.

`entity_literal_context` reads the same first definition. The separate scan of literals in `schema.rs:240-260` could select a later declaration of a built-in name. `entity_export` (`crates/typescript_artifacts/src/project.rs:23-45`) gets the path and `const_export_name` from the same literal, propagates the unknown entity diagnostic and requires an exported const for an import. It never unwraps an optional `definition` or searches later definitions for an export.

A built-in entity has no literal. The CLI checks for errors before it generates artifacts (`crates/isograph_cli/src/compile.rs:53-69`). Until the compiler resolves the type of each field position, validation reports `StructOrEnumReference` for `Array`, `Option`, `Result` and `Never` in that position. A direct call to `HostLanguage::generate_artifacts` can skip validation. For example, `field Option.a` asks for the parent type in `param_type.rs`, and `entity_literal_context` returns `Ok(None)` for `Option`. The artifact generator returns a diagnostic when the literal is absent.

### The memos of an entity

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs
/// The parse of the first definition of `entity_name`, when it is a
/// declaration. `None` when the first definition is an entry of
/// `BUILT_INS` or the name has no definition.
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&EntityDeclaration>;

/// What `name` refers to in a type where no type parameter in scope has
/// the name: the head of its first definition. The head of a declaration
/// has the number of slots of its type parameter list, and the head of an
/// entry of `BUILT_INS` is `BuiltIn::head`. Reads no body and no validity.
/// `None` when no definition has the name.
#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityHead>;

/// The entities whose validity the validity of `entity_name` reads.
#[memo]
pub(crate) fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityDependencies;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityDependencies {
    /// A part of the first definition failed to parse or has an error of
    /// its own.
    OwnError,
    /// Each name that a type of the first definition names and whose
    /// first definition is a declaration. Empty for a name that
    /// `entity_declaration` does not give a declaration.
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
pub(crate) fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    skipped: &BTreeSet<EntityName>,
) -> EntityValidity;

/// The entity of the first definition of `entity_name`: `named_entity` of
/// an entry of `BUILT_INS`, or the declaration with its types resolved
/// through `type_lookup`. `InvalidDeclaration` when its `entity_validity`
/// is `Invalid`, and `UnknownEntity` when no definition has the name.
#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<NamedEntity, NameProblem>;
```

`entity_declaration`, `named_type_head` and `entity_shape` read `entity_definitions(..).first`, so the first definition is decided once, in `source_entity_definitions`, and a missing name is `None` or `NameProblem::UnknownEntity` from that one lookup. A literal that declares `Number` is a later definition of `Number`, so it never defines what `Number` refers to. `entity_dependencies` of a built-in name is `Names` of the empty set, because an entry of `BUILT_INS` names no declared entity, and no reader of it tests where the name came from: it reads `entity_declaration`, which is `None`. `entity_validity` calls `entity_validity_without` with an empty set, and `type_lookup_without` with the declaration whose errors it reports. `entity_validity_without` is a plain function, because its argument `skipped` is a set that only the errors of one declaration need, and a memo keyed by it would add a derived node per pair of names.

`entity_dependencies` reads the head of each name without asking about validity. The only error of `declared_type_lookup` is `UnknownEntityError`. At the call to `entity_declaration_check`, `entity_dependencies` adapts that lookup with `|name| lookup(name).map_err(NameProblem::UnknownEntity)`. File diagnostics use `type_lookup_without`, which can also report `InvalidDeclaration`. Both pass the same declaration to the same check.

```rust
// new in crates/isograph_compiler/src/entity_declaration.rs
/// Each problem of `declaration`, at the span of its node, with its types
/// resolved through `lookup`, and whether a part of it did not parse. The
/// directive list is not read.
pub(crate) fn entity_declaration_check(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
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

/// A problem of a declaration, which `ValidationError` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DeclarationProblem {
    ShadowingTypeParameter(TypeParameterName),
    DuplicateTypeParameter(TypeParameterName),
    DuplicateRecordKey(ValueKeyName),
    DuplicateVariant(VariantName),
    /// A payload in parentheses that holds no type or more than one.
    WrappedTypeCount,
    Type(TypeProblem),
}
```

`duplicate_entity_error` (`crates/isograph_compiler/src/validation.rs:285-302`) reports `DuplicateDefinition` on each declaration in `later`. Its related location is `first.entity.definition`, which is `None` for a built-in entity. Only the first definition receives `entity_declaration_check`. Parse errors and the checks of directives and host syntax are independent of this check.

`entity_declaration_check` inspects the slots of the declaration. `items_that_parsed` (`crates/isograph_parser/src/chunk.rs:230-237`) drops failed slots and returns items with leftover `extra`, so its result alone cannot establish `PartsParse::Parsed`. An `Err` slot, a slot with `extra` or a type that returns `CheckFailure::Unparsed` makes the declaration `PartsParse::Unparsed` and its dependencies `OwnError`. Each intact sibling still receives its checks.

A wrapper or a variant with parentheses needs exactly one type. When each outer payload slot parsed without `extra`, `WrappedTypeCount` is at the second type or at the parentheses for an empty list. A failed outer slot suppresses the count. `struct Cursor(5)` has only the parse error and `struct Pair(5, Missing)` also reports `UnknownEntity` at `Missing`. Name resolution does not affect the slot count, so `struct Pair(Number, Missing)` reports both `WrappedTypeCount` and `UnknownEntity` at `Missing`. A unit variant has no parentheses and needs no payload check. `entity_shape` reads a wrapped payload only after validity establishes one resolved type.

The errors of a file call `entity_declaration_check` with `type_lookup_without(db, client, name)`, so a type in the declaration of `A` that names `B` has `InvalidDeclaration` when `B` is invalid without passing through `A`: `struct Path { parent: Option<Path>, x: Missing }` reports only `Missing`, and of `struct A { b: B }` and `struct B { a: A, c: C }` with `struct C(Int)`, `A` reports `InvalidDeclaration` of `B` and `B` reports `InvalidDeclaration` of `C`, not of `A`. The first item of a name in one list wins, and each later item of that name has its own error at its own span: `struct Triple<A, A, A>` has `DuplicateTypeParameter` on the second and on the third `A`. Each duplicate check of a list (type parameters, record keys, variants) walks the items that parsed with `prelude::insert_into_set_if_unique`, as `duplicate_argument_definition_errors` does (`validation.rs:372-393`), and reports each `DuplicateKey` it returns. `ShadowingTypeParameter` is on the first occurrence of a distinct name, so `struct Box<String, String>(String)` has one `DuplicateTypeParameter`, on the second `String`, and one `ShadowingTypeParameter`. A type parameter has the name of a type when `lookup` gives anything other than `UnknownEntity` for it.
## Values

```text
// from crates/isograph_parser/src/arguments.rs, the grammar of a value
value          = variable | string | integer | float | "true" | "false"
               | "[" , [ value , { separator , value } , [ separator ] ] , "]"   (* list *)
               | value-type , "(" , value , ")"                                  (* wrapper *)
               | value-type , "{" , [ record-entries ] , "}"                     (* record *)
               | value-type , "." , name , [ "(" , value , ")" ] ;               (* variant *)
value-type     = name , [ "<" , type , { separator , type } , [ separator ] , ">" ] ;
record-entries = name , ":" , value , { separator , name , ":" , value } , [ separator ] ;
```

- A constructed value writes its type's name before its payload, with all of the type's arguments or none: `Option<Number>.Some(5)` or `Option.Some(5)`, `Id<User>("u1")` or `Id("u1")`. Some of the arguments is an error: `Result<Option<Number>>.Ok(...)` is a `TypeArgumentCount` of `Result`. `Foo<>` does not parse.
- Written with all of its arguments, the value's type is resolved like any other type and must equal the expected type.
- Written without arguments, the value's type name must be the expected type's name, and the value takes the expected type's arguments. Nothing is solved: the expected type passes down to the payload, so `Option.Some(Option.None)` where `Option<Option<Number>>` is expected checks `Option.None` against `Option<Number>`. A name that is not the expected type's name is an error that names both (`Option.None` where `Size` is expected, `Option.Some(item)` where `T` is expected). A type that takes no arguments is always written this way, so `Density.Compact` where `Size` is expected is that error too.
- The expected type is always known where a value appears: a parameter's type, a payload's declared type, a key's declared type, a list's item type. A selection has no expected type for its own type arguments, so `printId(user)` still writes `printId<User>`.
- The checker accepts a list such as `[1, 2]` or `[]` when the enclosing parameter, record key, payload or array expects `Array<T>` and every item fits `T`. For any other expected type, the checker reports `LiteralMismatch` at the list.
- The payload, items and keys are checked against the declared types with the type arguments substituted. There is no implicit `Option.Some` and no anonymous literal of a declared type: where `Cursor` is expected, `"abc"` is a `String` and does not fit.
- The type of a literal is the entity of the entry of `BUILT_INS` that `LiteralKind::built_in` gives for its kind: a string is a `String`, an integer and a float are a `Number`, `true` and `false` are a `Boolean`, and the type of each list item is the one type argument of the expected `Array`.
- A variable fits only its exact type. A `Never` variable fits only `Never`.
- A number literal holds its text as written, `NumberLiteralText`. Integer text is retained through the plan and emitted unchanged; ordinary JavaScript number rounding applies, so `9007199254740993` is accepted. `-0` is negative zero. The existing finite-float policy remains: a float must be finite (`1e309` does not fit).
- A bare name is a variable, except `true` and `false`. `null` is a variable name like any other.
- A block string is not a value.
- A record value may write a key twice. It parses, and the check reports each later entry of the key.
- Variants are qualified by their enum's type: `Size.Compact`, `Option<Number>.None`. `Some(5)` is a wrapper value of an entity named `Some`.
- A payload in parentheses holds exactly one value. The parser reads it as a list, so `Cursor("a", "b")`, `Cursor()` and `Option.Some(1, 2)` parse, and the check reports each.
- No constructed value is a value of an opaque entity or of a type parameter. A literal is a value of the opaque entity that its kind names, and a list a value of `Array`.

A value as written is the parser's `NonConstantValue`, and the type that a constructed value writes is its `ValueType`, whose `arguments` is `None` when no `<...>` is written:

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

The finite-float check takes the parser's float node, which holds the text:

```rust
// new in crates/isograph_compiler/src/number.rs
/// `Err` when the `Number` nearest to `float` is not finite.
pub(crate) fn finite_number(float: FloatValue) -> Result<(), NotFinite>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;
```

`finite_number` parses float text with `expect("the lexer reads a number as text that f64::from_str accepts")` and reports a nonfinite result. It remains in the compiler because it takes the parser's `FloatValue`. Integer literals have no exact-representability check. Directive integers are converted only as required by the directive's Rust consumer; they receive no JavaScript precision restriction.

The value check walks the parse, and a value that it checks without a problem is lowered to the plan's `ArgumentValue` in the same walk:

```rust
// new in crates/isograph_compiler/src/check_value.rs
/// The field whose selection set holds the values, and the type parameters
/// and the variables that its values and types can name: the field's type
/// parameters, and its parameters with their types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub(crate) field: SelectableKey,
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}

/// Each problem of `value` against `expected`, at the span of the node
/// that has it, passed to `push`, and the plan's value of `value`. `None`
/// when a problem was pushed or a slot under `value` did not parse.
/// `selected` is the field whose parameter `value` fills.
pub(crate) fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    selected: SelectableKey,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    push: &mut impl FnMut(WithSpan<ValueProblem>),
) -> Option<ArgumentValue<VariableName>>;
```

`check_value` pushes its problems, as AGENTS.md ("`&mut T`") prefers for a walk that finds them at every depth of a value, so its result holds only the value: `Some` when the value has no problem and every slot under it parsed. `resolve_type` returns its problems in `CheckFailure` instead, because `ArgumentDefinition::type_` and `FieldOfName::parent` store them in a memo's result. `check_arguments` collects the pushed problems of every argument and returns `CheckFailure::Problems` when one was pushed, and `CheckFailure::Unparsed` when none was pushed and an argument is `None`, so no reader needs to know which of the two made one value `None`. `check_value` resolves a value's written type with `resolve_type_arguments` and `type_lookup`, and reads the shape of an entity from `entity_shape` of the value's type name, then `NamedEntity::applied_shape`, so it looks no name up twice. A record value with an entry that did not parse reports no `MissingKey`, because that entry may write the key. The plan reads only the value that `check_value` returns, so a value with a problem is never lowered, and no function that lowers a value meets a value that was not checked. `Scope::field` and `selected` are read only by the two variable problems, whose messages name them, as the messages of i2's plan did (`crates/isograph_compiler/src/execution_plan.rs:198-216`).

```rust
// new in crates/isograph_compiler/src/check_value.rs
/// A problem of a value, which `ValidationError` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ValueProblem {
    LiteralMismatch(LiteralMismatch),
    WrittenTypeMismatch(WrittenTypeMismatch),
    NameMismatch(NameMismatch),
    VariableTypeMismatch(VariableTypeMismatch),
    UndeclaredVariable(UndeclaredVariableError),
    UnknownVariant(QualifiedVariant),
    ConstructorShape(ConstructorShapeMismatch),
    MissingKey(ValueKeyName),
    UnknownKey(ValueKeyName),
    DuplicateObjectKey(ValueKeyName),
    /// The type that a constructed value writes does not resolve.
    Type(TypeProblem),
    NotFinite(NotFinite),
}

/// A literal whose type is not the expected type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct LiteralMismatch {
    /// The entity of the literal's kind.
    pub found: EntityName,
    pub expected: IsoType,
}

/// A constructed value that writes all of its type arguments,
/// and whose type is not the expected type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of type `{found}` does not fit `{expected}`.")]
pub struct WrittenTypeMismatch {
    pub found: IsoType,
    pub expected: IsoType,
}

/// A constructed value that leaves its type arguments out, and
/// whose type's name is not the expected type's.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A value of `{found}` does not fit `{expected}`.")]
pub struct NameMismatch {
    pub found: EntityName,
    pub expected: IsoType,
}

/// The type that a constructed value writes, with its resolved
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
    #[error("`{0}` is a list, so its value is written `[<items>]`.")]
    List(WrittenValueType),
    #[error("`{0}` is an opaque entity, so it has no constructed value.")]
    Opaque(WrittenValueType),
}
```

`VariableTypeMismatch` and `UndeclaredVariableError` are i2's (`crates/isograph_compiler/src/execution_plan.rs:198-216`), which PR 24 moves to `validation.rs` with their messages, because the value check now reports what the plan reported. PR 19 gives `VariableTypeMismatch` its `IsoType` fields, so it loses `Copy`. Both lose `Hash` in PR 24, because `AddressedPlanError`, which derives `Hash`, no longer holds them, and `ValidationError` does not derive it:

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 24
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{variable_type}`, to `{selected}` at a position of type `{expected}`."
)]
pub struct VariableTypeMismatch {
    pub field: SelectableKey,
    pub variable: VariableName,
    pub variable_type: IsoType,
    pub selected: SelectableKey,
    pub expected: IsoType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` uses the variable `{variable}`, which it does not declare.")]
pub struct UndeclaredVariableError {
    pub field: SelectableKey,
    pub variable: VariableName,
}
```

A shape error is found only after the value's written type resolved, so `WrittenValueType::arguments` holds resolved types, which print as the value writes them.

How each error arises, and where it is:

- `UndeclaredVariable` and `VariableTypeMismatch` for a variable, at the variable.
- `LiteralMismatch` for a literal whose kind's entity is not the expected type, at the literal. `WrittenTypeMismatch` for a constructed value that writes all of its type arguments and whose type resolves and is not the expected type (`Id<Post>("u1")` where `Id<User>` is expected), at the value.
- `NameMismatch` for a constructed value that leaves its type arguments out and whose type name is a type other than the expected type's name (`Density.Compact` or `Option.None` where `Size` is expected), at the value's type name.
- `Type` for a constructed value whose written type does not resolve: an unknown name (`Some(5)`), a declaration with an error (`A(1)` where `struct A(Int)` is declared), or some but not all of the type arguments (`Result<Option<Number>>.Ok(...)`), at the span that `resolve_type` gives. The name of a value that leaves its type arguments out resolves through `type_lookup` as the name of a written type does.
- `NotFinite` for a nonfinite float where `Number` is expected, at the number.
- `UnknownVariant` for a variant that the enum does not declare, or a variant value of a struct (`Cursor.Foo`) or of a type parameter (`T.Foo`), at the variant's name.
- `ConstructorShapeMismatch::Wrapper` for a payload in parentheses that does not hold exactly one value, at its second value, or at its parentheses when it holds none. Each value of the payload is checked against the payload type.
- `ConstructorShape` for a payload that does not have the form of the resolved type, at the value: a unit variant with a payload, a payload variant or a wrapper without one, a wrapper written as a record and the reverse, an enum written as a wrapper or a record, a value of the list entity written as a wrapper, a record or a variant (`List`, `Array(1)`, `Array.Foo`), and any constructed value of another opaque entity, built-in or declared (`Opaque`, `Clock(1)`, `String("a")`, `String.Foo`).
- `MissingKey` at the record, and `UnknownKey` and `DuplicateObjectKey` at the key of the entry. The first entry of a key wins, and each later entry of that key has its own `DuplicateObjectKey`: the check walks the entries with `prelude::insert_into_set_if_unique`. A later entry's value and an unknown key's value are not checked.

The value that `check_value` returns is the plan's data of a checked value. It holds what the value writes, at the iso level, and `typescript_artifacts` decides its JavaScript form ("TypeScript"):

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 34
/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    /// The text of the integer with its sign, `-0`, `42`.
    Integer(NumberLiteralText),
    /// The text of the float with its sign, `1.5`, `-1e10`.
    Float(NumberLiteralText),
    Boolean(Boolean),
    /// A record value, `Range { from: 1, to: 2 }`.
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    /// `Cursor("a")`
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    /// `Size.Compact` or `Option.Some(5)`
    Variant(Box<VariantArgumentValue<TVariable>>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    /// Each entry, by key.
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    /// The payload type that the struct declares, before its type
    /// parameters are substituted.
    pub declared_payload: IsoType,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}
```

`ArgumentValue` is i2's plan data (`crates/isograph_compiler/src/field_declaration.rs:84-93`), so the plan's literal data keeps the one type it has. `Object` holds the entity of the record from PR 30, after PR 23 removes the untyped object literal, because the JavaScript form of a record writes its `kind`. `WrapperArgumentValue::declared_payload` is the one fact about the struct that the JavaScript form of a wrapper reads (`wrapper_form`), so the printer reads no database. `check_value` builds each of these from the parse and the shape it already read; `argument_value` and `object_entries` (`field_declaration.rs:238-270`), which built `ArgumentValue` from an unchecked parse, are removed in PR 24.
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

- The parent is any type: an applied entity, a built-in entity such as `String` in `field String.uppercase to String`, or one of the parent's type parameters alone (`field<T> T.describe`), which puts the field on every type. A built-in entity is a parent like any other, with no special case. Isograph ships no fields on the built-in entities; a project declares them. The parent resolves with only the parent's type parameters in scope, so a type parameter after the name is an unknown name in the parent. Each parent type parameter must appear in the parent.
- The parameter types and the type after `to` resolve with both lists in scope. Each of the field's own type parameters must appear in a parameter type or after `to`.
- A name in both lists, a name twice in one list, or a type parameter with the name of a type is an error. A parameter declared twice is an error that leaves the field valid: the field has the first parameter of each name, and a later parameter of the name is left out and its type is not checked.
- A field with no `to` leads to an anonymous entity, as today. `to Never` is allowed.
- Two fields of one name are an error on the later one when one record type could match both parents: the later one is a later definition, `DuplicateDefinition`, with the most general such record type when the two parents differ. The first wins whether or not it has another error. The check is first-order unification of the two parents, with disjoint parameter indices for each field, a repeated type parameter bound to equal types, and the occurs check. `field Option<Cursor>.after` and `field Option<Range>.after` are both valid. `field<T> Option<T>.after` overlaps `field Option<Cursor>.after` on `Option<Cursor>`, `field<T> Result<T, String>.w` overlaps `field<U> Result<Number, U>.w` on `Result<Number, String>`, and `field<T> T.describe` overlaps `field User.describe` on `User`. `field<T> Result<T, T>.z` and `field Result<String, Foo>.z` do not overlap, and neither do `field<T> Result<T, Option<T>>.v` and `field<U> Result<Option<U>, U>.v`, which only an infinite type would match. Fields of one name on different entities never overlap.
- A record key is not a field. `struct User { name: String }` and `field User.name` do not conflict, and `name` is not selectable on a `User` record without a field declaration. This is the owner's current ruling: a record struct does not yet provide a selectable for each key through "Fields that the framework provides", and it may provide them later. Upstream checks an object literal against the selectables of its entity (`flattened_selectables_for_entity`, `../isograph/crates/isograph_schema/src/validate_argument_types.rs:365-413`), so a key that becomes a provided selectable would follow upstream; until then, hover and go to definition on a key read `member_definitions` (PR 30 of iso-types-integration.md).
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

/// The most general finite record that both parents match. Its free
/// parameters are T0, T1, … in order of first occurrence.
pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType>;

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
    Specific(&'a ParentKeyEntity),
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_>;
}
```

```rust
// new in crates/iso_types/src/parameter.rs
/// A parameter of a field with its resolved type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
```

The parent key is the part of a field's identity that tells apart two fields of one name on one entity (question 6 of iso-types-integration.md). A parent key is its own type and not an `IsoType`, so a parent type parameter is a `Position` and no name stands for it: the encoding writes `$` followed by the position, and reads no text of a type parameter. A key has the two variants of `TypeKind`, so a built-in entity's name is written once, by `parent_key`, as any entity's is, and `ParentKeyKind::Specific` borrows the `ParentKeyEntity` of the key.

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
    pub(crate) site: LiteralSite,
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
    pub overlaps: Vec<DuplicateSelectableError>,
}
```

The key of a field is `field_key(name, &parent_key(&parent))`, whose owner and pattern are question 6 of iso-types-integration.md. Two declarations with one key have equal parents up to the names of their type parameters, so the later one always overlaps the earlier, and a key names its first declaration. Each memo below reads that declaration:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 38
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
/// other than `DuplicateArgumentDefinition`, and it overlaps no earlier
/// field.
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

The type after `to` is `selectable_kind(db, client, key)`, whose `SelectableKind` is `Opaque`, `To(IsoType)`, or `UnresolvedTo` when the type after `to` does not resolve (PR 21 of iso-types-integration.md).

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

/// A problem of a field header, which `ValidationError` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FieldProblem {
    ShadowingTypeParameter(TypeParameterName),
    DuplicateTypeParameter(TypeParameterName),
    /// Declared after `field` and not in the parent.
    ParentTypeParameterNotInParent(TypeParameterName),
    /// Declared after the name and in no parameter type and not after `to`.
    UnusedTypeParameter(TypeParameterName),
    /// The field has the first parameter of the name and is valid when it
    /// has no other error.
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
    Type(TypeProblem),
}
```

A repeated parameter is i2's `DuplicateArgumentDefinition` (`crates/isograph_compiler/src/validation.rs:84-89`), "`Root.x` declares `a` more than once.", which `duplicate_argument_definition_errors` finds with `insert_into_set_if_unique` today (`:372-393`). `ShadowingTypeParameter` and `DuplicateTypeParameter` are the variants of a declaration's problems too, and each maps onto one `ValidationError` variant ("Errors").

Whether a type parameter appears in the parent, in a parameter type or after `to` is read from the names in the parse, so a type that does not resolve still counts its names. Each later type parameter or parameter that repeats the name of an earlier one has its own error at its own span; the type parameters after `field` and after the name form one list for this check, which walks them with `insert_into_set_if_unique`.

`fields_named` takes every field declaration whose parent resolves, whether or not it has another error, in source order. It compares each with every earlier declaration of its name that has no overlap itself. A field that overlaps one of them has a `DuplicateSelectableError` for each, and it does not exclude a later field. An earlier field with another error still wins. So `field Root.x(a: Int)` then `field Root.x` gives the second an overlap, and a selection of `x` on a `Root` has `InvalidSelectable`. Of `field Option<Cursor>.x`, `field<T> Option<T>.x` and `field Option<Range>.x`, only the second has an error. A field whose parent does not resolve takes no part: `field Gone.x` and `field<T> T.x` do not overlap.

An overlap is on the later field, names the earlier one, and holds `common_record` of the two parents when they differ. `common_record` assigns [disjoint parameter indices](scoped-parameter-indices.md) to the two parents and names the free parameters of the record in order of first occurrence. Two copies of `field<T> Option<T>.x` have the common record `Option<T0>`. The common record of `field<T> Box<T>.x` and `field<U> Box<Option<U>>.x` is `Box<Option<T0>>`. The common record of `field<T, U> Result<T, U>.x` and `field<T, V> Result<V, Option<T>>.x` is `Result<T0, Option<T1>>`.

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
- The resolution returns each parameter type with both lists of type parameters replaced, and does not read the arguments. A separate check takes those parameters and the arguments: arguments are positional, each is checked against its parameter type, and a missing argument and an extra argument are errors. A wrong argument leaves the record type available. The check returns the plan's value of every argument when no argument has a problem.
- The record under the selection has the type after `to` with both lists replaced. A field without `to` gives no record type.

```rust
// new in crates/isograph_compiler/src/resolve_selection.rs
/// The field that `selection` selects on a record of type `record`, with
/// its type arguments, its parameters and the type of the record under
/// it. `type_parameters` are those of the field whose selection set holds
/// `selection`, which its type arguments may name. The arguments of
/// `selection` are not read.
pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &BTreeSet<TypeParameterName>,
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
    /// parent the record matches, which has an error.
    pub declaration: Option<SelectableKey>,
}

/// A problem of a selection's resolution, which `ValidationError`
/// reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SelectionError {
    /// No field of the selection's name exists.
    UnknownSelectable(UnknownSelectableError),
    ParentMismatch(Box<ParentMismatch>),
    SelectionTypeArgumentCount(SelectionTypeArgumentCountError),
    /// An error of a type argument of the selection.
    TypeArgument(TypeProblem),
    /// No field without an error of the name matches the record, and a
    /// field of the name has an error.
    InvalidSelectable(SelectableName),
}

/// A record whose type matches the parent of no field of the selected name.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` is on {}, and this record's type is `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: SelectableName,
    /// The parent of each candidate, in source order.
    pub parents: NonEmpty<IsoType>,
    pub record: IsoType,
}

/// Each parent in backticks, joined with `, ` and with ` and ` before the
/// last: `` `Option<Cursor>` and `Option<Range>` ``.
fn parents_text(parents: &NonEmpty<IsoType>) -> String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Wrong number of type arguments: `{field}` takes {declared}, and this selection passes {passed}."
)]
pub struct SelectionTypeArgumentCountError {
    pub field: SelectableName,
    pub declared: usize,
    pub passed: usize,
}

/// The plan's value of each argument of `selection` against `parameters`,
/// or every problem of the arguments: a value problem at its node, each
/// parameter without an argument, and the arguments beyond the
/// parameters. An argument slot that did not parse keeps its position, is
/// not checked, and makes the result `Unparsed` when no argument has a
/// problem.
pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    resolved: &ResolvedSelection,
    selection: &Selection,
) -> Result<Vec<ArgumentValue<VariableName>>, CheckFailure<ArgumentListError>>;

/// A problem of a selection's arguments, which `ValidationError` reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ArgumentListError {
    MissingFieldArgument(MissingFieldArgument),
    TooManyFieldArguments(TooManyFieldArguments),
    Argument(ValueProblem),
}
```

A missing argument and an extra argument are i2's `MissingFieldArgument` and `TooManyFieldArguments` (`crates/isograph_compiler/src/validation.rs:77-97`), with their messages, "`Root.president` declares `number`, and this selection does not pass it." and "Too many arguments: `Root.president` takes 1, and this selection passes 2."; their `field` is `ResolvedSelection::field`. An unknown field is i2's `UnknownSelectableError`, "Field `User.nmae` is not defined.", whose payload PR 38 changes from a `SelectableKey` to the record type and the name, because a selection is resolved on a record type, which a type parameter or a type with arguments can be:

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 38
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{record}.{selectable}` is not defined.")]
pub struct UnknownSelectableError {
    pub record: IsoType,
    pub selectable: SelectableName,
}
```

`resolve_selection` returns at once on an unknown name, a name whose only matching fields have errors, a parent mismatch, a wrong number of type arguments or a type argument that did not parse, and otherwise returns every type argument error. `UnknownSelectable`, `InvalidSelectable`, `ParentMismatch` and `SelectionTypeArgumentCount` are at the selection's name, and `TypeArgument` at the span that `resolve_type` gives. `ParentMismatch` names at least one parent, because a name without a candidate is `UnknownSelectable` or `InvalidSelectable`; its message joins the parents with `, ` and ` and `, as in "`after` is on `Option<Cursor>` and `Option<Range>`, and this record's type is `Option<A>`." `check_arguments` calls `check_value` for each argument with `resolved.field` as `selected`, and returns every value problem, each missing argument and an extra-argument error, in that order. A `MissingFieldArgument` is at the argument list, or at the selection's name when no list is written, and a `TooManyFieldArguments` at the first extra argument. `Ok` holds one value per parameter, in the order of the parameters, which is the order in which a plan passes them.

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
    pub arguments: Result<Vec<ArgumentValue<VariableName>>, CheckFailure<ArgumentListError>>,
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

`EntrypointKey` is PR 46 of iso-types-integration.md. The record type resolves with an empty set of type parameters, because an entrypoint has none, and a selection without arguments reads no `Scope`.

## Errors

Every problem that the iso type checks find is a `ValidationError`, which `item_validation_errors` (`crates/isograph_compiler/src/validation.rs:184-223`) reports at the span of its node, and `CompilerError::Validation` carries (`crates/isograph_compiler/src/compiler_errors.rs:13-22`). There is no second error channel and no second walk of a file. A condition that i2 already reports keeps its variant, its payload and its message, and the iso type checks add a variant only for a condition that i2 has no variant for. Each message is written once: on the variant, or on the payload struct when the variant holds one. Upstream has one diagnostic per condition (`../isograph/crates/isograph_schema/src/memoized/client_selectable_access.rs:261-266`).

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 46
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum ValidationError {
    // the variants of i2 that stay, unchanged:
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
    UnknownSelectable(UnknownSelectableError),
    #[error("{0}")]
    DuplicateDefinition(DuplicateDefinitionError),
    #[error("{0}")]
    SelectionSetOnFieldWithoutTarget(SelectionSetOnFieldWithoutTargetError),
    #[error("{0}")]
    MissingFieldArgument(MissingFieldArgument),
    #[error("{0}")]
    DuplicateResponseName(DuplicateResponseName),
    #[error("{0}")]
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
    #[error("Naming variables `true` or `false` is not allowed.")]
    #[from(skip)]
    LiteralArgumentName,
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
    #[error("This object has more than one entry named `{0}`.")]
    #[from(skip)]
    DuplicateObjectKey(ValueKeyName),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
    // moved from the plan in PR 24:
    #[error("{0}")]
    VariableTypeMismatch(VariableTypeMismatch),
    #[error("{0}")]
    UndeclaredVariable(UndeclaredVariableError),
    // new:
    #[error("The declaration of `{0}` has an error.")]
    #[from(skip)]
    InvalidDeclaration(EntityName),
    #[error("{0}")]
    TypeArgumentCount(TypeArgumentCountError),
    #[error("The type parameter `{0}` takes no type arguments.")]
    #[from(skip)]
    TypeParameterArguments(TypeParameterName),
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    #[from(skip)]
    ShadowingTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is declared more than once.")]
    #[from(skip)]
    DuplicateTypeParameter(TypeParameterName),
    #[error("This record declares the key `{0}` more than once.")]
    #[from(skip)]
    DuplicateRecordKey(ValueKeyName),
    #[error("This enum declares the variant `{0}` more than once.")]
    #[from(skip)]
    DuplicateVariant(VariantName),
    #[error("A payload in parentheses holds exactly one type, as in `(String)`.")]
    #[from(skip)]
    WrappedTypeCount,
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    #[from(skip)]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    #[from(skip)]
    UnusedTypeParameter(TypeParameterName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    SelectionTypeArgumentCount(SelectionTypeArgumentCountError),
    #[error("A field named `{0}` has an error in its declaration.")]
    #[from(skip)]
    InvalidSelectable(SelectableName),
    #[error("{0}")]
    LiteralMismatch(LiteralMismatch),
    #[error("{0}")]
    WrittenTypeMismatch(WrittenTypeMismatch),
    #[error("{0}")]
    NameMismatch(NameMismatch),
    #[error("`{}` declares no variant `{}`.", .0.entity, .0.variant)]
    #[from(skip)]
    UnknownVariant(QualifiedVariant),
    #[error("{0}")]
    ConstructorShape(ConstructorShapeMismatch),
    #[error("This record does not write the key `{0}`.")]
    #[from(skip)]
    MissingKey(ValueKeyName),
    #[error("The constructor of this record declares no key `{0}`.")]
    #[from(skip)]
    UnknownKey(ValueKeyName),
    #[error("{0}")]
    NotFinite(NotFinite),
}

impl ValidationError {
    /// The first definition of the name that a `DuplicateDefinition` is a
    /// later definition of, when it has a location.
    pub fn related_definition(&self) -> Option<DefinitionLocation>;
}
```

`IntegerDoesNotFitI64` (E5) is removed from ordinary argument validation in PR 24 because integer text is emitted without an integer-range or exactness restriction. `ValidationError` follows `PlanError` in `crates/isograph_compiler/src/plan_error.rs:21-25`. The enum derives `derive_more::From` alongside `thiserror::Error`. Each variant with a dedicated error payload gets a conversion by default. Unit variants and variants that carry a name use `#[from(skip)]`.

The narrow problem types (`NameProblem`, `TypeProblem`, `DeclarationProblem`, `FieldProblem`, `SelectionError`, `ArgumentListError` and `ValueProblem`) are what each check can return, so no check returns a variant it cannot produce. They have no message of their own: each converts into `ValidationError` with a `From` impl that maps each of its variants onto the variant of the same condition, and a nested problem through the `From` of its own type:

```rust
// new in crates/isograph_compiler/src/validation.rs
impl From<NameProblem> for ValidationError {
    fn from(problem: NameProblem) -> Self {
        match problem {
            NameProblem::UnknownEntity(error) => ValidationError::UnknownEntity(error),
            NameProblem::InvalidDeclaration(name) => ValidationError::InvalidDeclaration(name),
        }
    }
}

impl From<TypeProblem> for ValidationError {
    fn from(problem: TypeProblem) -> Self {
        match problem {
            TypeProblem::Name(problem) => problem.to(),
            TypeProblem::TypeArgumentCount(error) => ValidationError::TypeArgumentCount(error),
            TypeProblem::TypeParameterArguments(name) => {
                ValidationError::TypeParameterArguments(name)
            }
        }
    }
}

// the impls of DeclarationProblem, FieldProblem, SelectionError,
// ArgumentListError and ValueProblem follow the same pattern: one arm per
// variant, onto the variant of the same name, or `.to()` for a nested
// problem.
```

These are hand-written because each maps every variant of one enum onto a different variant of `ValidationError`, which `derive_more::From` cannot derive. AGENTS.md's `derive_more::From` rule covers the conversion of a variant's payload into its enum, and none of these is that conversion. i2 hand-writes a `From` between two error types where no derive applies today: `impl From<PlanError> for Diagnostic` (`crates/isograph_compiler/src/plan_error.rs:98-102`) and `impl From<IdentifierError> for Diagnostic` (`crates/typescript_artifacts/src/identifier.rs:99-103`). Nesting each narrow type in one variant, as `PlanError` nests `AddressedPlanError` (`plan_error.rs:21-42`), would derive the conversion, but it would move i2's variants `UnknownEntity`, `UnknownSelectable`, `MissingFieldArgument`, `TooManyFieldArguments` and `DuplicateArgumentDefinition` out of `ValidationError` into the nested types, against the owner's ruling that each iso type error is a `ValidationError` variant with i2's name, and it would give a condition that two checks find, such as `DuplicateTypeParameter` in `DeclarationProblem` and in `FieldProblem`, one variant per check. `NameProblem::InvalidDeclaration` holds the `EntityName`:

```rust
// from crates/isograph_compiler/src/resolve_type.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(UnknownEntityError),
    InvalidDeclaration(EntityName),
}
```

A later definition of an entity or of a field is i2's `DuplicateDefinitionError` (`crates/isograph_compiler/src/validation.rs:115-121`), reported on each definition in `Definitions::later` (`:285-302`, `:327-340`). Each variant gains the location of the first definition, which go to definition and the related information read, and a field gains the most general record type that both parents match when the parents differ, which an overlap of two different parents needs to say where they meet. Upstream has one diagnostic for entities and one for selectables (`../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:63-71`, `../isograph/crates/isograph_schema/src/memoized/client_selectable_access.rs:220-231`):

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 10
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DuplicateDefinitionError {
    #[error("{0}")]
    Entity(DuplicateEntityError),
    #[error("{0}")]
    Selectable(DuplicateSelectableError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Entity `{name}` is defined more than once.")]
pub struct DuplicateEntityError {
    pub name: EntityName,
    /// The first definition. `None` when it is an entry of `BUILT_INS`.
    pub earlier: Option<DefinitionLocation>,
}

// from crates/isograph_compiler/src/schema.rs, after PR 38
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{key}` is defined more than once{}.", common_record_text(record))]
pub struct DuplicateSelectableError {
    pub key: SelectableKey,
    pub earlier: DefinitionLocation,
    /// The most general record type that both parents match. `None` when
    /// the two parents are equal.
    pub record: Option<IsoType>,
}

/// `, and a record of type `{record}` matches this declaration and the
/// earlier one`, or nothing for `None`.
fn common_record_text(record: &Option<IsoType>) -> String;
```

`DuplicateSelectableError` gains `earlier` in PR 10, where `record` does not exist yet, and `record` in PR 38, whose `fields_named` computes it, so its message is "Field `Option.after` is defined more than once, and a record of type `Option<Cursor>` matches this declaration and the earlier one." for `field<T> Option<T>.after` then `field Option<Cursor>.after`, and "Field `User.name` is defined more than once." as today for two equal parents. `DuplicateEntityError` replaces the `EntityName` payload of `DuplicateDefinitionError::Entity` and keeps its message. `related_definition` reads `earlier` of either variant, and `CompilerError::related_definition` returns it for `CompilerError::Validation`.

`iso_literal_validation_errors_in_file` keeps its signature, and `item_validation_errors` gains the iso type problems of each item, each converted with `.to()` and placed with `LiteralSpan::in_file` as today:

- An entity declaration: `duplicate_entity_error` when `entity_definitions` lists the declaration among the later definitions of its name, and otherwise the problems of `entity_declaration_check` with `type_lookup_without`.
- A field declaration: `duplicate_entity_error`'s counterpart for fields, which reads the overlaps of the declaration's entry in `fields_named` (found by its `DefinitionLocation`), the problems of `field_header_check`, and the errors of `literal_field` of its text, which hold every selection error and argument error of its selection set.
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

- A type converts by its structure. The TypeScript-owned `typescript_form(&BuiltIn)` transforms each canonical built-in; declared entities take the host alias branch. `TypeScriptForm` and `Primitive` live only in `typescript_artifacts`; their complete definitions, transformation, imports, and all three readers appear in [core-host-boundary.md](core-host-boundary.md). `String`, `Boolean` and `Number` have the forms `Primitive(String)`, `Primitive(Boolean)` and `Primitive(Number)`, so they are `string`, `boolean` and `number`, and `Array<T>` has the form `ReadonlyArray`, so it is `ReadonlyArray<T>`. Every other entity, a declared one or `Option`, `Result` or `Never`, has the form `Alias` and is its alias applied to the converted type arguments (`Result<T, E>`, `Clock`, `Handle<number>`), so the conversion of a type reads no declaration. The alias of an opaque entity is the type of its export (`type Clock = typeof Clock__entity`). A type parameter is its name. A type parameter or an entity whose name is a name that the generated TypeScript declares, imports or reads as a global, such as `ReturnType` or `ReadonlyArray`, collides with that name; this is a known gap for both, which a later allocator of generated names closes.
- Every struct and every generic enum, one without variants included, carries a required type-only brand, `{ readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn] }`: its name, then each of its type parameters as the parameter and the result of a function type. A type argument in both positions makes the brand invariant in it, so TypeScript accepts an `Option<Cursor>` where an `Option<Cursor>` is expected and rejects it where an `Option<string>` is expected, and the reverse (tsc 5.6.3). The invariance needs the consumer's tsconfig to enable `strictFunctionTypes`, which `strict` includes: without it, TypeScript compares the parameters of function types bivariantly, and the brand is covariant. A brand that held the type argument alone would be covariant and would accept an `Option<Cursor>` as an `Option<string>`. The brand is intersected with the declared type. `nominal` is a type-only `unique symbol` that the runtime package exports. Two structs or two generic enums with different names or different type arguments are neither assignable nor comparable, as type equality says.
- A wrapper whose declared payload type is an entity of the form `Primitive` is that primitive with the brand. Every other wrapper, a payload of a struct, an enum, an `Array`, another opaque entity or a type parameter, is `{ kind; value }` with the brand. A record is `{ kind; ...keys }` with the brand, with `kind` first and then the keys by name, and `{ kind }` without keys.
- An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, one per variant by name, and an enum without variants is `{ kind: 'E'; value: never }`, so that `Never` and `Void` are different types and neither is assignable to `string`. A generic enum intersects the parenthesized union, or `{ kind: 'E'; value: never }` when it has no variants, with its brand. An enum that is not generic has no brand, because its kinds already tell it apart.
- A record key named `kind` collides with the `kind` of the record's object, so the TypeScript host reports `TypeScriptHostError::KindKey` on the first key named `kind` of each record declaration. The rule is the host's, because the iso type system has no `kind`: another host language may represent a record without one. `struct User { kind: String, kind: Number }` has one `DuplicateRecordKey`, on the second `kind`, and one `KindKey`, on the first.
- A value converts to plain JavaScript data in the shape of its type (question 10 of iso-types-integration.md). The brand exists only in the type, so no value calls `brand`. A wrapper whose declared payload has the form `Primitive` is its payload, `'abc'`. Any other wrapper is `{ kind: 'Box', value: 1 }`, a record is `{ kind: 'User', name: 'x' }` with `kind` first and then its keys by name, whatever order the value writes them in, and a variant is `{ kind: 'Option.None' }` or `{ kind: 'Option.Some', value: 5 }`. A nested value converts the same way inside its parent. A list is an array, and a literal is its text: a number keeps its written text, so `-0` stays negative zero, and a string is single-quoted by swc. A variable stays in place, so that a plan replaces it with the entrypoint's value. TypeScript that a user writes builds a branded value with the runtime's `brand`, the identity at run time: `brand<Cursor>('abc')`.
- A field's parameters convert to a labeled readonly tuple, `readonly [number: number]`. A field with type parameters is generic over the parent's type parameters, then its own, in that order: `ResolvedSelection::type_arguments` follows the same order, so the reader of `contains(5)` on a `Page<Number>` writes `Page__contains<number>`.

The conversion lives in `typescript_artifacts`, which already builds a TypeScript AST (`crates/typescript_artifacts/src/module.rs:94-139`), prints it with swc (`crates/typescript_artifacts/src/swc.rs`) and derives the imports from what the module references (`crates/typescript_artifacts/src/imports.rs`). It produces `module.rs` nodes directly, so the rules of the conversion exist once, there is one TypeScript AST and one printer, and no type of the conversion has a `Display`. Upstream prints TypeScript types as strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5-66`); i2 deviates because its artifacts are an AST printed by swc.

`module.rs` gains what the conversion needs, and no second type of an existing name:

```rust
// from crates/typescript_artifacts/src/module.rs, after PR 10
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub name: Identifier,
    pub type_params: Vec<TypeParam>,
    pub aliased: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// The text of an integer, with `-` before a negative one.
    NumberLiteral(NumberLiteralText),
    BooleanLiteral(BooleanLiteral),
    /// `A & B`. A `Union` operand prints in parentheses.
    Intersection(Vec<TypeScriptType>),
    Union(Vec<TypeScriptType>),
    /// `{ readonly <key>: <type>; ... }`, in the order of the keys.
    Object(BTreeMap<MemberKey, TypeScriptType>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
    /// `readonly [<label>: <type>, ...]`. The members are in the order of
    /// the argument definitions, which is data.
    Tuple(Vec<TupleMember>),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
    /// `(<params>) => <return_type>`
    Function(Box<FunctionType>),
}

/// The key of a member of an object type. The order of the variants is the
/// order in which the members print.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MemberKey {
    /// `kind`
    Kind,
    Named(PropertyName),
    /// `[nominal]`
    Nominal,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionType {
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Number,
    Boolean,
    Null,
    Unknown,
    Never,
    Object,
    Void,
}
```

- `TypeAlias::type_params` exists because `types.ts` declares `Option<T>`, `Result<T, E>` and the generic structs. The `TypeParam` of `module.rs:82` is reused.
- `Object` is keyed by `MemberKey` in place of `PropertyName`, so `kind` prints first and the other keys print by name by construction, as AGENTS.md's canonical order requires; every existing object type keys its members with `MemberKey::Named`, so its order does not change. `Nominal` prints the computed key `[nominal]`.
- `Function` is the type of each element of a brand after the name, `(value: T) => T`, and it reuses `TypedName` (`module.rs:76-79`).
- `TypeScriptKeyword` gains `Number` and `Boolean`, the conversion of the forms `Primitive(Number)` and `Primitive(Boolean)`, and `Void`, the return type of the `iso()` overload of a `struct` or an `enum` literal.
- `swc.rs` prints a `Union` operand of an `Intersection` inside a `TsParenthesizedType`, and `MemberKey::Nominal` as a computed property key, because swc's printer adds neither.
- The kind of a struct or a variant is the existing `StringLiteral`, `'Range'` or `'Size.Compact'`, and the brand is an `Object` with the one key `Nominal` whose type is an `UnlabelledTuple`.

PR 10 reuses the primitive conversion from PR 7. The demo removes `entity String`, so a field that uses `String` has no export to import. The four readers that hold only an entity name until PRs 19, 21 and 38 (`parameters_type.rs`, `iso.rs`, `param_type.rs` and `entrypoint.rs`) reach `ModuleImports::entity_type`, which looks up a built-in and converts its host-owned form when `typescript_form(&BuiltIn)` is `Primitive` with `primitive_keyword`, as `typescript_type` does. They need no arm for `ReadonlyArray` or for a built-in `Alias`, because the interim `StructOrEnumReference` reports every name with an arity above 0 and every enum at those readers. Before PR 15 no uniform path exists, because `types.ts` and its aliases do not exist, and a declared opaque entity converts to `typeof X__entity`. From PR 15 each of these readers could build an `IsoType` and call `ModuleImports::iso_type`; each switches in the PR that gives its position a resolved type, so that each reader and its generated output change once. The branch is temporary, and PR 38 removes it with the last of these readers.

```rust
// from crates/typescript_artifacts/src/iso_type.rs, after PR 7
pub(crate) fn primitive_keyword(primitive: Primitive) -> TypeScriptKeyword {
    match primitive {
        Primitive::String => TypeScriptKeyword::String,
        Primitive::Number => TypeScriptKeyword::Number,
        Primitive::Boolean => TypeScriptKeyword::Boolean,
    }
}
```

```rust
// from crates/typescript_artifacts/src/imports.rs, before PR 10
impl ModuleImports {
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }
}
```

```rust
// from crates/typescript_artifacts/src/imports.rs, after PR 10
impl ModuleImports {
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        // Temporary until PR 38 converts the last reader of a bare name.
        if let TypeScriptForm::Primitive(primitive) = built_in(entity).map_or(TypeScriptForm::Alias, typescript_form) {
            return TypeScriptType::Keyword(primitive_keyword(primitive)).wrap_ok();
        }
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }
}
```

`StructOrEnumReference` excludes structs, enums and names with positive arity from the positions that still use a bare name. `Never` has arity zero and the keyword `Enum`. A declaration can use `Never` as a payload from PR 10 and `types.ts` defines its alias in PR 15. No import refers to `Never__entity`.

PR 17 begins emitting generic opaque aliases in `types.ts`. `iso_type_alias_item` supplies the type parameters of an opaque alias in order and wraps a generic query in `ReturnType`. The remaining readers of bare names supply `Vec::new()` until PRs 19, 21 and 38 switch them to `ModuleImports::iso_type`. PR 38 removes the primitive branch of `entity_type` because only opaque aliases backed by a literal still use that function.

```rust
// from crates/typescript_artifacts/src/iso_type.rs
/// The TypeScript type of a value of `type_`. `alias` gives the local name
/// of the alias of each entity of the form `Alias` and records its import.
pub(crate) fn typescript_type(
    type_: &IsoType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError>;

/// The alias that `types.ts` declares for a named entity of the form
/// `Alias`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IsoTypeAlias {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub body: IsoTypeAliasBody,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum IsoTypeAliasBody {
    /// The type of the export of the entity's literal.
    Opaque,
    /// A struct or a generic enum, whose type carries the brand of the
    /// alias's name and type parameters.
    Branded(TypeScriptType),
    /// An enum that is not generic.
    Unbranded(TypeScriptType),
}

/// The alias of the entity named `name`, whose types name the aliases of
/// the module that declares it.
pub(crate) fn iso_type_alias(
    name: EntityName,
    entity: &NamedEntity,
) -> Result<IsoTypeAlias, IdentifierError>;

/// `export type <name><type parameters> = <body>;`. An `Opaque` body is
/// `typeof <name>__entity`, or `ReturnType<typeof <name>__entity<...>>`
/// when the alias has type parameters, with the export imported from the
/// entity's literal.
pub(crate) fn iso_type_alias_item(
    alias: IsoTypeAlias,
    imports: &mut ModuleImports,
) -> Result<TypeScriptItem, IdentifierError>;

/// `readonly [number: number]`
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError>;

/// How a wrapper of the declared payload type `payload` is represented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrapperForm {
    /// The payload's primitive with the brand, `string & { ... }`, and the
    /// raw primitive as a value.
    BrandedPrimitive,
    /// `{ kind, value }`, with the brand on the type.
    KindAndValue,
}

pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm;
```

```rust
// from crates/typescript_artifacts/src/imports.rs, after PR 15
impl ModuleImports {
    /// The TypeScript type of `type_`, with each alias imported from
    /// `types.ts`.
    pub(crate) fn iso_type(&mut self, type_: &IsoType) -> Result<TypeScriptType, IdentifierError>;
}

enum ImportedName {
    // the variants of today, then:
    /// `import type { <name> } from '<types.ts>'`
    IsoTypeAlias(EntityName),
}

pub(crate) enum RuntimeTypeName {
    // the variants of today, then:
    #[strum(serialize = "nominal")]
    Nominal,
}
```

`iso_type_alias_item` consumes the alias so it can move the body into the output without cloning the TypeScript type tree. `IsoTypeAliasBody` holds the one shape that each body has, so a brand is never nested, never alone and never missing on a struct: `iso_type_alias_item` writes the brand from `alias.name` and `alias.type_parameters`, the only values a brand holds, and the export type of an `Opaque` body with `entity_alias` (`crates/typescript_artifacts/src/names.rs:91`), the function that names the import of every entity export. `wrapper_form` is `BrandedPrimitive` when `payload` is an entity whose `typescript_form` is `Primitive`, and `iso_type_alias` converts the payload with `typescript_type`, which gives the keyword, so the variant holds no keyword. `typescript_type` calls `alias` for each entity of the form `Alias`: `ModuleImports::iso_type` passes a closure that records `ImportedName::IsoTypeAlias`, and `iso_type_alias` passes one that returns the name, because `types.ts` declares every alias that it names.

A plan's literal data is `ArgumentValue` ("Values"), which `argument_value_expression` prints as the plan's data kinds, and `push_argument_value_text` prints as the text of a record plan's hash (`crates/typescript_artifacts/src/execution_plan.rs:203-268`, `crates/typescript_artifacts/src/names.rs:181-212`). These are the two printers of a value that i2 has, and each gains one arm per new variant:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after PR 34
/// `{ kind: 'Literal', value: 48 }`, `{ kind: 'Literal', value: 'abc' }`,
/// `{ kind: 'Variable', index: 0 }`,
/// `{ kind: 'Object', value: [['kind', ...], ['first', ...]] }` or
/// `{ kind: 'List', value: [...] }`.
fn argument_value_expression(
    value: &ArgumentValue<PlanVariable>,
) -> Result<Expression, NotIdentifierNameError>;
```

- `Float` prints as the data kind `Literal` with `Expression::NumberLiteral` of its text, as `Integer` does.
- `Object` prints as the data kind `Object` whose entries are `['kind', <the entity name as a Literal string>]` and then each entry by key.
- `Wrapper` prints as its payload when `wrapper_form(&declared_payload)` is `BrandedPrimitive`, and otherwise as the data kind `Object` with the entries `kind` and `value`.
- `Variant` prints as the data kind `Object` with the entry `kind`, `'<entity>.<variant>'`, and the entry `value` when it has a payload.
- `push_argument_value_text` writes a float as its text, a record as `Range{from:1 to:2}`, a wrapper as `Cursor("a")` and a variant as `Size.Compact` or `Option.Some(5)`, so two values of one text are one value.

The JavaScript form of a value is decided here, by the host's printer, and the compiler's `ArgumentValue` holds no `kind`. The boolean of a value is `isograph_parser::Boolean`, which `ArgumentValue::Boolean` holds today, and the printer maps it to `module.rs`'s `BooleanLiteral`, as it does today; no third boolean type exists.

The host's rule on record keys:

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after PR 12
pub enum TypeScriptHostError {
    // the variants of today, then:
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
}

/// The first key named `kind` of the record of `declaration`.
fn kind_key_errors(
    start: IsoLiteralStartIndex,
    declaration: &EntityDeclaration,
) -> Option<WithFileSpan<TypeScriptHostError>>;
```

`literal_errors` (`crates/isograph_extract_typescript/src/lib.rs:101-162`) chains `kind_key_errors` for an entity declaration, as it chains `reserved_argument_name_errors` (`:165-184`), the host's other rule about a name that its output cannot hold.
## Parsing

`isograph_parser` parses the iso syntax: tokenize, match brackets, chunk, and grammar consume. It records each node with its span and rejects only malformed text: it resolves no name. Its AST, its errors and its recovery are "The parser of the iso syntax" in [iso-types-integration.md](iso-types-integration.md).

- Each iso literal holds exactly one declaration.
- A separator is a comma, line breaks, or a comma together with line breaks. Every list allows a trailing separator and rejects a leading comma. A type argument list or a type parameter list has at least one item.
- `<` and `>` are brackets, so `>>` closes two type argument lists.
- A number is signed and has no leading zero. A float has a fraction, an exponent or both. A number followed directly by a letter, `_` or `.` is an error, and so is `.5`. The minus sign belongs to the number, so `- 1` is an error.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A value may start with a type name, with all of its type arguments or none: `Option<Number>.Some(5)`, `Option.Some(5)`. An empty list `Option<>` is an error. After a type with type arguments, the value continues with `(`, `{` or `.`. A variant's payload is in parentheses, so `Option<Number>.Some { value: 5 }` is an error. Parentheses do not group values.
- A malformed item of a list is an error at that item, and the other items of the list parse.
- A payload in parentheses, of a declaration or of a value, is a list, so `()` and `(Number, String)` parse. The check of the declaration or of the value reports a payload that does not hold exactly one item ("Validate on demand" in AGENTS.md).

## Fields that the framework provides

The framework will ship fields that no literal declares: `asX` for each variant `X` of every enum, built-in and declared, and `each` on `Array`. They are not in this stack, and neither is a field per key of a record struct, which the owner has not ruled in yet ("Field declarations"). mental-model.md, "Where entities and selectables come from", governs them: the core does not know how a field came to exist, and nothing in it branches on that.

The memos leave room for them. `fields_named` is the one memo that lists the field declarations of a name, and every reader of a field reads the memos of its key (`fields_named`, `field_type_parameters`, `field_argument_definitions`, `selectable_kind`, `field_validity`, `field_scope`) and never the parse. Only those memos read `field_declaration`. A provided field enters as an entry of `fields_named` and answers the same memos from its provider, and its selections resolve, check their arguments and plan as a declared field's do. `FieldOfName::definition` is a `DefinitionLocation` today, because every field is in a literal; the source trait of mental-model.md, "Sources", decides what a provided field holds there, and that trait is not designed here.

## Behaviors that the per-name memos change

Every example of iso-types-examples.md keeps its result, with the TypeScript of `Option` and `Result` in the order of behavior 10: first-wins for every definition, each later duplicate at its own position, the overlap check over every field whose parent resolves whatever its other errors, the first parameter of a repeated name, `InvalidDeclaration` and `InvalidSelectable`, numbers as text parsed with `expect` where a number is needed, the readonly brand, and TypeScript and plain-data JavaScript values built as `module.rs` nodes. These behaviors change:

1. A declaration or a field header with a parse error in one part is checked in its other parts. Before, a declaration or a header that did not convert reported no iso type error, and only its name took part (decision V). After, each type annotation that parsed is resolved and reports its problems, and each check of a list that parsed runs.
2. Decision W applies to one type annotation and to one value slot in place of a whole declaration: a type with a slot that did not parse is `Unparsed` and reports nothing else, and an unparsed value slot is skipped while its siblings are checked. A record value with an unparsed entry reports no `MissingKey`.
3. A field whose header has a parse error keeps its key when its parent and the type parameter list after `field` parsed. Its overlaps are checked, and a later declaration of its key has a `DuplicateDefinition` with it. `IsoTypeError::RedeclaredField`, which a later declaration had when the earlier one did not convert, is removed.
4. A selection whose arguments have a parse error still resolves: its field, hover, go to definition and nested selection set work, and each argument that parsed is checked. Before, a selection with any parse error in its name, type arguments or arguments did not convert and had no check.
5. The selection set of a field is checked when the field's scope resolves (the parent, the type parameter lists and every parameter type), whether or not its type after `to` resolves or it overlaps an earlier field. Before, a field with any error had no selection checks.
6. `InvalidDeclaration` in a declaration follows one order-independent rule: a type in the declaration of `A` that names `B` has it when an entity with an error of its own is reachable from `B` without passing `A`. Before, a declaration reported `InvalidDeclaration` only for the names that had failed in an earlier round of the fixpoint, and a declaration with an error of its own reported none. `struct A { x: Missing, b: B }` with `struct B(Int)` now reports `InvalidDeclaration` of `B` in `A` next to `UnknownEntity` of `Missing`.
7. Every error holds the span of its node: `Duplicate::index`, `TypeError::path`, `ValueError::path`, `TypePosition`, `FieldTypePosition`, `DeclarationError::declaration`, `FieldError::field` and `FieldOverlap::other` are removed, and the functions that mapped them to spans (`type_error_span`, `declaration_error_span`, `field_error_span`, `value_at_step`, `record_entry`) are not needed. The node of each error is the node that the earlier mapping found, and an error never falls back to the name of its declaration, because an unparsed node has no error.
8. Every iso type problem is a `ValidationError`, reported by `item_validation_errors`, and a condition that i2 reported before keeps its message. `IsoTypeError`, `iso_type_errors_in_file` and the reserved-name error of the earlier stack are removed: a declaration of a built-in name is a later definition, `DuplicateDefinition`. `ValidationError::related_definition` takes no database: `DuplicateDefinitionError` holds the location of the first definition.
9. The value check returns the plan's `ArgumentValue` of a value that it checked without a problem, in place of `javascript_value(&Declarations, &Value)` in `iso_types_typescript`, and `typescript_artifacts` prints its JavaScript form.
10. No generated file follows declaration order. A record type and a record value hold `kind` and then their keys by name, and an enum's union holds its variants by name, so `Option<T>` is `({ readonly kind: 'Option.None' } | { readonly kind: 'Option.Some'; readonly value: T }) & ...` and `Result<T, E>` lists `Result.Err` before `Result.Ok`. Before, both followed the declaration.
11. `String`, `Number`, `Boolean` and `Array` are entities of `BUILT_INS`, so `String("a")` and `String.Foo` report `ConstructorShapeMismatch::Opaque`, and `Array.Foo` reports `ConstructorShapeMismatch::List`, where the earlier stack reported `Unconstructed` and `UnknownVariant`.
12. A record key named `kind` is a TypeScript host error, so a declaration with one compiles in the iso type system and a type that names it is not `InvalidDeclaration`.

## Tests

Each test is in the PR that adds the behavior that it asserts (iso-types-integration.md, "The PRs"). A test of an integration PR builds a database with `db_with` (`crates/isograph_compiler/src/test_profile.rs`), as the compiler's tests do: one source file holds the declarations that the test reads, one literal per line, and the test's fixture is a second literal in that file or another file. A test of a declaration builds a database that holds only the fixture file. The test calls the memo (`entity_validity`, `entity_shape`, `fields_named`, `field_validity`, `literal_field`) or `iso_literal_validation_errors_in_file`, and asserts each error with the text at its span. A test of an argument value checks it against a parameter: `field Root.takes(x: <expected>)` and `field Root.Value { takes(<value>) }`. PR 10 adds the helpers, and each later integration PR adds the declarations that its tests read to `DECLARATIONS`:

```rust
// new in crates/isograph_compiler/src/iso_type_tests/mod.rs
/// The declarations of iso-types-examples.md that compile, with the
/// entities that its fields and selections name, each in its own literal.
const DECLARATIONS: &str = "...";

/// A database whose file `src/declarations.ts` holds `DECLARATIONS` and whose
/// file `src/fixture.ts` holds `fixture`.
fn db_with_fixture(fixture: &str) -> IsographDb<TestProfile>;

/// Each validation error of `src/fixture.ts`, with the text at its span.
fn fixture_errors(db: &IsographDb<TestProfile>) -> Vec<(String, ValidationError)>;

/// The type of the parameter of `field Root.t(x: {type_})` in the fixture,
/// which resolves.
fn resolved(db: &IsographDb<TestProfile>, type_: &str) -> IsoType;
```

The tests live in `crates/isograph_compiler/src/iso_type_tests/`, in `declarations.rs`, `values.rs`, `fields.rs`, `selections.rs` and `print.rs`, behind `#[cfg(test)]`. The tests of the TypeScript conversion are in `typescript_artifacts` and assert the swc output of the `module.rs` nodes, as its other tests do. They build each `IsoType` with `IsoType::apply`, `IsoType::parameter` and `built_in(..).head()`, and each `NamedEntity` with its `pub` fields, through the public API of `iso_types`, so no test helper is copied from `iso_types`. The tests of `match_parent`, `common_record` and `parent_key` are unit tests of `iso_types`, and the tests of `finite_number` are unit tests of the compiler's `number.rs`, because those functions read nothing but their arguments. No test asserts only what a `#[display]` attribute or a derive gives. Each unit test is in the core PR that adds its function, and it is the only reader of that function until the integration PR that calls it. The parser tests are in the parser PRs, and they assert the parsed tree. A test asserts `Eq` of the values that the memos return (AGENTS.md, "Tests"). Every test is an example of iso-types-examples.md.

## The PRs

The PRs are listed with their contents in [iso-types-integration.md](iso-types-integration.md), "The PRs". Each item of this doc is added by one of them:

- PR 4: `iso_type.rs`, `shape.rs` and `built_in.rs` of `iso_types`: `IsoType`, `TypeKind`, `EntityType`, `EntityHead`, `TypeArgumentCountError`, `NamedEntity`, `Shape`, `Payload`, and `BUILT_INS` with `BuiltIn`, `BuiltInShape`, `LiteralKind` and `built_in`.
- PR 5 is closed; integer literals have no exactness check. PR 34 adds `number.rs` with `finite_number` and `NotFinite`, because `FloatValue` is the parser's node of PR 33.
- PR 6: `matching.rs`.
- PR 7: `iso_type.rs` and `built_in.rs` of `typescript_artifacts`, including host-owned `TypeScriptForm`, `Primitive`, and the total `typescript_form(&BuiltIn)`, and the `module.rs` nodes it produces, and `parameter.rs` of `iso_types`, because `typescript_parameters` is the first reader of `Parameter`.
- PR 8: the variants `Float`, `Wrapper` and `Variant` of `ArgumentValue`, and their arms in `argument_value_expression` and `push_argument_value_text`. PR 30 gives `Object` its `ObjectArgumentValue`.
- PR 10: `Entity::keyword` in place of the memo `entity_keyword`, and `EntityKeyword::Opaque` in place of `EntityKeyword::Entity`.
- PR 10: `entity_declaration.rs`, `resolve_type.rs`, the `ValidationError` variants of a wrapper declaration, and the test helpers of "Tests". PRs 12, 14 and 17 extend `entity_declaration_check` with the problems of records, enums and type parameters. PR 17 adds `resolve_type_arguments` and `TypeParameterArguments`.
- PR 10: `source_entity_definitions` with the entry of `BUILT_INS` of the name, `EntityDefinition`, `EntityContent`, `EntityLiteral` with `LiteralSite`, `Entity::definition` as `Option<DefinitionLocation>`, `Entity::description`, and the `earlier` location of `DuplicateDefinitionError`.
- PR 12: `TypeScriptHostError::KindKey`.
- PRs 19 and 21: `field_argument_definitions` with resolved types, `selectable_kind` with `SelectableKind::To(IsoType)`, and `field_header_check` with `FieldProblem::Type` and `DuplicateArgumentDefinition`.
- PR 24: `check_value.rs` for variables and literals, `Scope`, `field_scope` and `check_arguments`. PRs 26, 28, 30, 32, 34 and 36 extend `check_value` with each kind of value.
- PR 38: `fields_named`, `field_declaration` keyed by `SelectableKey`, `field_validity`, `resolve_selection.rs` without type arguments, `literal_field`, and `DuplicateSelectableError::record`.
- PR 39: the `SelectableKey` of question 6 of iso-types-integration.md.
- PRs 42 and 44: `field_type_parameters`, the type parameter problems of `FieldProblem`, and the type arguments of `resolve_selection`.
- PR 46: `entrypoint_resolution` and `EntrypointError`.

A function is added with the signature that this doc gives it, and an item that only a later PR reads carries `#[expect(dead_code, reason = "...")]`, which names that PR, until that PR removes it.

The code of the earlier stack is the source that the PRs extract from: #1205, #1206 and #1207 (`origin/iso-types/03-declarations-and-values`, `04-fields-and-selections` and `05-typescript`), the tests of #1203 (`01-failing-tests`), and the parser of #1224 (`iso-types/parser`). Its `iso_types` validates a whole project. The before snippets below are that code, the after snippets are this doc, and each pair names the PR that lands the after form.

`iso_types`, whole-project validation of declarations, which PRs 4 and 10 replace:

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
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&EntityDeclaration>;
#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityHead>;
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
) -> Result<NamedEntity, NameProblem>;
pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, CheckFailure<TypeProblem>>;

// new in crates/iso_types/src/built_in.rs, after
pub static BUILT_INS: std::sync::LazyLock<[BuiltIn; 7]>;
pub fn built_in(name: EntityName) -> Option<&'static BuiltIn>;

// new in crates/typescript_artifacts/src/built_in.rs, after
pub(crate) fn typescript_form(built_in: &BuiltIn) -> TypeScriptForm;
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
pub struct NamedEntity {
    pub type_parameters: Vec<TypeParameterName>,
    pub shape: Shape,
}
pub enum Shape {
    Opaque,
    Struct(Payload),
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}
pub enum Payload {
    Wrapper(IsoType),
    Record(BTreeMap<ValueKeyName, IsoType>),
}
```

`Shape::Payload` is `Shape::Struct`, after its keyword, and the shape holds keys and variants by name, so `iso_types` no longer depends on `indexmap`. `Entity` is `NamedEntity`, with `pub` fields and without `new` and getters. `Declarations` and `ValidatedDeclarations` are removed. `Declarations::entity` is `entity_shape`, `Declarations::entities` is `entity_names` with `entity_shape` of each, and `Declarations::resolve_type` is `resolve_type` with `type_lookup`. `is_built_in`, `primitive` and `built_in_enums` are removed: the definitions of a name are its entry of `BUILT_INS` and its declarations, in `source_entity_definitions`, and a declaration of a built-in name is a later definition of the name, where the earlier stack checked `is_built_in` before the declarations. `NamedEntity::applied_shape` becomes `pub`, because the compiler's value check reads it.

`iso_types`, the errors of declarations and types, which PR 10 replaces:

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
pub(crate) enum DeclarationProblem {
    ShadowingTypeParameter(TypeParameterName),
    DuplicateTypeParameter(TypeParameterName),
    DuplicateRecordKey(ValueKeyName),
    DuplicateVariant(VariantName),
    WrappedTypeCount,
    Type(TypeProblem),
}
pub enum TypeProblem {
    Name(NameProblem),
    TypeArgumentCount(TypeArgumentCountError),
    TypeParameterArguments(TypeParameterName),
}
pub enum NameProblem {
    UnknownEntity(UnknownEntityError),
    InvalidDeclaration(EntityName),
}
pub enum CheckFailure<TProblem> {
    Unparsed,
    Problems(NonEmpty<WithSpan<TProblem>>),
}
```

`DeclarationError`, `Duplicate`, `DeclaredTypeError`, `TypePosition`, `PayloadPosition` and `TypeError` are removed, because each error is `WithSpan` at its node. `ReservedName` and `Redeclared` are removed, because a declaration of a built-in name and a second declaration of a name are both later definitions, which `DuplicateDefinition` reports. `KindKey` is the TypeScript host's `KindKey`. `DuplicateKey` is `DuplicateRecordKey`, because a record value's duplicate key is i2's `DuplicateObjectKey`. `WrappedTypeCount` is new, because the parser of the earlier stack rejected a payload that does not hold one type, and `isograph_parser` reads a payload in parentheses as a list. `UnknownName` is `UnknownEntity` with i2's `UnknownEntityError`. `TypeProblem` nests the two name problems in `NameProblem`, because the lookup of a name returns only those two. `ArgumentCountMismatch` is `TypeArgumentCountError` in `iso_types`, because `IsoType::apply` returns it, and `counted` is removed with it. None of these has a message: `ValidationError` has the message of each ("Errors").

`iso_types`, `IsoType`, in PR 4:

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
    pub fn apply(head: EntityHead, arguments: Vec<IsoType>) -> Result<IsoType, TypeArgumentCountError>;
    pub fn parameter(name: TypeParameterName) -> IsoType;
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> IsoType;
}
impl EntityType {
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

`EntityHead` is new, and `IsoType::apply` and `IsoType::parameter` replace the private `Head`, `Applied`, `AppliedEntity`, `apply`, `head` and `primitive` of `declarations.rs`. `IsoType::parameter` becomes `pub`, because the compiler builds a type parameter in `resolve_type`. `TypeKind` loses `String`, `Number`, `Boolean` and `Array`, because those are entities of `BUILT_INS`. `type_arguments_text` writes `<A, B>`, or nothing for no arguments: `fn type_arguments_text<'a>(arguments: impl IntoIterator<Item = &'a IsoType>) -> String`. It is private to `iso_types` until the compiler PR that prints `WrittenValueType` makes it `pub`; it no longer takes a generic `T: Display` as #1205's `written.rs` did.

`iso_types`, values, which PRs 5 and 24 replace:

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
    pub(crate) field: SelectableKey,
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}
pub(crate) fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    selected: SelectableKey,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    push: &mut impl FnMut(WithSpan<ValueProblem>),
) -> Option<ArgumentValue<VariableName>>;
pub(crate) enum ValueProblem {
    // ...
    DuplicateObjectKey(ValueKeyName),
    Type(TypeProblem),
    // ...
}

// new in crates/isograph_compiler/src/number.rs, after
pub(crate) fn finite_number(float: FloatValue) -> Result<(), NotFinite>;
```

`Scope` moves to the compiler and gains `field`, which the message of `UndeclaredVariableError` names. `ValueError` and `ValueStep` are removed. `LiteralMismatch`, `NameMismatch`, `QualifiedVariant`, `Constructor` and `ConstructorShapeMismatch` move to the compiler; `QualifiedVariant`, `Constructor` and the shape errors hold the compiler's `WrittenValueType`, whose arguments are resolved `IsoType`s in place of `WrittenType`s. A literal's mismatch holds the entity of its kind, and a written type's mismatch is `WrittenTypeMismatch`. `VariableMismatch` and `UnknownVariable` are i2's `VariableTypeMismatch` and `UndeclaredVariableError`, `DuplicateKey` is i2's `DuplicateObjectKey`, and `ConstructorShapeMismatch::Unconstructed` is removed, because a constructed value of `String` is one of an opaque entity. `check_value` returns the plan's value, so the lowering of the earlier stack is the same walk. The finite-float check lives in the compiler and takes the parser's `FloatValue`; integer text passes through unchanged. The other variants of `ValueProblem` are unchanged.

`iso_types`, fields and selections, which PRs 6 and 38 replace:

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
    type_parameters: &BTreeSet<TypeParameterName>,
    record: &IsoType,
    selection: &Selection,
) -> Result<ResolvedSelection, UnresolvedSelection>;
pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Scope,
    resolved: &ResolvedSelection,
    selection: &Selection,
) -> Result<Vec<ArgumentValue<VariableName>>, CheckFailure<ArgumentListError>>;
pub struct ResolvedSelection {
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
    pub parameters: Vec<Parameter>,
    pub record: Option<IsoType>,
}
pub struct DuplicateSelectableError {
    pub key: SelectableKey,
    pub earlier: DefinitionLocation,
    pub record: Option<IsoType>,
}

// new in crates/iso_types/src/matching.rs, after
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>>;
pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType>;
pub fn parent_key(parent: &IsoType) -> ParentKey;
pub enum ParentKey {
    Entity(ParentKeyEntity),
    Position(usize),
}
```

`Fields`, `ValidatedFields`, `Field`, `FieldError`, `FieldTypeError`, `FieldTypePosition`, `TypeArgumentError` and `ArgumentError` are removed. The parts of `Field` are the memos of its key: the parent and the parent type parameters are in `fields_named`, the type parameters are `field_type_parameters`, the parameters are `field_argument_definitions`, the type after `to` is `selectable_kind`, and `Field::scope` is `field_scope`. `Field::parent_key` is `parent_key` of the parent. `ResolvedSelection` holds the key of its field in place of a borrow of it, so a memo can return it. `FieldProblem`, `SelectionError`, `ParentMismatch` and `ArgumentListError` move to the compiler: `DuplicateTypeParameter` holds the name alone, `DuplicateParameter` is i2's `DuplicateArgumentDefinition`, `Type` holds a `TypeProblem`, `SelectionError::TypeArgument` holds a `TypeProblem`, `UnknownField` is i2's `UnknownSelectable`, `InvalidField` is `InvalidSelectable`, `TypeArgumentCountMismatch` is `SelectionTypeArgumentCountError`, `ArgumentListError::MissingArgument` and `ArgumentCount` are i2's `MissingFieldArgument` and `TooManyFieldArguments`, and `ArgumentListError::Argument` holds a `ValueProblem`. `FieldOverlap` is removed: an overlap is a later definition, `DuplicateSelectableError`. `Parameter`, `ParentKey`, `ParentKeyEntity` and `ParentKeyKind` stay in `iso_types`; `ParentKey` loses `String`, `Number`, `Boolean` and `Array`, `SpecificParent` is removed because `ParentKeyKind::Specific` borrows the `ParentKeyEntity`, and `ParentKeyKind::General` holds an `EntityName` in place of a `&str`, because the name is interned. `common_record` uses the same key representation for each parent with separate parameter positions.

`iso_types_typescript`, which PRs 7, 8 and 24 replace with `typescript_artifacts` and the compiler:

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
// from crates/typescript_artifacts/src/iso_type.rs, after
pub(crate) fn iso_type_alias(
    name: EntityName,
    entity: &NamedEntity,
) -> Result<IsoTypeAlias, IdentifierError>;
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError>;
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}
pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm;

// from crates/isograph_compiler/src/field_declaration.rs, after
pub enum ArgumentValue<TVariable> {
    // ...
    Float(NumberLiteralText),
    Object(ObjectArgumentValue<TVariable>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}
```

The crate `iso_types_typescript` is removed. Its conversion moves to `typescript_artifacts` and produces `module.rs` nodes, so `TypeScriptType`, `TypeScriptKeyword`, `TypeScriptAlias`, `Kind`, `TypeScriptBrand`, `TypeScriptMemberKey`, `TypeScriptDeclaration`, `TypeScriptTuple`, `joined` and every `Display` of the crate are removed, and a declaration's body is `IsoTypeAliasBody`. `JavaScriptValue`, its `Display` and `BooleanLiteral` are removed: the plan's literal data is i2's `ArgumentValue`, which `check_value` builds, and which `argument_value_expression` and `push_argument_value_text` print. `WrapperForm::BrandedPrimitive` holds no keyword, because `typescript_type` of the payload gives it. `typescript_parameters` takes the parameters of a valid field, which the compiler collects from `field_argument_definitions`.

`isograph_compiler`, the memos that change, in PRs 19 and 38:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, on i2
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

`SelectableKey` is the key of PR 39 of iso-types-integration.md. Below PR 39 it is `SelectableKey { entity, selectable }`, the name that the parent is written with and the field's name, as `field_declaration` keys today.
