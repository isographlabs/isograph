# Entity shapes

An entity's self type is either opaque, as today, or a shape that the iso literal declares and the compiler reads. A shape is a unit (`entity Compact()`), a nominal wrapper (`entity Cursor(String)`) or a nominal record (`entity User { name: String }`). `String`, `Int` and `Boolean` are shaped entities that the compiler provides, and `Array<T>` and `Option<T>` are structural types that the compiler provides. A value written in an iso literal (`president(1)`, `Cursor("abc")`, `User { name: "foo" }`, `Compact()`) is checked by the compiler against the type of the parameter that it fills, and TypeScript no longer checks it. At run time every shape is erased: `Cursor("abc")` is `"abc"`, `User { name: "foo" }` is `{ name: "foo" }`, and `Compact()` is `"Compact"`.

```text
// from a project's source file
entity Cursor(String)
entity Compact()
entity Full()
entity Point { x: Int, y: Int }

field Root.presidentsAfter(after: Cursor, size: Compact | Full) to President
field Root.Page {
  presidentsAfter(Cursor("abc"), Compact())
}
```

Upstream is `/Users/rbalicki/code/isograph` at `262ee53df`, and its paths are written `isograph/<path>:<line>`. The code that this doc reads is `e187c133a`. Related docs: [iso-type-annotations.md](iso-type-annotations.md) (the type grammar, unions, `Null`, `Array<T>`, type guards), [generic-entities.md](generic-entities.md), [argument-type-checks.md](../../past/language/argument-type-checks.md) (#1180, which this doc reverses), [conditional-selections.md](../conditional-selections.md) and [loadable.md](loadable.md).

## The reason for the design

The owner decided that the type checking of iso literals does not depend on the language that the artifacts are generated in. The consequences are these.

- Isograph owns the checker for its value language: the built-in scalars, `Array<T>`, `Option<T>`, unions, nominal wrappers, records and units. A check gives the same answer for a TypeScript host and for any other host.
- A check is not delegated to the host's type checker. The section "Rejected alternatives" names the three designs that this excludes.
- An opaque entity's self type is defined by the host, so no literal can be checked against it in a way that does not depend on the host. That is why an opaque entity accepts no literals. A variable of an opaque type, including an opaque generic entity such as `Result<User, LoginError>`, is checked by Isograph by name, with type arguments compared after substitution (generic-entities.md).
- Each host maps the shapes to its own types when artifacts are generated. TypeScript maps them to `string`, `number`, `boolean`, `T | null` for `Option<T>`, `ReadonlyArray<T>`, branded types and string literal types for units. The mapping is generation, and it never decides whether a value is valid.

## Decided by the owner

- The type checking of iso literals does not depend on the language that the artifacts are generated in.
- There is one kind of type, the entity, and one namespace. An entity's self type and the type of a parameter are the same type: the type of a value of that entity.
- All checking of a value written in an iso literal is done by Isograph. Types are nominal.
- An entity's self type is declared opaque (`` iso(`entity Clock`)<Date>() ``) or as a shape: `entity Foo(String)`, `entity User { name: String }`, or a unit. A shape recurses only through a name (`entity Path { parent: Option<Path> }`).
- Absence is written `Option<T>`, not `| Null`. `Option` is a built-in name that takes one type argument, like `Array`, and is structural. `Null` is not a type.
- `String`, `Int` and `Boolean` are shaped entities that the compiler provides. A project can declare fields on them (`field String.uppercase`).
- A wrapper's name is never omitted in a literal. Where the expected type is `Foo` (declared `entity Foo(String)`), the literal is `Foo("asdf")`, and a bare `"asdf"` is a type error.
- Shapes do not include literal types such as `"compact" | "full"`. The only use of a literal type is the encoding of a nominal type: the brand in the generated self type of a wrapper or a record, and the self type `'Compact'` of a unit.
- A fixed set of choices is a union of unit entities, `Compact | Full`. A unit has no payload. Its value at run time is its name as a string, and its generated TypeScript self type is the string literal type of its name.
- Values are erased at run time. `Foo("asdf")` is `"asdf"`. `` iso(`entity Foo(String)`) `` evaluates to an identity constructor typed `(value: string) => Foo`.
- Generic types such as `Result<T, E>` are supported. `Result` is an opaque generic entity as [generic-entities.md](generic-entities.md) designs it.
- This doc keeps: one namespace; "Entities are not divided into input types and output types"; U1 to U5 and G9; the cursor round trip of loadable.md with one declaration `entity Cursor(String)`; arbitrary TypeScript self types for opaque entities.

## Today

An entity name stands for two things. It is the self type of the fields on that entity, and it is the type of a parameter. The generated `parameters_type.ts` writes the entity's exported const for a parameter, the same type that `self` has in a field on that entity:

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs: demos/presidents/src/__isograph/Root/fields/president/parameters_type.ts
import type { Int as Int__entity } from '../../../../data-layer/entities';

export type Root__president__parameters = readonly [number: typeof Int__entity];
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs: demos/presidents/src/__isograph/String/fields/uppercase/param_type.ts
import type { StringEntity as String__entity } from '../../../../data-layer/entities';

export type String__uppercase__param = {
  readonly data: null;
  readonly parameters: readonly [];
  readonly self: typeof String__entity;
};
```

Every entity is opaque. The project declares `String` and `Int` like any other entity:

```ts
// from demos/presidents/src/data-layer/entities.ts
export const StringEntity = iso(`entity String`)<string>();

export const Int = iso(`entity Int`)<number>();
```

A type in iso is one entity name (#1190). The parser reads `name: Type` as an identifier (`crates/isograph_parser/src/variables.rs:28`, `parse_type_annotation` at `:79`), and `ArgumentDefinition.type_` is an `EntityName` (`crates/isograph_compiler/src/field_declaration.rs:118`). `mental-model.md` says "A nullable or list type is an entity whose backing type the project declares" (`docs-website/docs/design-docs/mental-model.md:228`).

The two checks of #1180 split the work:

- The planner compares a variable's declared entity name with the entity name of the position that it fills. `compose_value` (`crates/isograph_compiler/src/execution_plan.rs:440`) reports `VariableTypeMismatch` (`:202`). The check runs only on selections that an entrypoint's plan reaches, and it is skipped under a field without `to` (`:326`).
- TypeScript checks a literal against the parameter's backing type. `iso_module` calls `push_argument_mismatches` (`crates/typescript_artifacts/src/iso.rs:205`) for every declared field, and `argument_type` (`:266`) writes the literal as a TypeScript type. The overload returns `CheckedArguments<..., ArgumentMismatch<...>>` (`libs/isograph-runtime/src/isoTypes.ts:51`, `:62`).

```ts
// generated by crates/typescript_artifacts/src/iso.rs: demos/presidents/src/__isograph/iso.ts
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.MountRushmorePage', T>,
): CheckedArguments<
  IdentityWithInput<Root__MountRushmorePage__param>,
  | ArgumentMismatch<
    3,
    Root__president__parameters[0],
    'president(3): 3 does not fit number'
  >
  ...
>;
```

A value in an iso literal is a variable, a string, an integer, `true`, `false`, `null`, an object or a list (`NonConstantValue`, `crates/isograph_parser/src/arguments.rs:69`). The compiler's `ArgumentValue<TVariable>` (`crates/isograph_compiler/src/field_declaration.rs:99`) has the same variants, and one generic type serves the declaration selection set (`ArgumentValue<VariableName>`) and the composed plan (`ArgumentValue<PlanVariable>`).

An `entity` literal is `entity`, a name and an optional directive list (`parse_entity`, `crates/isograph_parser/src/parse_iso_literal.rs:265`). The Babel transform replaces `` iso(`entity X`)<T>() `` with `undefined` (`libs/isograph-babel-plugin/compileTag.js:17`), and the SWC plugin does the same (`crates/swc_isograph_plugin/src/lib.rs:393`).

## Upstream

Upstream checks every argument of every selection of every client field during validation (`isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:38`, the call at `:270`), in `value_satisfies_type` (`isograph/crates/isograph_schema/src/validate_argument_types.rs:143`).

- A variable fits when its declared type satisfies the position's type: equal names, membership in a union, lists compared item by item, and a nullable value does not fill a non-null position (`:54`).
- A scalar literal is checked against the entity by name. An integer literal fits `Int`, `Float` or `ID`, a string literal fits `String` or `ID`, a boolean literal fits `Boolean` (`:173` to `:217`, `scalar_literal_satisfies_type` at `:22`).
- `null` fits a nullable position (`:227`).
- A list literal fits when each item fits (`:241`, `list_satisfies_type` at `:454`).
- An object literal has no name. It is checked against the expected entity, or against any member of an expected union (`:247` to `:285`). Its keys are the entity's selectables (`flattened_selectables_for_entity`, `:370`). A key that the entity does not have is an error (`:407`). A missing key is an error unless its type is nullable (`:394` to `:399`).
- An enum literal is not checked (`todo!` at `:224`). Upstream's parser reads a bare identifier only as `true`, `false` or `null` (`isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:660`), because a variable is written `$name` (`:598`).

Upstream's built-in scalars are entities that the GraphQL protocol inserts with no location (`define_default_graphql_data_model_entities`, `isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50`). A second definition of one is a multiple-definitions error. Their JavaScript types are fixed names printed inline: `string`, `boolean`, `number` (`isograph/crates/graphql_network_protocol/src/graphql_network_protocol.rs:35`). Upstream has no nominal wrapper, no brand, no unit entity and no named literal.

This doc follows upstream in where the check runs (every declared field), in the relation for variables, in scalar literals checked by the built-in entity's name, in list literals, and in built-ins as entities without a location. It deviates in four places, each for a stated reason:

- A record literal names its entity (open question E1). The reason is consistency with the owner's ruling on wrappers.
- A record literal writes every key, including one whose type is `Option<T>` (open question E6). The reason is erasure: an omitted key is `undefined` at run time, and the generated type says `| null`.
- The keys of a record shape are not selectables (open question E5). The reason is that a record's keys are a fact about its values, and a selectable is constructed by a function.
- Literals and values are nominal and branded. Upstream has no nominal types. The reason is the owner's decision.

## Rejected alternatives

Each of these delegates a check of an iso literal to the host's type checker, so its answer depends on the host language. The owner's decision in "The reason for the design" excludes all three.

- #1180's TypeScript check of a literal against the parameter entity's backing type (`ArgumentMismatch` and `CheckedArguments` in the generated `iso.ts`). This doc deletes it.
- Literal constructors that call host functions, such as a generated `Cursor("abc")` call in TypeScript that the host compiler type-checks against the constructor's signature.
- Running the TypeScript checker as a library from the compiler, and asking it whether a literal's TypeScript type is assignable to the parameter's type.

## What the user writes and sees

```ts
// from a project's source file
export const Cursor = iso(`entity Cursor(String)`);
export const Compact = iso(`entity Compact()`);
export const Full = iso(`entity Full()`);
export const Point = iso(`entity Point { x: Int, y: Int }`);

export const presidentsAfter = iso(`
  field Root.presidentsAfter(after: Cursor, size: Compact | Full) to President
`)(({ parameters: [after, size] }) => {
  // after: Cursor__self_type, which is a string at run time
  // size: 'Compact' | 'Full'
  return fetchPage(after, size === 'Compact' ? 10 : 50);
});

export const endCursor = iso(`
  field Page.endCursor to Cursor
`)(({ self }) => applyDirectly(Cursor(self.endCursor), Cursor(self.endCursor)));
```

- `Cursor` is the identity function at run time, typed `(value: string) => Cursor__self_type`. `Compact` is the string `'Compact'`, typed `'Compact'`. `Point` is typed `(value: { readonly x: number; readonly y: number }) => Point__self_type`.
- A host value of a shaped entity is made with its constructor. `Cursor("abc")` type-checks as a `Cursor`, and `"abc"` does not.

The compiler reports each of these at the value, in the editor and in `isograph compile`:

```text
// from a project's source file, each selection in field Root.Page, with the error that the compiler reports at the underlined value
presidentsAfter("abc", Compact())
                ^^^^^  `Root.Page` passes `"abc"` to `Root.presidentsAfter` at a position of type `Cursor`.
presidentsAfter(Cursor(1), Compact())
                       ^   `Root.Page` passes `1` to `Root.presidentsAfter` at a position of type `String`.
presidentsAfter(Cursor("abc"), Small())
                               ^^^^^^^  `Root.Page` passes `Small()` to `Root.presidentsAfter` at a position of type `Compact | Full`.
presidentsAfter(Cursor { value: "abc" }, Compact())
                ^^^^^^^^^^^^^^^^^^^^^^^  `Cursor` wraps one value, so a value of it is written `Cursor(<value>)`.
plot(Point { x: 1 })
     ^^^^^^^^^^^^^^  `Point` declares the key `y`, and this literal does not write it.
plot({ x: 1, y: 2 })
     ^^^^^^^^^^^^^^  An object literal names its entity, as in `Point { x: 1, y: 2 }`.
clockAt(1)
        ^  `Root.Page` passes `1` to `Root.clockAt` at a position of type `Clock`.
```

```text
// from a project's source file, with field Root.Outer(s: String) { presidentsAfter(s, Compact()) }
presidentsAfter(s, Compact())
                ^  `Root.Outer` passes the variable `s`, of type `String`, to `Root.presidentsAfter` at a position of type `Cursor`.
presidentsAfter(Cursor(s), Compact())
                (no error: `Cursor(s)` converts a `String` explicitly)
```

Hover, go-to-definition and find-references work on the name in `Cursor("abc")` and `Point { ... }`, which resolve to the entity. Semantic tokens give that name the token type `type`.

## The model

### Kinds of entity

```text
// from a project's source file, one declaration of each kind
export const Clock = iso(`entity Clock`)<Date>();         opaque: the compiler never reads Date
export const Compact = iso(`entity Compact()`);           unit
export const Cursor = iso(`entity Cursor(String)`);       wrapper of String
export const Path = iso(`entity Path { parent: Option<Path> }`); record
String, Int, Boolean                                      built-in, no declaration
```

- A wrapper's payload and a record's key are written with the type grammar of iso-type-annotations.md, with `Option<T>` in place of `| Null`: a union of names, `Array<T>` and `Option<T>`, where `Array` and `Option` are the only names that take type arguments. `entity User { friends: Array<String>, nickname: Option<String> }` and `entity P(Array<P> | String)` are shapes.
- A shape recurses only through a name. `entity Path { parent: Option<Path> }` is valid. A wrapper whose payload reaches the wrapper itself through wrapper payloads alone, such as `entity P(P | String)` or `entity A(B)` with `entity B(A)`, is a validation error, because TypeScript rejects its self type: `tsc` 5.6.3 reports TS2456 "Type alias 'P' circularly references itself" for `type P = Branded<'P', P | string>`. A record or `Array` between the two breaks the cycle: `type P = Branded<'P', ReadonlyArray<P> | string>` compiles.
- `Array` is a built-in structural type, not a declared nominal wrapper. The list literal `["a", "b"]` fits `Array<String>` with no name. The owner's ruling that a wrapper's name is never omitted does not cover `Array`.
- A built-in entity's values are written without a name: `"text"` is a `String`, `1` is an `Int`, `true` is a `Boolean`. A built-in is a structural primitive, so the ruling on wrappers does not cover it either. The parser has no float literal (`a_float_is_not_a_value`, `crates/isograph_parser/src/arguments.rs:974`), so there is no built-in `Float`.
- `Option<T>` is structural, as `Array` is. `null` is its absent value, and a value that fits `T` also fits `Option<T>` with no `Some(...)` around it (open question E17). The ruling on wrappers covers declared nominal wrappers and not `Option`. `Option<T>` is erased: TypeScript writes `T | null`, and a Swift host would write `T?`. `Option<Option<T>>` cannot be represented under that encoding, because `Some(None)` and `None` are both `null`, so it is an error at the declaration that writes it (open question E18).

### Values and literals

```text
// from crates/isograph_parser/src/arguments.rs, the grammar of a value after this doc
value       = variable | string | integer | "true" | "false" | "null"
            | object | list | constructed | record ;
constructed = name , "(" , [ value ] , ")" ;
record      = name , object ;
object      = "{" , [ name , ":" , value , { separator , name , ":" , value } ] , "}" ;
list        = "[" , [ value , { separator , value } ] , "]" ;
```

- `Compact()` is a unit's value. `Cursor("abc")` is a wrapper's value. `Point { x: 1, y: 2 }` is a record's value.
- An identifier followed by a parenthesis group or a brace group is the name of a constructed value or a record literal. Any other identifier in value position is a variable, `true`, `false` or `null`, as today.
- The parser records the arguments of `Name(...)` as an argument list. A constructed value with two or more arguments is a reader selection set error and a validation error at the list ("Validate on demand": the parse records the structure, and the reader that builds `WrittenArgumentValue` rejects it).

### The check

A value fills a position whose type is a union of members (`Wrapper<EntityName>`). The check selects the candidate members by the form of the value, then checks the value against them.

- A variable fits when its declared type fits the position's type: every member of the variable's type is a member of the position's type, where `Array<S>` is a member of `Array<E>` when `S` fits `E`. A `T` fits `Option<T>`, and an `Option<T>` does not fit `T`. This is upstream's relation (`isograph/crates/isograph_schema/src/validate_argument_types.rs:54`), where "a nullable value does not fill a non-null position". A `String` variable does not fit `Cursor`, because types are nominal.
- A string literal fits a position whose type has the member `String`. An integer literal needs `Int`, and `true` and `false` need `Boolean`. `null` fits `Option<T>` and nothing else. Against `Option<T>`, any other value is checked against `T`.
- A list literal fits a position whose type has an `Array<T>` member, and each item is checked against `T`. With two `Array` members the list fits when the items fit one of them.
- `Name()`, `Name(value)` and `Name { ... }` fit a position whose type has the member `Name`. The literal is then checked against `Name`'s shape: `Name()` needs a unit, `Name(value)` needs a wrapper and `value` is checked against the payload type, and `Name { ... }` needs a record, writes exactly its keys, and each entry is checked against the key's type.
- An anonymous object literal `{ ... }` fits no position (held option of E1).
- An opaque entity accepts no literal. A variable of that entity's type fits.
- Host-supplied values (an entrypoint's arguments and a loadable selection's missing arguments) are checked by TypeScript against the generated parameter types, as today.

The check runs over every declared field's selection set, at any depth, and not only over the selections that a plan reaches. Upstream does the same (`isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:38`), and so did #1180's TypeScript check. It lives in a memo keyed by the declared field, `argument_type_errors(db, client, entity, selectable)`, because the question it answers ("do the arguments that this field's selections pass fit?") is determined by that field's declaration and the declarations that it reads. Per pico.md's "Memos are keyed by the narrowest input that determines the result", the key is the field and not the file or the client's whole schema. Its readers are `compiler_errors_in_file`, which the editor's diagnostics and `isograph compile` read. The planner does not read it. `isograph compile` writes no artifacts while any compiler error stands (`crates/isograph_cli/src/compile.rs:56`), so a plan is never written for a literal that does not type-check.

### Erasure

- `Compact()` is the string `"Compact"` in the plan and at run time. Two different units erase to two different strings, so a union of units is distinguishable at run time, and a field's function narrows `'Compact' | 'Full'` with its own code.
- `Cursor("abc")` is `"abc"`, and `Point { x: 1, y: 2 }` is `{ x: 1, y: 2 }`. A wrapper and a record erase to their payload. A union of two wrappers or records is not distinguishable at run time. Discrimination of those stays the `@discriminated` type guards of iso-type-annotations.md (U1).
- Two literals that erase to the same value have the same record plan key. `names.rs` hashes the erased `ArgumentValue<PlanVariable>`.

### Generics

`Result<T, E>` is an opaque generic entity exactly as generic-entities.md designs it: a TypeScript backing `ResultBacking<T, E>` that is a tagged union, declared with a generic function type and applied with an instantiation expression. Shapes do not change that. A parameter of type `Result<User, LoginError>` accepts only variables, because `Result` is opaque. Where generic-entities.md prints a type argument as `typeof <E>__entity`, it prints the self type of this doc instead (`Cursor__self_type`, `'Compact'`, `string`). A shaped generic entity, such as `entity Pair<A, B> { first: A, second: B }` or a `Result` written as a literal, is open question E8 and is not designed here.

## Parser types

### Entity declarations

```text
// from crates/isograph_parser/src/parse_iso_literal.rs, the grammar of an entity declaration after this doc
entity-declaration = "entity" , name , [ shape ] , [ directives ] ;
shape              = "(" , [ type ] , ")" | "{" , [ entry , { separator , entry } , [ separator ] ] , "}" ;
entry              = name , ":" , type ;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub shape: Option<WithSpan<EntityShapeDeclaration>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

```rust
// from crates/isograph_parser/src/entity_shape.rs, a new file
/// The shape after the name of an `entity` literal.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum EntityShapeDeclaration {
    /// `()` or `(String)`.
    Payload(PayloadList),
    /// `{ name: String }`.
    Record(RecordShapeDeclaration),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityShapeDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct PayloadList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<PayloadType, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = PayloadTypeSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct PayloadType(
    #[resolve_field]
    #[parent_variant(PayloadType)]
    pub WithSpan<TypeAnnotation>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityShapeDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordShapeDeclaration(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<RecordShapeEntry, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = RecordShapeEntrySlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordShapeEntry {
    #[resolve_field]
    #[parent_variant(RecordShapeEntry)]
    pub key: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    #[parent_variant(RecordShapeEntry)]
    pub type_: WithSpan<TypeAnnotation>,
}

pub type EntityShapeDeclarationPath<'a> =
    PositionResolutionPath<&'a EntityShapeDeclaration, EntityDeclarationPath<'a>>;

pub type PayloadListPath<'a> =
    PositionResolutionPath<&'a PayloadList, EntityShapeDeclarationPath<'a>>;

pub type PayloadTypeSlotPath<'a> =
    PositionResolutionPath<&'a Slot<PayloadType, UnparsedChunkItems>, PayloadListPath<'a>>;

pub type PayloadTypePath<'a> = PositionResolutionPath<&'a PayloadType, PayloadTypeSlotPath<'a>>;

pub type RecordShapeDeclarationPath<'a> =
    PositionResolutionPath<&'a RecordShapeDeclaration, EntityShapeDeclarationPath<'a>>;

pub type RecordShapeEntrySlotPath<'a> = PositionResolutionPath<
    &'a Slot<RecordShapeEntry, UnparsedChunkItems>,
    RecordShapeDeclarationPath<'a>,
>;

pub type RecordShapeEntryPath<'a> =
    PositionResolutionPath<&'a RecordShapeEntry, RecordShapeEntrySlotPath<'a>>;
```

- `TypeAnnotation` is the type of iso-type-annotations.md's change 2. Its parent enum `TypeAnnotationParent` gains `PayloadType(Box<PayloadTypePath<'a>>)` and `RecordShapeEntry(Box<RecordShapeEntryPath<'a>>)`.
- `ValueKeyNameWrapper` (`crates/isograph_parser/src/arguments.rs:109`) has the parent type `ObjectEntryPath<'a>` today. It becomes the enum `ValueKeyNameWrapperParent<'a>` with `ObjectEntry(ObjectEntryPath<'a>)` and `RecordShapeEntry(RecordShapeEntryPath<'a>)`.
- `Slot` gains `(<PayloadType, UnparsedChunkItems>, PayloadListPath<'a>)` and `(<RecordShapeEntry, UnparsedChunkItems>, RecordShapeDeclarationPath<'a>)` in its `pins` list (`crates/isograph_parser/src/chunk.rs:211`). `UnparsedChunkItemsParent` gains `PayloadList(PayloadListPath<'a>)`, `PayloadTypeSlot(PayloadTypeSlotPath<'a>)`, `RecordShapeDeclaration(RecordShapeDeclarationPath<'a>)` and `RecordShapeEntrySlot(RecordShapeEntrySlotPath<'a>)`.
- `IsographResolutionNode` gains `EntityShapeDeclaration`, `PayloadList`, `PayloadType`, `#[from] PayloadTypeSlot`, `RecordShapeDeclaration`, `RecordShapeEntry` and `#[from] RecordShapeEntrySlot`, each over its path.
- The parser records the number of payload types as written. The compiler reads it: `()` is a unit, `(T)` is a wrapper, and two or more is `ShapeError::PayloadArity`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let directive_set = consume_directives(cursor)?;
    cursor.consume_line_breaks();
    EntityDeclaration {
        name: name.interned().map(EntityNameWrapper),
        directive_set,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after this change
fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let shape = consume_entity_shape(cursor);
    let directive_set = consume_directives(cursor)?;
    cursor.consume_line_breaks();
    EntityDeclaration {
        name: name.interned().map(EntityNameWrapper),
        shape,
        directive_set,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/entity_shape.rs, a new file
pub(crate) fn consume_entity_shape(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<EntityShapeDeclaration>> {
    if let Some(payload) = cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            PayloadList(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                parse_payload_type,
            ))
        },
    ) {
        return payload.map(EntityShapeDeclaration::Payload).wrap_some();
    }
    cursor
        .consume_group_if(
            BracketKind::Brace,
            IsographSemanticToken::Brace,
            |cursor, children| {
                RecordShapeDeclaration(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Brace),
                    parse_record_shape_entry,
                ))
            },
        )
        .map(|record| record.map(EntityShapeDeclaration::Record))
}

fn parse_payload_type(cursor: &mut ItemCursor<'_>) -> Result<PayloadType, WithSpan<AstError>> {
    PayloadType(parse_type_annotation(cursor)?).wrap_ok()
}

fn parse_record_shape_entry(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordShapeEntry, WithSpan<AstError>> {
    let (key, type_) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::ObjectKey,
                Expectation::RecordShapeEntry,
            )
        },
        parse_type_annotation,
    )?;
    RecordShapeEntry {
        key: key.map(ValueKeyNameWrapper),
        type_,
    }
    .wrap_ok()
}
```

`Expectation` gains `RecordShapeEntry`, printed "an entry of a record, like 'name: String'".

### Values

```rust
// from crates/isograph_parser/src/arguments.rs
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Boolean(BooleanValue),
    Null(NullValue),
    Object(ObjectLiteral),
    List(ListLiteral),
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Boolean(BooleanValue),
    Null(NullValue),
    Object(#[parent_variant(Value)] ObjectLiteral),
    List(ListLiteral),
    Constructed(ConstructedValue),
    Record(RecordLiteral),
}

/// `Cursor("abc")` or `Compact()`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ConstructedValue {
    #[resolve_field]
    #[parent_variant(ConstructedValue)]
    pub entity: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(ConstructedValue)]
    pub arguments: WithSpan<ArgumentList>,
}

/// `Point { x: 1, y: 2 }`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordLiteral {
    #[resolve_field]
    #[parent_variant(RecordLiteral)]
    pub entity: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(RecordLiteral)]
    pub entries: WithSpan<ObjectLiteral>,
}

#[derive(Debug)]
pub enum ObjectLiteralParent<'a> {
    Value(NonConstantValueParent<'a>),
    RecordLiteral(RecordLiteralPath<'a>),
}

pub type ConstructedValuePath<'a> =
    PositionResolutionPath<&'a ConstructedValue, NonConstantValueParent<'a>>;

pub type RecordLiteralPath<'a> =
    PositionResolutionPath<&'a RecordLiteral, NonConstantValueParent<'a>>;
```

- `ObjectLiteral`'s `parent_type` changes from `NonConstantValueParent<'a>` to `ObjectLiteralParent<'a>`, and `ObjectLiteralPath` changes with it.
- `ArgumentListParent` gains `ConstructedValue(ConstructedValuePath<'a>)`. The arguments of `Cursor("abc")` are an `ArgumentList` of `Argument`s, so every value inside resolves, highlights and formats as a selection's argument does.
- `EntityNameWrapperParent` (`crates/isograph_parser/src/parse_iso_literal.rs:95`) gains `ConstructedValue(ConstructedValuePath<'a>)` and `RecordLiteral(RecordLiteralPath<'a>)`. The name is a resolve leaf, and `entity_or_selectable_of_node` (`crates/isograph_lsp/src/entity_or_selectable.rs:37`) already maps every `EntityNameWrapper` to `entity_named`, so hover and go-to-definition need no change.
- `IsographResolutionNode` gains `ConstructedValue(ConstructedValuePath<'a>)` and `RecordLiteral(RecordLiteralPath<'a>)`. The exhaustive matches in `crates/isograph_lsp/src/entity_or_selectable.rs` and `crates/isograph_lsp/src/completion.rs` list them, and the shape nodes, in the arm that returns `None`.
- The name is recorded as `IsographSemanticToken::Type(DeclarationOrReference::Reference)`, which the editor maps to the LSP type `type` (#1199).

```rust
// from crates/isograph_parser/src/arguments.rs, parse_non_constant_value
        match cursor.peek().map(|peek| peek.view().item.reference()) {
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral,
            ))) => {
                return NonConstantValue::String(parse_string_literal(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::IntegerLiteral,
            ))) => {
                return NonConstantValue::Integer(parse_integer_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::Identifier,
            ))) => {
                return parse_identifier_value(cursor);
            }
            Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
                return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
            }
            _ => {}
        }
```

```rust
// from crates/isograph_parser/src/arguments.rs, parse_non_constant_value, after this change
        match cursor.peek().map(|peek| peek.view().item.reference()) {
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral,
            ))) => {
                return NonConstantValue::String(parse_string_literal(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::IntegerLiteral,
            ))) => {
                return NonConstantValue::Integer(parse_integer_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::Identifier,
            ))) => {
                return match cursor.peek_kind_after_next() {
                    Some(ChunkContentItem::Group(group))
                        if group.opening.item.0 == BracketKind::Parenthesis =>
                    {
                        NonConstantValue::Constructed(parse_constructed_value(cursor)?).wrap_ok()
                    }
                    Some(ChunkContentItem::Group(group))
                        if group.opening.item.0 == BracketKind::Brace =>
                    {
                        NonConstantValue::Record(parse_record_literal(cursor)?).wrap_ok()
                    }
                    _ => parse_identifier_value(cursor),
                };
            }
            Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
                return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
            }
            _ => {}
        }
```

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_object_literal(cursor: &mut ItemCursor<'_>) -> Result<ObjectLiteral, WithSpan<AstError>> {
    let object = cursor
        .require_group(
            BracketKind::Brace,
            IsographSemanticToken::Brace,
            |cursor, children| {
                ObjectLiteral(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Brace),
                    parse_object_entry,
                ))
            },
        )
        .map_err(|()| cursor.expected(Expectation::Value))?;
    object.item.wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
fn parse_object_literal(cursor: &mut ItemCursor<'_>) -> Result<ObjectLiteral, WithSpan<AstError>> {
    require_object_literal(cursor)
        .map(|object| object.item)
        .map_err(|()| cursor.expected(Expectation::Value))
}

fn require_object_literal(cursor: &mut ItemCursor<'_>) -> Result<WithSpan<ObjectLiteral>, ()> {
    cursor.require_group(
        BracketKind::Brace,
        IsographSemanticToken::Brace,
        |cursor, children| {
            ObjectLiteral(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Brace),
                parse_object_entry,
            ))
        },
    )
}

fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<ConstructedValue, WithSpan<AstError>> {
    let entity = require_interned_identifier::<EntityName>(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::Value,
    )?
    .map(EntityNameWrapper);
    let arguments =
        consume_argument_list(cursor).ok_or_else(|| cursor.expected(Expectation::Value))?;
    ConstructedValue { entity, arguments }.wrap_ok()
}

fn parse_record_literal(cursor: &mut ItemCursor<'_>) -> Result<RecordLiteral, WithSpan<AstError>> {
    let entity = require_interned_identifier::<EntityName>(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::Value,
    )?
    .map(EntityNameWrapper);
    let entries = require_object_literal(cursor).map_err(|()| cursor.expected(Expectation::Value))?;
    RecordLiteral { entity, entries }.wrap_ok()
}
```

The `ok_or_else` in `parse_constructed_value` returns the expectation error and does not panic, although `peek_kind_after_next` already saw the group.

The formatter needs no change. It prints `Cursor("abc")` as it prints `president(1)` today, a parenthesis group with one item per line, and `entity Point { x: Int, y: Int }` as it prints a selection set, one entry per line.

## Compiler types

### Types

This doc uses iso-type-annotations.md's `Wrapper<EntityName>` for a parameter's type, a payload type and a key's type, with D4 reversed by the owner: absence is `Option<T>`, `Null` is not a type, and T2 (whether `Null` is an entity) no longer arises. `WrapperVariant` has no `Null` variant, `Wrapper` gains `Option`, and `TypeName::Null` becomes `TypeName::Option`.

```rust
// from crates/isograph_compiler/src/wrapper.rs, after iso-type-annotations.md's change 2 and this doc
/// A type in an iso literal. `List` is `Array<W>`, `Option` is `Option<W>`
/// and `Union` is `W | ...`. A type with one member is not a `Union`. The
/// type inside `Option` is not an `Option`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wrapper<T> {
    Inner(T),
    List(Box<Wrapper<T>>),
    Option(Box<Wrapper<T>>),
    Union(UnionWrapper<T>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UnionWrapper<T>(pub Vec<WrapperVariant<T>>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WrapperVariant<T> {
    Inner(T),
    List(Box<Wrapper<T>>),
}

/// A member of a type.
#[derive(Clone, Copy, Debug)]
pub enum WrapperVariantRef<'a, T> {
    Inner(&'a T),
    List(&'a Wrapper<T>),
    Option(&'a Wrapper<T>),
}

impl<T> Wrapper<T> {
    /// The members of the type: the type itself for `Inner`, `List` and
    /// `Option`, and each variant for `Union`.
    pub fn variants(&self) -> impl Iterator<Item = WrapperVariantRef<'_, T>> {
        let (single, union) = match self {
            Wrapper::Inner(inner) => (WrapperVariantRef::Inner(inner).wrap_some(), [].as_slice()),
            Wrapper::List(item) => (WrapperVariantRef::List(item).wrap_some(), [].as_slice()),
            Wrapper::Option(item) => (WrapperVariantRef::Option(item).wrap_some(), [].as_slice()),
            Wrapper::Union(union) => (None, union.0.as_slice()),
        };
        single
            .into_iter()
            .chain(union.iter().map(|variant| match variant {
                WrapperVariant::Inner(inner) => WrapperVariantRef::Inner(inner),
                WrapperVariant::List(item) => WrapperVariantRef::List(item),
            }))
    }
}
```

- `wrapper_of_type_annotation` and `print_type` are iso-type-annotations.md's, with each `Null` arm replaced by an `Option` arm. `Option` takes exactly one type argument, as `Array` does, and `wrapper_of_type_annotation` returns `Wrapper::Option` for it.
- `TypeAnnotationError` gains `NestedOption` ("`Option<Option<T>>` has no representation, because `None` and `Some(None)` are both `null`."), returned for `Option<T>` whose `T` converts to a `Wrapper::Option`, and `OptionInUnion` ("`Option` is not a member of a union. Write `Option<A | B>`."), returned for a union member that is `Option<T>`. Both are reported at the declaration that writes the type, as the other `TypeAnnotationError`s are.
- `ReservedEntityName` covers `Array` and `Option`. `Null` is an ordinary name, and a project may declare an entity named `Null`.
- `ArgumentDefinition.type_` is `Wrapper<EntityName>`, as iso-type-annotations.md's section "Order relative to positional arguments" states.

### Built-in entities

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: DefinitionLocation,
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: EntityDefinition,
}

/// Where an entity is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityDefinition {
    /// An `entity` literal.
    Declared(DefinitionLocation),
    /// The compiler defines the entity, and it has no location.
    BuiltIn(BuiltInEntity),
}

/// An entity that the compiler defines. Its values are written without a
/// name: a string, an integer, and `true` or `false`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BuiltInEntity {
    String,
    Int,
    Boolean,
}

impl BuiltInEntity {
    pub fn of(name: EntityName) -> Option<BuiltInEntity> {
        match name.lookup() {
            "String" => BuiltInEntity::String.wrap_some(),
            "Int" => BuiltInEntity::Int.wrap_some(),
            "Boolean" => BuiltInEntity::Boolean.wrap_some(),
            _ => None,
        }
    }
}
```

- `source_entity_definitions` (`crates/isograph_compiler/src/schema.rs:297`) chains `BuiltInEntity::of(entity_name)` as an `Entity` with `EntityDefinition::BuiltIn` before the declarations. A project that declares `entity String` gets the duplicate definition error, as upstream's `insert_entity_into_schema_or_emit_multiple_definitions_diagnostic` reports.
- `EntityOrSelectable::definition` (`crates/isograph_lsp/src/entity_or_selectable.rs:17`) returns `Option<DefinitionLocation>`, `None` for a built-in entity. Go-to-definition on `String` returns no location. Find-references on `String` still lists the references.
- `entity_export` (`crates/typescript_artifacts/src/project.rs:24`) is read only for an opaque entity (the section "Generated TypeScript"), which is always `Declared`. It matches `EntityDefinition::BuiltIn` and returns the diagnostic "`{entity}` is defined by the compiler and has no export." This arm is reachable only through a caller that skips `value_type_of_entity`, and it returns an error instead of panicking.
- `declared_entity_names` is unchanged: it lists the `entity` literals, so `iso.ts` has no overload for a built-in entity.

### Shapes

```rust
// from crates/isograph_compiler/src/entity_shape.rs, a new file
/// What the compiler knows about the values of an entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntityShape {
    Declared(DeclaredShape),
    BuiltIn(BuiltInEntity),
}

/// The shape that an `entity` literal declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclaredShape {
    /// `entity Clock` with `<Date>()`. The compiler does not read the values.
    Opaque,
    /// `entity Compact()`. Its one value is `Compact()`, which is the string
    /// `"Compact"` at run time.
    Unit,
    /// `entity Cursor(String)`. A value is `Cursor(<payload>)`, which is the
    /// payload at run time.
    Wrapper(Wrapper<EntityName>),
    /// `entity Point { x: Int, y: Int }`.
    Record(RecordShape),
}

/// The type of each key of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordShape(pub BTreeMap<ValueKeyName, Wrapper<EntityName>>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ShapeError {
    #[error("{0}")]
    TypeAnnotation(TypeAnnotationError),
    #[error("A payload type of this entity did not parse.")]
    UnparsedPayload,
    #[error(
        "An entity wraps at most one type, and this declaration writes {0}. A record is written `entity Name {{ key: Type }}`."
    )]
    PayloadArity(usize),
    #[error("An entry of this record did not parse.")]
    UnparsedEntry,
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateKey(ValueKeyName),
}

/// The shape of `declaration`, or `Opaque` when it writes none.
pub fn shape_of_declaration(
    declaration: &EntityDeclaration,
) -> Result<DeclaredShape, WithSpan<ShapeError>> {
    let Some(shape) = declaration.shape.as_ref() else {
        return DeclaredShape::Opaque.wrap_ok();
    };
    match shape.item.reference() {
        EntityShapeDeclaration::Payload(payload) => {
            let types = every_item(payload.0.reference())
                .map_err(|_| ShapeError::UnparsedPayload.with_span(shape.location))?;
            match <[_; 1]>::try_from(types) {
                Ok([payload]) => DeclaredShape::Wrapper(
                    wrapper_of_type_annotation(payload.item.0.item.reference())
                        .map_err(|error| error.map(ShapeError::TypeAnnotation))?,
                ),
                Err(types) if types.is_empty() => DeclaredShape::Unit,
                Err(types) => {
                    return ShapeError::PayloadArity(types.len())
                        .with_span(shape.location)
                        .wrap_err();
                }
            }
            .wrap_ok()
        }
        EntityShapeDeclaration::Record(record) => every_item(record.0.reference())
            .map_err(|_| ShapeError::UnparsedEntry.with_span(shape.location))?
            .into_iter()
            .try_fold(BTreeMap::new(), |mut keys, entry| {
                let key = entry.item.key.reference();
                let type_ = wrapper_of_type_annotation(entry.item.type_.item.reference())
                    .map_err(|error| error.map(ShapeError::TypeAnnotation))?;
                vacant_entry_if_unique(&mut keys, key.item.0)
                    .map_err(|DuplicateKey(key_name)| {
                        ShapeError::DuplicateKey(key_name).with_span(key.location)
                    })?
                    .insert(type_);
                keys.wrap_ok()
            })
            .map(|keys| DeclaredShape::Record(RecordShape(keys))),
    }
}

/// The declaration of `entity`. `Err` when no literal or more than one
/// literal declares it.
#[memo]
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Result<EntityDeclaration, DefinitionsError>

/// The shape that the `entity` literal of `entity` declares.
#[memo]
pub fn declared_entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<DeclaredShape>

/// `BuiltIn` for an entity that the compiler defines, and the declared shape
/// otherwise. `Err` when the entity is not defined exactly once.
#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<EntityShape>
```

- `entity_declaration` has the form of `field_declaration` (`crates/isograph_compiler/src/field_declaration.rs:34`) over `IsoLiteralItem::Entity`.
- `declared_entity_shape` calls `entity_declaration`, maps its `DefinitionsError` with `entity_definition_diagnostic`, then calls `shape_of_declaration` and maps its error to a `Diagnostic` without a location. Validation reports the same error at its span.
- `entity_shape` matches `entity_named(...)?.definition`: `BuiltIn(built_in)` gives `EntityShape::BuiltIn(built_in)`, and `Declared(_)` gives `EntityShape::Declared(declared_entity_shape(...)?.clone())`.
- The `match <[_; 1]>::try_from(types)` has the form of `wrapper_variant_of_member`'s arity match in iso-type-annotations.md.

```rust
// from crates/isograph_compiler/src/entity_shape.rs, a new file
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{entity}` wraps itself{}. A wrapper reaches itself only through a record or `Array`.",
    wrapper_cycle_route_text(.route)
)]
pub struct WrapperCycleError {
    pub entity: EntityName,
    /// The wrappers after `entity` on the way back to `entity`, which is the
    /// last one.
    pub route: Vec<EntityName>,
}

/// `Err` when the payload type of `entity` reaches `entity` through the payload
/// types of wrappers alone.
#[memo]
pub fn wrapper_cycle<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Result<(), WrapperCycleError>
```

- `wrapper_cycle` walks a worklist of `(EntityName, Vec<EntityName>)`. It starts with the `Inner` members of `entity`'s payload. For each member whose `entity_shape` is `Declared(Wrapper(payload))`, it pushes the `Inner` members of `payload` with the route extended. A member equal to `entity` is the error. A member already visited, a `List` member, a record, a unit, an opaque entity, a built-in entity and a lookup `Err` end that branch. The worklist is a loop over mutable state, which AGENTS.md permits.
- `wrapper_cycle_route_text` has the form of `self_selection_route_text` (`crates/isograph_compiler/src/execution_plan.rs:229`) with " wraps" in place of " selects".
- Its reader is the validation of an entity declaration.

### Validation

- `item_validation_errors` (`crates/isograph_compiler/src/validation.rs:163`) reports for an entity declaration: `ValidationError::EntityShape(ShapeError)` at the error's span, from `shape_of_declaration`; `UnknownEntity` for each name in a payload type or a key's type that no entity defines, at the name, as iso-type-annotations.md does for a parameter's type; `ValidationError::WrapperCycle(WrapperCycleError)` at the declaration's name.
- `untyped_value_errors` (`crates/isograph_compiler/src/validation.rs:515`) gains two arms. A `Constructed` value with two or more parsed arguments is `ValidationError::ConstructorArity(ConstructorArityError)` at the argument list, and each argument is walked. A `Record` literal reports a duplicate key as an `Object` does today, and walks its entries.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{entity}(...)` writes {count} values. A value of an entity is written `{entity}(<value>)` for a wrapper and `{entity}()` for a unit."
)]
pub struct ConstructorArityError {
    pub entity: EntityName,
    pub count: usize,
}
```

### The written value and the plan value

`ArgumentValue<TVariable>` splits. The declaration selection set holds what the literal wrote, constructor names included. The composed selection set holds the erased value.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TVariable>(pub BTreeMap<SelectionName, ReaderSelection<TVariable>>);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TVariable> {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TValue>(pub BTreeMap<SelectionName, ReaderSelection<TValue>>);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TValue> {
    pub name: SelectableName,
    pub arguments: Vec<TValue>,
    pub selection_set: Option<ReaderSelectionSet<TValue>>,
}

/// A value as a selection writes it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WrittenArgumentValue {
    Variable(VariableName),
    String(StringLiteralValue),
    Integer(i64),
    Boolean(Boolean),
    Null,
    /// `{ x: 1 }`, an object literal without a name.
    Object(BTreeMap<ValueKeyName, WrittenArgumentValue>),
    List(Vec<WrittenArgumentValue>),
    /// `Compact()`
    Unit(EntityName),
    /// `Cursor("abc")`
    Wrapped(Box<WrappedArgumentValue>),
    /// `Point { x: 1, y: 2 }`
    Record(RecordArgumentValue),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WrappedArgumentValue {
    pub entity: EntityName,
    pub value: WrittenArgumentValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecordArgumentValue {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, WrittenArgumentValue>,
}
```

- `ArgumentValue<TVariable>` keeps its variants and its type parameter, and is the erased value. After this change it is instantiated with `PlanVariable` only (open question E14).
- The declaration selection set is `ReaderSelectionSet<WrittenArgumentValue>`, where it is `ReaderSelectionSet<VariableName>` today. The composed selection set is `ReaderSelectionSet<ArgumentValue<PlanVariable>>`, where it is `ReaderSelectionSet<PlanVariable>` today. `RecordPlanKey.nested_selection_sets` holds `MemoRef<ReaderSelectionSet<ArgumentValue<PlanVariable>>>`.
- `argument_value` (`crates/isograph_compiler/src/field_declaration.rs:272`) becomes `written_argument_value` and returns `WrittenArgumentValue`. A `Constructed` value with no parsed argument is `Unit`, with one is `Wrapped`, and with more is `ReaderSelectionSetError::ConstructorArity(ConstructorArityError)`, whose `Diagnostic` text is the error's text. A `Record` literal's entries go through `object_entries`, so a duplicate key is `DuplicateObjectKey` as for an object.
- `Ord` on `WrittenArgumentValue` orders the variants in declaration order. The order of selection sets under a field with `to` is taken from the composed selection set, whose `Ord` is unchanged.

### Erasure in composition

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn compose_value<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    place: ArgumentPlace<'_>,
    steps: &mut Vec<ValueStep>,
    value: &ArgumentValue<VariableName>,
    expected: Option<Expected>,
) -> Result<ArgumentValue<PlanVariable>, PlanError> {
    match value {
        ArgumentValue::Variable(name) => {
            let received = composition.received.get(name).ok_or_else(|| {
                place.error(
                    steps,
                    AddressedPlanError::UndeclaredVariable(UndeclaredVariableError {
                        field: composition.field,
                        variable: name.dereference(),
                    }),
                )
            })?;
            if let Some(expected) = expected
                && received.type_ != expected.type_
            {
                return place
                    .error(
                        steps,
                        AddressedPlanError::VariableTypeMismatch(
                            VariableTypeMismatch {
                                field: composition.field,
                                variable: name.dereference(),
                                variable_type: received.type_,
                                selected: expected.selected,
                                expected: expected.type_,
                            }
                            .boxed(),
                        ),
                    )
                    .wrap_err();
            }
            ArgumentValue::clone(received.value)
        }
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Integer(integer) => ArgumentValue::Integer(integer.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Null => ArgumentValue::Null,
        ArgumentValue::Object(entries) => ArgumentValue::Object(
            entries
                .iter()
                .map(|(key, entry)| {
                    steps.push(ValueStep::Entry(key.dereference()));
                    let composed = compose_value(composition, place, steps, entry, None);
                    steps.pop();
                    (key.dereference(), composed?).wrap_ok::<PlanError>()
                })
                .collect::<Result<BTreeMap<_, _>, _>>()?,
        ),
        ArgumentValue::List(items) => ArgumentValue::List(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    steps.push(ValueStep::Item(index));
                    let composed = compose_value(composition, place, steps, item, None);
                    steps.pop();
                    composed
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after this change
/// The erased value: a unit is its name as a string, and a wrapper and a record
/// are their payloads.
fn compose_value<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    place: ArgumentPlace<'_>,
    steps: &mut Vec<ValueStep>,
    value: &WrittenArgumentValue,
) -> Result<ArgumentValue<PlanVariable>, PlanError> {
    match value {
        WrittenArgumentValue::Variable(name) => {
            let received = composition.received.get(name).ok_or_else(|| {
                place.error(
                    steps,
                    AddressedPlanError::UndeclaredVariable(UndeclaredVariableError {
                        field: composition.field,
                        variable: name.dereference(),
                    }),
                )
            })?;
            ArgumentValue::clone(received)
        }
        WrittenArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        WrittenArgumentValue::Integer(integer) => ArgumentValue::Integer(integer.dereference()),
        WrittenArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        WrittenArgumentValue::Null => ArgumentValue::Null,
        WrittenArgumentValue::Object(entries) => {
            ArgumentValue::Object(compose_entries(composition, place, steps, entries)?)
        }
        WrittenArgumentValue::List(items) => ArgumentValue::List(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    steps.push(ValueStep::Item(index));
                    let composed = compose_value(composition, place, steps, item);
                    steps.pop();
                    composed
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        WrittenArgumentValue::Unit(entity) => {
            ArgumentValue::String(entity.unchecked_conversion())
        }
        WrittenArgumentValue::Wrapped(wrapped) => {
            steps.push(ValueStep::Wrapped);
            let composed = compose_value(composition, place, steps, wrapped.value.reference());
            steps.pop();
            return composed;
        }
        WrittenArgumentValue::Record(record) => ArgumentValue::Object(compose_entries(
            composition,
            place,
            steps,
            record.entries.reference(),
        )?),
    }
    .wrap_ok()
}

fn compose_entries<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    place: ArgumentPlace<'_>,
    steps: &mut Vec<ValueStep>,
    entries: &BTreeMap<ValueKeyName, WrittenArgumentValue>,
) -> Result<BTreeMap<ValueKeyName, ArgumentValue<PlanVariable>>, PlanError> {
    entries
        .iter()
        .map(|(key, entry)| {
            steps.push(ValueStep::Entry(key.dereference()));
            let composed = compose_value(composition, place, steps, entry);
            steps.pop();
            (key.dereference(), composed?).wrap_ok::<PlanError>()
        })
        .collect()
}
```

- `Composition.received` becomes `BTreeMap<VariableName, &'a ArgumentValue<PlanVariable>>`. `Received`, `VariableCheck`, `Callee`, `Expected`, `first_variable`'s use in `compose_selection` and `selection_set_first_variable` are deleted, because composition no longer compares types. `compose_selection` no longer reads `field_argument_definitions` or `declared_field`.
- `composed_selection_set`'s doc comment loses the sentence about the declared type of a variable.
- `AddressedPlanError::VariableTypeMismatch` is deleted. `VariableTypeMismatch` moves to `argument_types.rs`.
- `ValueStep` gains `Wrapped`, the payload of a constructed value. `value_at_step` (`crates/isograph_compiler/src/plan_error.rs:214`) maps `(Constructed(value), Wrapped)` to the first parsed argument of `value.arguments`, and `(Record(record), Entry(key))` to the entry of `record.entries` with that key.

### The check

```rust
// from crates/isograph_compiler/src/argument_types.rs, a new file
/// Every error of the arguments that the selections of the declaration
/// selection set of `field entity.selectable` pass, at any depth.
#[memo]
pub fn argument_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Vec<ArgumentTypeError>

/// Each addressed error of `argument_type_errors` of each field that `path`
/// declares, with the span of its address.
#[memo]
pub fn argument_type_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedArgumentTypeError>>

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error, derive_more::From)]
pub enum ArgumentTypeError {
    /// Shown at its address.
    #[error("{}", .0.item)]
    #[from(skip)]
    Addressed(Box<WithAddress<AddressedArgumentTypeError>>),
    /// A declaration that the check reads has an error, which that
    /// declaration's parse or validation reports at its own span.
    #[error("{0}")]
    InvalidDeclaration(InvalidDeclarationError),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum AddressedArgumentTypeError {
    #[error("{0}")]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    #[error("{0}")]
    LiteralTypeMismatch(Box<LiteralTypeMismatch>),
    #[error("{0}")]
    ConstructorShapeMismatch(ConstructorShapeMismatch),
    #[error("`{}` declares the key `{}`, and this literal does not write it.", .0.entity, .0.key)]
    MissingRecordKey(RecordKey),
    #[error("`{}` declares no key `{}`.", .0.entity, .0.key)]
    UnknownRecordKey(RecordKey),
    #[error("An object literal names its entity, as in `Point {{ x: 1, y: 2 }}`.")]
    UnnamedObject,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{}`, to `{selected}` at a position of type `{}`.",
    printed_type(.variable_type),
    printed_type(.expected)
)]
pub struct VariableTypeMismatch {
    pub field: SelectableKey,
    pub variable: VariableName,
    pub variable_type: Wrapper<EntityName>,
    pub selected: SelectableKey,
    pub expected: Wrapper<EntityName>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` passes `{}` to `{selected}` at a position of type `{}`.",
    printed_value(.value),
    printed_type(.expected)
)]
pub struct LiteralTypeMismatch {
    pub field: SelectableKey,
    pub value: WrittenArgumentValue,
    pub selected: SelectableKey,
    pub expected: Wrapper<EntityName>,
}

/// A constructed value or a record literal whose form does not match the
/// shape of the entity that it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ConstructorShapeMismatch {
    #[error("`{0}` takes no payload, so its value is written `{0}()`.")]
    Unit(EntityName),
    #[error("`{0}` wraps one value, so a value of it is written `{0}(<value>)`.")]
    Wrapper(EntityName),
    #[error("`{0}` is a record, so a value of it is written `{0} {{ <key>: <value> }}`.")]
    Record(EntityName),
    #[error(
        "`{0}` is declared without a shape, so no literal is a value of it. A selection passes a variable of type `{0}`."
    )]
    Opaque(EntityName),
    #[error(
        "`{0}` is defined by the compiler, and its values are written without a name, as `\"text\"`, `1` or `true`."
    )]
    BuiltIn(EntityName),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RecordKey {
    pub entity: EntityName,
    pub key: ValueKeyName,
}
```

```rust
// from crates/isograph_compiler/src/argument_types.rs, a new file
/// The field whose declaration selection set is checked, and the declared
/// type of each of its variables.
struct Check<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    variables: BTreeMap<VariableName, &'a Wrapper<EntityName>>,
}

/// `parents` holds the alias of each selection that holds `selection_set`,
/// outermost first.
fn check_selection_set<TProfile: CompilationProfile>(
    check: &Check<'_, TProfile>,
    entity: EntityName,
    parents: &mut Vec<SelectionName>,
    selection_set: &ReaderSelectionSet<WrittenArgumentValue>,
    errors: &mut Vec<ArgumentTypeError>,
)

fn check_selection<TProfile: CompilationProfile>(
    check: &Check<'_, TProfile>,
    entity: EntityName,
    parents: &mut Vec<SelectionName>,
    alias: SelectionName,
    selection: &ReaderSelection<WrittenArgumentValue>,
    errors: &mut Vec<ArgumentTypeError>,
)

/// `steps` holds the steps from the argument of `place` to `value`.
fn check_value<TProfile: CompilationProfile>(
    check: &Check<'_, TProfile>,
    position: Position<'_>,
    steps: &mut Vec<ValueStep>,
    value: &WrittenArgumentValue,
    expected: &Wrapper<EntityName>,
    errors: &mut Vec<ArgumentTypeError>,
)

/// The argument of a selection, and the field that the selection selects.
#[derive(Clone, Copy)]
struct Position<'a> {
    place: ArgumentPlace<'a>,
    selected: SelectableKey,
}

/// Whether a value of type `supplied` is a value of type `expected`: every
/// member of `supplied` is a member of `expected`.
pub(crate) fn type_fits(supplied: &Wrapper<EntityName>, expected: &Wrapper<EntityName>) -> bool {
    supplied
        .variants()
        .all(|member| expected.variants().any(|candidate| member_fits(member, candidate)))
}

fn member_fits(
    supplied: WrapperVariantRef<'_, EntityName>,
    expected: WrapperVariantRef<'_, EntityName>,
) -> bool {
    match (supplied, expected) {
        (WrapperVariantRef::Inner(supplied), WrapperVariantRef::Inner(expected)) => {
            supplied == expected
        }
        (WrapperVariantRef::List(supplied), WrapperVariantRef::List(expected))
        | (WrapperVariantRef::Option(supplied), WrapperVariantRef::Option(expected)) => {
            type_fits(supplied, expected)
        }
        (WrapperVariantRef::Inner(_) | WrapperVariantRef::List(_), WrapperVariantRef::Option(expected)) => {
            expected.variants().any(|candidate| member_fits(supplied, candidate))
        }
        (WrapperVariantRef::Option(_), WrapperVariantRef::Inner(_) | WrapperVariantRef::List(_))
        | (WrapperVariantRef::Inner(_), WrapperVariantRef::List(_))
        | (WrapperVariantRef::List(_), WrapperVariantRef::Inner(_)) => false,
    }
}

/// Prints a value in the syntax of an iso literal.
pub fn print_value(value: &WrittenArgumentValue, out: &mut String)

fn printed_value(value: &WrittenArgumentValue) -> String

fn printed_type(type_: &Wrapper<EntityName>) -> String
```

- `argument_type_errors` reads `field_argument_definitions` of the field and builds `Check.variables` from it. Its `Err` is one `InvalidDeclaration(InvalidDeclarationError::Lookup(...))` and nothing else. It reads `selectable_reader_selection_set` of the field the same way. It calls `check_selection_set` on `entity` with empty `parents`.
- `check_selection` reads `field_argument_definitions` of the selected field when the selection passes an argument, and zips the arguments with the definitions, so a count mismatch stays validation's error. Each argument is `check_value` against its definition's `type_`. A nested selection set is checked on `selection_set_target` of the selected field. Each lookup `Err` is pushed as `InvalidDeclaration` and ends that branch, and the siblings are still checked.
- `check_value` follows the section "The check" of "The model". A variable that `Check.variables` does not hold is skipped, because the planner reports `UndeclaredVariable` and validation reports nothing for it. For a list literal against two or more `Array` members, it checks the items against each member into a separate `Vec` and keeps the first member with no error. Against `Option<T>`, `null` fits and any other value is checked against `T` with no step added, because `Option` is erased. For `Unit`, `Wrapped` and `Record` it reads `entity_shape` of the named entity only after it has found that entity among the members, so an unknown name is a `LiteralTypeMismatch`.
- `print_value` is `write_value` (`crates/typescript_artifacts/src/iso.rs:312`) moved to the compiler, with three arms added: `Unit(e)` prints `e()`, `Wrapped(w)` prints `e(` then the value then `)`, and `Record(r)` prints `e ` then the entries as an object. `write_separated` moves with it.
- `printed_type` calls iso-type-annotations.md's `print_type`.
- `ArgumentPlace` moves from `execution_plan.rs` to `plan_error.rs` and gains `fn address(self, steps: &[ValueStep]) -> PlanErrorAddress`. `ArgumentPlace::error` calls it.
- `argument_type_errors_in_file` lists the selectable declarations of `parsed_iso_literals_in_file(db, client, path)`, calls `argument_type_errors` for each, and keeps each `Addressed` error with the span of `address_span`. `addressed_error_in_file` (`crates/isograph_compiler/src/plan_error.rs:122`) becomes generic over the error type so that both readers use it.

```rust
// from crates/isograph_compiler/src/compiler_errors.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CompilerError<THostError: std::fmt::Display> {
    #[error("{0}")]
    Parse(ParseError),
    #[error("{0}")]
    Host(THostError),
    #[error("{0}")]
    Validation(ValidationError),
    #[error("{0}")]
    Plan(AddressedPlanError),
    #[error("{0}")]
    ArgumentType(AddressedArgumentTypeError),
}
```

`compiler_errors_in_file` chains `argument_type_errors_in_file(db, client, path)` after the plan errors.

### Directive arguments

`ValueDeserializer` (`crates/isograph_compiler/src/directive_set.rs:139`) rejects an object and a list today. It rejects the two new forms the same way, because no directive takes an entity's value.

```rust
// from crates/isograph_compiler/src/directive_set.rs, after this change, the arms added to ValueDeserializer::deserialize_any
            NonConstantValue::Constructed(_) => DeserializationError::custom(
                "A directive argument cannot be the value of an entity, such as `Name(...)`.",
            )
            .wrap_err(),
            NonConstantValue::Record(_) => {
                DeserializationError::custom("A directive argument cannot be a record.").wrap_err()
            }
```

### References

`selection_references` (`crates/isograph_compiler/src/references.rs:128`) adds an entity reference for the name of each `Constructed` value and `Record` literal in the selection's arguments, at any depth, with `entity_reference`. The validation of an entity declaration adds a reference for each name in its shape's types, as `type_annotation_references` does for a parameter's type.

## Generated TypeScript

### Runtime types

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
declare const nominalBrand: unique symbol;

/**
 * A value of the entity named `TName` whose payload is `TPayload`. A value of
 * another entity with the same payload is not assignable to it.
 */
export type Branded<TName extends string, TPayload> = TPayload & {
  readonly [nominalBrand]: TName;
};

/**
 * The type of `iso` for an entity declared with a payload or a record: the
 * identity function from the payload to the entity's self type.
 */
export type ShapedEntity<TSelf, TPayload> = (value: TPayload) => TSelf;
```

`ArgumentMismatch` and `CheckedArguments` are deleted.

`tsc` 5.6.3 with `strict` and `exactOptionalPropertyTypes` compiled these declarations, with `Foo("asdf")` assignable to `string`, `"asdf"` not assignable to `Foo`, a `Cursor` not assignable to `Foo`, the recursive `Branded<'P', ReadonlyArray<P> | string>` and `Branded<'Path', { readonly parent: Path | null }>`, and `'Compact' | 'Full'` narrowed by `===`. The scratch file is not in the repository.

### The self type of an entity

```rust
// from crates/typescript_artifacts/src/self_type.rs, a new file
/// The TypeScript type of a value of `entity`: `typeof <E>__entity` for an
/// opaque entity, `'<E>'` for a unit, `<E>__self_type` for a wrapper or a
/// record, and `string`, `number` or `boolean` for a built-in entity.
pub(crate) fn value_type_of_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType>

/// The TypeScript type of a value of `type_`. `Array<T>` is `ReadonlyArray<T>`,
/// `Option<T>` is `T | null`, and a union is the union of the types of its
/// members.
pub(crate) fn value_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &Wrapper<EntityName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType>

/// `{ readonly <key>: <type>; ... }`
fn record_payload_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &RecordShape,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType>

/// The module `<E>/self_type.ts`. `None` when `entity` is not a wrapper or a
/// record.
#[memo]
pub(crate) fn self_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>
```

- `ModuleImports` gains `ImportedName::SelfType(EntityName)` and `fn self_type(&mut self, entity: EntityName) -> Result<TypeScriptType, IdentifierError>`, which records `import type { <E>__self_type } from '<path to <E>/self_type>'` and returns the reference. `names.rs` gains `SELF_TYPE = "self_type"`, `self_type_name(entity)` and `entity_artifact_path(entity, stem)`, which is `<E>/<stem>.ts`.
- `ModuleImports::entity_type` keeps its name and its body, and its only caller is `value_type_of_entity` for `DeclaredShape::Opaque`.
- `TypeScriptKeyword` gains `Number` and `Boolean`. `RuntimeTypeName` gains `Branded` and `ShapedEntity`, and loses `ArgumentMismatch` and `CheckedArguments`. `TypeScriptType::IntegerLiteral`, `TypeScriptType::BooleanLiteral` and `TypeScriptType::UnlabelledTuple` lose their only caller, `argument_type`, and are deleted with their printer arms in `swc.rs`.
- The four callers of `entity_type` change: `param_type_module` (`crates/typescript_artifacts/src/param_type.rs:64`) and `entrypoint.rs:56` call `value_type_of_entity`, `field_overload` (`crates/typescript_artifacts/src/iso.rs:181`) calls `value_type_of_entity` for `TRecord`, and `parameters_type_module` (`crates/typescript_artifacts/src/parameters_type.rs:64`) calls `value_type` on `definition.type_`.
- `generate_artifacts` (`crates/typescript_artifacts/src/lib.rs:51`) chains `self_type_artifact` for each of `declared_entity_names` after the files of the fields.

```ts
// generated by crates/typescript_artifacts/src/self_type.rs: __isograph/Cursor/self_type.ts
import type { Branded } from '@isograph/runtime';

export type Cursor__self_type = Branded<'Cursor', string>;
```

```ts
// generated by crates/typescript_artifacts/src/self_type.rs: __isograph/Path/self_type.ts
import type { Branded } from '@isograph/runtime';

export type Path__self_type = Branded<
  'Path',
  { readonly parent: Path__self_type | null }
>;
```

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs: demos/presidents/src/__isograph/Root/fields/president/parameters_type.ts, after this change
export type Root__president__parameters = readonly [number: number];
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs: demos/presidents/src/__isograph/String/fields/uppercase/param_type.ts, after this change
export type String__uppercase__param = {
  readonly data: null;
  readonly parameters: readonly [];
  readonly self: string;
};
```

### `iso.ts`

```rust
// from crates/typescript_artifacts/src/iso.rs
fn entity_overload(
    entity: EntityName,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("entity {entity}"),
        returns: imports.runtime_type(RuntimeTypeName::Entity)?,
    }
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after this change
fn entity_overload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Overload>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let returns = match declared_entity_shape(db, client, entity).clone_err()? {
        DeclaredShape::Opaque => imports.runtime_type(RuntimeTypeName::Entity)?,
        DeclaredShape::Unit => TypeScriptType::StringLiteral(entity.lookup().to_owned()),
        DeclaredShape::Wrapper(payload) => {
            let payload = value_type(db, client, payload, imports)?;
            imports.generic_runtime_type(
                RuntimeTypeName::ShapedEntity,
                vec![imports.self_type(entity)?, payload],
            )?
        }
        DeclaredShape::Record(record) => {
            let payload = record_payload_type(db, client, record, imports)?;
            imports.generic_runtime_type(
                RuntimeTypeName::ShapedEntity,
                vec![imports.self_type(entity)?, payload],
            )?
        }
    };
    Overload {
        literal: format!("entity {entity}"),
        returns,
    }
    .wrap_ok()
}
```

`entity_overload` reads `declared_entity_shape`, whose type has no `BuiltIn` variant, because `declared_entity_names` lists only `entity` literals.

```rust
// from crates/typescript_artifacts/src/iso.rs, iso_module, after this change
    let mut overloads = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let declared = declared_field(db, client, key.entity, key.selectable).clone_err()?;
            field_overload(db, client, key.dereference(), declared, &mut imports)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
```

- `push_argument_mismatches`, `argument_type` and `write_selection` are deleted. `write_value` and `write_separated` move to `argument_types.rs` as `print_value`.
- `field_overload` loses its `mismatches` parameter and the `CheckedArguments` branch, and gains `db` and `client` for `value_type_of_entity`. Its return type becomes `DiagnosticResult<Overload>`.

```ts
// generated by crates/typescript_artifacts/src/iso.rs: demos/presidents/src/__isograph/iso.ts, after this change
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.MountRushmorePage', T>,
): IdentityWithInput<Root__MountRushmorePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.number', T>,
): IdentityWithInputTo<President__number__param, number>;
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs: the overloads of entity Cursor(String), entity Compact() and entity Point { x: Int, y: Int }
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Compact', T>,
): 'Compact';
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Cursor', T>,
): ShapedEntity<Cursor__self_type, string>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Point', T>,
): ShapedEntity<
  Point__self_type,
  { readonly x: number; readonly y: number }
>;
```

## Transforms and host errors

An `entity` literal has three forms in the host file:

```ts
// from a project's source file
export const Clock = iso(`entity Clock`)<Date>();        // replaced with undefined, as today
export const Compact = iso(`entity Compact()`);          // replaced with 'Compact'
export const Cursor = iso(`entity Cursor(String)`);      // replaced with (x) => x
```

```js
// from libs/isograph-babel-plugin/compileTag.js, after this change
const unitEntityRegex = /^\s*entity\s+([^\s(){}<@]+)\s*\(\s*\)/;
const shapedEntityRegex = /^\s*entity\s+[^\s(){}<@]+\s*[({]/;
const entityRegex = /^\s*entity\s+\S/;
```

- `parseIsoLiteral` returns `{ kind: 'unitEntity', name }` when `unitEntityRegex` matches, `{ kind: 'shapedEntity' }` when `shapedEntityRegex` matches, and `{ kind: 'entity' }` when `entityRegex` matches, tested in that order.
- `compileTag` replaces `iso(...)` with `t.stringLiteral(name)` for a unit and with `x => x` for a shaped entity. When `iso(...)` is the callee of a call, it throws "Invalid iso tag usage. An entity literal with a shape is not called: iso(`entity Name(Type)`)."
- The SWC plugin's `IsoLiteral` (`crates/swc_isograph_plugin/src/lib.rs:230`) gains `UnitEntity(String)` and `ShapedEntity`, and `compile_iso_call_statement` has the same three branches, with `IsographTransformError::ShapedEntityLiteralCalled` for the call. `ENTITY_REGEX` is joined by `UNIT_ENTITY_REGEX` and `SHAPED_ENTITY_REGEX` with the patterns above.
- `literal_errors` (`crates/isograph_extract_typescript/src/lib.rs:101`) reports `TypeScriptHostError::CalledShapedEntity` at the literal's span for an `IsoLiteralItem::Entity` whose `shape` is `Some` and whose `associated_js_function` is `Present`.

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after this change
    #[error(
        "An entity literal with a shape is the entity's constructor, and it is not called: export const Name = iso(`entity Name(Type)`);"
    )]
    CalledShapedEntity,
```

## Migration

- `demos/presidents/src/data-layer/entities.ts` deletes `StringEntity` and `Int`. `Name` stays opaque: `President.name`'s function returns `self.name`, a plain string from the opaque `President`, and `entity Name(String)` would need `Name(self.name)` there.
- Every generated file of the demo that imports `Int__entity` or `String__entity` (`iso.ts`, six `parameters_type.ts` files and `String/fields/uppercase/param_type.ts`) prints `number` or `string` instead.
- The demo writes literals only in `Root.MountRushmorePage` (`president(1)`, `president(3)`, `president(26)`, `president(16)`), and each fits `Int`.
- `crates/isograph_compiler/src/test_profile.rs` and `crates/typescript_artifacts/tests/generate_artifacts.rs` declare `entity Int` or `entity String` in fixtures. Those declarations are deleted, because they are now duplicate definitions.
- The tests of #1180 (`the_overload_of_a_field_that_passes_a_literal_checks_it_against_the_parameter`) are deleted. `a_variable_whose_type_does_not_fit_the_position_it_fills_is_an_error` moves from the planner's tests to `argument_types.rs` and asserts `argument_type_errors`.

`mental-model.md` changes:

- "Entity" gains: "A named entity's values are opaque or shaped. An opaque entity's values are host-language values that the compiler does not read. A shaped entity is a unit (`entity Compact()`), a wrapper (`entity Cursor(String)`) or a record (`entity Point { x: Int, y: Int }`). `String`, `Int` and `Boolean` are shaped entities that the compiler defines."
- "EntityDeclaration" states the grammar of this doc and the struct gains `shape: Option<EntityShape>`.
- In "SelectableDeclaration", the paragraph at `:228` ("A type in iso ... is an entity name. ... A nullable or list type is an entity whose backing type the project declares ...") is replaced by: "A type in iso, the type after `to` and the type of an argument definition, is a union of entity names, `Array<T>` and `Option<T>`. Absence is `Option<T>`."
- In "Arguments", `ArgumentDefinition.type_` is `Wrapper<EntityName>`, `ArgumentValue` gains `Unit(EntityName)`, `Wrapped(EntityName, ArgumentValue)` and `Record(EntityName, Vec<ObjectEntry>)`, and the sentence "TypeScript checks a literal argument against the backing type of the entity ..." at `:291` is replaced by: "The compiler checks every argument of every selection against the type of the parameter that it fills. A literal fits a shaped entity's shape. An opaque entity accepts no literal, only a variable of its type."

## Consequences for other docs

These docs are not edited here.

- iso-type-annotations.md: D4 is reversed. Absence is `Option<T>`, `Null` is not a type, and T2 no longer arises. `WrapperVariant::Null` is deleted, `TypeName::Null` becomes `TypeName::Option`, and `Option` is reserved as `Array` is. Its section "A parameter whose type includes a list of itself" (`:907`) becomes false: `entity P(Array<P> | String)` makes `Tree(P([path]))` legal inside `field Query.Tree(path: P)`, and `Path { parent: path }` is accepted for `entity Path { parent: Option<Path> }`. The planner's growing-argument check (`growing_argument_check`, `crates/isograph_compiler/src/execution_plan.rs:891`) remains needed. A unit needs no `@discriminated` type guard, because the runtime can test `value === 'Compact'`. Whether U3's directive is then needed only for opaque entities, wrappers and records is a question for that doc.
- argument-type-checks.md (past): its literal check is deleted and its variable check moves out of the planner.
- generic-entities.md: a type argument is printed as the self type of this doc. Its relation of two `AppliedEntity` values replaces the `Inner` arm of `member_fits` when it lands.
- conditional-selections.md: its example `Contact({ kind: "email" })` is an anonymous object literal, which the held option of E1 rejects. With members declared as units (`entity ByName()`, `entity ByEmail()`) it is `Contact(ByEmail())`, and the predicate can be the unit test `value === 'ByEmail'`. With members that carry data it is `Contact(ByEmail { address: "..." })`. Its section 8 says "A literal that a condition passes to a predicate is not checked against the type of the predicate's parameter, as no literal is checked today". After this doc that literal is checked by the same `check_value` against the predicate's parameter type (open question E11).
- loadable.md: `typeof Cursor__entity` (`:39`) becomes `Cursor__self_type`, and the cursor round trip needs one declaration, `entity Cursor(String)`. A field returns `Cursor(text)`, and the loadable function's parameter accepts only a `Cursor`.

## Each property this design alters

- #1180 is reversed. The compiler judges literals. The TypeScript overload check (`ArgumentMismatch`, `CheckedArguments`, the `never` placeholder for a variable inside a literal, `push_argument_mismatches`, `argument_type`) is deleted.
- The variable check runs over every declared field's selections, at any depth, and not only over the selections that a plan reaches. It no longer skips the selections under a field without `to` (`crates/isograph_compiler/src/execution_plan.rs:326`); such a selection set is a validation error, and the check records it as `InvalidDeclaration`. The check moves from `composed_selection_set` to the memo `argument_type_errors`, and a plan whose variable does not fit is `Ok`. Artifacts are still not written while the error stands.
- A variable inside a list or a record literal is checked against the item type or the key's type. Today it is checked by neither check.
- An opaque entity accepts no literals. Today a literal that the backing type accepts fits through TypeScript: `"compact"` fits an entity backed by `'compact' | 'full'`, and `null` fits an entity backed by `number | null`.
- A parameter whose values are a fixed set of choices, which today accepts a string literal through TypeScript (`'compact' | 'full'`), has no string literal after this design. The project declares a union of unit entities, `size: Compact | Full`, and writes `Compact()`.
- D4 of iso-type-annotations.md is reversed: absence is `Option<T>`, a built-in structural type that takes one type argument, and `Null` is not a type. T2 no longer arises.
- `String`, `Int` and `Boolean` are entities that the compiler defines. A project's `entity String` or `entity Int` is a duplicate definition. `Entity.definition` becomes `EntityDefinition`, and a built-in entity has no location.
- The self type of a built-in entity is printed inline (`string`, `number`, `boolean`), and `Option<T>` is printed `T | null`, where today it is `typeof <E>__entity` from the project's export.
- The grammar gains `entity Name()`, `entity Name(Type)`, `entity Name { key: Type }` and the values `Name()`, `Name(value)` and `Name { ... }`. An identifier followed by a parenthesis group or a brace group in value position is no longer a variable followed by leftover tokens.
- `ArgumentValue` splits. `WrittenArgumentValue` records the constructor name, which the check reads, and `ArgumentValue<PlanVariable>` is the erased value. `ReaderSelection` and `ReaderSelectionSet` take the value type as their type parameter instead of the variable type. The constructor name is an `EntityNameWrapper` in the parser, a resolve leaf with semantic token type `type`, read by hover, go-to-definition and find-references.
- An `entity` literal with a shape is not called and is not given a type argument. Its exported const is a function (wrapper or record) or a string (unit). Babel, SWC and `literal_errors` gain a branch for it.
- iso-type-annotations.md's proof that a parameter cannot be a list of itself becomes false. The growing-argument check remains needed.
- `mental-model.md` "Entity", "EntityDeclaration", "SelectableDeclaration" and "Arguments" change, and the sentence "a nullable or list type is an entity whose backing type the project declares" is deleted.
- A directive argument that is `Name(...)` or `Name { ... }` is a deserialization error, as an object or a list is today.
- `iso.ts` returns the plain identity type for every field, and imports `<E>/self_type.ts` for each shaped entity that an overload names. Each wrapper and record entity has a new artifact, `<E>/self_type.ts`.
- `ValueKeyNameWrapper` and `ObjectLiteral` get parent enums, because they appear in two positions.
- `null` fits only `Option<T>`, and a value of `T` fits `Option<T>` with no constructor. `Option<Option<T>>` and a union member `Option<T>` are type errors at the declaration that writes them.
- `Option` is a reserved name, as `Array` is, and `Null` is an ordinary name that a project may declare.
- If the owner accepts the held option of E16 (declared unions), these also change. A union in a type is a declared name, and there is no anonymous union, because absence is `Option<T>` and not `| Null`. iso-type-annotations.md's union syntax in parameter types and its union after `to` (its change 4) change to names. conditional-selections.md's `ContactBy` union becomes a declaration. Each host's generated types name each union (TypeScript `type Size = 'Compact' | 'Full'`).

## Constructs that AGENTS.md asks to be raised

- `type_fits` and `member_fits` return `bool`. The two cases are "fits" and "does not fit", and the callers negate or combine them with `all` and `any`. Upstream's `variable_type_satisfies_argument_type` returns `bool` (`isograph/crates/isograph_schema/src/validate_argument_types.rs:54`), and #1180's `variable_type_satisfies` did.
- `BuiltInEntity::of` returns `Option`. `None` is a name that the compiler does not define, which every project entity is.
- `parse_constructed_value` returns an expectation error where `consume_argument_list` returns `None`. The caller's lookahead makes that branch unreachable, and the code returns an error instead of panicking.
- `entity_export` returns a `Diagnostic` for a built-in entity, which its callers do not pass. The branch is reachable only through a caller that skips `value_type_of_entity`.
- No `Arc`, `Rc`, `Mutex`, `Cell`, `static`, atomic, trait or `Infallible` is added. `wrapper_cycle` is a worklist loop.

## Open questions

Each question states upstream's behavior, the options, the costs and the held option.

- E1 asks whether an anonymous object literal `{ ... }` is accepted for a single expected record entity. Upstream accepts an object literal for an entity or for any member of a union (`isograph/crates/isograph_schema/src/validate_argument_types.rs:247`). The options are these: (a) the name is required, `Point { x: 1, y: 2 }`, and `{ x: 1, y: 2 }` is the error `UnnamedObject`; (b) the name may be omitted when the expected type has exactly one record member, and is required to pick a member of a union with two or more records. The owner's ruling that a wrapper's name is never omitted is evidence for (a). The cost of (a) is this: it breaks conditional-selections.md's form `Contact({ kind: "email" })` and deviates from upstream's anonymous object. The cost of (b) is this: a record and a wrapper differ in whether the name is optional, and adding a second record to a union turns every unnamed literal of that type into an error. This doc holds (a), by consistency with the wrapper ruling.
- E2 asks how a unit entity is declared. It must be in the iso literal, because the compiler does not read the host call, and today `entity Foo` with `<T>()` declares an opaque entity. Upstream has no unit entity; a GraphQL enum value is the nearest construct. The options are these: (a) `entity Compact()`, an empty payload list; (b) a directive, `entity Compact @unit`; (c) a keyword, `unit Compact` or `entity Compact unit`. The cost of (a) is this: `()` and `(String)` differ by one token, and an author who deletes a payload type silently turns a wrapper into a unit. The cost of (b) is this: a directive decides the kind of a declaration, the shape needs `entity_directive_set` before it can be read, and a directive list is validated on demand, so a misspelled `@unti` declares an opaque entity that accepts no literal. The cost of (c) is this: a new keyword in the transforms' regular expressions and in the parser's dispatch (`crates/isograph_parser/src/parse_iso_literal.rs:226`). This doc holds (a), because the declaration then reads like its value, `Compact()`.
- E3 asks how a unit's value is written. A bare `Compact` in value position is a variable reference today, because a variable is a bare identifier (`president(number)`, positional-arguments.md). Upstream writes a variable `$number`, so its bare identifier is free (`isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:598`). The options are these: (a) `Compact()`; (b) a bare name, resolved as a variable first and as an entity second; (c) a capitalization rule, where a bare identifier that starts with an upper-case letter is an entity. The cost of (a) is this: two characters that carry no data. The cost of (b) is this: the parser cannot record what the text is, a later declaration of a variable named `Compact` silently changes the meaning of the literal, and hover and semantic tokens need the schema to decide the token type. The cost of (c) is this: a naming rule that the language does not have anywhere else, and a variable named `Count` becomes impossible. This doc holds (a).
- E4 asks whether wrappers and records carry a tag at run time, so that every union of shaped entities is distinguishable without `@discriminated` type guards. Upstream tags every record with `__typename` (iso-type-annotations.md, section "How the runtime learns the member"). The options are these: (a) erased, as decided in chat; (b) a wrapper or a record is `{ kind: '<Name>', value }` at run time. The cost of (a) is this: a union of two wrappers or two records needs a type guard to be tested, and `Ok<T> | Err<E>` cannot be told apart (E8). The cost of (b) is this: the framework defines the representation of those values, which iso-type-annotations.md's option (a) under U1 rejects as contradicting "the framework is dumb", a field's function receives `{ kind, value }` instead of the payload, and a host value is not the payload. This doc holds (a), because the owner decided erasure and the framework does not define a value's representation.
- E5 asks whether a record shape gives selectables, so that `entity Point { x: Int, y: Int }` has `Point.x`. Upstream checks an object literal's keys against the entity's selectables (`isograph/crates/isograph_schema/src/validate_argument_types.rs:370`), because a GraphQL input object's fields are its selectables. The options are these: (a) no; (b) yes, each key is a selectable whose function reads the key. The cost of (a) is this: a field on `Point` that needs `x` declares `field Point.x to Int` itself and reads `self.x`. The cost of (b) is this: the compiler generates a function for each key, which is a second way for a selectable to come to exist, and "Where entities and selectables come from" says the core does not branch on how a selectable came to exist. This doc holds (a).
- E6 asks whether a record literal may omit a key whose type is `Option<T>`. Upstream allows it (`isograph/crates/isograph_schema/src/validate_argument_types.rs:394`). The options are these: (a) every key is written; (b) a key whose type is `Option<T>` may be omitted. The cost of (a) is this: `Point { x: 1, label: null }` writes `null` explicitly. The cost of (b) is this: under erasure an omitted key is absent at run time, so the generated type must say `label?: string | null` with `exactOptionalPropertyTypes`, or the compiler writes `null` into the erased value, which is a value the literal did not write. This doc holds (a).
- E7 asks how host code names a shaped entity's self type. The options are these: (a) import `<E>__self_type` from the generated `__isograph/<E>/self_type.ts`; (b) `ReturnType<typeof Cursor>`, written by the user; (c) a runtime helper `SelfType<typeof Cursor>`. The cost of (a) is this: a host file imports from the artifact folder, as it imports an entrypoint today. The cost of (b) is this: it does not apply to a unit, whose const is a string. The cost of (c) is this: a type in the runtime whose only reader is host code. This doc holds (a).
- E8 asks whether shaped generic entities exist, so that a `Result` can be written as a literal in iso (`entity Ok<T>(T)`, `entity Err<E>(E)`, and `Result<T, E>` standing for `Ok<T> | Err<E>`). Upstream has no generics. This needs three things. First, type parameters inside shapes, which is generic-entities.md extended to shapes. Second, a runtime tag on wrappers: under erasure `Ok(x)` is `x` and `Err(e)` is `e`, so a `Result` cannot be told apart at run time and the field's function cannot narrow it. This is E4 with a concrete case: erasure cannot express a sum type whose members have overlapping payloads. Third, a way to name a union, because the grammar has no type alias. The options are these: (a) `Result` stays opaque, as generic-entities.md designs it, and a parameter of type `Result<User, LoginError>` accepts only variables; (b) shaped generics, tags and a type alias form, `type Result<T, E> = Ok<T> | Err<E>`. The cost of (a) is this: no literal `Result` in an argument. The cost of (b) is this: all three additions, and the tag reverses E4. This doc holds (a): `Result` stays opaque until a literal `Result` in an argument has a consumer, and erasure stays.
- E9 asks how the built-in entities are provided. Upstream inserts its scalars with no location in the protocol's schema (`isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50`). The options are these: (a) `source_entity_definitions` chains a fixed list, and `Entity.definition` is `EntityDefinition`; (b) `@isograph/runtime` ships a source file with iso literals that the project's globs include. The cost of (a) is this: go-to-definition on `String` has no target. The cost of (b) is this: a built-in's shape is a primitive that no iso literal can declare, so the source file needs a declaration form that projects cannot use, and every project's globs must include a file in `node_modules`. This doc holds (a), which is upstream's.
- E10 asks where the type check lives and whether the planner reads it. Upstream checks in validation (`isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:38`). The owner decided for #1180 that arguments are checked during artifact generation. The options are these: (a) a memo per declared field, read by `compiler_errors_in_file`, and the planner does not read it; (b) the planner reads it and an entrypoint's plan is `Err` when a field that it plans has an argument type error; (c) item validation. The cost of (a) is this: a plan can be built for a field whose arguments do not fit, which is harmless because `isograph compile` writes no artifacts while a compiler error stands. The cost of (b) is this: every plan memo depends on the check of every field it plans, and the error is reported twice. The cost of (c) is this: validation is per literal, and the check reads other literals' declarations, so an edit to one field's parameters re-validates every literal that selects it. This doc holds (a).
- E11 asks whether a literal that a condition of conditional-selections.md passes to a predicate is checked. The options are these: (a) the same `check_value` against the predicate's parameter type; (b) no check, as that doc says today. The cost of (a) is this: the check walks conditions as well as selections. The cost of (b) is this: a predicate receives a value that its parameter type does not have. This doc holds (a), applied when conditional-selections.md lands.
- E12 asks how the generated self type is named and where it lives. The options are these: (a) `<E>__self_type` in `__isograph/<E>/self_type.ts`; (b) in `iso.ts` itself. The cost of (a) is this: a new folder level `<E>/` next to `<E>/fields/`. The cost of (b) is this: every host file that names a self type imports `iso.ts`, which changes on every edit. This doc holds (a), parallel to `output_type.ts`.
- E13 asks whether a constructed value with no payload but a wrapper type, `Cursor()`, is a parse error or a check error. The parser records the argument list as written, so this doc holds that it is the check's `ConstructorShapeMismatch::Wrapper`, by "Validate on demand".
- E14 asks whether `ArgumentValue<TVariable>` keeps its type parameter after the split. After this doc it is instantiated with `PlanVariable` only. The options are these: (a) keep it, which keeps the existing property; (b) drop it, which is a mechanical change to every reader of `ArgumentValue`. This doc holds (a), and (b) is a separate cleanup if the owner asks for it.
- E15 asks whether the shape of an entity declaration is written before or after its type parameters when generic-entities.md lands: `entity Box<T>(T)`. This doc holds that type parameters come first, and E8 decides whether such a declaration exists.
- E16 asks whether unions are anonymous or declared with a name. The owner said: "I don't really care about whether you can have anonymous unions per se." That is an input and not a decision to remove them. iso-type-annotations.md's decision list says "Union types are the direction: `foo: Bar | Baz`". Upstream's iso types have no union syntax (iso-type-annotations.md, section "Today"), and a GraphQL union is declared with a name (`union U = A | B`). The options are these: (a) anonymous unions, `size: Compact | Full` written inline in any type; (b) declared unions, `entity Size = Compact | Full` (the syntax is open). Absence is `Option<T>` (owner's decision), so under (b) there is no anonymous union at all. The membership check is the same in both options: a union is a set of members, and a declared union looks the set up, so the checker does not get smaller under (b). The cost of (a) is this: the grammar still has no way to name a union, which is the missing piece for `Result<T, E>` standing for `Ok<T> | Err<E>` (E8); there is no declaration on which a future runtime tag or discrimination rule for the members would be written (E4); and a generated host type has no name (TypeScript writes the members inline instead of `type Size = 'Compact' | 'Full'`, and a Swift host has no enum name). The cost of (b) is this: iso-type-annotations.md's union syntax in parameter types and its union after `to` (its change 4) change to names, conditional-selections.md's `ContactBy` union becomes a declaration, and a one-off union needs a declaration. This doc holds (b). The examples in this doc write `Compact | Full` inline; under (b) they write `entity Size = Compact | Full` and `size: Size`.
- E17 asks whether a value of `T` passed where `Option<T>` is expected is written bare or as `Some(x)`. Upstream accepts a non-null value at a nullable position (`isograph/crates/isograph_schema/src/validate_argument_types.rs:54`, `:227`). The options are these: (a) bare, so `5` fits `Option<Int>` and `null` is the absent value; (b) `Some(5)` and `None()`, as for a declared wrapper. The cost of (a) is this: `Option` is the one wrapping type whose name is omitted, which the owner's ruling allows because it covers declared nominal wrappers and `Option` is structural like `Array`. The cost of (b) is this: every optional argument writes `Some(...)`, `Some` and `None` become reserved constructor names, and the literal still erases to the bare value, so the name carries nothing at run time. This doc holds (a).
- E18 asks what `Option<Option<T>>` means. Under the erased encoding TypeScript writes `T | null`, so `Some(None)` and `None` are both `null` and the type cannot be represented. The options are these: (a) `Option<Option<T>>` is a type error at the declaration that writes it (`TypeAnnotationError::NestedOption`), and so is a union member `Option<T>` (`OptionInUnion`); (b) `Option` is tagged at run time, `{ some: value }` or `null`. The cost of (a) is this: a parameter cannot distinguish "not given" from "given as absent", and a project that needs it declares a unit or a wrapper for the inner absence. The cost of (b) is this: every optional value in every field's function is wrapped, which is the framework defining a value's representation, as E4's option (b) does. This doc holds (a).

## Changes, in order

### 0. Prerequisite: iso-type-annotations.md changes 1 and 2

A shape's types and the relation need unions, `Option<T>` and `Array<T>`. Today a parameter's type is a bare `EntityNameWrapper` (`crates/isograph_parser/src/variables.rs:28`) and a wrapper is a parse error. This doc depends on iso-type-annotations.md's change 1 (the tokens `<`, `>` and `|`) and change 2 (the switch) landing first. That doc predates #1190, and its snippets are rewritten against `e187c133a` before it is implemented, with D4 reversed: absence is `Option<T>`, so `WrapperVariant` has no `Null` variant, `Wrapper` has an `Option` variant, and T2 does not arise. Its verification is its own.

### 1. Prefactor: built-in entities

- This change adds `EntityDefinition`, `BuiltInEntity`, the built-in arm of `source_entity_definitions`, the `Option<DefinitionLocation>` of `EntityOrSelectable::definition`, `TypeScriptKeyword::Number` and `Boolean`, and prints a built-in entity's self type inline. `parameters_type.ts` still takes an `EntityName` (before change 0) or a `Wrapper` (after it).
- It deletes `entity String` and `entity Int` from the demo and from the test fixtures.
- It can land before change 0.
- The user sees this: `field String.uppercase` works without a declaration of `String`, go-to-definition on `String` returns nothing, and `entity Int` in a project is "Entity `Int` is defined more than once."
- The verification is `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `pnpm -C demos/presidents typecheck`.

### 2. Prefactor: the declaration selection set holds `WrittenArgumentValue`

- This change adds `WrittenArgumentValue` with the variants that `ArgumentValue` has today, makes `ReaderSelection` and `ReaderSelectionSet` generic over the value type, and makes `compose_value` convert `WrittenArgumentValue` to `ArgumentValue<PlanVariable>`.
- No behavior changes. The generated files are byte for byte the same.
- The verification is `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `git diff --exit-code demos/presidents/src/__isograph` after `isograph compile` in the demo.

### 3. Prefactor: the variable check moves out of the planner

- This change adds `argument_types.rs` with `argument_type_errors`, `argument_type_errors_in_file`, `type_fits`, `member_fits`, `VariableTypeMismatch` and `CompilerError::ArgumentType`, and checks variables only, at every position (top-level arguments, list items and object entries), over every declared field. It deletes `VariableCheck`, `Callee`, `Expected`, `Received` and `AddressedPlanError::VariableTypeMismatch` from the planner. It moves `ArgumentPlace` to `plan_error.rs`.
- It lands after change 0, because the relation is over `Wrapper<EntityName>`. The TypeScript literal check of #1180 stays until change 5.
- The user sees this: a variable that does not fit is reported in a field that no entrypoint plans, and inside a list literal.
- The verification is `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`.

### 4. Shapes

- This change adds the entity declaration grammar, `EntityShapeDeclaration` and its parts, `ShapeError`, `DeclaredShape`, `EntityShape`, `RecordShape`, `entity_declaration`, `declared_entity_shape`, `entity_shape`, `wrapper_cycle`, the validation of an entity declaration, `Branded`, `ShapedEntity`, `self_type.rs`, `<E>/self_type.ts`, the new `entity_overload`, the Babel and SWC branches, and `CalledShapedEntity`.
- A shaped entity can be declared, its self type is branded, and a host value is made with its constructor. No literal names it yet.
- The verification is `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p swc_isograph_plugin`, `pnpm -C libs/isograph-babel-plugin test`, and `pnpm -C demos/presidents typecheck`.

### 5. Literals and the reversal of #1180

- This change adds `ConstructedValue`, `RecordLiteral`, `ObjectLiteralParent`, `ValueKeyNameWrapperParent`, the `Unit`, `Wrapped` and `Record` variants of `WrittenArgumentValue`, `ConstructorArityError`, `ValueStep::Wrapped`, the literal arms of `check_value`, `LiteralTypeMismatch`, `ConstructorShapeMismatch`, `RecordKey`, `UnnamedObject`, `print_value`, the erasure arms of `compose_value`, the directive deserializer arms, and the references of constructor names.
- It deletes `push_argument_mismatches`, `argument_type`, `write_selection`, `ArgumentMismatch`, `CheckedArguments`, `TypeScriptType::IntegerLiteral`, `TypeScriptType::BooleanLiteral` and `TypeScriptType::UnlabelledTuple`.
- It makes the `mental-model.md` edits of the section "Migration".
- The user sees every error of the section "What the user writes and sees", and `president("x")` in the demo is a compiler error at `"x"` instead of a TypeScript error at the field's function.
- The tests cover each error of that section; a list literal against `Array<Int>` and against `Array<Int> | Array<String>`; a variable inside `Cursor(s)`, inside a list and inside a record; `null` and `1` against `Option<Int>`, `null` against `Int`, a variable of type `Option<Int>` against `Int` and of type `Int` against `Option<Int>`; `Option<Option<Int>>` and `Option<Int> | String` in a declaration; a literal against an opaque entity; `Cursor()`, `Compact("x")` and `Cursor("a", "b")`; resolution of a position on a constructor name to `EntityNameWrapper`; the semantic token of a constructor name; the erased plan values of `Compact()`, `Cursor("abc")` and `Point { x: 1, y: 2 }`; equal record plan keys for `Cursor("abc")` and a variable bound to `"abc"`; a directive argument `@d(Compact())`; and the degenerate cases `entity Empty {}`, `Empty {}`, `entity P(P | String)`, `entity A(B)` with `entity B(A)`, and `entity P(Array<P> | String)`.
- The verification is `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p prelude pending_docs`, `pnpm -C demos/presidents typecheck`, `pnpm -C libs/isograph-runtime test`, and `grep -rn "ArgumentMismatch\|CheckedArguments" crates libs demos` returns nothing.
