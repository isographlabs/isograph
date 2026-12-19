# Iso types

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid.

The cases are [iso-types-examples.md](iso-types-examples.md), and every example there is a test. The algorithms are [iso-types-algorithms.md](iso-types-algorithms.md). The code is [#1203](https://github.com/isographlabs/isograph/pull/1203): a commit that declares the four crates below with unimplemented bodies and failing tests, then one commit per crate area that implements it.

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Crates

The type system has nothing to do with parsing or with Isograph. It takes data and returns data.

- `crates/iso_types` is the type system. It holds the written forms (types, entity declarations, values, field declarations, selections), validates declarations and fields, resolves types, checks values and resolves selections. It depends on `prelude`, `derive_more`, `indexmap`, `nonempty` and `thiserror`. It has no text, no spans, no TypeScript and no lexer. Errors are located by the index of a declaration in the input and by a path inside it.
- `crates/iso_types_parser` turns text into the written forms of `iso_types`: `parse_declarations`, `parse_type` and `parse_value`. It owns the `logos` lexer. It does not parse `field` headers or selection sets, because Isograph's parser owns that grammar and hands each type and value to this crate. Its tests are `#[cfg(test)]` in the crate.
- `crates/iso_types_typescript` converts types, declarations, values and field parameters to TypeScript text. It reads the shapes through the public accessors of `iso_types`.
- `crates/iso_types_tests` has no items of its own. Its `#[cfg(test)]` modules are the compile, fit, field, selection, print and TypeScript tests over source text. A field or selection test builds a `FieldDeclaration` or a `Selection` in Rust, with each type and value parsed from text by `iso_types_parser`.

None of the four depends on an Isograph crate. `crates/prelude/src/postfix_constructors.rs` lists all four in `RUST_ROOTS`.

Isograph calls `iso_types_parser` for the types and values in an iso literal, `validate_declarations` and `Declarations::validate_fields` once per compile, `Fields::resolve_selection` and `Declarations::check_arguments` for each selection, and `iso_types_typescript` when it generates artifacts. That integration is not part of #1203.

## Types

```text
// from crates/iso_types_parser/src/grammar.rs, the grammar that written_type consumes
type = name , [ "<" , type , { separator , type } , ">" ] ;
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

Each derives `Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display`.

## Declarations

```text
// from crates/iso_types_parser/src/grammar.rs, the grammar that declarations consumes
declaration     = opaque | struct | enum ;
opaque          = "entity" , name , [ type-parameters ] ;
struct          = "struct" , name , [ type-parameters ] , payload ;
enum            = "enum" , name , [ type-parameters ] , "{" , [ variant , { separator , variant } ] , "}" ;
type-parameters = "<" , name , { separator , name } , ">" ;
payload         = "(" , type , ")"                       (* wrapper *)
                | "{" , [ record-keys ] , "}" ;          (* record *)
variant         = name , [ "(" , type , ")" ] ;
record-keys     = name , ":" , type , { separator , name , ":" , type } ;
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
    /// `None` for a variant written without a payload, `Point`.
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
/// A set of entity declarations in which every name is declared once and
/// every written type resolves. It holds the built-in enums `Option`,
/// `Result` and `Never` with the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations(pub(crate) BTreeMap<EntityName, Entity>);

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

/// `declarations` with the built-in enums, or every error of every
/// declaration.
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
) -> Result<Declarations, NonEmpty<DeclarationError>>;

impl Declarations {
    /// `written` with each name resolved to a type parameter of `scope`, to
    /// a built-in type or to an entity of `self`, in that order.
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>>;

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare, a built-in type other than an enum included.
    pub fn entity(&self, name: &EntityName) -> Option<&Entity>;

    /// The shape of the entity that `entity` names, with its type parameters
    /// replaced by the type arguments of `entity`. `None` for an entity that
    /// `self` does not declare.
    pub fn applied_shape(&self, entity: &EntityType) -> Option<Shape>;
}
```

Isograph calls `validate_declarations` with every `entity`, `struct` and `enum` declaration of a project. `resolve_type` resolves a type written outside a declaration, such as an expected type. `entity` and `applied_shape` are the read accessors that `iso_types_typescript` uses: `applied_shape` gives the payload, key and variant types of an applied struct or enum, which `typescript_value` follows into nested values.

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
    Type(Box<DeclaredTypeError>),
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
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{name}` takes {expected} type arguments, and this type writes {written}.")]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}
```

The errors of all declarations are in declaration order. A written type that has an unknown name and arguments that do not resolve reports each of those errors. A written type whose name and arguments resolve and whose argument count is wrong reports the count.

## Values

```text
// from crates/iso_types_parser/src/grammar.rs, the grammar that value consumes
value          = variable | string | integer | float | "true" | "false"
               | [ value-type ] , "[" , [ value , { separator , value } ] , "]"   (* list *)
               | value-type , "(" , value , ")"                                  (* wrapper *)
               | value-type , "{" , [ record-entries ] , "}"                     (* record *)
               | value-type , "." , name , [ "(" , value , ")" ] ;               (* variant *)
value-type     = name , [ "<" , type , { separator , type } , ">" ] ;
record-entries = name , ":" , value , { separator , name , ":" , value } ;
```

- A list or a constructed value writes its type's name before its payload, with all of the type's arguments or none: `Option<Number>.Some(5)` or `Option.Some(5)`, `Array<Number>[1, 2]` or `Array[1, 2]`, `Id<User>("u1")` or `Id("u1")`. Some of the arguments is an error: `Result<Option<Number>>.Ok(...)` is an `ArgumentCount` of `Result`. `Foo<>` does not parse.
- Written with all of its arguments, the value's type is resolved like any other type and must equal the expected type.
- Written without arguments, the value's type name must be the expected type's name, and the value takes the expected type's arguments. Nothing is solved: the expected type passes down to the payload, so `Option.Some(Option.None)` where `Option<Option<Number>>` is expected checks `Option.None` against `Option<Number>`. A name that is not the expected type's name is an error that names both (`Option.None` where `Size` is expected, `Option.Some(item)` where `T` is expected). A type that takes no arguments is always written this way, so `Density.Compact` where `Size` is expected is that error too.
- The expected type is always known where a value appears: a parameter's type, a payload's declared type, a key's declared type, an array's item type. A selection has no expected type for its own type arguments, so `printId(user)` still writes `printId<User>`.
- A list without its type's name (`[1, 2]`) is an error: a list is written `Array[1, 2]`.
- The payload, items and keys are checked against the declared types with the type arguments substituted. There is no implicit `Option.Some` and no anonymous literal of a declared type: where `Cursor` is expected, `"abc"` is a `String` and does not fit.
- A literal's type is `String`, `Boolean` or `Number`.
- A variable fits only its exact type. A `Never` variable fits only `Never`.
- A number literal's value is what JavaScript's `Number()` gives for its text, so `-0` is negative zero. A literal with a fraction or an exponent must be finite (`1e309` does not fit). An integer literal must equal its `Number` exactly (`9007199254740993` does not fit, `9007199254740993.0` fits as `9007199254740992`).
- A bare name is a variable, except `true` and `false`. `null` is a variable name like any other.
- Variants are qualified by their enum's type: `Size.Compact`, `Option<Number>.None`. `Some(5)` is a wrapper value of an entity named `Some`.
- No literal is a value of an opaque entity or of a type parameter.

```rust
// from crates/iso_types/src/written.rs
/// The type that a list or a constructed value writes before its payload,
/// with all of its type arguments or none: `Option<Number>` in
/// `Option<Number>.Some(5)`, and `Option` in `Option.Some(5)`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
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
// from crates/iso_types/src/check.rs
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

/// A number without a fraction and without an exponent, as written with its
/// sign: `5`, `-0`, `9007199254740992`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerLiteral(pub String);

/// A number with a fraction, an exponent or both, as written with its sign:
/// `1.5`, `-0.25`, `1e10`, `-2E+4`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLiteral(pub String);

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
    #[error("This record writes the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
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
- `Type` for a list or a constructed value whose written type does not resolve: an unknown name (`Some(5)`), or some but not all of the type arguments (`Result<Option<Number>>.Ok(...)`).
- `ListWithoutType` for a list without its type's name (`[1, 2]`).
- `InexactInteger` and `NotFinite` for a number literal where `Number` is expected.
- `UnknownVariant` for a variant that the enum does not declare, or a variant value of a struct, a built-in type or a type parameter.
- `ConstructorShape` for a payload that does not have the form of the resolved type: a unit variant with a payload, a payload variant or a wrapper without one, a wrapper written as a record and the reverse, an enum written as a wrapper or a record, a list of a type that is not `Array`, an `Array` written as a wrapper or a record, any constructed value of an opaque entity, and a constructed value of `String`, `Number`, `Boolean` or a type parameter.
- `MissingKey`, `UnknownKey` and `DuplicateKey` for record entries. A duplicate's value and an unknown key's value are not checked.

## Field declarations

A field declaration's type parameters are split in two lists. The list after `field` holds the parent's type parameters, which the record's type supplies. The list after the name holds the field's own type parameters, which a selection supplies. The type after `to` is a full type.

```text
// the grammar of a field header in Isograph's parser, which hands each type to parse_type
field-declaration = "field" , [ type-parameters ] , type , "." , name , [ type-parameters ] , [ parameters ] , [ "to" , type ] ;
parameters        = "(" , [ parameter , { separator , parameter } ] , ")" ;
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

- The parent is any type: an applied entity, a built-in, or one of the parent's type parameters alone (`field<T> T.describe`), which puts the field on every type. The parent resolves with the parent's type parameters in scope. Each of them must appear in the parent.
- The parameter types and the type after `to` resolve with both lists in scope. Each of the field's own type parameters must appear in a parameter type or after `to`.
- A name in both lists, a name twice in one list, or a type parameter with the name of a type is an error. A parameter declared twice is an error.
- A field with no `to` leads to an anonymous entity, as today. `to Never` is allowed.
- Two fields of one name are an error when one record type could match both parents. The check is first-order unification of the two parents, with each field's type parameters renamed apart, a repeated type parameter bound to equal types, and the occurs check. `field Option<Cursor>.after` and `field Option<Range>.after` are both valid. `field<T> Option<T>.after` overlaps `field Option<Cursor>.after` on `Option<Cursor>`, `field<T> Result<T, String>.w` overlaps `field<U> Result<Number, U>.w` on `Result<Number, String>`, and `field<T> T.describe` overlaps `field User.describe` on `User`. `field<T> Result<T, T>.z` and `field Result<String, Foo>.z` do not overlap, and neither do `field<T> Result<T, Option<T>>.v` and `field<U> Result<Option<U>, U>.v`, which only an infinite type would match. Fields of one name on different entities never overlap.
- A record key is not a field. `struct User { name: String }` and `field User.name` do not conflict.
- `Size.Compact` is a value, so `field Root.paint(size: Size.Compact)` and `field User.x to Size.Compact` fail in `parse_type`.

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
    /// `None` for a field written without `to`.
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
/// A set of field declarations in which every type resolves against
/// `declarations`, every type parameter is used where it is declared, and
/// a selection of a name on a record matches at most one field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields<'a> {
    pub(crate) declarations: &'a Declarations,
    /// Each field, at the index of its declaration in the input.
    pub(crate) all: Vec<Field>,
    /// The index of each field of each name.
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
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
    /// `fields` with every type resolved, or every error of every field.
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
    ) -> Result<Fields<'_>, NonEmpty<FieldError>>;
}

impl Fields<'_> {
    /// The field of the declaration at `index` in the input.
    pub fn field(&self, index: usize) -> Option<&Field>;
}

impl Field {
    pub fn parent_type_parameters(&self) -> &[TypeParameterName];
    pub fn parent(&self) -> &IsoType;
    pub fn name(&self) -> &FieldName;
    pub fn type_parameters(&self) -> &[TypeParameterName];
    pub fn parameters(&self) -> &[Parameter];
    /// The type after `to`. `None` for a field written without `to`.
    pub fn to(&self) -> Option<&IsoType>;
    /// The scope of the field's selection set.
    pub fn scope(&self) -> Scope;
}
```

Isograph calls `validate_fields` with every field declaration of a project after `validate_declarations`, and keeps the index of each declaration to name its artifacts and to look the field up with `field`. `Field::scope` holds both lists of type parameters and the parameters with their types.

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
    #[error("This field declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    #[error("This field declares the parameter `{0}` more than once.")]
    DuplicateParameter(VariableName),
    #[error("{0}")]
    Overlap(FieldOverlap),
    #[error("{0}")]
    Type(Box<FieldTypeError>),
}

/// Two fields of one name whose parents both match one record type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "This field and the field of the declaration at {other} have the same name, and a record of type `{record}` matches both parents."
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

Whether a type parameter appears in the parent, in a parameter type or after `to` is read from the written types, so a type that does not resolve still counts its names. `Overlap` is on the later of two overlapping fields, names the earlier one, and holds the unifier applied to the earlier field's parent. A type parameter left in that type is one of the two fields' type parameters, and the later field's are renamed with a `'` suffix. The check compares every pair of valid fields of one name, so it reports each overlapping pair once.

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
    sum                                                   // error: sum is on Page<Number>, and this record is a Page<String>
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
impl Fields<'_> {
    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`. The arguments of `selection` are not read.
    pub fn resolve_selection(
        &self,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>>;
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
pub struct ResolvedSelection {
    /// The index of the selected field's declaration.
    pub field: usize,
    /// The type of each parent type parameter of the field, then of each of
    /// its own type parameters.
    pub type_arguments: Vec<IsoType>,
    /// Each parameter of the field, with both lists of type parameters
    /// replaced in its type.
    pub parameters: Vec<Parameter>,
    /// The type after the field's `to`, with its type parameters replaced.
    /// `None` for a field written without `to`.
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
#[error("`{field}` is on {}, and this record is of type `{record}`.", parents_text(parents))]
pub struct ParentMismatch {
    pub field: FieldName,
    /// The parent of each field of the name, in declaration order.
    pub parents: Vec<IsoType>,
    pub record: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` takes {expected} type arguments, and this selection writes {written}.")]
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
#[error("The field takes {expected} arguments, and this selection passes {written}.")]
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

Isograph calls `resolve_selection` for each selection in a selection set, with the scope of the enclosing field and the type of the record, and resolves the nested selection set with the returned `record`. It then calls `check_arguments` with the same scope, the returned `parameters` and the selection's arguments. A wrong argument therefore does not hide the record type, and the nested selection set is still resolved. `resolve_selection` returns at once on an unknown name, a parent mismatch or a wrong number of type arguments, and otherwise returns every type argument error. `check_arguments` returns every argument error, each missing argument and an extra-argument error, in that order. An empty result means every argument fits.

## TypeScript

```text
// from iso-types-examples.md, nine of the conversions of declarations
struct Cursor(String)           -> type Cursor = string & { readonly [nominal]: ['Cursor'] }
struct Id<T>(String)            -> type Id<T> = string & { readonly [nominal]: ['Id', T] }
struct Box<T>(T)                -> type Box<T> = { readonly kind: 'Box'; readonly value: T } & { readonly [nominal]: ['Box', T] }
struct Range { from: Number, to: Number }
                                -> type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: ['Range'] }
enum Size { Compact, Full }     -> type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' }
enum Option<T> { Some(T), None }
                                -> type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: ['Option', T] }
enum Never {}                   -> type Never = { readonly kind: 'Never'; readonly value: never }
entity Clock                    -> type Clock = typeof Clock__entity
entity Handle<T>                -> type Handle<T> = ReturnType<typeof Handle__entity<T>>
```

- A type converts by its structure. `String`, `Boolean` and `Number` are `string`, `boolean` and `number`, and `Array<T>` is `ReadonlyArray<T>`. A struct or an enum is its alias applied to the converted type arguments (`Result<T, E>`). An opaque entity is the type of its export (`typeof President__entity`, `ReturnType<typeof Handle__entity<number>>`). A type parameter is its name.
- Every struct and every generic enum carries a required type-only brand, `{ readonly [nominal]: ['Name', T1, ..., Tn] }`: its name, then all of its type arguments. The brand is intersected with the declared type. `nominal` is a type-only `unique symbol` that the runtime package exports. Two structs or two generic enums with different names or different type arguments are neither assignable nor comparable, as type equality says.
- A wrapper whose payload type is written `String`, `Number` or `Boolean` is that primitive with the brand. Every other wrapper, a payload of a struct, an enum, an `Array`, an opaque entity or a type parameter, is `{ kind; value }` with the brand. A record is `{ kind; ...keys }` with the brand, and `{ kind }` without keys.
- An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, and an enum without variants is `{ kind: 'E'; value: never }`, so that `Never` and `Void` are different types and neither is assignable to `string`. A generic enum intersects the parenthesized union with its brand. An enum that is not generic has no brand, because its kinds already tell it apart.
- A value is built for the type it was checked against, so a value that leaves its type arguments out is built for the expected type's arguments. A struct value and a value of a generic enum are `make<T>(...)`, where `make` is the runtime's function that adds the brand: a branded primitive wrapper is `make<Cursor>('abc')`, any other struct is `make<Box<number>>({ kind: 'Box', value: 1 })` or `make<User>({ kind: 'User', name: 'x' })`, and a generic enum value is `make<Option<number>>({ kind: 'Option.None' })`. A nested value is built the same way inside its parent. A value of an enum that is not generic is a plain object, `{ kind: 'Size.Compact' }`. A list is an array and a literal is its text: a number keeps its written text, so `-0` stays negative zero, and a string is single-quoted. `as` on a hand-written object stays possible.
- A field's parameters convert to a labeled readonly tuple, `readonly [number: number]`. A field with type parameters is generic over the parent's type parameters, then its own, in that order: `ResolvedSelection::type_arguments` follows the same order, so the reader of `contains(5)` on a `Page<Number>` writes `Page__contains<number>`.

```rust
// from crates/iso_types_typescript/src/lib.rs
/// The TypeScript type of a value of `type_`. A struct or an enum is the
/// name of its alias with its type arguments, and an opaque entity is the
/// type of its export.
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> String;

/// The TypeScript alias of `entity`, `type Cursor = ...`. `None` when
/// `declarations` holds no entity named `entity`.
pub fn typescript_declaration(declarations: &Declarations, entity: &EntityName) -> Option<String>;

/// The JavaScript expression of `value`, a value of `type_` that
/// `Declarations::check_value` accepts. A struct value and a value of a
/// generic enum are built with `make`: `make<Cursor>('abc')`,
/// `make<Option<number>>({ kind: 'Option.None' })`.
pub fn typescript_value(declarations: &Declarations, value: &Value, type_: &IsoType) -> String;

/// The TypeScript tuple of `field`'s parameters, `readonly [number: number]`.
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> String;
```

Isograph's artifact generation calls `typescript_declaration` for each declared entity and for `Option`, `Result` and `Never`, `typescript_type` for each type it writes (a record type, a type argument of a reader), `typescript_value` for each literal argument with the parameter type it was checked against, and `typescript_parameters` for each field's parameters type. A variable inside a value converts to its name.

## Parsing

The parser is tokenize, match brackets, and grammar consume, as the iso parser is. It records the written forms and rejects only malformed text: it resolves no name.

- The tokens are names, integers, floats, strings, line breaks, `,`, `:`, `.`, `<`, `>`, and the brackets `(`, `)`, `{`, `}`, `[`, `]`. `<` and `>` are tokens, not matched brackets, so `>>` closes two type argument lists. Spaces and tabs separate tokens.
- A number is signed and has no leading zero. A float has a fraction, an exponent or both. A number followed directly by a letter, `_` or `.` is an error, and so is `.5`. The minus sign belongs to the number, so `- 1` is an error.
- A separator is a comma, line breaks, or a comma together with line breaks. Inside brackets and type argument lists, a trailing separator is allowed and a leading comma is not. A type argument list or a type parameter list has at least one item.
- Declarations are separated by line breaks: two on one line is an error.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A value may start with a type name, with all of its type arguments or none: `Option<Number>.Some(5)`, `Option.Some(5)`. The parser records whether the arguments are written, and an empty list `Option<>` is an error. After a type with type arguments, the value continues with `(`, `{`, `[` or `.`. A variant's payload is in parentheses, so `Option<Number>.Some { value: 5 }` is an error. Parentheses do not group values.
- A line break after the period of a variant is an error.
- A parse returns its first error, with no recovery.

```rust
// from crates/iso_types_parser/src/lib.rs
/// The declarations of `source`, each starting on its own line.
pub fn parse_declarations(source: &str) -> Result<Vec<EntityDeclaration>, ParseError>;

/// The one type that `source` writes, `Option<Array<Number>>`.
pub fn parse_type(source: &str) -> Result<WrittenType, ParseError>;

/// The one value that `source` writes,
/// `Filter.Between(Range { from: 1, to: 16 })`.
pub fn parse_value(source: &str) -> Result<Value, ParseError>;

/// The first error in `source`, in source order.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct ParseError {
    /// The byte range of `source` that has the error. Empty at the end of
    /// the input.
    pub span: Range<usize>,
    pub problem: ParseProblem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseProblem {
    #[error("{0}")]
    Expected(ExpectedFound),
    #[error("This {0} is never closed.")]
    UnclosedBracket(Bracket),
    #[error("This closing {0} closes nothing.")]
    UnmatchedCloser(Bracket),
    #[error("This comma follows no item.")]
    CommaWithoutItem,
    #[error("A number does not start with `0` followed by another digit.")]
    LeadingZero,
    #[error("A number with a fractional part starts with a digit, as in `0.5`.")]
    MissingIntegerPart,
    #[error("A number is not followed directly by a letter, `_` or `.`.")]
    TrailingCharacters,
    #[error("This string has no closing quote on its line.")]
    UnterminatedString,
    #[error("This character is not part of the iso syntax.")]
    UnsupportedCharacter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
#[display("Expected {expected}, found {found}.")]
pub struct ExpectedFound {
    pub expected: Expectation,
    pub found: Found,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Expectation {
    #[strum(to_string = "the keyword `entity`, `struct` or `enum`")]
    DeclarationKeyword,
    #[strum(to_string = "a name")]
    Name,
    #[strum(to_string = "a type, like `Number` or `Array<String>`")]
    Type,
    #[strum(to_string = "a value, like `x`, `1`, `\"a\"`, `Array<Number>[1]` or `Size.Compact`")]
    Value,
    #[strum(to_string = "`:`")]
    Colon,
    #[strum(to_string = "an opening brace")]
    OpenBrace,
    #[strum(to_string = "a payload in parentheses or in braces")]
    Payload,
    #[strum(to_string = "`(`, `{`, `[` or `.` after the type of a value")]
    Constructor,
    #[strum(to_string = "`,` or `>`")]
    TypeArgumentSeparator,
    #[strum(to_string = "a comma, a line break or the closing bracket")]
    ItemSeparator,
    #[strum(to_string = "the closing bracket")]
    EndOfGroup,
    #[strum(to_string = "a line break or the end of the input")]
    EndOfDeclaration,
    #[strum(to_string = "the end of the input")]
    EndOfInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Found {
    #[strum(to_string = "{0}")]
    Token(TokenKind),
    #[strum(to_string = "the end of the input")]
    EndOfInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum TokenKind {
    #[strum(to_string = "a name")]
    Identifier,
    #[strum(to_string = "an integer")]
    Integer,
    #[strum(to_string = "a float")]
    Float,
    #[strum(to_string = "a string")]
    String,
    #[strum(to_string = "a line break")]
    LineBreak,
    #[strum(to_string = "`,`")]
    Comma,
    #[strum(to_string = "`:`")]
    Colon,
    #[strum(to_string = "`.`")]
    Period,
    #[strum(to_string = "`<`")]
    LessThan,
    #[strum(to_string = "`>`")]
    GreaterThan,
    #[strum(to_string = "`{0}`")]
    Open(Bracket),
    #[strum(to_string = "a closing {0}")]
    Close(Bracket),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Bracket {
    #[strum(to_string = "parenthesis")]
    Parenthesis,
    #[strum(to_string = "brace")]
    Brace,
    #[strum(to_string = "square bracket")]
    Square,
}
```

Isograph's parser calls `parse_type` for each type in a field header (the parent, each parameter type, the type after `to`) and for each type argument of a selection, `parse_value` for each argument, and `parse_declarations` for the text of `entity`, `struct` and `enum` literals.

## Changes from the first version of #1203

The first version of #1203 (`eb41ccf8d`) is one crate with twelve number types and no fields. Each change below is in the restructured #1203.

The crate splits in four. `parse/` moves to `crates/iso_types_parser/src/`, `typescript.rs` moves to `crates/iso_types_typescript/src/lib.rs`, and `tests/` moves to `crates/iso_types_tests/src/tests/` except `tests/parse.rs`, which becomes `crates/iso_types_parser/src/tests.rs`.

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

A value writes its type's name with all of its type arguments or none (`WrittenValueType`), a list may write its type, and every literal keeps its text, because `iso_types_typescript` writes it:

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

pub struct IntegerLiteral(pub String);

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

The TypeScript methods on `Declarations` become free functions in `iso_types_typescript`, an opaque entity converts to the type of its export, every struct and generic enum gets the `nominal` brand in place of the type-arguments property, and the declarations lose their trailing semicolon:

```rust
// from crates/iso_types/src/typescript.rs at eb41ccf8d
impl Declarations {
    pub fn typescript_type(&self, type_: &IsoType) -> String;
    pub fn typescript_declaration(&self, entity: &EntityName) -> Option<String>;
}
```

```rust
// from crates/iso_types_typescript/src/lib.rs
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> String;
pub fn typescript_declaration(declarations: &Declarations, entity: &EntityName) -> Option<String>;
pub fn typescript_value(declarations: &Declarations, value: &Value, type_: &IsoType) -> String;
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> String;
```

`fields.rs`, `FieldDeclaration`, `ParameterDeclaration`, `Selection`, `FieldName`, `Declarations::entity`, `Declarations::applied_shape`, `DeclarationProblem::KindKey` and the public `Entity`, `Shape` and `Payload` are new.

## Open questions

These are the held options of #1203.

1. Declarations are separated by line breaks, and two on one line is an error.
2. A trailing comma is allowed in type arguments and in type parameters.
3. A parse returns its first error, with no recovery.
4. A value with a duplicate key parses, and the check reports the duplicate.
5. Block strings are not values.
6. A string converts to TypeScript as its written characters in single quotes, with each unescaped `'` escaped. The escape sequences of an iso string are not otherwise defined.
7. A number converts to TypeScript as its written text, which JavaScript reads as the same `Number`.
8. A field's parent resolves with only the type parameters after `field` in scope, so a type parameter after the name is an unknown name in the parent.
