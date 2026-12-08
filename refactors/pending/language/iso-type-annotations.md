# Iso type annotations

Status: under discussion. Nothing here is implemented. No implementation starts until the open decisions below are settled.

`to` clauses and variable declarations stop using GraphQL type syntax (`Pet`, `Pet!`, `[Pet!]!`, nullable by default) and use iso's own TypeScript-like annotations: `User`, `User | Null`, `User | Org`, `Array<User>`, `Result<User, LoginError>`. This doc fixes the grammar, the parser types, the compiler's semantic model and checks, what the runtime and generated TypeScript do with each shape, and the migration of the pet demo.

## Decisions

Decided by the user:

- D1. `Array<T>` is the only list syntax. `T[]` and `[T]` do not parse as types.
- D2. A type is a name with optional type arguments. Users declare generic entities (`entity Result<T, E>`). `Array` is a built-in generic entity name, not syntax.
- D3. Types are non-null by default.
- D4. There is no `null` keyword. Absence is `| Null`, and `Null` is a built-in named entity (defined under Semantic model).

Open, each with the option this doc holds:

- O1. Parentheses and a leading `|`: allow or reject. Held: reject both. With `|` as the only operator and type arguments delimited by `<>`, parentheses never change a type's meaning, and a leading `|` only serves multi-line layout. Upstream has no union syntax at all; its iso types are GraphQL types (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794`).
- O2. Variable annotations: (a) the same syntax as `to`, (b) keep GraphQL syntax for variables. Held: (a). Under (b) one literal would hold `$id: ID` meaning nullable next to `to ID` meaning non-null. Upstream parses both with the same function (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:256`, `:752`), so (a) keeps upstream's one-grammar property.
- O3. GraphQL interop: (a) a schema field's GraphQL type maps structurally to the same semantic `Wrapper`, (b) iso restates schema types. Held: (a). i2 already does this (`crates/graphql_network_protocol/src/protocol_data.rs:485`), as does upstream (`../isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:71`). Hovers and errors print the mapped type in iso syntax.
- O4. Runtime discrimination of union members, for a target with two or more non-`Null` members: (a) the field returns a tag `{ kind: 'User', data }`, (b) the field returns a member map `{ User: UserBacking | null, Org: OrgBacking | null }`, (c) each entity declaration supplies a discriminator function, (d) the runtime checks the value's structure, (e) no discrimination. Held: (b). Upstream tags: a `Link` carries `__typename` (`../isograph/libs/isograph-react/src/core/IsographEnvironment.ts:117`), and an abstract type's link type is a union of `Link<"Concrete">` (`../isograph/crates/graphql_network_protocol/src/graphql_network_protocol.rs:217`). The deviation has a correctness reason: a tag must be known when the field returns, but in construction a record's backing data is usually a `PromiseWrapper` that resolves later (`refactors/pending/runtime/construction.md`), so a REST field cannot know synchronously whether `/node/1` is a user. Under (b) each entry is that member's backing data, which can itself be a `PromiseWrapper` resolving to null, and the generated refinement is a property read. (b) costs one thing: its type admits two non-null entries, a field-author bug the types cannot rule out for async backing data. (c) needs code that understands the backing container, which only the user has. (d) contradicts the runtime knowing nothing about types. (e) leaves the refinement nodes with nothing to compute. A target with one non-`Null` member is never tagged: `to User` returns User's backing data, because there is nothing to discriminate.
- O5. Selections under a union target: (a) only refinements `asUser { ... }`, (b) inline fragments `... on User`, (c) refinements plus selectables common to every member. Held: (a). Upstream names refinements `as<Concrete>` (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:375`), and i2 uses the same prefix for GraphQL abstract types (`crates/graphql_network_protocol/src/protocol_data.rs:401`). (b) has no syntax in i2. (c) is unsound: a field declared on `User` takes `self: UserBacking`, while the union record's backing data is the member map.
- O6. `| Null` at runtime: (a) `loadEntrypoint` does not call a node whose record's value is `null`, and that node's value is `null`; (b) a nullable `to` field receives an item constructor and runs it zero or one times. Held: (a). Upstream reads a null link as null and reads nothing under it (`../isograph/libs/isograph-react/src/core/read.ts:723`). (b) defers construction of the whole subtree until the field decides, and every nullable pointer must thread `item`. (a) adds one value check to the runtime; the runtime still knows no types. An async `| Null` lives inside the `PromiseWrapper`, so (a) never skips it and first-tick construction is unchanged.
- O7. `to Array<T>`: (a) the field receives `item: (element: TBacking) => ItemCleanupPair<TItem>` and owns iteration, and the compiler generates one item plan per selection site; (b) the runtime iterates. Held: (a). The runtime knows nothing about time, so it cannot iterate a list that is inside a `PromiseWrapper`. Upstream reads a plural link list from the store (`../isograph/libs/isograph-react/src/core/read.ts:705` to `:726`), which construction has no counterpart for.
- O8. An item plan's root: (a) node 0's value is the element's backing data, passed by the list field; (b) node 0 is a field such as `Query.userById($id)` and the list field passes the element's key as a variable, as the friends-list work in progress does. Held: (a). (b) requires a root field that maps a key to a record for every list target; (a) requires none, and the list field fetches per element itself.
- O9. Target shapes: (a) accept every `Wrapper` as a `to` target, (b) accept the shapes listed under Pointer shapes and reject the rest. Held: (b). The item protocol has one level, so `Array<Array<User>>` and `User | Array<User>` have no construction. Upstream `Plural` nests arbitrarily (`../isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:29`), but upstream reads from a store.
- O10. Binding a generic entity's parameters in a field: (a) `field Result<T, E>.ok to T`, (b) `field Result.ok to T`. Held: (a). Under (a) the literal itself says that `T` is a parameter. Under (b) resolving `T` needs the `entity Result<T, E>` declaration from another file, and a missing declaration makes `T` ambiguous with an entity named `T`. Upstream has no generics.
- O11. Old syntax after the switch: (a) `!` and `[T]` are parse errors, (b) accepted as aliases. Held: (a). An unmarked `Pet` meant nullable and now means non-null, so an alias would hide that the meaning of every unmarked type flipped. The migration rewrites every annotation in the same commit as the parser change.

Open questions that generics (D2) raise, with held answers where this doc has one:

- G1. Type parameter bounds (`T extends Node`). Held: none. Nothing is selectable under a bare `T`, so a selection set under a type-parameter target is an error.
- G2. Type arguments are full annotations: `Result<User | Null, Array<LoginError>>` is valid. Substitution is structural; the result must still be an accepted pointer shape where it is used as a target.
- G3. A generic entity's backing data is a TypeScript generic type. Entity backing declarations are assumed syntax today (`iso(\`entity User\`)<Backing>()` in construction.md). A generic one needs a TypeScript type constructor, which TypeScript can only name, not pass: the declaration names an exported generic alias (`iso(\`entity Result<T, E>\`)` paired with `export type Result<T, E> = ...`). The exact syntax is undecided.
- G4. Entrypoints on a generic entity (`entrypoint Result.ok`) have no instantiation. Held: rejected.
- G5. GraphQL has no generics, so a schema type never takes arguments; `User<X>` on a schema entity is an arity error.
- G6. Artifacts are per field declaration, not per instantiation. `Result/ok/` holds one resolver for every `Result<A, B>`, because the runtime function is shared; the param and output types are TypeScript generics.
- G7. A parameter name that equals an entity name (`field Result<User, E>.ok`). Held: an error, because otherwise `to User` in that literal would silently mean the parameter.
- G8. Recursive generics (`field List<T>.tail to List<T> | Null`) need no special handling, because the compiler instantiates per selection.
- G9. Generic selectables with variables (`field Result<T, E>.map($f: ...)`): variable annotations may not mention type parameters, because a variable's type must print as a GraphQL type or a JSON value.

## Grammar

```ebnf
(* from crates/isograph_parser/src/variables.rs, after *)
type              = member , { "|" , member } ;
member            = name , [ type_arguments ] ;
type_arguments    = "<" , type , { "," , type } , ">" ;
type_parameters   = "<" , name , { "," , name } , ">" ;

entity_decl       = "entity" , name , [ type_parameters ] ;
field_decl        = "field" , name , [ type_parameters ] , "." , name , [ variables ] ,
                    [ "to" , type ] , [ description ] , [ selection_set ] ;
variable_decl     = "$" , name , ":" , type , [ "=" , value ] ;
```

Before:

```ebnf
(* from refactors/past/fields-pointers.md *)
type = name , [ "!" ] | "[" , type , "]" , [ "!" ] ;
```

`Null` and `Array` are names like any other; the compiler gives them meaning. A line break ends a type, as it ends `!` today. `<` and `>` become a fourth bracket kind, so the bracket matcher pairs them and `parse_each_chunk` splits type arguments on commas. `|` becomes a non-bracket token. `!` stays a token so `User!` reports `expected end of type, found '!'` at the `!`.

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
    Angle,
}
```

`NonBracketTokenKind` gains `Pipe`. `IsographSemanticToken` gains `Pipe` and `AngleBracket`. `Expectation` and `AstError` are unchanged: `[` in type position is `expected a type annotation, found '['`.

## Parser types

```rust
// from crates/isograph_parser/src/variables.rs
/// `first | rest[0] | rest[1] ...`. A single member has an empty `rest`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    pub first: WithSpan<NamedTypeAnnotation>,
    #[resolve_field]
    pub rest: Vec<WithSpan<NamedTypeAnnotation>>,
}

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
    #[resolve_field] pub Vec<WithSpan<Slot<TypeAnnotation, UnparsedChunkItems>>>,
);

#[derive(Debug)]
pub enum TypeAnnotationParent<'a> {
    Variable(VariableDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    TypeArgument(Box<TypeArgumentSlotPath<'a>>),
}

pub type TypeAnnotationPath<'a> = PositionResolutionPath<&'a TypeAnnotation, TypeAnnotationParent<'a>>;
pub type NamedTypeAnnotationPath<'a> =
    PositionResolutionPath<&'a NamedTypeAnnotation, TypeAnnotationPath<'a>>;
pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, NamedTypeAnnotationPath<'a>>;
pub type TypeArgumentSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeAnnotation, UnparsedChunkItems>,
    TypeArgumentListPath<'a>,
>;
```

```rust
// from crates/isograph_parser/src/type_parameters.rs (new)
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterList(
    #[resolve_field] pub Vec<WithSpan<Slot<TypeParameterNameWrapper, UnparsedChunkItems>>>,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TypeParameterNameWrapper(pub TypeParameterName);

#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}
```

`TypeParameterName` is a new `string_key_newtype!` in `common_lang_types`. `EntityDeclaration` gains `type_parameters: Option<WithSpan<TypeParameterList>>` after `name`. `SelectableDeclaration` gains the same field after `parent_type`. A name inside a type annotation stays `EntityNameWrapper`: the parser does not know whether `T` is a parameter, and the compiler resolves it (Compiler checks).

Before (current `crates/isograph_parser/src/variables.rs`):

```rust
// from crates/isograph_parser/src/variables.rs
pub enum TypeAnnotation {
    Named(NamedTypeAnnotation),
    List(Box<ListTypeAnnotation>),
    Union(UnionTypeAnnotation),
}
pub struct UnionTypeAnnotation(pub Vec<WithOptionalSpan<UnionVariant>>);
pub enum UnionVariant {
    Named(NamedTypeAnnotation),
    List(Box<ListTypeAnnotation>),
    Null(NullTypeAnnotation),
}
pub struct NullTypeAnnotation;
pub struct NamedTypeAnnotation {
    pub name: WithSpan<EntityNameWrapper>,
}
pub struct ListTypeAnnotation {
    pub inner: Option<WithSpan<TypeAnnotation>>,
    pub extra: Option<WithSpan<UnparsedChunkItems>>,
}
```

Removed: `ListTypeAnnotation`, `UnionTypeAnnotation`, `UnionVariant`, `NullTypeAnnotation`, `NamedOrList`, `parse_bracket_interior_type`, their paths, and `IsographResolutionNode::{ListTypeAnnotation, UnionTypeAnnotation}`. `IsographResolutionNode` gains `TypeAnnotation(TypeAnnotationPath<'a>)` (hover on `|` shows the whole union) and `TypeParameterNameWrapper(TypeParameterNameWrapperPath<'a>)`. Every member now has source text, so no span is `None` and `WithOptionalSpan` leaves this file. `Null` written in the source has a span, which `refactors/past/type-annotation-union.md`'s synthetic `Null` did not.

```rust
// from crates/isograph_parser/src/variables.rs
pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>>;

/// A name and, when `<` follows, its type arguments.
fn parse_named_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NamedTypeAnnotation>, WithSpan<AstError>>;

/// `<` ... `>` split on commas, each chunk parsed by `parse_type_annotation`.
fn consume_type_argument_list(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<TypeArgumentList>>;
```

```rust
// from crates/isograph_parser/src/type_parameters.rs (new)
/// Called by the entity and field declaration parsers right after the entity name.
pub(crate) fn consume_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<TypeParameterList>>;
```

`parse_type_annotation` keeps its two callers, `consume_to_target` and `parse_variable_declaration`, and gains `consume_type_argument_list` as a third.

## Semantic model

`Null` is a built-in named entity with no type parameters, no selectables, and backing data `null`. A union that contains it is nullable. No node ever sits on a `Null` record, which is why the runtime skips nodes whose record value is `null` (O6). `Array` is a built-in entity with one type parameter; `Array<T>` is `Wrapper::List`. A source or schema entity named `Null` or `Array` is a duplicate definition.

`Wrapper` is unchanged. Its inner type changes for `to` targets from `EntityName` to `TypeReference`:

```rust
// from crates/isograph_compiler/src/wrapper.rs
/// What an `Inner` of a `to` target names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TypeReference {
    Entity(AppliedEntity),
    /// A type parameter of the declaration the annotation is in.
    Parameter(TypeParameterName),
}

/// `Result<User, LoginError>`; `arguments` is empty for a non-generic entity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppliedEntity {
    pub name: EntityName,
    pub arguments: Vec<Wrapper<TypeReference>>,
}

/// The wrapper `annotation` writes. `Null` becomes `WrapperVariant::Null`, `Array<X>` becomes
/// `List`, and a single member is not a `Union`.
pub fn wrapper_of_type_annotation(
    annotation: &TypeAnnotation,
    parameters: &[TypeParameterName],
) -> Result<Wrapper<TypeReference>, TypeAnnotationError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeAnnotationError {
    /// A type argument slot did not parse.
    Unparsed,
    /// `Null<X>`, `Array`, or `Array<A, B>`.
    BuiltInArity(BuiltInArity),
    /// The union names the same member twice.
    DuplicateMember(EntityName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltInArity {
    pub name: EntityName,
    pub expected: usize,
    pub found: usize,
}
```

`ClientPointerTarget::Parsed` holds `Wrapper<TypeReference>`. `ServerSelectable::target` stays `Wrapper<EntityName>`; GraphQL types never take arguments. `wrapper_of_type_annotation`'s caller is `selectable_of_declaration` (`crates/isograph_compiler/src/schema.rs:484`), which passes the declaration's parameter names.

### Pointer shapes

```rust
// from crates/isograph_compiler/src/wrapper.rs
/// The accepted `to` targets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PointerShape {
    /// `M`, `M | Null`: the field's value backs one record, inline in the load plan.
    Record(RecordShape),
    /// `Array<M>`, `Array<M> | Null`: the field runs an item plan per element.
    List(ListShape),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordShape {
    pub members: RecordMembers,
    pub nullability: Nullability,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListShape {
    pub element: RecordShape,
    pub nullability: Nullability,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordMembers {
    /// `User`, `Result<User, E>`, or a type parameter `T`.
    One(TypeReference),
    /// Two or more entities. The value is a member map; selections are refinements.
    Many(ManyMembers),
}

/// At least two, in written order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManyMembers {
    pub first: AppliedEntity,
    pub second: AppliedEntity,
    pub rest: Vec<AppliedEntity>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnsupportedTarget {
    /// `to Null`.
    OnlyNull,
    /// `Array<Array<T>>`.
    NestedList,
    /// `User | Array<User>`.
    ListInUnion,
    /// `T | User`: a refinement cannot name a parameter.
    ParameterInUnion,
}

pub fn pointer_shape(target: &Wrapper<TypeReference>) -> Result<PointerShape, UnsupportedTarget>;
```

`Selectable::target_entity` and `ClientPointerTarget::target_entity` (`crates/isograph_compiler/src/schema.rs:108`, `:119`) return the first inner entity today, as upstream's `UnionTypeAnnotationDeclaration::inner` does (`../isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:182`). Both are replaced by `selection_target`, which keeps every member:

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectionTarget {
    /// Selections are selectables of this entity, with the entity's parameters substituted.
    Entity(AppliedEntity),
    /// Selections are the refinements `as<Member>`, one per member.
    Members(ManyMembers),
    /// Nothing is selectable.
    Parameter(TypeParameterName),
}

impl<TSelectableData> Selectable<TSelectableData> {
    /// `None` for a client field and for an unparsed or unsupported target.
    pub fn selection_target(&self) -> Option<SelectionTarget>;
}
```

### Variables

`variable_type` (`crates/isograph_compiler/src/merged_selection.rs:883`) keeps its signature and `VariableType`. It maps `X` to `NonNull(Named(X))`, `X | Null` to `Nullable(Named(X))`, `Array<V>` to `NonNull(List(V))`, and `Array<V> | Null` to `Nullable(List(V))`. Any other union, a type parameter, or a type argument on anything but `Array` is `UnsupportedVariableType`. `print_variable_type` (`crates/graphql_network_protocol/src/print_operation.rs:282`) and `variable_type_satisfies` (`crates/graphql_network_protocol/src/argument_errors.rs:265`) are unchanged.

## Compiler checks

- Each name resolves to one of: a type parameter of the declaration, `Null`, `Array`, or an entity. `named_types` (`crates/isograph_compiler/src/validation.rs:352`) recurses into type arguments and skips parameters and built-ins.
- Arity: `Null` takes 0 arguments, `Array` takes 1, a declared generic entity takes as many as it declares, and every other entity takes 0.
- A union names no member twice; `Null` counts as a member.
- A `to` target has a `PointerShape`; otherwise the error is the `UnsupportedTarget` variant on the target's span.
- A type parameter is declared once per list and does not equal an entity name (G7).
- A variable annotation converts to a `VariableType` (above) and mentions no type parameter (G9).
- Under a `SelectionTarget::Members` selection, every selection is a refinement `as<Member>` of a member, each at most once, with no arguments.
- Under a `SelectionTarget::Parameter` selection, no selection set is allowed (G1).
- An entrypoint's entity is not generic (G4).

## Runtime

`loadEntrypoint` (`libs/isograph-runtime/src/loadPlan.ts`) gains the null rule (O6) and a root value for item plans (O8). Each list node carries its item plan (O7).

```ts
// from libs/isograph-runtime/src/loadPlan.ts
export type LoadPlanNode = {
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly parentRecord: number | null;
  readonly selects: Selects | null;
  /** The plan run per element: non-null only for an `Array` target. */
  readonly item: LoadPlan | null;
};

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  readonly self: unknown;
  /** Constructs `item` on one element's backing data; `null` when the node has no item plan. */
  readonly item: ((element: unknown) => ItemCleanupPair<unknown>) | null;
};

/** Node 0's field in an item plan: its value is the element `construct` was given. */
export const element = ({ self }: { readonly self: unknown }): ItemCleanupPair<unknown> => [self, () => {}];

/** A refinement on a member map: the member's backing data, or null. */
export const refinement =
  (member: string) =>
  ({ self }: { readonly self: { readonly [member: string]: unknown } }): ItemCleanupPair<unknown> =>
    [self[member] ?? null, () => {}];

/** `loadEntrypoint` with `rootSelf` as node 0's `self`. `loadEntrypoint(plan, v)` is `construct(plan, v, null)`. */
export function construct(plan: LoadPlan, variables: Variables, rootSelf: unknown): ItemCleanupPair<unknown>;
```

In the forward pass, a node whose `parentRecord` value is `null` is not called; its value is `null` and it has no cleanup. A selection-set node on that record therefore yields `null`, which is what the generated `| null` type says. A node with an item plan receives `item: (element) => construct(node.item, variables, element)`.

## Generated TypeScript

`User`, `Org`, and `Result<T, E>` below are each entity's backing type, written as `demos/construction/src/HomePage.tsx` writes them.

The resolver's return value, `ItemCleanupPair<V>`, has this `V` per target:

```ts
// generated by crates/typescript_artifacts/src/generate_types.rs
// to User
User
// to User | Null
User | null
// to User | Org
{ readonly User: User | null; readonly Org: Org | null }
// to User | Org | Null
{ readonly User: User | null; readonly Org: Org | null } | null
// to Array<User>: the resolver is generic in its item's value and picks its own container
<TItem>(input: {
  readonly self: User;
  readonly item: (element: User) => ItemCleanupPair<TItem>;
}) => ItemCleanupPair<unknown>
// to T | Null in field Result<T, E>.ok
<T, E>(input: { readonly self: Result<T, E> }) => ItemCleanupPair<T | null>
```

`IdentityWithParam` (`demos/pet-demo/src/__isograph/iso.ts:23`) erases a resolver's generics, so a list or generic field gets `IdentityGeneric = <F extends TConstraint>(field: F) => F`. The value at a selection site:

```ts
// generated by crates/typescript_artifacts/src/generate_types.rs
// user { Avatar }, to User | Null
readonly user: { readonly Avatar: User__Avatar__output_type } | null;
// node { asUser { name } asOrg { title } }, to User | Org | Null
readonly node: {
  readonly asUser: { readonly name: User__name__output_type } | null;
  readonly asOrg: { readonly title: Org__title__output_type } | null;
} | null;
// friends { FriendAvatar }, to Array<User>: the container is what the resolver returns
readonly friends: ReturnType<typeof friends<{ readonly FriendAvatar: User__FriendAvatar__output_type }>>[0];
// login { ok { name } }, to Result<User, LoginError>
readonly login: { readonly ok: { readonly name: User__name__output_type } | null };
```

`wrapped_type` (`crates/typescript_artifacts/src/generate_types.rs:280`) already prints `ReadonlyArray<T>` and `(A | B | null)` for `Wrapper` and is unchanged for parameters and schema scalars.

## Examples

```ts
// from demos/construction/src/HomePage.tsx, after
export const user = iso(`
  field Query.user to User | Null
`)((): ItemCleanupPair<User | null> => fetchDisposable('/user'));

export const friends = iso(`
  field User.friends to Array<User>
`)(<TItem>({ self, item }: { readonly self: User; readonly item: (element: User) => ItemCleanupPair<TItem> }) =>
  chainDisposable(self, (u) => {
    const items = (u?.friendIds ?? []).map((id) => item(fetchDisposable(`/users/${id}`)));
    return [wrapResolvedValue(items.map(([value]) => value)), () => items.forEach(([, cleanup]) => cleanup())];
  }),
);

// A union: one fetch, split per member. Each entry resolves to null when the node is the other member.
export const node = iso(`
  field Query.node($id: ID) to User | Org
`)(({ parameters }): ItemCleanupPair<{ readonly User: User; readonly Org: Org }> => {
  const [response, cleanup] = fetchDisposable<NodeJson>(`/nodes/${parameters.id}`);
  return [
    {
      User: mapPromiseWrapper(response, (n) => (n.type === 'user' ? n : null)),
      Org: mapPromiseWrapper(response, (n) => (n.type === 'org' ? n : null)),
    },
    cleanup,
  ];
});

export const HomePage = iso(`
  field Query.HomePage {
    user { Avatar }
    node(id: "1") { asUser { Avatar } asOrg { Logo } }
  }
`)(...);
```

Before, `field Query.user to User` meant `User | null` and `User.friends` had no list form other than `[User!]!`.

```ts
// from demos/construction/src/Result.ts (illustrative)
export type Result<T, E> = { readonly ok: T | null; readonly err: E | null };
iso(`entity Result<T, E>`);

export const ok = iso(`
  field Result<T, E>.ok to T | Null
`)(<T, E>({ self }: { readonly self: Result<T, E> }): ItemCleanupPair<T | null> => [self.ok, () => {}]);

export const login = iso(`
  field Mutation.login($password: String) to Result<User, LoginError>
`)(...);
```

## GraphQL-backed projects

The schema stays GraphQL SDL. Each schema type maps to the iso type that hovers and errors print:

```text
User       ->  User | Null
User!      ->  User
[User!]!   ->  Array<User>
[User]     ->  Array<User | Null> | Null
[User!]    ->  Array<User> | Null
[User]!    ->  Array<User | Null>
```

GraphQL interfaces and unions remain named entities. Their refinements (`refinement_to`, `crates/graphql_network_protocol/src/protocol_data.rs:404`) and their discrimination by `__typename` in generated schema fields are unchanged; O4's member map applies only to iso `to` targets with two or more members. Variables print to the operation text as GraphQL types through the unchanged `VariableType`.

Migration of `demos/pet-demo/src`, in the commit that changes the parser:

```text
Pet.ts               field Pet.bestFriend to Pet                  ->  to Pet | Null
Owner.ts             field Pet.owner to Owner!                    ->  to Owner
SpeciesRoute.ts      ($species: PetSpecies!)                      ->  ($species: PetSpecies)
SetTagline.ts        ($id: ID!, $tagline: String!)                ->  ($id: ID, $tagline: String)
PetDetailRoute.ts    ($id: ID!)                                   ->  ($id: ID)
PetCheckinsCard.ts   ($limit: Int = 3)                            ->  ($limit: Int | Null = 3)
```

The comments in `demos/construction/src/HomePage.tsx` change the same way (`to User` becomes `to User | Null`). The parser tests in `crates/isograph_parser/src/parse_iso_literal.rs` that match `TypeAnnotation::Union`, `UnionVariant`, or `ListTypeAnnotation`, and `crates/isograph_compiler/src/wrapper.rs`'s `to_clauses_convert_structurally` and `a_top_level_null_variant_is_nullable`, change their fixtures to the new syntax. `docs-website/docs/design-docs/mental-model.md` gains the `Null` and `Array` entities, generic entities, and the mapping above.

## Changes, in order

1. Tokens: `BracketKind::Angle`, `NonBracketTokenKind::Pipe`, their semantic tokens. No grammar uses them yet.
2. Parser types and `parse_type_annotation`, the pet-demo migration, and the parser test fixtures, in one commit (O11).
3. Compiler: `TypeReference`, `wrapper_of_type_annotation`, `PointerShape`, `SelectionTarget`, and the checks.
4. Runtime: the null rule, `construct`, `element`, `refinement`, `LoadPlanNode.item`. Load plan generation emits them.
5. Generics: `TypeParameterList` on entity and field declarations, substitution, and generic TypeScript output. This step depends on entity backing declarations (G3).
