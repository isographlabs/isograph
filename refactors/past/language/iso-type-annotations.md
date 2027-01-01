# Iso type annotations

A type in an iso literal is a union of names, and a name may take type arguments. Types are non-null by default. A type is written in two positions: after `to` in a field declaration, and after `:` in a parameter of a field declaration. This doc replaces today's `T`, `T!` and `[T]` in both positions.

```text
// from a project's source file, today
field Pet.avatar(size: Int!, tags: [String!], fallback: Image) to Image
```

```text
// from a project's source file, after this doc
field Pet.avatar(size: Int, tags: Array<String> | Null, fallback: Image | Null) to Image
```

The examples write a parameter without `$`, as [positional-arguments.md](../positional-arguments.md) decides. At `942c79c21` the parser still requires `$size`. The snippets marked "from" are the code at `942c79c21`.

The check that a passed value is acceptable for a parameter's type is [argument-type-checks.md](argument-type-checks.md). User-declared generic entities are [generic-entities.md](generic-entities.md).

## Decided by the owner

- D1. `Array<T>` is the only list syntax. `T[]` and `[T]` do not parse as types.
- D2. A type is a name with optional type arguments. Users can declare generic entities. `Array` is a name, and the grammar has no list syntax.
- D3. Types are non-null by default.
- D4. There is no `null` keyword in a type. Absence is `| Null`, and `Null` is a built-in entity.
- GraphQL is not a design constraint. A construct that GraphQL cannot express is not supported in GraphQL.
- An iso literal has no enum literal.
- Entities are not divided into input types and output types.
- Union types are the direction: `foo: Bar | Baz`. The members are entities that JavaScript can tell apart.

## Today

Upstream is `/Users/rbalicki/code/isograph` at `262ee53df`, and its paths are written `isograph/<path>:<line>`. Upstream parses a type with one function in both positions (`isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794`, called at `:256` for `to` and at `:752` for a variable). Upstream's types are GraphQL types: a name or a bracketed type, each with an optional `!`. Upstream has no union syntax. i2 follows upstream today.

```text
// from crates/isograph_parser/src/variables.rs, the grammar that parse_type_annotation accepts today
type        = named-or-list , [ "!" ] ;
named-or-list = name | "[" , type , "]" ;
name        = identifier ;
```

A type without `!` is nullable. The parser records that as a union with a `Null` variant that has no span.

```rust
// from crates/isograph_parser/src/variables.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum TypeAnnotation {
    Named(NamedTypeAnnotation),
    List(Box<ListTypeAnnotation>),
    Union(UnionTypeAnnotation),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct UnionTypeAnnotation(#[resolve_field] pub Vec<WithOptionalSpan<UnionVariant>>);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnionTypeAnnotationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum UnionVariant {
    Named(#[parent_variant(Union)] NamedTypeAnnotation),
    List(#[parent_variant(Union)] Box<ListTypeAnnotation>),
    Null(NullTypeAnnotation),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    parent_type = UnionTypeAnnotationPath<'a>,
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path
)]
pub struct NullTypeAnnotation;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct NamedTypeAnnotation {
    #[resolve_field]
    #[parent_variant(NamedTypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListTypeAnnotation {
    #[resolve_field]
    #[parent_variant(List)]
    pub inner: Option<WithSpan<TypeAnnotation>>,
    #[resolve_field]
    #[parent_from]
    pub extra: Option<WithSpan<UnparsedChunkItems>>,
}

#[derive(Debug)]
pub enum TypeAnnotationParent<'a> {
    Variable(VariableDeclarationPath<'a>),
    List(Box<ListTypeAnnotationPath<'a>>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Union(Box<UnionTypeAnnotationPath<'a>>),
}
```

The other parser items that a type touches today:

- Token kinds. `IsographLangTokenKind::Exclamation` (`crates/isograph_parser/src/token_kind.rs:56`) and `NonBracketTokenKind::Exclamation` exist for `!`. `[` and `]` are `BracketKind::Bracket` (`crates/isograph_parser/src/non_bracket_token.rs:32`). `<`, `>` and `|` have no token kind and lex as `Error`.
- Semantic tokens. A type's name, and the `[` and `]` of a list type, are recorded as `IsographSemanticToken::GraphQLTypeName`. `!` is recorded as `IsographSemanticToken::Exclamation` (`crates/isograph_parser/src/semantic_token.rs:6`). The editor maps `GraphQLTypeName` to the LSP type `TYPE` and `Exclamation` to `OPERATOR` (`crates/isograph_lsp/src/semantic_tokens.rs:332`).
- Resolution nodes. `IsographResolutionNode` has `NamedTypeAnnotation`, `ListTypeAnnotation` and `UnionTypeAnnotation`. A position on a name resolves to `EntityNameWrapper`, whose parent is `EntityNameWrapperParent::NamedTypeAnnotation` (`crates/isograph_parser/src/parse_iso_literal.rs:95`).
- Expectations. `Expectation::TypeAnnotation` prints "a type, like 'String', 'String!', or '[String]'", and `Expectation::EndOfType` is reported inside a list type's brackets (`crates/isograph_parser/src/parse_error.rs:37`).

The compiler reads a type in four places:

- `wrapper_of_type_annotation` (`crates/isograph_compiler/src/wrapper.rs:46`) converts a type to `Wrapper<EntityName>`. Its only caller is `selectable_kind_of_declaration` (`crates/isograph_compiler/src/schema.rs:412`), which keeps the first entity name of the wrapper and discards the rest.
- `variable_type` (`crates/isograph_compiler/src/variable_type.rs:20`) converts a parameter's type to `VariableType`. Its reader is validation (`crates/isograph_compiler/src/validation.rs:484`).
- `named_types` (`crates/isograph_compiler/src/validation.rs:279`) lists the names of a `to` type, and validation reports each name that no entity declares.
- `type_annotation_references` (`crates/isograph_compiler/src/references.rs:121`) lists the names of a type as references to entities.

```rust
// from crates/isograph_compiler/src/variable_type.rs
pub enum VariableType {
    NonNull(NonNullVariableType),
    Nullable(NonNullVariableType),
}

pub enum NonNullVariableType {
    Named(EntityName),
    List(Box<VariableType>),
}
```

Nothing reads whether a `to` type is nullable or a list. The compiler keeps one entity name (`SelectableKind::To`, `crates/isograph_compiler/src/schema.rs:37`). The generated `iso` overload passes that entity's backing type as `TRecord` (`crates/typescript_artifacts/src/iso.rs:123`). At run time a `to` field returns a `ConstructedField` (`libs/isograph-runtime/src/executionPlan.ts:161`), and the field's own function calls `constructRecord` once for each record that it has. In the presidents demo `field Presidency.president to President` leads to one record that may be absent, and `field Query.mountRushmore to President` leads to a list of records, and both write the same `to` type (`demos/presidents/src/data-layer/fields.ts:81`, `:138`).

## The grammar

```text
// from crates/isograph_parser/src/variables.rs, the grammar that parse_type_annotation accepts after this doc
type      = member , { "|" , member } ;
member    = name , [ "<" , [ type , { separator , type } , [ separator ] ] , ">" ] ;
separator = "," | line-break ;
name      = identifier ;
```

- One function parses a type in both positions, as upstream's does and as today's does.
- `Null` and `Array` are names. The parser does not know them. The compiler gives them their meaning (the section "Compiler types").
- A type has no parentheses and no leading `|`.
- `<` and `>` are a fourth kind of bracket. The bracket matcher pairs them, and the chunker splits the interior at commas and line breaks, as it does inside `(`, `{` and `[`. A comma inside `<` and `>` therefore does not end the parameter that contains the type.
- A line break inside a parameter list ends a parameter, so the members of a union are written on one line. A line break is accepted inside `<` and `>`.
- `!`, `[T]` and `T[]` are parse errors.

A prototype of this grammar produced these errors. The prototype is not in the repository.

```text
// from crates/isograph_parser/src/parse_error.rs, the errors of a prototype of this change, with the offsets of each span
"field Query.foo(a: Int!) { id }"          23..24  Expected a comma, a line break, or ')', found error.
"field Query.foo(a: [Int]) { id }"         20..25  Expected a type, like 'String', 'Array<String>', or 'String | Null', found a group opened by '['.
"field Query.foo(a: (Int | Null)) { id }"  20..32  Expected a type, like 'String', 'Array<String>', or 'String | Null', found a group opened by '('.
"field Query.foo(a: | Int) { id }"         20..21  Expected a type, like 'String', 'Array<String>', or 'String | Null', found pipe ('|').
"field Query.foo(a: Int |) { id }"         25..25  Expected a type, like 'String', 'Array<String>', or 'String | Null', found nothing more.
"field Query.foo(a: Array<Int) { id }"     25..26  Unclosed '<'
"field Query.foo to User > { id }"         24..25  Unexpected '>'
"field Query.foo(a: Array<Int String>)"    30..36  Expected a comma, a line break, or '>', found non-variable identifier (e.g. 'x' or 'Foo').
```

## Parser types

### Tokens

```rust
// from crates/isograph_parser/src/token_kind.rs
    #[token("!")]
    #[display("exclamation mark ('!')")]
    Exclamation,
```

```rust
// from crates/isograph_parser/src/token_kind.rs, after this change
    #[token(">")]
    #[display("closing angle bracket ('>')")]
    CloseAngleBracket,
    #[token("<")]
    #[display("open angle bracket ('<')")]
    OpenAngleBracket,
    #[token("|")]
    #[display("pipe ('|')")]
    Pipe,
```

`Exclamation` is deleted from `IsographLangTokenKind` and from `NonBracketTokenKind`, because nothing reads it. A `!` lexes as `Error`.

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
}
```

```rust
// from crates/isograph_parser/src/non_bracket_token.rs, after this change
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
    AngleBracket,
}

impl BracketKind {
    pub fn opening(self) -> &'static str {
        match self {
            BracketKind::Parenthesis => "'('",
            BracketKind::Brace => "'{'",
            BracketKind::Bracket => "'['",
            BracketKind::AngleBracket => "'<'",
        }
    }

    pub fn closing(self) -> &'static str {
        match self {
            BracketKind::Parenthesis => "')'",
            BracketKind::Brace => "'}'",
            BracketKind::Bracket => "']'",
            BracketKind::AngleBracket => "'>'",
        }
    }
}
```

`NonBracketTokenKind` gains `Pipe`. `From<IsographLangTokenKind> for SplitToken` maps `OpenAngleBracket` to `SplitToken::Bracket(BracketToken::Open(BracketKind::AngleBracket))`, `CloseAngleBracket` to the `Close` of the same kind, and `Pipe` to `SplitToken::NonBracket(NonBracketTokenKind::Pipe)`. `From<NonBracketTokenKind> for IsographLangTokenKind` maps `Pipe` back. `leftover_token` (`crates/isograph_parser/src/semantic_token.rs:32`) lists `NonBracketTokenKind::Pipe` in the arm that returns `Content`, where `Exclamation` is listed today.

### Semantic tokens

```rust
// from crates/isograph_parser/src/semantic_token.rs
    At,
    Exclamation,
    Comma,
}
```

```rust
// from crates/isograph_parser/src/semantic_token.rs, after this change
    At,
    Pipe,
    Comma,
}
```

- A name in a type is recorded as `GraphQLTypeName`, as today.
- `<` and `>` are recorded as `GraphQLTypeName`, as the `[` and `]` of a list type are today.
- `|` is recorded as `Pipe`. `lsp_type_index` maps `Pipe` to `OPERATOR`, in the arm where `Exclamation` is listed today.

### AST

```rust
// from crates/isograph_parser/src/variables.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation(#[resolve_field] pub NonEmpty<WithSpan<NamedTypeAnnotation>>);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct NamedTypeAnnotation {
    #[resolve_field]
    #[parent_variant(NamedTypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub type_arguments: Option<WithSpan<TypeArgumentList>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NamedTypeAnnotationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeArgumentList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<TypeArgument, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeArgumentSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeArgument(
    #[resolve_field]
    #[parent_variant(TypeArgument)]
    pub WithSpan<TypeAnnotation>,
);

#[derive(Debug)]
pub enum TypeAnnotationParent<'a> {
    Variable(VariableDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    TypeArgument(Box<TypeArgumentPath<'a>>),
}

pub type TypeAnnotationPath<'a> =
    PositionResolutionPath<&'a TypeAnnotation, TypeAnnotationParent<'a>>;

pub type NamedTypeAnnotationPath<'a> =
    PositionResolutionPath<&'a NamedTypeAnnotation, TypeAnnotationPath<'a>>;

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, NamedTypeAnnotationPath<'a>>;

pub type TypeArgumentSlotPath<'a> =
    PositionResolutionPath<&'a Slot<TypeArgument, UnparsedChunkItems>, TypeArgumentListPath<'a>>;

pub type TypeArgumentPath<'a> = PositionResolutionPath<&'a TypeArgument, TypeArgumentSlotPath<'a>>;
```

- `TypeAnnotation` is the members in source order. A type that is not a union has one member.
- `TypeArgumentList` has the shape of `ListLiteral` (`crates/isograph_parser/src/arguments.rs:35`), and `TypeArgument` has the role that `ListLiteralValue` has there.
- `ListTypeAnnotation`, `UnionTypeAnnotation`, `UnionVariant`, `NullTypeAnnotation`, their path types, `NamedOrList`, `BracketInteriorType`, `parse_named_or_list` and `parse_bracket_interior_type` are deleted. No node of a type is synthesized, so `variables.rs` stops using `WithOptionalSpan`.
- `Slot` gains the entry `(<TypeArgument, UnparsedChunkItems>, TypeArgumentListPath<'a>)` in its `pins` list (`crates/isograph_parser/src/chunk.rs:211`).
- `UnparsedChunkItemsParent` loses `ListTypeAnnotation` and gains `TypeArgumentList(TypeArgumentListPath<'a>)` and `TypeArgumentSlot(TypeArgumentSlotPath<'a>)`.
- `IsographResolutionNode` loses `ListTypeAnnotation` and `UnionTypeAnnotation` and gains `TypeAnnotation(TypeAnnotationPath<'a>)`, `TypeArgumentList(TypeArgumentListPath<'a>)`, `TypeArgument(TypeArgumentPath<'a>)` and `#[from] TypeArgumentSlot(TypeArgumentSlotPath<'a>)`. `NamedTypeAnnotation` stays.
- `|` is not an AST node, because it carries no information that a hover or a highlight reads. In the prototype a position on `|` resolves to `TypeAnnotation`, a position on `<` or `>` resolves to `TypeArgumentList`, and a position on a name resolves to `EntityNameWrapper`.
- `EntityNameWrapperParent::NamedTypeAnnotation(NamedTypeAnnotationPath<'a>)` keeps its name and its payload type. The parent of that path changes from `TypeAnnotationParent` to `TypeAnnotationPath`.
- `Expectation::EndOfType` is deleted. `Chunk::first_item` and `ItemCursor::record_leftover_chunk` lose their last caller and are deleted. The `pub(crate) use` of `parse_one_chunk` in `lib.rs` loses its last reader outside `chunk.rs` and is deleted.

### Parse functions

```rust
// from crates/isograph_parser/src/variables.rs
pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>> {
    let core = parse_named_or_list(cursor)?;
    if cursor
        .consume_token_if(
            NonBracketTokenKind::Exclamation,
            IsographSemanticToken::Exclamation,
        )
        .is_some()
    {
        return core
            .item
            .into_type_annotation()
            .with_span(core.location)
            .wrap_ok();
    }
    let location = core.location;
    let written = WithGenericLocation::new(core.item.into_union_variant(), location.wrap_some());
    let null = WithGenericLocation::new(UnionVariant::Null(NullTypeAnnotation), None);
    TypeAnnotation::Union(UnionTypeAnnotation(vec![written, null]))
        .with_span(location)
        .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/variables.rs, after this change
pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        let head = parse_named_type_annotation(cursor)?;
        let mut tail = vec![];
        while cursor
            .consume_token_if(NonBracketTokenKind::Pipe, IsographSemanticToken::Pipe)
            .is_some()
        {
            tail.push(parse_named_type_annotation(cursor)?);
        }
        TypeAnnotation(NonEmpty { head, tail }).wrap_ok()
    })
}

fn parse_named_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NamedTypeAnnotation>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        let name = cursor
            .require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::GraphQLTypeName,
            )
            .map_err(|()| cursor.expected(Expectation::TypeAnnotation))?;
        let type_arguments = cursor.consume_group_if(
            BracketKind::AngleBracket,
            IsographSemanticToken::GraphQLTypeName,
            |cursor, children| {
                TypeArgumentList(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::AngleBracket),
                    parse_type_argument,
                ))
            },
        );
        NamedTypeAnnotation {
            name: name.interned().map(EntityNameWrapper),
            type_arguments,
        }
        .wrap_ok()
    })
}

fn parse_type_argument(cursor: &mut ItemCursor<'_>) -> Result<TypeArgument, WithSpan<AstError>> {
    TypeArgument(parse_type_annotation(cursor)?).wrap_ok()
}
```

The callers of `parse_type_annotation` stay `consume_to_target` (`crates/isograph_parser/src/parse_iso_literal.rs:312`) and `parse_variable_declaration` (`crates/isograph_parser/src/variables.rs:135`), and neither changes. The loop is a parser cursor's state machine. `Expectation::TypeAnnotation` prints "a type, like 'String', 'Array<String>', or 'String | Null'".

### Formatter

`parse_each_chunk` records a `Comma` token after each item (`crates/isograph_parser/src/chunk.rs:150`), and `format_recorded` prints each `Comma` as a comma and a line break. Without a change the prototype formats `a: Array<Int | Null> | Null` as `a: Array<Int|Null,` followed by a line break and `>|Null`. After this change the formatter prints a type on one line, with a space on each side of `|`, with `, ` between two type arguments, and with no comma after the last type argument.

```rust
// from crates/isograph_parser/src/format_iso_literal.rs
struct Formatted {
    out: String,
    indent: usize,
    previous: Previous,
}

#[derive(Copy, Clone)]
enum Previous {
    Nothing,
    Comma,
    Token(PreviousToken),
}

enum Gap {
    None,
    Space,
    Line,
}
```

```rust
// from crates/isograph_parser/src/format_iso_literal.rs, after this change
struct Formatted {
    out: String,
    indent: usize,
    /// The number of `<` that are open at this token.
    type_argument_depth: usize,
    previous: Previous,
}

#[derive(Copy, Clone)]
enum Previous {
    Nothing,
    Comma,
    /// A `Comma` that was recorded inside `<` and `>`. Nothing is printed for
    /// it until the next token shows whether another type argument follows.
    TypeArgumentComma,
    Token(PreviousToken),
}

enum Gap {
    None,
    Space,
    CommaAndSpace,
    Line,
}
```

- `with_token` returns `Formatted { previous: Previous::TypeArgumentComma, ..self }` for a `Comma` when `type_argument_depth` is not zero, and its existing result otherwise.
- `with_token` computes the next `type_argument_depth` from `(role, lexeme)`: `(GraphQLTypeName, "<")` adds one, `(GraphQLTypeName, ">")` subtracts one with `saturating_sub`, and every other token keeps it.
- `gap` returns `Gap::None` for `Previous::TypeArgumentComma` when `lexeme` is `">"`, and `Gap::CommaAndSpace` otherwise. `apply_gap` pushes `", "` for `Gap::CommaAndSpace`.
- `space_after` and `space_before` each list `IsographSemanticToken::Pipe`.
- `list_indent` is unchanged. It returns `Neither` for `<` and `>`, because their role is `GraphQLTypeName`.

The prototype compiled this change and printed these results:

```text
// from crates/isograph_parser/src/format_iso_literal.rs, the output of a prototype of this change for three parameter lists and two `to` types
a: Array<Int | Null> | Null,
b: Bar | Baz,
a: Map<String, Array<Int>>,
a: Array<>,
) to User | Org {
field Query.foo to Array<User> {
```

## Compiler types

`Null` and `Array` are names with a meaning that the compiler fixes. `Null` is the `Null` variant of a wrapper, and `Array<T>` is the `List` variant. No source declares them, and `entity_definitions` does not return them.

```rust
// from crates/isograph_compiler/src/wrapper.rs, after this change
/// The meaning of a name in a type.
pub(crate) enum TypeName {
    Null,
    Array,
    Entity(EntityName),
}

impl TypeName {
    pub(crate) fn of(name: EntityName) -> Self {
        match name.lookup() {
            "Null" => TypeName::Null,
            "Array" => TypeName::Array,
            _ => TypeName::Entity(name),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeAnnotationError {
    #[error("A type argument did not parse.")]
    UnparsedTypeArgument,
    #[error("`Null` takes no type argument.")]
    NullWithTypeArguments,
    #[error("`Array` takes exactly one type argument, and this type writes {0}.")]
    ArrayArity(usize),
    #[error("`{0}` takes no type argument.")]
    EntityWithTypeArguments(EntityName),
}
```

```rust
// from crates/isograph_compiler/src/wrapper.rs
/// Returns `None` when a list's inner type did not parse.
pub fn wrapper_of_type_annotation(annotation: &TypeAnnotation) -> Option<Wrapper<EntityName>> {
```

```rust
// from crates/isograph_compiler/src/wrapper.rs, after this change
/// A type with one member that is not `Null` is not a `Union`.
pub fn wrapper_of_type_annotation(
    annotation: &TypeAnnotation,
) -> Result<Wrapper<EntityName>, WithSpan<TypeAnnotationError>> {
    let variants = annotation
        .0
        .iter()
        .map(wrapper_variant_of_member)
        .collect::<Result<Vec<_>, _>>()?;
    match <[WrapperVariant<EntityName>; 1]>::try_from(variants) {
        Ok([WrapperVariant::Inner(name)]) => Wrapper::Inner(name),
        Ok([WrapperVariant::List(item)]) => Wrapper::List(item),
        Ok([WrapperVariant::Null]) => Wrapper::Union(UnionWrapper(WrapperVariant::Null.wrap_vec())),
        Err(variants) => Wrapper::Union(UnionWrapper(variants)),
    }
    .wrap_ok()
}

fn wrapper_variant_of_member(
    member: &WithSpan<NamedTypeAnnotation>,
) -> Result<WrapperVariant<EntityName>, WithSpan<TypeAnnotationError>> {
    let name = member.item.name.item.0;
    let arguments = member.item.type_arguments.as_ref();
    match (TypeName::of(name), arguments) {
        (TypeName::Null, None) => WrapperVariant::Null.wrap_ok(),
        (TypeName::Null, Some(arguments)) => TypeAnnotationError::NullWithTypeArguments
            .with_span(arguments.location)
            .wrap_err(),
        (TypeName::Entity(name), None) => WrapperVariant::Inner(name).wrap_ok(),
        (TypeName::Entity(name), Some(arguments)) => {
            TypeAnnotationError::EntityWithTypeArguments(name)
                .with_span(arguments.location)
                .wrap_err()
        }
        (TypeName::Array, None) => TypeAnnotationError::ArrayArity(0)
            .with_span(member.location)
            .wrap_err(),
        (TypeName::Array, Some(arguments)) => {
            let items = every_item(arguments.item.0.reference()).map_err(|_| {
                TypeAnnotationError::UnparsedTypeArgument.with_span(arguments.location)
            })?;
            match <[_; 1]>::try_from(items) {
                Ok([argument]) => WrapperVariant::List(
                    wrapper_of_type_annotation(argument.item.0.item.reference())?.boxed(),
                )
                .wrap_ok(),
                Err(items) => TypeAnnotationError::ArrayArity(items.len())
                    .with_span(arguments.location)
                    .wrap_err(),
            }
        }
    }
}

/// Prints a type in the syntax of an iso literal.
pub fn print_type(type_: &Wrapper<EntityName>, out: &mut String) {
    let mut variants = type_.variants();
    if let Some(first) = variants.next() {
        print_variant(first, out);
    }
    variants.for_each(|variant| {
        out.push_str(" | ");
        print_variant(variant, out);
    });
}

fn print_variant(variant: WrapperVariantRef<'_, EntityName>, out: &mut String) {
    match variant {
        WrapperVariantRef::Inner(name) => out.push_str(name.lookup()),
        WrapperVariantRef::List(item) => {
            out.push_str("Array<");
            print_type(item, out);
            out.push('>');
        }
        WrapperVariantRef::Null => out.push_str("Null"),
    }
}
```

`Wrapper`, `UnionWrapper` and `WrapperVariant` are unchanged. `WrapperVariantRef` and `Wrapper::variants` are defined in argument-type-checks.md, in the section "The relation between two types". The prototype compiled and ran the conversion and the printer:

```text
// from crates/isograph_compiler/src/wrapper.rs, the output of a prototype of wrapper_of_type_annotation and print_type
Array<Int | Null> | Null   Union([List(Union([Inner(Int), Null])), Null])
Bar | Baz                  Union([Inner(Bar), Inner(Baz)])
Null                       Union([Null])
Array<Array<Int>>          List(List(Inner(Int)))
Array                      20..25  `Array` takes exactly one type argument, and this type writes 0.
Array<Int, String>         25..38  `Array` takes exactly one type argument, and this type writes 2.
Null<Int>                  24..29  `Null` takes no type argument.
User<Int>                  24..29  `User` takes no type argument.
```

The readers change as follows.

- `VariableType`, `NonNullVariableType`, `variable_type` and `print_variable_type` are deleted, and `variable_type.rs` with them. `VariableType` cannot represent `Bar | Baz`. A parameter's type is the `Wrapper<EntityName>` that `wrapper_of_type_annotation` returns. `Scope` holds `Vec<(VariableName, Option<Wrapper<EntityName>>)>`, and the `None` is a type whose conversion returned `Err`. The relation that replaces `variable_type_satisfies` is in argument-type-checks.md.
- `named_types` and `type_annotation_references` walk the new AST and skip `Null` and `Array`:

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
/// The entity names are in source order. `Null` and `Array` are not entity
/// names.
fn named_types(annotation: &TypeAnnotation) -> NamedTypes<'_> {
    annotation
        .0
        .iter()
        .flat_map(|member| -> NamedTypes<'_> {
            let name = match TypeName::of(member.item.name.item.0) {
                TypeName::Entity(_) => member.item.name.wrap_some(),
                TypeName::Null | TypeName::Array => None,
            };
            let arguments = member
                .item
                .type_arguments
                .iter()
                .flat_map(|arguments| items_that_parsed(arguments.item.0.reference()))
                .flat_map(|argument| named_types(argument.item.0.item.reference()));
            name.into_iter().chain(arguments).boxed()
        })
        .boxed()
}
```

- `named_types` moves to `wrapper.rs` as `pub(crate)`, and `type_annotation_references` becomes `named_types(annotation).map(entity_reference).boxed()`. `list_named_types` and `list_type_annotation_references` are deleted.
- `selectable_declaration_errors` (`crates/isograph_compiler/src/validation.rs:210`) reports `UnknownEntity` for each name of each parameter's type, as it does today for the names of a `to` type. It reports each `Err` of `wrapper_of_type_annotation` for a parameter's type as `ValidationError::TypeAnnotation(TypeAnnotationError)` at the error's span.
- `item_validation_errors` reports `ValidationError::ReservedEntityName(EntityName)` at the name of an `entity Null` or `entity Array` declaration, with the text "`{0}` is a name that the compiler defines, and a project cannot declare an entity with that name."
- The exhaustive matches on `IsographResolutionNode` in `crates/isograph_lsp/src/entity_or_selectable.rs:95` and `crates/isograph_lsp/src/completion.rs:115` list the new variants in the arm that returns `None`.

### The type after `to`

A `to` type names one entity. `Null` and `Array` after `to` are errors, because nothing reads them and the field's function decides how many records there are (open question T1).

```rust
// from crates/isograph_compiler/src/wrapper.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TargetTypeError {
    #[error("{0}")]
    Annotation(TypeAnnotationError),
    #[error(
        "A `to` type names an entity. The field's function decides whether a record is present, so `Null` is not written after `to`."
    )]
    Null,
    #[error(
        "A `to` type names an entity. The field's function decides how many records there are, so `Array` is not written after `to`."
    )]
    Array,
    #[error("A `to` type that names more than one entity is not supported.")]
    Union,
}

/// The entity that a `to` type names.
pub fn target_entity(
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<EntityName, WithSpan<TargetTypeError>> {
    let wrapper = wrapper_of_type_annotation(annotation.item.reference())
        .map_err(|error| error.map(TargetTypeError::Annotation))?;
    match wrapper {
        Wrapper::Inner(name) => name.wrap_ok(),
        Wrapper::List(_) => TargetTypeError::Array
            .with_span(annotation.location)
            .wrap_err(),
        Wrapper::Union(union) => union
            .0
            .iter()
            .find_map(|variant| match variant {
                WrapperVariant::Null => TargetTypeError::Null.wrap_some(),
                WrapperVariant::List(_) => TargetTypeError::Array.wrap_some(),
                WrapperVariant::Inner(_) => None,
            })
            .unwrap_or(TargetTypeError::Union)
            .with_span(annotation.location)
            .wrap_err(),
    }
}
```

```rust
// from crates/isograph_compiler/src/schema.rs
        Some(target_type) => SelectableKind::To(
            wrapper_of_type_annotation(target_type.item.reference())
                .and_then(|wrapper| wrapper.inner_values().next().copied())
                .ok_or(UnparsedTargetTypeError(SelectableKey {
                    entity: declaration.parent_type.item.0,
                    selectable: declaration.name.item.0,
                })),
        ),
```

```rust
// from crates/isograph_compiler/src/schema.rs, after this change
        Some(target_type) => SelectableKind::To(target_entity(target_type).map_err(|_| {
            UnparsedTargetTypeError(SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            })
        })),
```

- `SelectableKind` keeps its shape. Its doc comment becomes "The entity that the type after `to` names."
- The text of `UnparsedTargetTypeError` becomes "The `to` type of `{0}` does not name one entity." The readers of `SelectableKind` receive this error. Validation reports the reason: `selectable_declaration_errors` calls `target_entity` and reports its `Err` as `ValidationError::TargetType(TargetTypeError)` at the error's span.
- `Wrapper::inner_values` loses its only caller outside tests and is deleted with its test.
- The prototype compiled `target_entity` and `named_types` and printed these results:

```text
// from crates/isograph_compiler/src/wrapper.rs, the output of a prototype of target_entity, with the offsets of each error's span in `field Query.inner to <type> { id }`
to User                User
to User | Null         21..32  A `to` type names an entity. The field's function decides whether a record is present, so `Null` is not written after `to`.
to Array<User>         21..32  A `to` type names an entity. The field's function decides how many records there are, so `Array` is not written after `to`.
to Array<User> | Null  21..39  A `to` type names an entity. The field's function decides how many records there are, so `Array` is not written after `to`.
to User | Org          21..31  A `to` type that names more than one entity is not supported.
to User<Int>           25..30  `User` takes no type argument.
to Null                21..25  A `to` type names an entity. The field's function decides whether a record is present, so `Null` is not written after `to`.
```

## Unions

### Which operations need the member

A value whose type is `Bar | Baz` reaches four operations.

- A selection passes the value to another field. The compiler compares types (argument-type-checks.md). The runtime copies the value. No operation reads which member the value is.
- A field's function receives the value. Its generated TypeScript type is the union of the members' backing types, and the function narrows it with its own code.
- A selection set chooses selections by the member. The runtime needs the member.
- A `to` field leads to a record whose entity is one of several. The selections under it are selectables of one entity, so the runtime needs the member of each record.

The first two operations need nothing from the framework. A union in a parameter's type that no selection set tests is supported by the grammar, by the relation of argument-type-checks.md and by the generated types alone.

### How the runtime learns the member

Upstream tags every record. A `Link` carries `__typename` (`isograph/libs/isograph-react/src/core/IsographEnvironment.ts:117`), and an `as<Concrete>` refinement compares `data.__typename` (`isograph/crates/artifact_content/src/eager_reader_artifact.rs:251`). Upstream's tag comes from GraphQL. i2 has no network protocol, so the options are these.

- (a) The framework mandates a tagged representation, in which a value of a union is `{ kind: 'Bar', value }`. The cost is that a selection that passes a `Bar` to a parameter of type `Bar | Baz` must wrap it, so passing a value stops being a copy. A literal needs a tag syntax. The framework defines the representation of a user's value, which contradicts "the framework is dumb".
- (b) Each entity that is tested declares a type guard, a TypeScript function `(value: unknown) => value is Backing`. The runtime calls it and reads the boolean. `Null` and `Array` have type guards that the runtime defines. The cost is that the compiler cannot check that two type guards do not accept the same value, and it cannot check that the type guards of a union's members accept every value of the union.
- (c) A `to` field returns one constructor per member, and the field's function chooses which one to call. No type guard is involved, and exactly one member is constructed by construction. The cost is that `ConstructedField` and every helper that builds one change for union targets, the mechanism does not apply to a parameter, and a parameter test still needs (b). The framework then has two mechanisms.
- (d) The framework does not discriminate. A union is passed along and handed to functions. The cost is that a selection set cannot depend on the member, which removes the use that conditional-selections.md builds toward.

This doc holds (b).

The earlier objection to (b) was that a member must be known when the field returns, and a field's backing data is usually a `PromiseWrapper` at that time. That objection does not apply to the runtime in the repository. A `to` field returns a `ConstructedField`, and the field's own function calls `constructRecord(record)` when it has the record (`libs/isograph-runtime/src/executionPlan.ts:161`). The demo's helper `constructWhenArrived` calls it after the promise resolves (`demos/presidents/src/data-layer/promisedRecord.ts:53`). The member is needed when `constructRecord` runs, and at that time the record is a resolved value that a type guard can test. The remaining constraint is on the field's author: a field whose target is a union calls `constructRecord` with a value that the members' type guards can test.

(b) also uses one mechanism for a parameter and for a record. The test is a condition on steps and on reader selections, which conditional-selections.md already designs for a user-written predicate. When no type guard accepts a record, no guarded step runs and no property is written. When two type guards accept a record, both guarded blocks run. Neither case throws.

### How an entity declares a type guard

An entity declares a type guard with the directive `@discriminated` and passes the type guard as the argument of the call.

```ts
// from a project's source file
export const ByName = iso(`entity ByName @discriminated`)(
  (value): value is { readonly kind: 'name'; readonly name: string } =>
    typeof value === 'object' &&
    value !== null &&
    'kind' in value &&
    value.kind === 'name',
);

export const Int = iso(`entity Int`)<number>();
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type Entity = <TBacking>() => TBacking;
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
export type Entity = <TBacking>() => TBacking;

/** A function that tests whether a value is a value of the entity. */
export type TypeGuard<TBacking> = (value: unknown) => value is TBacking;

/** The type of `iso` for an entity declared with `@discriminated`. */
export type DiscriminatedEntity = <TBacking>(
  typeGuard: TypeGuard<TBacking>,
) => TypeGuard<TBacking>;

/** The backing type of an entity declared with `@discriminated`. */
export type GuardedType<TTypeGuard> =
  TTypeGuard extends TypeGuard<infer TBacking> ? TBacking : never;
```

- The exported const of a plain entity has the backing type as its TypeScript type and `undefined` as its value, as today. The exported const of a discriminated entity is the type guard itself.
- `entity_overload` (`crates/typescript_artifacts/src/iso.rs:153`) returns `RuntimeTypeName::DiscriminatedEntity` for a discriminated entity. The overload's literal stays `entity {entity}`.
- `ModuleImports::entity_type` (`crates/typescript_artifacts/src/imports.rs:139`) takes the entity's `EntityDeclarationDirectiveSet` and returns `GuardedType<typeof <E>__entity>` for a discriminated entity and `typeof <E>__entity` otherwise.
- The Babel transform (`libs/isograph-babel-plugin/compileTag.js:21`) and the SWC plugin replace the call of an entity literal with `undefined` when the call has no argument, as today, and with the argument when the call has one argument. A call with more arguments throws the existing error.
- The scratch project compiled these declarations and the types `GuardedType<typeof ByName> | GuardedType<typeof ByEmail>` and `ReadonlyArray<typeof Int> | null` under `tsc` 5.6.3 with `strict` and `exactOptionalPropertyTypes`.

```rust
// from crates/isograph_compiler/src/directive_set.rs, after this change
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum EntityDeclarationDirectiveSet {
    Discriminated(DiscriminatedDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DiscriminatedDirectiveSet {
    pub discriminated: DiscriminatedDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DiscriminatedDirectiveParameters {}

#[memo]
pub fn entity_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<EntityDeclarationDirectiveSet>
```

`EntityDeclarationDirectiveSet` has the form of `SelectableDeclarationDirectiveSet`, and `entity_directive_set` has the form of `field_directive_set` (`crates/isograph_compiler/src/directive_set.rs:60`). `item_validation_errors` deserializes an entity declaration's directives as `EntityDeclarationDirectiveSet`, where it deserializes them as `EmptyDirectiveSet` today (`crates/isograph_compiler/src/validation.rs:161`).

The host language reports a literal whose call does not match its directive. `literal_errors` (`crates/isograph_extract_typescript/src/lib.rs:94`) returns `None` for an entity's second error today.

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after this change
    #[error(
        "An entity declared with `@discriminated` is called with its type guard: iso(`entity Name @discriminated`)((value): value is BackingType => ...)."
    )]
    MissingTypeGuard,
    #[error(
        "An entity that is called with a function is declared with `@discriminated`: iso(`entity Name @discriminated`)(typeGuard). An entity without a type guard is called with no arguments: iso(`entity Name`)<BackingType>()."
    )]
    UnexpectedTypeGuard,
```

`literal_errors` reports `MissingTypeGuard` at the literal's span for `Discriminated` with `AssociatedJsFunction::Absent`, and `UnexpectedTypeGuard` for `None` with `AssociatedJsFunction::Present`.

### The test

A test is written as a condition of conditional-selections.md, with the entity's name where that doc writes the name of a predicate.

```text
// from a project's source file
field Query.Contact(by: ByName | ByEmail) {
  if ByName(by) {
    contactByName(by)
  } else {
    contactByEmail(by)
  }
}
```

- The condition's predicate is the entity's type guard, which the generated plan imports from the entity's export. `Null(x)` uses `(value) => value === null`, and `Array(x)` uses `Array.isArray`. The runtime exports both.
- Inside the block the type of `by` is the variants of its type that the tested name selects. Inside `else` it is the other variants. `Array(x)` selects every `Array<...>` variant. The argument type check reads the narrowed type from its `Scope`.
- A test of a name that is not a variant of the argument's type is `ValidationError::TestOfNonVariant`, at the name, with the text "`{variable}` has the type `{type}`, which has no variant `{tested}`."
- A test of an entity that has no type guard is `ValidationError::EntityWithoutTypeGuard(EntityName)`, at the name, with the text "`{0}` is not declared with `@discriminated`, so a selection set cannot test whether a value is a `{0}`. Declare it as `entity {0} @discriminated` and pass a type guard." The planner does not depend on validation. For the same literal the planner's memo returns an `Err` with the same text.
- An entity needs a type guard only when a selection set tests it. `Int | Null` needs none for `Int`, and `if ByName(by) { } else { }` needs none for `ByEmail`.

### A union after `to`

```text
// from a project's source file
field Query.viewer to User | Org

field Query.Header {
  viewer {
    if User(self) {
      name
    } else {
      legalName
    }
  }
}
```

- `SelectableKind::To` holds `Result<NonEmpty<EntityName>, UnparsedTargetTypeError>`, and `TargetTypeError::Union` is deleted. `Null` and `Array` after `to` stay errors.
- `TRecord` of the generated `iso` overload is the union of the members' backing types.
- `self` names the record of the selection set that contains the test. `self` is a reserved parameter name.
- A selection under a union target that is outside every test is an error, because `User.name` and `Org.name` are different selectables.
- The runtime runs one nested plan for every record. Each step of the plan that belongs to a test carries the condition, and the condition's argument is the record.

### Staging

The grammar change of this doc parses a union in both positions. After that change a union in a parameter's type is checked and typed, and a union after `to` is the validation error `TargetTypeError::Union`. The directive `@discriminated`, the type guard and the test ship together in a later change, because nothing reads a type guard before a test exists. That change depends on conditional-selections.md. The union after `to` ships after it.

### Consequences for conditional-selections.md

That doc is not edited here. These are the changes that the union direction makes to it.

- Its example declares one entity `ContactBy` whose TypeScript backing type is a union, and a user-written `predicate isByName(by: ContactBy!)`. With this doc the union is the iso type `ByName | ByEmail`, and the predicate is the type guard of `entity ByName @discriminated`. The `predicate` declaration is not needed for a test of a member.
- Whether the `predicate` declaration stays for tests that are not about a member, such as `isAdmin(role)`, is a question for that doc.
- Its sentence "The framework has no notion of a member of a union" and its exclusion of a test of a record under `to A | B` (its section 9) no longer hold.
- A condition's arguments need a way to name the record (`self`).
- A block changes the type of a variable, which that doc's validation does not model. The type of `data` in each block can be computed from the tested names.
- Its examples write `ContactBy!` and `Mode!`, which become `ContactBy` and `Mode`.
- Its questions about `expected: boolean` and about `any` in `GuardedType` are unchanged. This doc's `GuardedType` has no `any`.

## A parameter whose type includes a list of itself

A type expression is finite, and it cannot name itself. The grammar has no type alias, and an entity's name is opaque to the compiler. A parameter's type therefore cannot be a union that includes a list of itself.

`Tree([path])` inside `field Query.Tree(path: P)` is a type error for every `P` that the grammar can write. The rule of argument-type-checks.md accepts a list literal only for an `Array<U>` variant of the expected type, with each item accepted by `U`. For `[path]` to be accepted by `P`, `P` needs a variant `Array<U>` such that `P` is accepted by `U`. `P` is accepted by `U` only when every variant of `P` is accepted by a variant of `U`. `Array<U>` is a variant of `P`, so `U` needs a variant `Array<V>` such that `U` is accepted by `V`. That is the starting condition again, for `U` in place of `P`, and `U` is a strict part of `P`. A finite type has no infinite chain of strict parts, so no `P` satisfies the condition.

An entity whose TypeScript backing type is recursive, such as `entity Path` with `type PathBacking = string | ReadonlyArray<PathBacking>`, does not change this. `Path` is a named entity, and a list literal is not accepted by a named entity.

The object form is not excluded. `Tree({ inner: path })` inside `field Query.Tree(path: Path)` passes the type check, because an object literal is accepted by a named entity and the compiler does not read backing types. The planner's rule for an argument that grows (`refactors/pending/positional-arguments/06-plan-arguments.md`) stays necessary for object literals, and for a caller that plans a literal without validating it.

## What moved to generic-entities.md

The change of this doc is implementable without user-declared generics. The grammar keeps type arguments, because `Array<T>` needs them. The compiler gives a meaning to the type arguments of `Array` only, and a type argument on any other name is `TypeAnnotationError::EntityWithTypeArguments`.

generic-entities.md holds type parameters on `entity` and `field` declarations, a name in a type that refers to a type parameter, substitution, the generated TypeScript for a generic entity, and the old questions O10 and G1 to G9. The reason for the split is that generics depend on decisions that the switch does not need: how a TypeScript backing type takes a parameter, and what a selection under a type parameter means.

## Migration

A script counted the types that tracked files write today, outside `relay-crates`, `refactors` and the blog. The count is by regular expression and can be off by a few. The compile errors and failing tests after the parser change are the complete list.

- The files write 102 types after `to`: 72 are written `T`, 9 are written `T!`, and 21 are written with brackets.
- The files write 74 types of parameters: 35 are written `T`, 30 are written `T!`, and 9 are written with brackets.
- The count by file is `crates/isograph_parser/src/parse_iso_literal.rs` 48, `crates/isograph_lsp/src/file_diagnostics.rs` 20, `crates/isograph_compiler/src/execution_plan.rs` 14, `crates/isograph_compiler/src/references.rs` 9, `crates/isograph_compiler/src/test_profile.rs` 8, `crates/isograph_parser/src/format_iso_literal.rs` 8, `demos/presidents/src/data-layer/fields.ts` 11, `crates/typescript_artifacts/tests/generate_artifacts.rs` 8, `crates/isograph_lsp/src/definition.rs` 7, `docs-website/docs/design-docs/mental-model.md` 7, `crates/isograph_cli/src/adapter.rs` 6, `crates/isograph_compiler/src/schema.rs` 5, `crates/isograph_compiler/src/directive_set.rs` 4, `crates/isograph_lsp/src/completion.rs` 4, `crates/isograph_cli/src/state.rs` 2, `crates/isograph_parser/src/parse_error.rs` 2, `crates/swc_isograph_plugin/tests/transform.rs` 1, `libs/isograph-babel-plugin/BabelPluginIsograph.test.js` 1, and 11 in five pages of `docs-website/docs` that describe upstream's product (`parameters.md`, `pagination.md`, `mutations.md`, `data-driven-dependencies.md`, `how-isograph-works/one-pager.md`).

The rewrite of a parameter's type is mechanical.

```text
// from a project's source file, each type of a parameter before and after
Int!        Int
Int         Int | Null
[Int!]!     Array<Int>
[Int!]      Array<Int> | Null
[Int]!      Array<Int | Null>
[Int]       Array<Int | Null> | Null
```

The rewrite of a `to` type keeps the entity name and drops everything else: `to Pet`, `to Pet!`, `to [Pet!]!` and `to [Pet]` all become `to Pet`.

- The presidents demo writes eleven `to` types in `demos/presidents/src/data-layer/fields.ts` and no parameter type. All eleven are a bare name (`to President`, `to Name`, `to String`, `to Int`), and none changes.
- The tests that assert the old AST or the old conversion are rewritten against the new one. `to_clauses_convert_structurally` (`crates/isograph_compiler/src/wrapper.rs:110`) asserts conversions of parameter types instead, because a `to` type no longer converts to a list or a union. The parser tests that assert `GraphQLTypeName` for `[` assert it for `<`.
- `mental-model.md` changes in three places. In "Wrapper", "`List` is `[W]`" becomes "`List` is `Array<W>`", and "`Union([W, Null])` is `W | null`" becomes "`Union([W, Null])` is `W | Null`". The block under "A GraphQL type annotation is a wrapper" is replaced by the six rows above with their wrappers, under the sentence "An iso type is a wrapper". The sentences "A selectable's target is a `Wrapper<EntityName>`" and "A selectable's target is a `Wrapper`" become "A selectable's target is an entity. A parameter's type is a `Wrapper<EntityName>`", and the target of `User.bestFriend` is written `User`.
- The five upstream pages of `docs-website/docs` are not rewritten. They describe upstream's language, including `$` and defaults.
- The positional-arguments docs write about 160 parameter types in their examples, and 34 of them write `!`. Those docs are not edited by this doc.

### Order relative to positional arguments

- This doc holds that the six positional-arguments changes land first. The cost is that this doc's change also edits what change 06 adds. `ArgumentDefinition.type_` becomes `Wrapper<EntityName>`, `field_argument_definitions` returns `Err` for a type whose conversion returned `Err`, and `argument_type` takes `&Wrapper<EntityName>` and prints `typeof <E>__entity` for `Inner`, `ReadonlyArray<...>` for `List`, `null` for `Null` and the members joined with `|` for `Union`. The tests that the six changes add are migrated with the rest.
- In the other order this doc's change lands first. The cost is that the six positional-arguments docs, which are being implemented now, need their snippets and their 160 example types rewritten before each is implemented, and change 06 must be rewritten against `Wrapper<EntityName>`.

## Each property this design alters

- A type without a marker is non-null. Today it is nullable.
- A type is written on one line, except inside `<` and `>`.
- `<` and `>` are brackets in every position of a literal, and an unmatched one is a bracket error.
- `!` is no longer a token.
- A `to` type is one entity name. Today the parser accepts a list or a nullable type after `to`, and the compiler ignores everything but the first name.
- `mental-model.md` says that a selectable's target is a `Wrapper<EntityName>`. After this doc the target is an entity, and after the union change it is a non-empty list of entities.
- `Null` and `Array` cannot be declared as entities by a project.
- A parameter's type is a `Wrapper<EntityName>`. `VariableType` is deleted.
- `wrapper_of_type_annotation` returns `Result` with a located error. Today it returns `Option`.
- The semantic token `Exclamation` is replaced by `Pipe`.
- The formatter prints a type's commas without a line break.
- A name in a parameter's type that no entity declares is an error. Today only the names of a `to` type are checked.
- With the union change, an entity literal's call may take one argument, and the exported const of a discriminated entity is a function.

## Open questions

Each question states upstream's behavior, the options, the costs and the held option.

- T1 asks what a `to` type may write. Upstream reads the full type of a pointer's target to generate the TypeScript type of the link (`isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:26`). In i2 the types of a `to` field come from the return type of the field's function, and no code reads the nullability or the list of the `to` type. The options are these: (a) a `to` type names entities only, and `Null` and `Array` are errors; (b) the parser accepts every type after `to` and the compiler ignores everything but the names, as today; (c) the compiler accepts every type and checks it against the function. The cost of (a) is this: `mental-model.md` changes, and a reader of a declaration does not see from the literal whether the field leads to a list. The cost of (b) is this: an annotation that nothing reads can contradict the function. The cost of (c) is this: `ConstructedField` hides how many records the function constructs, so the check needs a change to the runtime's protocol. This doc holds (a). The deviation from upstream follows from i2 taking the types from the function.
- T2 asks whether `Null` is an entity. D4 calls `Null` a built-in entity. Upstream has no `Null` type; nullability is a flag on its union (`isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:151`). The options are these: (a) `Null` and `Array` are names with a fixed meaning in a type, they are not in `entity_definitions`, and a project cannot declare them; (b) a built-in source declares `entity Null`. The cost of (a) is this: `field Null.x` cannot be declared, and hover and go-to-definition have nothing to show for `Null`. The cost of (b) is this: `mental-model.md` says that iso literals are the only definitions, and `Wrapper` already has a `Null` variant that is not an entity. This doc holds (a).
- T3 concerns the names of the semantic tokens. `GraphQLTypeName` is the role of a name in a type. The name is stale, because the types are not GraphQL types. A rename needs the owner's request. This doc holds no rename.
- T4 concerns a message for `!`. The options are these: (a) `!` is an error token, and the error is "Expected a comma, a line break, or ')', found error."; (b) `Exclamation` stays as a token so that the parser can report "types are non-null by default". The cost of (b) is this: a token kind that only an error message reads. This doc holds (a).
- U1 asks how the runtime learns the member of a union. The section "Unions" states upstream's behavior and the four options. This doc holds (b), a type guard for each tested entity.
- U2 concerns the syntax of a test. Upstream has `as<Concrete>` refinement fields for GraphQL abstract types (`isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:375`) and no test of a variable. The options are these: (a) `if ByName(by) { }`, the condition form of conditional-selections.md with an entity name as the predicate; (b) `if by is ByName { }`; (c) refinement fields `asUser { }` for records only. The cost of (a) is this: `Null(x)` and `Array(x)` read as calls. The cost of (b) is this: a second condition form and a keyword `is`. The cost of (c) is this: it does not apply to a parameter. This doc holds (a).
- U3 asks how an entity declares a type guard. Upstream has nothing comparable. The options are these: (a) the directive `@discriminated` and the type guard as the call's argument; (b) an optional argument with no directive, detected from the host call; (c) a separate `predicate` literal per entity, as conditional-selections.md writes today; (d) the exported const keeps the backing type, the type guard is a second export, and generated code casts. The cost of (a) is this: one directive and two host errors. The cost of (b) is this: the compiler learns whether an entity can be tested from the host language's extractor, which matches a regular expression, and not from the literal. The cost of (c) is this: a third kind of definition, and a test names the predicate and not the entity, so the compiler cannot narrow. The cost of (d) is this: a cast in generated code. This doc holds (a). The directive's name is the owner's word "discriminated".
- U4 asks where a type guard is required. The options are these: (a) only an entity that a selection set tests needs one; (b) every named member of a union with two or more named members needs one, at the declaration of the type. The cost of (a) is this: a union of entities that JavaScript cannot tell apart can be declared and passed along. The cost of (b) is this: a check at a declaration that no reader asked for, which "Validate on demand" excludes. This doc holds (a).
- U5 asks how a test under a union `to` type names the record. The options are these: (a) `self`; (b) typed blocks without a condition, `User { name }`; (c) a test with no argument, `if User() { }`. The cost of (a) is this: a reserved parameter name. The cost of (b) is this: a second form for the same test. This doc holds (a).

The earlier version of this doc had these questions.

- O1 asked about parentheses and a leading `|`. This doc still rejects both. A line break ends a parameter, so a leading `|` would not allow a union over several lines.
- O2 asked whether both positions have the same syntax. This doc still holds it, with upstream.
- O3 asked about GraphQL interop. It is no longer a question. The owner decided that GraphQL is not a constraint, and the code has no schema source.
- O4 asked how a union is discriminated. It is reopened as U1. The held option changes from the member map to a type guard, because the objection to a type guard no longer applies.
- O5 asked about selections under a union target. It is reopened as U2 and U5.
- O6 asked what `| Null` does at run time. The code has decided it since. The runtime has no check for `null`. The field's function decides whether it calls `constructRecord`.
- O7 asked how `to Array<T>` runs. The code has decided it since. The field's function calls `constructRecord` once per record, and one nested plan serves every record.
- O8 asked about the root of an item plan. The code has decided it since. `constructRecord` receives the record.
- O9 asked which shapes a `to` type accepts. T1 replaces it.
- O10 asked how a field binds a generic entity's parameters. It moved to generic-entities.md.
- O11 asked about the old syntax after the switch. This doc still holds that `!` and `[T]` are parse errors and that one commit rewrites every type. T4 is its remaining part.
- G1 to G9 moved to generic-entities.md, which states the status of each.

## Constructs that AGENTS.md asks to be raised

- This doc introduces no `bool`. `space_after` and `space_before` in `format.rs` return `bool` today and gain one pattern each. The predicate `variant_accepts` is raised in argument-type-checks.md.
- This doc introduces no `panic!`, `unwrap`, `expect` or `unreachable!`. `type_argument_depth` uses `saturating_sub`, because the recorded tokens of `<` and `>` are balanced and no reader needs a failure for the other case.
- This doc introduces no `Arc`, `Rc`, `Mutex`, `Cell`, `static` or atomic.
- This doc introduces no trait.
- This doc introduces no `Result` that is always `Ok`. `wrapper_of_type_annotation` returns `Err` for an arity error.

## Changes, in order

### 1. Prefactor: `<`, `>` and `|` are tokens

- This change adds `OpenAngleBracket`, `CloseAngleBracket` and `Pipe` to `IsographLangTokenKind`, `AngleBracket` to `BracketKind` and `Pipe` to `NonBracketTokenKind`, with the conversions of the section "Tokens". It does not delete `Exclamation`.
- The user sees this: an unmatched `<` reports "Unclosed '<'", and a `|` in a wrong place is named "pipe ('|')" in an error. Today both report "found error".
- The tests are these: `the_six_brackets_split_as_brackets` covers eight brackets, the tokenizer test of punctuation covers `|`, and `matched_brackets.rs` asserts "Unclosed '<'" and "Unexpected '>'".
- The verification is `cargo test -p isograph_parser` and `cargo clippy -p isograph_parser --all-targets -- -D warnings`.

### 2. The switch

- This change makes every change of the sections "The grammar", "Parser types" and "Compiler types", the relation of argument-type-checks.md's section "The relation between two types", the edits of `mental-model.md`, and the rewrite of every type in the files of the section "Migration".
- It lands after the six positional-arguments changes, and it edits `ArgumentDefinition`, `field_argument_definitions` and `argument_type` as the section "Order relative to positional arguments" states.
- The user sees this: `field Pet.avatar(size: Int, tags: Array<String> | Null) to Image` parses. `size: Int!` is a parse error. `to Array<Image>` is the error of `TargetTypeError::Array`. `entity Null` is the error of `ReservedEntityName`. A hover or an error that prints a type prints it in the new syntax.
- The tests cover the parse of each row of the migration list; each error of the prototype's list; resolution of a position on a name, on `|` and on `<`; the format of `a: Array<Int | Null> | Null` and of a type with two type arguments; each `TypeAnnotationError` and each `TargetTypeError`; `ReservedEntityName`; `UnknownEntity` for a name in a parameter's type; the degenerate cases `Array<>`, `Null` alone and a union of one name written twice.
- The verification is `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p prelude pending_docs`, `pnpm -C demos/presidents typecheck`, and `grep -rn "Exclamation" crates/isograph_parser crates/isograph_lsp` returns nothing.

### 3. Type guards and the test of a parameter

- This change adds `@discriminated`, `EntityDeclarationDirectiveSet`, `entity_directive_set`, the TypeScript types, the transform change, the two host errors, the test `if Name(argument) { } else { }`, narrowing, `TestOfNonVariant` and `EntityWithoutTypeGuard`.
- It lands after conditional-selections.md's condition exists in the plan and in the runtime. That doc is updated first, as the section "Consequences for conditional-selections.md" lists.
- The verification is `cargo test --workspace`, `pnpm -C demos/presidents typecheck`, and the Babel and SWC plugin tests.

### 4. A union after `to`

- This change makes `SelectableKind::To` hold a non-empty list of entities, deletes `TargetTypeError::Union`, adds `self`, and reports a selection outside every test under a union target.
- The verification is `cargo test --workspace` and `pnpm -C demos/presidents typecheck`.
