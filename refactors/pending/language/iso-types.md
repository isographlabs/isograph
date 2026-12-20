# Iso types

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid.

The cases are [iso-types-examples.md](iso-types-examples.md), and every example there is a test. The algorithms are [iso-types-algorithms.md](iso-types-algorithms.md). The code is [#1203](https://github.com/isographlabs/isograph/pull/1203), which declares the three crates below with `todo!()` bodies and their tests, and #1205, #1206 and #1207, which implement `declarations.rs`, `check.rs` and `iso_type.rs`, then `fields.rs`, then `iso_types_typescript`. Each test of #1203 that reaches a `todo!()` body is marked `#[should_panic(expected = "not yet implemented")]`, and each implementing commit removes the mark from exactly the tests that its code makes pass, so every commit of the stack passes `cargo test --workspace` and CI. The fit tests that need `validate_fields` keep the mark until #1206. The iso syntax is parsed by `isograph_parser` (#1224), described in [iso-types-integration.md](iso-types-integration.md).

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Crates

The type system has nothing to do with parsing or with Isograph. It takes data and returns data.

- `crates/iso_types` is the type system. It holds the written forms (types, entity declarations, values, field declarations, selections), validates declarations and fields, resolves types, checks values and resolves selections. It depends on `intern`, `string_key_newtype`, `prelude`, `derive_more`, `indexmap`, `nonempty` and `thiserror`. A number in a `Value` is `prelude::IntegerLiteral` or `prelude::FloatLiteral`, the types in which `isograph_parser` records it. It has no text, no spans, no TypeScript and no lexer. Errors are located by the index of a declaration in the input and by a path inside it.
- `crates/iso_types_typescript` converts types, declarations and field parameters to structured TypeScript, and values to JavaScript data. Each result has a `Display` that prints it, and `Display` is the only printer. It reads the shapes through the public accessors of `iso_types`. It depends on `iso_types`, `derive_more`, `nonempty` and `prelude`.
- `crates/iso_types_tests` has no items of its own. Its `#[cfg(test)]` modules are the compile, fit, field, selection, print and TypeScript tests over source text. Each fixture is parsed as an iso literal by `isograph_parser::parse_iso_literal` and converted by `isograph_parser`'s `written` module: a declaration is one literal, a field is a `field` literal converted by `written_field_declaration` (`field("field<T> T.asOk<E> to Result<T, E>")`), a type is the type of a parameter, and a value is the argument of a selection.

Neither `iso_types` nor `iso_types_typescript` depends on `common_lang_types` or any other crate that depends on pico, and neither has a grammar. As upstream does, every name that can repeat is interned: `iso_types` defines its names with `string_key_newtype!` (an entity name, a variable name, a field name, a type parameter name, a variant name, a record key, the text of a string literal and the text of a number) and depends on `intern`, `string_key_newtype` and `prelude` for them. `common_lang_types` defines no second version of these names: it depends on `iso_types` and re-exports each under the name that the compiler uses, so one concept has one type and no code converts between two. `iso_types_tests` depends on `isograph_parser`, which depends on `iso_types`. `crates/prelude/src/postfix_constructors.rs` lists the three in `RUST_ROOTS`.

Isograph converts the types, values and declarations of its parse with `isograph_parser`'s `written` module, and calls `validate_declarations` and `Declarations::validate_fields` once per compile, `Fields::resolve_selection` and `Declarations::check_arguments` for each selection, and `iso_types_typescript` when it generates artifacts. That integration is not part of #1203. pico stores a memo's result and keys a memo by its parameters, so `Fields` owns its fields and takes the `Declarations` as a parameter, and validation returns the valid part with the errors. A type derives `Ord` or `Hash` in the PR whose code first orders or hashes it: `EntityName`, `VariableName`, `TypeParameterName` and `FieldName` derive `Ord` in #1203 and `RecordKey` and `VariantName` derive `Hash` in #1203, because the maps of `iso_types` read them, `RecordKey` and `VariantName` derive `Ord` in #1205, whose sets of repeated names read it, and a written type, a value, an `IsoType`, a parent key or a JavaScript value gains them in the PR of PRs 1 to 9 that keys a memo or a map by it. PR 8 resolves the record type of an entrypoint with `Declarations::resolve_type` and `Scope::default()`, which names nothing, because an entrypoint has no type parameters.

## Types

```text
// from crates/isograph_parser/src/types.rs, the grammar of a type
type = name , [ "<" , type , { separator , type } , [ separator ] , ">" ] ;
```

The built-in types are `String`, `Boolean`, `Number`, `Array<T>`, and the enums `Option<T>`, `Result<T, E>` and `Never`:

```text
// from crates/iso_types/src/declarations.rs, the declarations that built_in_enums builds
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
enum Never {}
```

- `Number` is an IEEE double. There is no other number type.
- `Never` is an enum without variants. It has no values, and it is a type like any other: it is not a subtype of anything, and only `Never` fits `Never`.
- There is no `null`, no tuple, no inline union, no inline object type and no literal type.
- A name in a type refers to a type parameter in scope, then to a built-in type, then to a declared entity. A type parameter takes no type arguments.

A written type is a name and its type arguments. A resolved type is an `IsoType`.

```rust
// from crates/iso_types/src/written.rs
/// A type as an iso literal writes it: a name and its type arguments.
/// `Array<String>` is the name `Array` with the one argument `String`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct WrittenType {
    pub name: EntityName,
    pub arguments: Vec<WrittenType>,
}
```

```rust
// from crates/iso_types/src/iso_type.rs
/// A type whose names all refer to the built-in types, to entities of the
/// `Declarations` that resolved it, each with the number of type arguments
/// that it takes, or to type parameters in scope. Printed in the syntax of
/// an iso literal.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{_0}")]
pub struct IsoType(pub(crate) TypeKind);

impl IsoType {
    pub fn kind(&self) -> &TypeKind;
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
    pub fn name(&self) -> &EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

Only `iso_types` constructs an `IsoType`. Its field and the fields of `EntityType` are `pub(crate)`, and the TypeScript crate reads them through `kind`, `name` and `arguments`. Two types are equal when they are the same built-in, the same entity with pairwise equal type arguments, or the same type parameter. Equality is the only relation between types: there is no subtyping, no promotion and no variance.

The names:

```rust
// from crates/iso_types/src/names.rs
/// The name of an entity or of a built-in type, which share one namespace.
pub struct EntityName(pub String);
/// A key of a record entity or of a record literal.
pub struct RecordKey(pub String);
pub struct VariableName(pub String);
/// A type parameter of a declaration or of a field, `T` in
/// `entity Pair<T, E>` and in `field<T> Page<T>.count`.
pub struct TypeParameterName(pub String);
/// The name of a variant of an enum, `Compact` in
/// `enum Size { Compact, Full }`. Scoped to its enum.
pub struct VariantName(pub String);
/// The name of a field, `contains` in `field<T> Page<T>.contains(item: T)`.
pub struct FieldName(pub String);
```

Each derives `Clone, Debug, PartialEq, Eq, PartialOrd, Ord, derive_more::Display`: the sets and the maps of `iso_types` order them, and the error messages print them. `RecordKey` and `VariantName` derive `Ord` from #1205 on, and also derive `Hash`, because an `IndexMap` holds them as keys.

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

A declaration does not compile when it declares a built-in name, a name declared earlier, a type parameter twice, a type parameter with the name of a type, a record key twice, a record key named `kind` or a variant twice, or when one of its written types does not resolve. A written type does not resolve when a name is unknown or when the number of type arguments is wrong.

```rust
// from crates/iso_types/src/written.rs
/// An `entity`, `struct` or `enum` declaration as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityDeclaration {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub body: DeclarationBody,
}

/// The part of a declaration that its keyword decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationBody {
    /// `entity Clock`. The host defines the self type.
    Opaque,
    /// `struct Cursor(String)` or `struct User { name: String }`.
    Payload(PayloadDeclaration),
    /// `enum Shape { Circle(Number), Rect(Rect), Point }`, or `enum Void {}`.
    Enum(Vec<VariantDeclaration>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadDeclaration {
    /// `(String)`
    Wrapper(WrittenType),
    /// `{ name: String }`
    Record(Vec<RecordEntry>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantDeclaration {
    pub name: VariantName,
    pub payload: Option<WrittenType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordEntry {
    pub key: RecordKey,
    pub type_: WrittenType,
}
```

```rust
// from crates/iso_types/src/declarations.rs
/// The entities whose declarations have no error, with the built-in enums
/// `Option`, `Result` and `Never`, and the name of each declaration that
/// has an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations {
    pub(crate) valid: BTreeMap<EntityName, Entity>,
    pub(crate) invalid: BTreeSet<EntityName>,
}

/// The declarations without an error, and every error in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedDeclarations {
    pub declarations: Declarations,
    pub errors: Vec<DeclarationError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) shape: Shape,
}

impl Entity {
    pub fn type_parameters(&self) -> &[TypeParameterName];
    pub fn shape(&self) -> &Shape;
}

/// The types in a shape may be the entity's type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Opaque,
    Payload(Payload),
    /// Each variant in declaration order, and the type of its payload when
    /// it has one.
    Enum(IndexMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key in declaration order.
    Record(IndexMap<RecordKey, IsoType>),
}

/// `declarations` with the built-in enums, and every error of every
/// declaration. The first declaration of a name is validated, and each
/// later one has `Redeclared`. `invalid_names` are the names whose first
/// declaration has a parse error: a declaration of `declarations` with one
/// of those names has `Redeclared`, and a type that names one has
/// `InvalidDeclaration`, as a type that names a declaration with an error.
/// An invalid name that is a built-in type has no effect.
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
    invalid_names: &[EntityName],
) -> ValidatedDeclarations;

impl Declarations {
    /// `written` with each name resolved to a type parameter of `scope`, to
    /// a built-in type or to an entity of `self`, in that order.
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>>;

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare without an error, a built-in type other than an enum
    /// included.
    pub fn entity(&self, name: &EntityName) -> Option<&Entity>;

    /// Each entity without an error with its name, the built-in enums
    /// included, in name order.
    pub fn entities(&self) -> impl Iterator<Item = (&EntityName, &Entity)>;
}

/// Whether `name` is a built-in type: `String`, `Boolean`, `Number`,
/// `Array`, `Option`, `Result` or `Never`.
pub fn is_built_in(name: &EntityName) -> bool;

impl Entity {
    /// The shape of `self` with its type parameters replaced by `arguments`.
    pub(crate) fn applied_shape(&self, arguments: &[IsoType]) -> Shape;
}
```

Isograph calls `validate_declarations` with every `entity`, `struct` and `enum` declaration of a project that converted, and with the names of the declarations that did not. A declaration with an error is left out of the lookup, and the other declarations stay valid (question 3 of iso-types-integration.md). A type that names a left-out declaration has `InvalidDeclaration`, so a declaration that names one is left out in turn, until no more declarations are left out. `resolve_type` resolves a type written outside a declaration, such as an expected type. `entity` and `entities` are the read accessors of the compiler and of `iso_types_typescript`, and `is_built_in` matches the seven names. #1205 adds `entities` and `is_built_in`. `Entity::applied_shape` gives the payload, key and variant types of an applied struct or enum, which `check_value` checks nested values against; the value check calls it on the entity that the lookup of the value's type name returned, so it looks no name up twice.

```rust
// from crates/iso_types/src/declarations.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct DeclarationError {
    /// The index of the declaration in the input.
    pub declaration: usize,
    pub problem: DeclarationProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclarationProblem {
    #[error(
        "This name is a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or `Never`) and cannot be declared."
    )]
    ReservedName,
    #[error("An earlier declaration declares this name.")]
    Redeclared,
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error(
        "This declaration declares the type parameter `{}` more than once.",
        .0.name
    )]
    DuplicateTypeParameter(Duplicate<TypeParameterName>),
    #[error("This record declares the key `{}` more than once.", .0.name)]
    DuplicateKey(Duplicate<RecordKey>),
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
    #[error("This enum declares the variant `{}` more than once.", .0.name)]
    DuplicateVariant(Duplicate<VariantName>),
    #[error("{0}")]
    Type(Box<DeclaredTypeError>),
}

/// An item of a list that has the name of an earlier item of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicate<T> {
    pub name: T,
    /// The index of the item in its list.
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct DeclaredTypeError {
    pub position: TypePosition,
    pub error: TypeError,
}

/// The written type of a declaration that has the error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypePosition {
    /// The type of a wrapper's payload.
    Wrapped(PayloadPosition),
    /// The type of a key of a record.
    Key(RecordKey),
}

/// The entity itself, or one variant of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadPosition {
    Entity,
    Variant(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct TypeError {
    /// The index of each type argument from the written type to the name
    /// that has the error. Empty for the outermost name.
    pub path: Vec<usize>,
    pub problem: TypeProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeProblem {
    #[error("No type is named `{0}`.")]
    UnknownName(EntityName),
    #[error("{0}")]
    ArgumentCount(ArgumentCountMismatch),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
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
```

`counted(1, "type argument")` is `1 type argument`, and `counted(2, "type argument")` is `2 type arguments`, so `Array` reports "`Array` takes 1 type argument, and this type writes 0."

The errors of all declarations are in declaration order. A written type whose name has an error (an unknown name, or a declaration with an error) and whose arguments do not resolve reports each of those errors: `struct B(A<Missing>)`, where `A` has an error, reports `InvalidDeclaration` of `A` and `UnknownName` of `Missing`. A written type whose name and arguments resolve and whose argument count is wrong reports the count. The first item of a name in one list wins, and each later item of that name has its own error, which holds the later item's index in its list: `struct Triple<A, A, A>` has `DuplicateTypeParameter` at index 1 and at index 2. `ShadowingTypeParameter` is reported once per distinct name and `KindKey` once per record, so `struct Box<String, String>(String)` has one `DuplicateTypeParameter`, at index 1, and one `ShadowingTypeParameter`, and `struct User { kind: String, kind: Number }` has one `DuplicateKey`, at index 1, and one `KindKey`.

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
- A number literal holds its text and the nearest `f64`, which only its constructor computes, so the check reads a value and parses no text. `-0` is negative zero. A literal with a fraction or an exponent must be finite (`1e309` does not fit). An integer literal must equal its `Number` exactly (`9007199254740993` does not fit, `9007199254740993.0` fits as `9007199254740992`). The parser reports `AstError::NotANumber` at a number token whose text the constructor rejects, which the isograph lexer never produces.
- A bare name is a variable, except `true` and `false`. `null` is a variable name like any other.
- Variants are qualified by their enum's type: `Size.Compact`, `Option<Number>.None`. `Some(5)` is a wrapper value of an entity named `Some`.
- No literal is a value of an opaque entity or of a type parameter.

```rust
// from crates/iso_types/src/written.rs
/// The type that a list or a constructed value writes before its payload,
/// with all of its type arguments or none: `Option<Number>` in
/// `Option<Number>.Some(5)`, and `Option` in `Option.Some(5)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments.iter().flat_map(NonEmpty::iter)))]
pub struct WrittenValueType {
    pub name: EntityName,
    /// `None` when the value leaves its type arguments out, and for a type
    /// that takes none.
    pub arguments: Option<NonEmpty<WrittenType>>,
}
```

`arguments` is `None` when no `<...>` is written, and `Some` with at least one type when it is, so "left out" and "written" are different values and an empty written list cannot be represented.

```rust
// from crates/iso_types/src/value.rs
/// A value as an iso literal writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Variable(VariableName),
    String(StringLiteral),
    Integer(IntegerLiteral),
    Float(FloatLiteral),
    Boolean(BooleanLiteral),
    /// `Array<Number>[1, 2]` or `[1, 2]`
    List(ListValue),
    /// `Cursor("abc")`, `Box<Number>(1)` or `Range { from: 1, to: 2 }`
    Entity(EntityValue),
    /// `Size.Compact` or `Option<Number>.Some(1)`
    Variant(VariantValue),
}

/// The characters between the quotes of a string, as written, with each
/// escape sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringLiteral(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListValue {
    /// `Array<Number>` in `Array<Number>[1, 2]` and `Array` in `Array[1, 2]`.
    /// `None` for `[1, 2]`.
    pub type_: Option<WrittenValueType>,
    pub items: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityValue {
    pub entity: WrittenValueType,
    pub payload: ConstructorPayload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantValue {
    pub variant: QualifiedVariant,
    /// `None` for `Size.Compact`.
    pub payload: Option<Box<Value>>,
}

/// `Size.Compact`, `Option<Number>.Some` or `Option.Some`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{entity}.{variant}")]
pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorPayload {
    /// `(value)`
    Wrapped(Box<Value>),
    /// `{ key: value }`, in source order.
    Record(Vec<ValueEntry>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueEntry {
    pub key: RecordKey,
    pub value: Value,
}

/// The entity or the variant that a constructed value names.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum Constructor {
    #[display("{_0}")]
    Entity(WrittenValueType),
    #[display("{_0}")]
    Variant(QualifiedVariant),
}

/// The type parameters and the variables that the values and the types in
/// a field's selection set can name: the field's type parameters, and its
/// parameters with their types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub(crate) type_parameters: BTreeSet<TypeParameterName>,
    pub(crate) variables: BTreeMap<VariableName, IsoType>,
}

impl Declarations {
    /// An error for each part of `value` that does not fit `expected`.
    pub fn check_value(&self, scope: &Scope, value: &Value, expected: &IsoType) -> Vec<ValueError>;
}
```

The number literals are prelude's. E5 adds `IntegerLiteral` and #1224 adds `FloatLiteral`, and `isograph_parser` calls their constructors when it parses a number token, so `written` copies the literal:

```rust
// from crates/prelude/src/number_literal.rs
/// A number without a fraction and without an exponent, as written with its
/// sign, `5`, `-0` or `9007199254740992`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IntegerLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl IntegerLiteral {
    /// `None` when `text` is not an optional `-` and digits without a
    /// leading zero.
    pub fn new(text: String) -> Option<IntegerLiteral>;
    pub fn text(&self) -> &str;
    pub fn value(&self) -> f64;
}

/// A number with a fraction, an exponent or both, as written with its sign,
/// `1.5`, `-0.25`, `1e10` or `-2E+4`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl FloatLiteral {
    /// `None` when `text` has a character other than a digit, `.`, `e`,
    /// `E`, `+` and `-`, or is not a number.
    pub fn new(text: String) -> Option<FloatLiteral>;
    pub fn text(&self) -> &str;
    pub fn value(&self) -> f64;
}
```

A `Scope` comes from `Field::scope` or from `Scope::default()`, which names nothing. `Declarations::check_arguments` calls `check_value` for each argument, and the variable tests call it directly with the scope of `field Root.Example`.

```rust
// from crates/iso_types/src/check.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct ValueError {
    /// The steps from the checked value to the value that has the error.
    pub path: Vec<ValueStep>,
    pub problem: ValueProblem,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueStep {
    Item(usize),
    Key(RecordKey),
    /// The payload of a wrapper or of a wrapper variant.
    Payload,
}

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
    #[error("This record writes the key `{}` more than once.", .0.name)]
    DuplicateKey(Duplicate<RecordKey>),
    /// The type that a list or a constructed value writes does not resolve.
    #[error("{0}")]
    Type(TypeError),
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

How each error arises:

- `UnknownVariable` and `VariableMismatch` for a variable.
- `LiteralMismatch` for a literal whose type is not the expected type, and for a list or a constructed value that writes all of its type arguments and whose type resolves and is not the expected type (`Id<Post>("u1")` where `Id<User>` is expected).
- `NameMismatch` for a list or a constructed value that leaves its type arguments out and whose type name is a type other than the expected type's name (`Density.Compact` or `Option.None` where `Size` is expected).
- `Type` for a list or a constructed value whose written type does not resolve: an unknown name (`Some(5)`), a declaration with an error (`A(1)` where `struct A(Int)` is declared), or some but not all of the type arguments (`Result<Option<Number>>.Ok(...)`). The name of a value that leaves its type arguments out resolves as the name of a written type does.
- `ListWithoutType` for a list without its type's name (`[1, 2]`).
- `InexactInteger` and `NotFinite` for a number literal where `Number` is expected.
- `UnknownVariant` for a variant that the enum does not declare, or a variant value of a struct (`Cursor.Foo`), of `String`, `Number`, `Boolean` or `Array` (`String.Foo`, `Array.Foo`) or of a type parameter (`T.Foo`). A variant value of an opaque entity is `ConstructorShape`.
- `ConstructorShape` for a payload that does not have the form of the resolved type: a unit variant with a payload, a payload variant or a wrapper without one, a wrapper written as a record and the reverse, an enum written as a wrapper or a record, a list of a type that is not `Array`, an `Array` written as a wrapper or a record (`List`, `Array(1)`), any constructed value of an opaque entity, and a wrapper or a record of `String`, `Number`, `Boolean` or a type parameter (`Unconstructed`, `String("a")`).
- `MissingKey`, `UnknownKey` and `DuplicateKey` for record entries. The first entry of a key wins, and each later entry of that key has its own `DuplicateKey`, whose index is the position of the entry in the record. A later entry's value and an unknown key's value are not checked.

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

```rust
// from crates/iso_types/src/written.rs
/// A `field` declaration as written, without its directives, its
/// description and its selection set. `field<T> T.asOk<E> to Result<T, E>`
/// has the parent type parameter `T`, the parent `T`, the name `asOk`, the
/// type parameter `E` and the type `Result<T, E>` after `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration {
    /// The type parameters after `field`.
    pub parent_type_parameters: Vec<TypeParameterName>,
    pub parent: WrittenType,
    pub name: FieldName,
    /// The type parameters after the name.
    pub type_parameters: Vec<TypeParameterName>,
    pub parameters: Vec<ParameterDeclaration>,
    pub to: Option<WrittenType>,
}

/// `number: Number`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterDeclaration {
    pub name: VariableName,
    pub type_: WrittenType,
}
```

```rust
// from crates/iso_types/src/fields.rs
/// The fields whose declarations have no error, in which every type
/// resolves, every type parameter is used where it is declared, and a
/// selection of a name on a record matches at most one field, and the name
/// of each field declaration that has an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields {
    /// Each field without an error, at the index of its declaration in the
    /// input.
    pub(crate) all: Vec<Option<Field>>,
    /// The index of each field without an error of each name.
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
    pub(crate) invalid: BTreeSet<FieldName>,
}

/// The fields without an error, and every error in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedFields {
    pub fields: Fields,
    pub errors: Vec<FieldError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub(crate) parent_type_parameters: Vec<TypeParameterName>,
    /// The types of the records that the field is on, where each parent type
    /// parameter stands for any type.
    pub(crate) parent: IsoType,
    pub(crate) name: FieldName,
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) to: Option<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}

impl Declarations {
    /// `fields` with every type resolved, and every error of every field.
    /// Of two fields of one name whose parents resolve and overlap, the
    /// earlier one wins whether or not it has another error, and the later
    /// one has `Overlap`. A field that declares a parameter name more than
    /// once has the first parameter of each name. `invalid_names` are the
    /// names of the field declarations that did not convert, which a
    /// selection treats as fields with an error.
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
        invalid_names: &[FieldName],
    ) -> ValidatedFields;
}

impl Fields {
    /// The field of the declaration at `index` in the input. `None` when
    /// that declaration has an error.
    pub fn field(&self, index: usize) -> Option<&Field>;
}

impl Field {
    pub fn parent_type_parameters(&self) -> &[TypeParameterName];
    pub fn parent(&self) -> &IsoType;
    pub fn name(&self) -> &FieldName;
    pub fn type_parameters(&self) -> &[TypeParameterName];
    pub fn parameters(&self) -> &[Parameter];
    /// The type after `to`.
    pub fn to(&self) -> Option<&IsoType>;
    /// The parent with each parent type parameter replaced by its position
    /// in the order in which the parent first names the parent type
    /// parameters. `field<B, A> Result<A, B>.isOk` has the key `Result`
    /// applied to positions 0 and 1, and `field<T> Result<T, T>.either` has
    /// the key `Result` applied to position 0 twice.
    pub fn parent_key(&self) -> ParentKey;
    /// The scope of the field's selection set.
    pub fn scope(&self) -> Scope;
}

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
    General(&'a str),
    /// Any other name and its arguments, as for `field Page<Number>.sum` and
    /// `field<T> Result<T, T>.either`.
    Specific(SpecificParent<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecificParent<'a> {
    pub name: &'a str,
    pub arguments: &'a [ParentKey],
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_>;
}
```

Isograph calls `validate_fields` after `validate_declarations` with every field declaration of a project that converted and has no syntax that the compiler does not check yet, and with the names of the other field declarations. It keeps the index of each declaration to look the field up with `field`. A field with an error is left out, and the other fields stay valid. The message of `Overlap` holds no index: the compiler maps `other` to the earlier declaration's location and shows it as related information of the diagnostic. `Field::scope` holds both lists of type parameters and the parameters with their types. `Field::parent_key` is the part of a field's identity that tells apart two fields of one name on one entity (question 6 of iso-types-integration.md): `ParentKeyKind::General` keeps today's artifact names, and `Specific` adds the encoded arguments. A parent key is its own type and not an `IsoType`, so a parent type parameter is a `Position` and no name stands for it: the encoding writes `$` followed by the position, and reads no text of a type parameter. The positions follow the first occurrence of each parent type parameter in the parent, not the order of the list after `field`, so `field<A, B> Result<B, A>.swap` has the key `Result` applied to positions 0 and 1, and so do `field<A, B> Result<A, B>.isOk` and every other parent that differs from it only in the names or the declared order of its parent type parameters.

```rust
// from crates/iso_types/src/fields.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct FieldError {
    /// The index of the field declaration in the input.
    pub field: usize,
    pub problem: FieldProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FieldProblem {
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    /// The index is in the parent type parameters followed by the field's
    /// own type parameters.
    #[error(
        "This field declares the type parameter `{}` more than once.",
        .0.name
    )]
    DuplicateTypeParameter(Duplicate<TypeParameterName>),
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    /// The field has the first parameter of the name and is valid when it
    /// has no other error.
    #[error("This field declares the parameter `{}` more than once.", .0.name)]
    DuplicateParameter(Duplicate<VariableName>),
    #[error("{0}")]
    Overlap(FieldOverlap),
    #[error("{0}")]
    Type(Box<FieldTypeError>),
}

/// Two fields of one name whose parents both match one record type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "A field of this name declared earlier is on a parent that a record of type `{record}` also matches."
)]
pub struct FieldOverlap {
    /// The index of the earlier field declaration.
    pub other: usize,
    /// The most general record type that matches both parents.
    pub record: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct FieldTypeError {
    pub position: FieldTypePosition,
    pub error: TypeError,
}

/// The written type of a field declaration that has the error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldTypePosition {
    Parent,
    Parameter(VariableName),
    To,
}
```

Whether a type parameter appears in the parent, in a parameter type or after `to` is read from the written types, so a type that does not resolve still counts its names. Each later type parameter or parameter that repeats the name of an earlier one has its own error at its own index; the index of a type parameter counts the parent type parameters, then the field's own.

The overlap check takes every field declaration whose parent resolves, whether or not it has another error, in declaration order. It compares each with every earlier declaration of its name that has no `Overlap` itself. A field that overlaps one of them has `Overlap` for each, and it does not exclude a later field. An earlier field with another error still wins. So `field Root.x(a: Int)` then `field Root.x` gives the second `Overlap`, and a selection of `x` on a `Root` has `InvalidField`. Of `field Option<Cursor>.x`, `field<T> Option<T>.x` and `field Option<Range>.x`, only the second has an error. A field whose parent does not resolve takes no part: `field Gone.x` and `field<T> T.x` do not overlap.

`Overlap` is on the later field, names the earlier one, and holds the unifier applied to the earlier field's parent. The later field's type parameters are renamed apart with a suffix of `'`, one `'` longer than the longest run of `'` that ends a type parameter of the earlier field, and unification binds a type parameter of the later field to a type parameter of the earlier field. The record keeps the earlier field's type parameter names. A type parameter of the later field that remains in the record gets its own name back, unless the record already names a type parameter of the earlier field with that name, in which case it keeps the suffix. `field<T> Option<T>.x` declared twice has `Overlap` on `Option<T>`, `field<T> Box<T>.x` then `field<U> Box<Option<U>>.x` has `Overlap` on `Box<Option<U>>`, and `field<T, U> Result<T, U>.x` then `field<T, V> Result<V, Option<T>>.x` has `Overlap` on `Result<T, Option<T'>>`.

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

- The candidates are the fields of the selected name. Each candidate's parent is matched one way against the record type: a parent type parameter binds to the part of the record type at its position, a repeated parent type parameter binds to equal types, and everything else must be equal. A type parameter of the enclosing field in the record type matches only a parent type parameter or itself. The overlap check of field declarations leaves at most one match.
- The selection's type arguments must be as many as the field's own type parameters. Each resolves in the enclosing scope.
- The resolution returns each parameter type with both lists of type parameters replaced, and does not read the arguments. A separate check takes those parameters and the arguments: arguments are positional, each is checked against its parameter type, and a missing argument and an extra argument are errors. A wrong argument leaves the record type available.
- The record under the selection has the type after `to` with both lists replaced. A field without `to` gives no record type.

```rust
// from crates/iso_types/src/written.rs
/// A selection as written, without its alias, its directives and its
/// selection set. `asOk<String>(e)` selects `asOk` with the type argument
/// `String` and the argument `e`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub field: FieldName,
    pub type_arguments: Vec<WrittenType>,
    pub arguments: Vec<Value>,
}
```

```rust
// from crates/iso_types/src/fields.rs
impl Fields {
    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`, and `declarations` resolve its type arguments. The
    /// arguments of `selection` are not read.
    pub fn resolve_selection(
        &self,
        declarations: &Declarations,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection<'_>, NonEmpty<SelectionError>>;
}

impl Declarations {
    /// An error for each of `arguments` that does not fit the parameter at
    /// its position in `parameters`, and for each argument that is missing
    /// or extra.
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSelection<'a> {
    pub field: &'a Field,
    /// The type of each parent type parameter of the field, then of each of
    /// its own type parameters.
    pub type_arguments: Vec<IsoType>,
    /// Each parameter of the field, with both lists of type parameters
    /// replaced in its type.
    pub parameters: Vec<Parameter>,
    /// The type after the field's `to`, with its type parameters replaced.
    pub record: Option<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SelectionError {
    #[error("No field is named `{0}`.")]
    UnknownField(FieldName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    TypeArgumentCount(TypeArgumentCountMismatch),
    #[error("{0}")]
    TypeArgument(TypeArgumentError),
    /// No field without an error of the name matches the record, and a
    /// field of the name has an error.
    #[error("A field named `{0}` has an error in its declaration.")]
    InvalidField(FieldName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentListError {
    #[error("This selection does not pass `{0}`.")]
    MissingArgument(VariableName),
    #[error("{0}")]
    ArgumentCount(SelectionArgumentCountMismatch),
    #[error("{0}")]
    Argument(ArgumentError),
}

/// A record whose type matches the parent of no field of the selected name.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` is on {}, and this record's type is `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: FieldName,
    /// The parent of each field of the name, in declaration order.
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

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct TypeArgumentError {
    /// The index of the type argument in the selection.
    pub type_argument: usize,
    pub error: TypeError,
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

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct ArgumentError {
    /// The index of the argument in the selection.
    pub argument: usize,
    pub error: ValueError,
}
```

Isograph calls `resolve_selection` for each selection in a selection set, with the scope of the enclosing field and the type of the record, and resolves the nested selection set with the returned `record`. It then calls `check_arguments` with the same scope, the returned `parameters` and the selection's arguments. A wrong argument therefore does not hide the record type, and the nested selection set is still resolved. `resolve_selection` returns at once on an unknown name, a name whose only matching fields have errors, a parent mismatch or a wrong number of type arguments, and otherwise returns every type argument error. `check_arguments` returns every argument error, each missing argument and an extra-argument error, in that order. An empty result means every argument fits. `ParentMismatch` names at least one parent, because a name without a field without an error is `UnknownField` or `InvalidField`; its message joins the parents with `, ` and ` and `, as in "`after` is on `Option<Cursor>` and `Option<Range>`, and this record's type is `Option<A>`."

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
                                -> type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: readonly ['Option', (value: T) => T] }
enum Never {}                   -> type Never = { readonly kind: 'Never'; readonly value: never }
enum NoValue<T> {}              -> type NoValue<T> = { readonly kind: 'NoValue'; readonly value: never } & { readonly [nominal]: readonly ['NoValue', (value: T) => T] }
entity Clock                    -> type Clock = typeof Clock__entity
entity Handle<T>                -> type Handle<T> = ReturnType<typeof Handle__entity<T>>
```

- A type converts by its structure. `String`, `Boolean` and `Number` are `string`, `boolean` and `number`, and `Array<T>` is `ReadonlyArray<T>`. A struct, an enum or an opaque entity is its alias applied to the converted type arguments (`Result<T, E>`, `Clock`, `Handle<number>`), so the conversion of a type reads no declaration. The alias of an opaque entity is the type of its export (`type Clock = typeof Clock__entity`). A type parameter is its name. A type parameter whose name is a name that the generated TypeScript declares or imports, such as `ReturnType`, collides with that name; this is a known gap, which a later allocator of generated names closes.
- Every struct and every generic enum, one without variants included, carries a required type-only brand, `{ readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn] }`: its name, then each of its type arguments as the parameter and the result of a function type. A type argument in both positions makes the brand invariant in it, so TypeScript accepts an `Option<Cursor>` where an `Option<Cursor>` is expected and rejects it where an `Option<string>` is expected, and the reverse (tsc 5.6.3). A brand that held the type argument alone would be covariant and would accept an `Option<Cursor>` as an `Option<string>`. The brand is intersected with the declared type. `nominal` is a type-only `unique symbol` that the runtime package exports. Two structs or two generic enums with different names or different type arguments are neither assignable nor comparable, as type equality says.
- A wrapper whose payload type is written `String`, `Number` or `Boolean` is that primitive with the brand. Every other wrapper, a payload of a struct, an enum, an `Array`, an opaque entity or a type parameter, is `{ kind; value }` with the brand. A record is `{ kind; ...keys }` with the brand, and `{ kind }` without keys.
- An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, and an enum without variants is `{ kind: 'E'; value: never }`, so that `Never` and `Void` are different types and neither is assignable to `string`. A generic enum intersects the parenthesized union, or `{ kind: 'E'; value: never }` when it has no variants, with its brand. An enum that is not generic has no brand, because its kinds already tell it apart.
- A value converts to plain JavaScript data in the shape of its type (question 10 of iso-types-integration.md). `javascript_value` reads the declaration of the struct that a wrapper or a record value names: whether a wrapper is a branded primitive, and the order of a record's keys. The brand exists only in the type, so no value calls `brand`. A branded primitive wrapper is its payload, `'abc'`. Any other wrapper is `{ kind: 'Box', value: 1 }`, a record is `{ kind: 'User', name: 'x' }` with its keys in declaration order, and a variant is `{ kind: 'Option.None' }` or `{ kind: 'Option.Some', value: 5 }`. A nested value converts the same way inside its parent. A list is an array, and a literal is its text: a number keeps its written text, so `-0` stays negative zero, and a string is single-quoted. A variable stays in place, so that a plan replaces it with the entrypoint's value. TypeScript that a user writes builds a branded value with the runtime's `brand`, the identity at run time: `brand<Cursor>('abc')`.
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
pub fn typescript_declaration(name: &EntityName, entity: &Entity) -> TypeScriptDeclaration;

/// The TypeScript tuple of `field`'s parameters, `readonly [number: number]`.
pub fn typescript_parameters(field: &Field) -> TypeScriptTuple;

/// The form of a wrapper of the declared payload type `payload`.
pub(crate) enum WrapperForm {
    /// The payload type is `String`, `Number` or `Boolean`: the primitive
    /// with the brand.
    BrandedPrimitive,
    /// `{ kind, value }` with the brand.
    KindAndValue,
}

pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm;

/// Each item printed, with `separator` between two items.
pub(crate) fn joined<T: Display>(items: impl IntoIterator<Item = T>, separator: &str) -> String;
```

`typescript_declaration` and `javascript_value` read `wrapper_form`, and every `Display` of the crate joins its parts with `joined`.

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
    #[display("'{}'", single_quoted(_0.0.as_str()))]
    String(StringLiteral),
    /// A number's text, as written.
    #[display("{_0}")]
    Number(String),
    #[display("{}", boolean_text(*_0))]
    Boolean(BooleanLiteral),
    /// `'Range'`, `'Size.Compact'`
    #[display("{_0}")]
    Kind(Kind),
    /// `{ kind: 'Range', from: 1 }`, with `kind` first and then each key in
    /// declaration order.
    #[display("{}", object_text(_0))]
    Object(Vec<(TypeScriptMemberKey, JavaScriptValue<V>)>),
    #[display("[{}]", joined(_0, ", "))]
    Array(Vec<JavaScriptValue<V>>),
}

/// The JavaScript value of `value`, a value that `Declarations::check_value`
/// accepts. A wrapper of a primitive is its payload, another wrapper is an
/// object of its `kind` and its payload's `value`, a record is an object of
/// its `kind` and its keys, a variant is an object of its `kind` and its
/// payload's `value`, and a list is an array.
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
) -> JavaScriptValue<VariableName>;
```

Isograph's artifact generation calls `typescript_declaration` for each entity that `Declarations::entities` lists, `Option`, `Result` and `Never` included, `typescript_type` for each type it writes (a record type, a type argument of a reader), and `typescript_parameters` for each field's parameters type, and maps each result to its own TypeScript AST with an exhaustive match (question 9 of iso-types-integration.md). The plan composition calls `javascript_value` for each literal argument that `check_arguments` accepted, and prints the result as the data kinds of a plan step.

## Parsing

`isograph_parser` parses the iso syntax: tokenize, match brackets, chunk, and grammar consume. It records the written forms with their spans and rejects only malformed text: it resolves no name. Its AST, its errors, its recovery and its conversion to the written forms of `iso_types` are #1224 in [iso-types-integration.md](iso-types-integration.md).

- Each iso literal holds exactly one declaration.
- A separator is a comma, line breaks, or a comma together with line breaks. Every list allows a trailing separator and rejects a leading comma. A type argument list or a type parameter list has at least one item.
- `<` and `>` are brackets, so `>>` closes two type argument lists.
- A number is signed and has no leading zero. A float has a fraction, an exponent or both. A number followed directly by a letter, `_` or `.` is an error, and so is `.5`. The minus sign belongs to the number, so `- 1` is an error.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A value may start with a type name, with all of its type arguments or none: `Option<Number>.Some(5)`, `Option.Some(5)`. An empty list `Option<>` is an error. After a type with type arguments, the value continues with `(`, `{`, `[` or `.`. A variant's payload is in parentheses, so `Option<Number>.Some { value: 5 }` is an error. Parentheses do not group values.
- A malformed item of a list is an error at that item, and the other items of the list parse.

## Changes from the first version of #1203

The first version of #1203 (`eb41ccf8d`) is one crate with twelve number types and no fields. Each change below is in the restructured #1203.

The crate splits in three. `parse/` is removed, because `isograph_parser` parses the iso syntax, `typescript.rs` moves to `crates/iso_types_typescript/src/lib.rs`, and `tests/` moves to `crates/iso_types_tests/src/tests/` except `tests/parse.rs`, whose tests become unit tests of `isograph_parser` (iso-types-integration.md, #1224).

The number types become `Number`, and a type parameter becomes a variant of the type. `BodyType` merges into `IsoType`, so `TypeKind` loses its type parameter.

```rust
// from crates/iso_types/src/iso_type.rs at eb41ccf8d
pub struct IsoType(pub(crate) TypeKind<IsoType>);

pub(crate) enum TypeKind<T> {
    String,
    Integer(IntegerType),
    Float(FloatType),
    Boolean,
    Array(Box<T>),
    Entity(EntityType<T>),
}

pub(crate) enum IntegerType { I8, I16, I32, I64, I128, U8, U16, U32, U64, U128 }
pub(crate) enum FloatType { F32, F64 }
```

```rust
// from crates/iso_types/src/iso_type.rs
pub struct IsoType(pub(crate) TypeKind);

pub enum TypeKind {
    String,
    Number,
    Boolean,
    Array(Box<IsoType>),
    Entity(EntityType),
    Parameter(TypeParameterName),
}
```

An enum may have no variants:

```rust
// from crates/iso_types/src/written.rs at eb41ccf8d
pub enum DeclarationBody {
    Opaque,
    Payload(PayloadDeclaration),
    Enum(NonEmpty<VariantDeclaration>),
}
```

```rust
// from crates/iso_types/src/written.rs
pub enum DeclarationBody {
    Opaque,
    Payload(PayloadDeclaration),
    Enum(Vec<VariantDeclaration>),
}
```

A value writes its type's name with all of its type arguments or none (`WrittenValueType`), a list may write its type, and every literal keeps its text, because `iso_types_typescript` writes it. A number literal is `prelude::IntegerLiteral` or `prelude::FloatLiteral`, which holds the text and the nearest `f64` that its constructor computes:

```rust
// from crates/iso_types/src/check.rs at eb41ccf8d
pub enum Value {
    Variable(VariableName),
    String,
    Integer(IntegerLiteral),
    Float(FloatLiteral),
    Boolean,
    List(Vec<Value>),
    Entity(EntityValue),
    Variant(VariantValue),
}

pub enum IntegerLiteral {
    NonNegative(u128),
    Negative(NonZeroU128),
}

pub struct EntityValue {
    pub entity: EntityName,
    pub payload: ConstructorPayload,
}

pub struct QualifiedVariant {
    pub entity: EntityName,
    pub variant: VariantName,
}
```

```rust
// from crates/iso_types/src/check.rs
pub enum Value {
    Variable(VariableName),
    String(StringLiteral),
    Integer(IntegerLiteral),
    Float(FloatLiteral),
    Boolean(BooleanLiteral),
    List(ListValue),
    Entity(EntityValue),
    Variant(VariantValue),
}

pub struct EntityValue {
    pub entity: WrittenValueType,
    pub payload: ConstructorPayload,
}

pub struct QualifiedVariant {
    pub entity: WrittenValueType,
    pub variant: VariantName,
}
```

The value check takes a `Scope` in place of a map of variables, because a value inside a generic field names the field's type parameters (`Option<T>.Some(item)`). `LiteralMismatch` names the value's type as well as the expected type, because a constructed value that writes its type arguments has a type that the expected type does not determine (`Id<Post>("u1")` where `Id<User>` is expected). `NameMismatch` and `ListWithoutType` are new. The shape errors name the written value type, which carries the type arguments when they are written. `ParseProblem::IntegerOutOfRange` is removed, because the check of a number's value is against `Number`.

```rust
// from crates/iso_types/src/check.rs at eb41ccf8d
pub fn check_value(
    &self,
    variables: &BTreeMap<VariableName, IsoType>,
    value: &Value,
    expected: &IsoType,
) -> Vec<ValueError>;

pub enum ValueProblem {
    LiteralMismatch(IsoType),
    // ...
}

pub enum ConstructorShapeMismatch {
    Unit(QualifiedVariant),
    Wrapper(Constructor),
    Record(EntityName),
    Enum(EntityName),
    Opaque(EntityName),
}
```

```rust
// from crates/iso_types/src/check.rs
pub fn check_value(&self, scope: &Scope, value: &Value, expected: &IsoType) -> Vec<ValueError>;

pub enum ValueProblem {
    LiteralMismatch(LiteralMismatch),
    NameMismatch(NameMismatch),
    // ...
    Type(TypeError),
    ListWithoutType,
    InexactInteger,
    NotFinite,
}

pub enum ConstructorShapeMismatch {
    Unit(QualifiedVariant),
    Wrapper(Constructor),
    Record(WrittenValueType),
    Enum(WrittenValueType),
    List(WrittenValueType),
    Opaque(WrittenValueType),
    Unconstructed(WrittenValueType),
}
```

The TypeScript methods on `Declarations` become free functions in `iso_types_typescript`, a type converts without reading the declarations, an opaque entity converts to its alias, whose declaration is the type of its export, every struct and generic enum gets the `nominal` brand in place of the type-arguments property, and the declarations lose their trailing semicolon:

```rust
// from crates/iso_types/src/typescript.rs at eb41ccf8d
impl Declarations {
    pub fn typescript_type(&self, type_: &IsoType) -> String;
    pub fn typescript_declaration(&self, entity: &EntityName) -> Option<String>;
}
```

```rust
// from crates/iso_types_typescript/src/typescript.rs and javascript.rs
pub fn typescript_type(type_: &IsoType) -> TypeScriptType;
pub fn typescript_declaration(name: &EntityName, entity: &Entity) -> TypeScriptDeclaration;
pub fn typescript_parameters(field: &Field) -> TypeScriptTuple;
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
) -> JavaScriptValue<VariableName>;
```

The restructured #1203 also folds in what the integration needs (decision F of iso-types-integration.md): `validate_declarations` and `validate_fields` return the valid part with the errors, `validate_declarations` and `validate_fields` take the names that did not convert, `TypeProblem::InvalidDeclaration` and `SelectionError::InvalidField` are new, `Fields` owns its fields and `resolve_selection` takes the `Declarations`, `Field::parent_key` and its `ParentKey` are new, the names derive `Ord` and `Hash` where the maps read them, the number literals hold their value next to their text, and the TypeScript conversions return structured TypeScript and JavaScript data in place of text.

`fields.rs`, `FieldDeclaration`, `ParameterDeclaration`, `Selection`, `FieldName`, `Declarations::entity`, `Declarations::entities`, `is_built_in`, `Duplicate`, `DeclarationProblem::KindKey` and the public `Entity`, `Shape` and `Payload` are new. Each repeated name in a list has its own error with its index, in place of one error per name.

## Open questions

These are the held options of #1203.

1. A value with a duplicate key parses, and the check reports the duplicate.
2. Block strings are not values.
3. A number converts to TypeScript as its written text, which JavaScript reads as the same `Number`.
4. A field's parent resolves with only the type parameters after `field` in scope, so a type parameter after the name is an unknown name in the parent.
