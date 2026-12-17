# Generic entities

A project can declare an entity with type parameters, and a type can apply that entity to type arguments. This doc is the part of the owner's decision D2 ("a type is a name with optional type arguments, and users can declare generic entities") that [iso-type-annotations.md](iso-type-annotations.md) does not build. It is idle until that doc's change 2 lands.

```text
// from a project's source file
entity Result<T, E>

field Result<T, E>.ok to T

field Query.Login(attempt: Result<User, LoginError>) {
  attempt {
    ok {
      name
    }
  }
}
```

Upstream is `/Users/rbalicki/code/isograph` at `262ee53df`. Upstream has no generics. Its types are GraphQL types (`isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794`).

## What iso-type-annotations.md already provides

- The grammar of a type has type arguments: `member = name , [ "<" , type , { separator , type } , ">" ]`.
- `NamedTypeAnnotation` has `type_arguments: Option<WithSpan<TypeArgumentList>>`.
- `wrapper_of_type_annotation` gives a meaning to the type arguments of `Array` only. A type argument on another name is `TypeAnnotationError::EntityWithTypeArguments`.

## What this doc adds

### Grammar

```text
// from crates/isograph_parser/src/parse_iso_literal.rs, the grammar of the two declarations after this doc
entity-declaration = "entity" , name , [ type-parameters ] , [ directives ] ;
field-declaration  = "field" , name , [ type-parameters ] , "." , name , [ parameters ] , [ "to" , type ] , [ directives ] , [ selection-set ] ;
type-parameters    = "<" , name , { separator , name } , [ separator ] , ">" ;
```

A field on a generic entity writes the entity's type parameters again, so that the literal itself says which names are type parameters (question O10).

### Parser types

```rust
// from crates/isograph_parser/src/type_parameters.rs, a new file
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterList(
    #[resolve_field]
    pub  Vec<
        WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>,
    >,
);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterNameWrapper(pub common_lang_types::TypeParameterName);

#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}

pub type TypeParameterListPath<'a> =
    PositionResolutionPath<&'a TypeParameterList, TypeParameterListParent<'a>>;

pub type TypeParameterSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeParameterNameWrapper, UnparsedChunkItems>,
    TypeParameterListPath<'a>,
>;
```

- `TypeParameterName` is a new `string_key_newtype!` in `common_lang_types`.
- `EntityDeclaration` (`crates/isograph_parser/src/parse_iso_literal.rs:32`) gains `type_parameters: Option<WithSpan<TypeParameterList>>` after `name`. `SelectableDeclaration` (`:57`) gains the same field after `parent_type`.
- A name inside a type stays an `EntityNameWrapper`. The parser does not decide whether `T` is a type parameter. The compiler decides it from the declaration's `type_parameters`.
- The list is parsed with `consume_group_if(BracketKind::AngleBracket, ...)` and `parse_each_chunk`, as a type argument list is.

### Compiler types

```rust
// from crates/isograph_compiler/src/wrapper.rs, after this doc
/// What a name in a type refers to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TypeReference {
    Entity(AppliedEntity),
    /// A type parameter of the declaration that the type is in.
    Parameter(TypeParameterName),
}

/// `Result<User, LoginError>`. `arguments` is empty for an entity without
/// type parameters.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppliedEntity {
    pub name: EntityName,
    pub arguments: Vec<Wrapper<TypeReference>>,
}

pub fn wrapper_of_type_annotation(
    annotation: &TypeAnnotation,
    parameters: &[TypeParameterName],
) -> Result<Wrapper<TypeReference>, WithSpan<TypeAnnotationError>>;

/// Replaces each `TypeReference::Parameter` with the argument at the
/// parameter's position.
pub fn substitute(
    type_: &Wrapper<TypeReference>,
    parameters: &[TypeParameterName],
    arguments: &[Wrapper<TypeReference>],
) -> Wrapper<TypeReference>;
```

- `Wrapper<EntityName>` becomes `Wrapper<TypeReference>` for a parameter's type and for a `to` type. `TypeAnnotationError::EntityWithTypeArguments` is deleted, and the number of type arguments is compared with the entity's declaration by validation.
- The relation of [argument-type-checks.md](../../past/language/argument-type-checks.md) compares two `AppliedEntity` values by name and by each argument in both directions, because a user's backing type can use a type parameter in any position.
- A selection of a field on `Result<User, LoginError>` reads the field's types after `substitute`.

### Validation

- A type parameter is declared once in a list.
- A type parameter's name is not the name of a declared entity (question G7).
- A field on an entity declares the same number of type parameters as the entity.
- A type applies an entity to the number of type arguments that the entity declares.
- A selection set under a `to` type that is a type parameter is an error (question G1).
- An entrypoint's entity has no type parameters (question G4).

### Generated TypeScript

The backing type of a generic entity is a TypeScript type constructor. TypeScript cannot pass a type constructor as a type argument, so the declaration passes a generic function type, and generated code applies it with an instantiation expression.

```ts
// from a project's source file
type ResultBacking<T, E> =
  | { readonly kind: 'ok'; readonly value: T }
  | { readonly kind: 'error'; readonly error: E };

export const Result = iso(`entity Result<T, E>`)<
  <T, E>() => ResultBacking<T, E>
>();
```

```ts
// generated by crates/typescript_artifacts/src/imports.rs, the backing type of `Result<User, Int>`
ReturnType<typeof Result__entity<typeof User__entity, typeof Int__entity>>
```

The scratch project compiled this form under `tsc` 5.6.3 with `strict` and `exactOptionalPropertyTypes`, and the applied type equals `ResultBacking<UserBacking, number>`. Artifacts are per field declaration and not per application. The directory of `Result.ok` holds one function for every `Result<A, B>`, and its parameter and output types are TypeScript generics (question G6).

## Open questions

Each question keeps the letter and number that it had in the earlier version of iso-type-annotations.md. Upstream has no generics, so no question has an upstream behavior to follow.

- O10 asks how a field binds the type parameters of its entity. The options are these: (a) `field Result<T, E>.ok to T`; (b) `field Result.ok to T`. The cost of (a) is this: the parameter list is written on every field. The cost of (b) is this: resolving `T` needs the `entity Result<T, E>` declaration from another file, and without that declaration `T` reads as an entity named `T`. This doc holds (a).
- G1 asks whether a type parameter has bounds. This doc holds that it has none. No selectable is declared on a bare `T`, so a selection set under a `to` type that is a type parameter is an error.
- G2 asks what a type argument may be. This doc holds that it is a full type, so `Result<User | Null, Array<LoginError>>` is valid.
- G3 asks how a generic entity declares its backing type. This doc holds the generic function type and the instantiation expression of the section "Generated TypeScript". The earlier version had no answer.
- G4 concerns an entrypoint on a generic entity, which has no type arguments to apply. This doc holds that it is an error.
- G5 noted that GraphQL has no generics. It is no longer a question, because GraphQL is not a design constraint and the code has no schema source.
- G6 asks whether artifacts are per field declaration or per application. This doc holds that they are per field declaration.
- G7 concerns a type parameter whose name is an entity's name. This doc holds that it is an error, because `to User` in such a literal would otherwise mean the parameter.
- G8 concerns recursive application, such as `field List<T>.tail to List<T>`. This doc holds that it needs no rule, because each selection substitutes once.
- G9 concerns a parameter's type that mentions a type parameter. The earlier version rejected it because a variable's type had to print as a GraphQL type. That reason is gone. This doc holds that it is allowed, and the argument check compares types after `substitute`.
- G10 asks whether a discriminated entity can be generic. A type guard tests a value and cannot test a type argument. This doc holds that `@discriminated` on an entity with type parameters is an error.

## Each property this design alters

- An `entity` literal and a `field` literal may write `<` after a name.
- The inner type of a `Wrapper` for a parameter's type and a `to` type is `TypeReference`. After iso-type-annotations.md it is `EntityName`.
- `wrapper_of_type_annotation` takes the declaration's type parameters.
- The exported const of a generic entity has a generic function type as its TypeScript type.

## Constructs that AGENTS.md asks to be raised

This doc introduces no `bool`, no panic construct, no shared-state primitive and no trait.

## Changes, in order

1. The parser accepts type parameters on `entity` and `field` declarations. The verification is `cargo test -p isograph_parser`.
2. The compiler resolves a name to `TypeReference`, checks the rules of the section "Validation", and substitutes at each selection. The verification is `cargo test --workspace`.
3. The generated types apply a generic entity's backing type. The verification is `cargo test -p typescript_artifacts` and `pnpm -C demos/construction typecheck`.
